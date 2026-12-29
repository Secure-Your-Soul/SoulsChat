use futures::StreamExt;
use nym_sdk::mixnet::{MixnetClientBuilder, MixnetMessageSender, Recipient, StoragePaths};
use std::path::PathBuf;
use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub enum NetCommand {
    SendMessage { to: String, payload: Vec<u8> },
}

#[derive(Debug, Clone)]
pub enum NetEvent {
    MyAddress(String),
    IncomingMessage { payload: Vec<u8> },
    Status(String),
}

pub async fn run_nym_backend(
    storage_dir: PathBuf,
    mut cmd_rx: mpsc::UnboundedReceiver<NetCommand>,
    event_tx: mpsc::UnboundedSender<NetEvent>,
) {
    let _ = event_tx.send(NetEvent::Status("Przygotowywanie magazynu...".into()));

    if let Err(e) = std::fs::create_dir_all(&storage_dir) {
        let _ = event_tx.send(NetEvent::Status(format!("Błąd tworzenia katalogu: {e}")));
        return;
    }

    let storage_paths = match StoragePaths::new_from_dir(&storage_dir) {
        Ok(paths) => paths,
        Err(e) => {
            let _ = event_tx.send(NetEvent::Status(format!("Błąd StoragePaths: {e}")));
            return;
        }
    };

    let _ = event_tx.send(NetEvent::Status("Budowanie klienta Nym...".into()));

    let builder = match MixnetClientBuilder::new_with_default_storage(storage_paths).await {
        Ok(b) => b,
        Err(e) => {
            let _ = event_tx.send(NetEvent::Status(format!("Błąd magazynu klienta: {e}")));
            return;
        }
    };

    let disconnected_client = match builder.build() {
        Ok(c) => c,
        Err(e) => {
            let _ = event_tx.send(NetEvent::Status(format!("Błąd budowy klienta: {e}")));
            return;
        }
    };

    let _ = event_tx.send(NetEvent::Status("Łączenie z mixnetem...".into()));

    let mut client = match disconnected_client.connect_to_mixnet().await {
        Ok(c) => c,
        Err(e) => {
            let _ = event_tx.send(NetEvent::Status(format!("Błąd połączenia z mixnetem: {e}")));
            return;
        }
    };

    let _ = event_tx.send(NetEvent::MyAddress(client.nym_address().to_string()));
    let _ = event_tx.send(NetEvent::Status("Połączono".into()));

    loop {
        tokio::select! {
            Some(msg) = client.next() => {
                let _ = event_tx.send(NetEvent::IncomingMessage { payload: msg.message });
            }

            Some(cmd) = cmd_rx.recv() => {
                match cmd {
                    NetCommand::SendMessage { to, payload } => {
                        if let Ok(recipient) = to.trim().parse::<Recipient>() {
                            let _ = client
                                .send_plain_message(recipient, payload)
                                .await;
                        } else {
                            let _ = event_tx.send(NetEvent::Status("Niepoprawny adres odbiorcy".into()));
                        }
                    }
                }
            }
        }
    }
}
use crate::e2ee;
use crate::ratchet;
use crate::state::{ChatMessage, E2EE_IDENTITY, NYM_ADDRESS, NYM_CMD_TX, NYM_MESSAGES, NYM_STATUS, PEER_BUNDLES, SESSIONS};
use dioxus::prelude::{spawn, ReadableExt, WritableExt};

pub fn start_mixnet() {
    if NYM_CMD_TX.read().is_some() {
        return;
    }

    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<NetCommand>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<NetEvent>();

    *NYM_CMD_TX.write() = Some(cmd_tx);

    let storage_dir =
        if let Some(proj_dirs) = directories::ProjectDirs::from("com", "securesouls", crate::state::APP_NAME) {
            proj_dirs.data_local_dir().join("nym-default")
        } else {
            PathBuf::from("./data/nym-default")
        };

    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Nie udało się utworzyć Tokio runtime");

        rt.block_on(run_nym_backend(storage_dir, cmd_rx, event_tx));
    });

    spawn(async move {
        while let Some(ev) = event_rx.recv().await {
            match ev {
                NetEvent::MyAddress(addr) => *NYM_ADDRESS.write() = addr,
                NetEvent::Status(s) => *NYM_STATUS.write() = s,
                NetEvent::IncomingMessage { payload } => {
                    let mut body = String::from("[nie udało się odszyfrować]");
                    let mut chat_id = "unknown".to_string();

                    let id_guard = E2EE_IDENTITY.read();
                    if let Some(id) = id_guard.as_ref() {
                        // 1) spróbuj istniejących sesji ratcheta
                        let mut sessions = SESSIONS.read().clone();
                        let mut handled = false;
                        for (peer_addr, st) in sessions.iter_mut() {
                            if let Ok((sender_nym, bytes)) = ratchet::decrypt_message(id, st, &payload) {
                                chat_id = if sender_nym.is_empty() { peer_addr.clone() } else { sender_nym };
                                body = String::from_utf8_lossy(&bytes).to_string();
                                SESSIONS.write().insert(peer_addr.clone(), st.clone());
                                handled = true;
                                break;
                            }
                        }

                        // 2) jeśli brak sesji, spróbuj zainicjalizować z bootstrapu (wymaga znanego bundle peera)
                        if !handled {
                            if let Ok(env) = bitcode::decode::<ratchet::RatchetEnvelope>(&payload) {
                                if env.ver == 3 {
                                    if let (Some(kem_ct), Some(eph)) = (env.bootstrap_kem_ct.as_ref(), env.bootstrap_eph_x25519.as_ref()) {
                                        let peers = PEER_BUNDLES.read().clone();
                                        if let Some((peer_addr, bundle)) = peers.iter().find(|(addr, b)| *addr == &env.sender_nym || b.ed25519 == env.sender_ed25519).map(|(a,b)|(a.clone(), b.clone())) {
                                            match ratchet::init_session_as_receiver(id, peer_addr.clone(), &bundle, kem_ct, eph, env.header.dh_pub) {
                                                Ok(mut st) => {
                                                    if let Ok((sender_nym, bytes)) = ratchet::decrypt_message(id, &mut st, &payload) {
                                                        chat_id = if sender_nym.is_empty() { peer_addr.clone() } else { sender_nym };
                                                        body = String::from_utf8_lossy(&bytes).to_string();
                                                        SESSIONS.write().insert(peer_addr.clone(), st);
                                                        handled = true;
                                                    }
                                                }
                                                Err(e) => { body = format!("[błąd sesji: {e}]"); handled = true; }
                                            }
                                        } else {
                                            body = "[brak klucza nadawcy - zaimportuj bundle]".to_string();
                                            handled = true;
                                        }
                                    }
                                }
                            }
                        }

                        // 3) fallback: stary format Envelope v2
                        if !handled {
                            let peers = PEER_BUNDLES.read().clone();
                            for (peer_addr, _) in peers.iter() {
                                if let Ok(bytes) = e2ee::decrypt_with(id, &payload) {
                                    chat_id = peer_addr.clone();
                                    body = String::from_utf8_lossy(&bytes).to_string();
                                    break;
                                }
                            }
                        }
                    }

                    NYM_MESSAGES.write().push(ChatMessage {
                        chat_id,
                        from_me: false,
                        body,
                        ts_ms: 0,
                    });
                }
            }
        }
    });
}

pub fn send_mixnet_message(to: impl Into<String>, text: impl Into<String>) -> bool {
    let to = to.into();
    let text = text.into();

    let Some(tx) = NYM_CMD_TX.read().as_ref().cloned() else {
        return false;
    };

    let peer = PEER_BUNDLES.read().get(&to).cloned();
    let Some(peer) = peer else {
        *NYM_STATUS.write() = "Brak klucza E2EE odbiorcy (wymiana kluczy)".into();
        return false;
    };

    let id_guard = E2EE_IDENTITY.read();
    let Some(me) = id_guard.as_ref() else {
        *NYM_STATUS.write() = "Brak tożsamości E2EE".into();
        return false;
    };

    let my_nym = NYM_ADDRESS.read().clone();

    // sesja ratcheta (PFS/PCS) - tworzona przy pierwszej wiadomości
    let mut sessions = SESSIONS.read().clone();
    let st = if let Some(st) = sessions.get_mut(&to) {
        st
    } else {
        match ratchet::init_session_as_sender(me, to.clone(), &peer) {
            Ok(st) => { sessions.insert(to.clone(), st); sessions.get_mut(&to).unwrap() }
            Err(e) => { *NYM_STATUS.write() = format!("Błąd inicjalizacji sesji: {e}"); return false; }
        }
    };

    let payload = match ratchet::encrypt_message(me, &my_nym, st, text.as_bytes()) {
        Ok(p) => p,
        Err(e) => {
            *NYM_STATUS.write() = format!("Błąd szyfrowania: {e}");
            return false;
        }
    };
    SESSIONS.write().insert(to.clone(), st.clone());

    tx.send(NetCommand::SendMessage { to, payload }).is_ok()
}
