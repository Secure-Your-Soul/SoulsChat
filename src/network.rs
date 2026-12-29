use crate::platforms::{
    NymAdapter, PeerId, PlatformCommand, PlatformEvent, PlatformKind, TransportAdapter, WirePacket,
};
use std::path::PathBuf;
use tokio::sync::mpsc;

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
fn sessions_db_path() -> PathBuf {
    if let Some(proj_dirs) =
        directories::ProjectDirs::from("com", "securesouls", crate::state::APP_NAME)
    {
        proj_dirs.data_local_dir().join("souls.fjall")
    } else {
        PathBuf::from("./data/souls.fjall")
    }
}

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
fn persist_sessions_best_effort() {
    let _ = crate::crypto::e2ee::persist_sessions_to_db(&sessions_db_path());
}
#[cfg(not(all(feature = "storage", not(target_arch = "wasm32"))))]
fn persist_sessions_best_effort() {}

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
pub fn persist_mls_best_effort() {
    crate::crypto::e2ee::persist_mls_best_effort_to_db(&sessions_db_path());
}
#[cfg(not(all(feature = "storage", not(target_arch = "wasm32"))))]
pub fn persist_mls_best_effort() {}

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
pub fn load_mls_best_effort() {
    crate::crypto::e2ee::load_mls_best_effort_from_db(&sessions_db_path());
}
#[cfg(not(all(feature = "storage", not(target_arch = "wasm32"))))]
pub fn load_mls_best_effort() {}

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

// Adapter transportu (Nym) uruchamiany przez warstwę platforms.rs
fn start_transport_backend(
    storage_dir: PathBuf,
    mut cmd_rx: mpsc::UnboundedReceiver<NetCommand>,
    event_tx: mpsc::UnboundedSender<NetEvent>,
) {
    let (p_cmd_tx, p_cmd_rx) = mpsc::unbounded_channel::<PlatformCommand>();
    let (p_evt_tx, mut p_evt_rx) = mpsc::unbounded_channel::<PlatformEvent>();

    let adapter = NymAdapter;
    adapter.start(storage_dir, p_cmd_rx, p_evt_tx);

    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Nie udało się utworzyć Tokio runtime");
        rt.block_on(async move {
            loop {
                tokio::select! {
                    Some(ev) = p_evt_rx.recv() => {
                        match ev {
                            PlatformEvent::Ready { local_address, .. } => { let _ = event_tx.send(NetEvent::MyAddress(local_address)); let _ = event_tx.send(NetEvent::Status("Połączono".into())); }
                            PlatformEvent::Incoming { payload, .. } => { let _ = event_tx.send(NetEvent::IncomingMessage { payload }); }
                            PlatformEvent::Status { message, .. } => { let _ = event_tx.send(NetEvent::Status(message)); }
                            PlatformEvent::Error { message, .. } => { let _ = event_tx.send(NetEvent::Status(message)); }
                        }
                    }
                    Some(cmd) = cmd_rx.recv() => {
                        match cmd {
                            NetCommand::SendMessage { to, payload } => {
                                let _ = p_cmd_tx.send(PlatformCommand::Send(WirePacket {
                                    to: PeerId { platform: PlatformKind::Nym, address: to },
                                    payload,
                                }));
                            }
                        }
                    }
                }
            }
        });
    });
}
use crate::crypto::e2ee;
use crate::crypto::ratchet;
use crate::state::{
    ChatMessage, E2EE_IDENTITY, NYM_ADDRESS, NYM_CMD_TX, NYM_MESSAGES, NYM_STATUS, PEER_BUNDLES,
    SEEN_MSG_IDS, SESSIONS,
};
use bitcode::{Decode, Encode};
use dioxus::prelude::{ReadableExt, WritableExt, spawn};
use rand_core::{OsRng, RngCore};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Encode, Decode, Debug)]
enum WireKind {
    Msg(String),
    Ack(u64),
    GroupMsg {
        group_id: String,
        mls_ciphertext: Vec<u8>,
    },
    MlsWelcome {
        welcome: Vec<u8>,
    },
    MlsCommit {
        group_id: String,
        commit: Vec<u8>,
    },
}

#[derive(Clone, Encode, Decode, Debug)]
struct WireMessage {
    id: u64,
    ts_ms: i64,
    kind: WireKind,
}

#[derive(Clone)]
struct PendingMsg {
    to: String,
    payload: Vec<u8>,
    attempts: u8,
    last_sent: Instant,
}

fn pending() -> &'static Mutex<HashMap<u64, PendingMsg>> {
    static P: OnceLock<Mutex<HashMap<u64, PendingMsg>>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(HashMap::new()))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

fn rand_id() -> u64 {
    OsRng.next_u64()
}

fn mark_seen(id: u64) -> bool {
    let mut seen = SEEN_MSG_IDS.write();
    if seen.contains(&id) {
        return false;
    }
    seen.insert(id);
    if seen.len() > 5000 {
        // proste ograniczenie
        let keep: std::collections::HashSet<u64> = seen.iter().copied().take(4000).collect();
        *seen = keep;
    }
    true
}

pub fn start_mixnet() {
    if NYM_CMD_TX.read().is_some() {
        return;
    }
    start_retry_loop();

    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<NetCommand>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<NetEvent>();

    *NYM_CMD_TX.write() = Some(cmd_tx);

    let storage_dir = if let Some(proj_dirs) =
        directories::ProjectDirs::from("com", "securesouls", crate::state::APP_NAME)
    {
        proj_dirs.data_local_dir().join("nym-default")
    } else {
        PathBuf::from("./data/nym-default")
    };

    start_transport_backend(storage_dir, cmd_rx, event_tx);

    spawn(async move {
        while let Some(ev) = event_rx.recv().await {
            match ev {
                NetEvent::MyAddress(addr) => *NYM_ADDRESS.write() = addr,
                NetEvent::Status(s) => *NYM_STATUS.write() = s,
                NetEvent::IncomingMessage { payload } => {
                    let mut body = String::from("[nie udało się odszyfrować]");
                    let mut chat_id = "unknown".to_string();
                    let mut should_push = true;

                    let id_guard = E2EE_IDENTITY.read();
                    if let Some(id) = id_guard.as_ref() {
                        let mut decrypted_bytes: Option<(String, Vec<u8>)> = None;
                        // 1) spróbuj istniejących sesji ratcheta
                        let mut sessions = SESSIONS.read().clone();
                        let mut handled = false;
                        for (peer_addr, st) in sessions.iter_mut() {
                            if let Ok((sender_nym, bytes)) =
                                ratchet::decrypt_message(id, st, &payload)
                            {
                                let cid = if sender_nym.is_empty() {
                                    peer_addr.clone()
                                } else {
                                    sender_nym
                                };
                                decrypted_bytes = Some((cid.clone(), bytes));
                                SESSIONS.write().insert(peer_addr.clone(), st.clone());
                                persist_sessions_best_effort();
                                handled = true;
                                break;
                            }
                        }

                        // 2) jeśli brak sesji, spróbuj zainicjalizować z bootstrapu (wymaga znanego bundle peera)
                        if !handled {
                            if let Ok(env) = bitcode::decode::<ratchet::RatchetEnvelope>(&payload) {
                                if env.ver == 4 {
                                    if let (Some(kem_ct), Some(eph)) = (
                                        env.bootstrap_kem_ct.as_ref(),
                                        env.bootstrap_eph_x25519.as_ref(),
                                    ) {
                                        let peers = PEER_BUNDLES.read().clone();
                                        if let Some((peer_addr, bundle)) = peers
                                            .iter()
                                            .find(|(addr, b)| {
                                                *addr == &env.sender_nym
                                                    || b.ed25519 == env.sender_ed25519
                                            })
                                            .map(|(a, b)| (a.clone(), b.clone()))
                                        {
                                            // Nie nadpisuj istniejącej sesji bootstrapem (ochrona przed resetem/replay)
                                            if SESSIONS.read().contains_key(&peer_addr) {
                                                body =
                                                    "[zignorowano bootstrap: sesja już istnieje]"
                                                        .to_string();
                                                handled = true;
                                            } else {
                                                match ratchet::init_session_as_receiver(
                                                    id,
                                                    peer_addr.clone(),
                                                    &bundle,
                                                    kem_ct,
                                                    eph,
                                                    &env.header_nonce,
                                                    &env.header_ct,
                                                ) {
                                                    Ok((mut st, _header)) => {
                                                        if let Ok((sender_nym, bytes)) =
                                                            ratchet::decrypt_message(
                                                                id, &mut st, &payload,
                                                            )
                                                        {
                                                            let cid = if sender_nym.is_empty() {
                                                                peer_addr.clone()
                                                            } else {
                                                                sender_nym
                                                            };
                                                            decrypted_bytes = Some((cid, bytes));
                                                            SESSIONS
                                                                .write()
                                                                .insert(peer_addr.clone(), st);
                                                            persist_sessions_best_effort();
                                                            handled = true;
                                                        }
                                                    }
                                                    Err(e) => {
                                                        body = format!("[błąd sesji: {e}]");
                                                        handled = true;
                                                    }
                                                }
                                            }
                                        } else {
                                            body = "[brak klucza nadawcy - zaimportuj bundle]"
                                                .to_string();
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
                                    decrypted_bytes = Some((peer_addr.clone(), bytes));
                                    break;
                                }
                            }
                        }

                        if let Some((cid, bytes)) = decrypted_bytes {
                            chat_id = cid.clone();
                            if let Ok(wire) = bitcode::decode::<WireMessage>(&bytes) {
                                match wire.kind {
                                    WireKind::Ack(ack_id) => {
                                        pending().lock().unwrap().remove(&ack_id);
                                        should_push = false;
                                    }
                                    WireKind::Msg(text) => {
                                        if mark_seen(wire.id) {
                                            body = text;
                                            send_ack(&chat_id, wire.id);
                                        } else {
                                            should_push = false; // anti-replay / duplikat
                                        }
                                    }
                                    WireKind::GroupMsg {
                                        group_id,
                                        mls_ciphertext,
                                    } => {
                                        if mark_seen(wire.id) {
                                            match crate::crypto::mls::receive_group(
                                                &group_id,
                                                &mls_ciphertext,
                                            ) {
                                                Ok(Some(pt)) => {
                                                    chat_id = format!("group:{group_id}");
                                                    body = String::from_utf8_lossy(&pt).to_string();
                                                    persist_mls_best_effort();
                                                    send_ack(&chat_id, wire.id);
                                                }
                                                Ok(None) => {
                                                    persist_mls_best_effort();
                                                    should_push = false;
                                                }
                                                Err(e) => {
                                                    body = format!("[błąd MLS: {e}]");
                                                    chat_id = format!("group:{group_id}");
                                                }
                                            }
                                        } else {
                                            should_push = false;
                                        }
                                    }
                                    WireKind::MlsWelcome { welcome } => {
                                        if mark_seen(wire.id) {
                                            match crate::crypto::mls::join_group(&welcome) {
                                                Ok(gid) => {
                                                    chat_id = format!("group:{gid}");
                                                    body =
                                                        format!("[Dołączono do grupy MLS: {gid}]");
                                                    crate::state::MLS_GROUP_MEMBERS
                                                        .write()
                                                        .entry(gid.clone())
                                                        .or_default();
                                                    persist_mls_best_effort();
                                                    send_ack(&chat_id, wire.id);
                                                }
                                                Err(e) => {
                                                    body = format!("[błąd MLS welcome: {e}]");
                                                }
                                            }
                                        } else {
                                            should_push = false;
                                        }
                                    }
                                    WireKind::MlsCommit { group_id, commit } => {
                                        if mark_seen(wire.id) {
                                            match crate::crypto::mls::receive_group(
                                                &group_id, &commit,
                                            ) {
                                                Ok(_) => {
                                                    chat_id = format!("group:{group_id}");
                                                    body = format!(
                                                        "[Zaktualizowano grupę MLS: {group_id}]"
                                                    );
                                                    persist_mls_best_effort();
                                                    send_ack(&chat_id, wire.id);
                                                }
                                                Err(e) => {
                                                    chat_id = format!("group:{group_id}");
                                                    body = format!("[błąd MLS commit: {e}]");
                                                }
                                            }
                                        } else {
                                            should_push = false;
                                        }
                                    }
                                }
                            } else {
                                // kompatybilność ze starym payloadem (sam tekst)
                                body = String::from_utf8_lossy(&bytes).to_string();
                            }
                        }
                    }

                    if should_push {
                        NYM_MESSAGES.write().push(ChatMessage {
                            chat_id,
                            from_me: false,
                            body,
                            ts_ms: now_ms(),
                        });
                    }
                }
            }
        }
    });
}

fn send_raw(to: &str, payload: Vec<u8>) -> bool {
    let Some(tx) = NYM_CMD_TX.read().as_ref().cloned() else {
        return false;
    };
    tx.send(NetCommand::SendMessage {
        to: to.to_string(),
        payload,
    })
    .is_ok()
}

fn encrypt_payload_for_peer(to: &str, plaintext: &[u8]) -> Result<Vec<u8>, String> {
    let peer = PEER_BUNDLES
        .read()
        .get(to)
        .cloned()
        .ok_or("Brak klucza E2EE odbiorcy (wymiana kluczy)")?;
    let id_guard = E2EE_IDENTITY.read();
    let me = id_guard.as_ref().ok_or("Brak tożsamości E2EE")?;
    let my_nym = NYM_ADDRESS.read().clone();

    let mut sessions = SESSIONS.read().clone();
    if !sessions.contains_key(to) {
        let st = ratchet::init_session_as_sender(me, to.to_string(), &peer)
            .map_err(|e| format!("Błąd inicjalizacji sesji: {e}"))?;
        sessions.insert(to.to_string(), st);
    }
    let st = sessions.get_mut(to).ok_or("Brak sesji")?;
    let payload = ratchet::encrypt_message(me, &my_nym, st, plaintext)
        .map_err(|e| format!("Błąd szyfrowania: {e}"))?;
    SESSIONS.write().insert(to.to_string(), st.clone());
    Ok(payload)
}

pub fn send_mls_welcome(recipient: String, welcome: Vec<u8>) -> bool {
    let wire = WireMessage {
        id: rand_id(),
        ts_ms: now_ms(),
        kind: WireKind::MlsWelcome { welcome },
    };
    let plain = bitcode::encode(&wire);
    let payload = match encrypt_payload_for_peer(&recipient, &plain) {
        Ok(p) => p,
        Err(e) => {
            *NYM_STATUS.write() = e;
            return false;
        }
    };
    pending().lock().unwrap().insert(
        wire.id,
        PendingMsg {
            to: recipient.clone(),
            payload: payload.clone(),
            attempts: 1,
            last_sent: Instant::now(),
        },
    );
    send_raw(&recipient, payload)
}

pub fn send_mls_commit(recipient: String, group_id: String, commit: Vec<u8>) -> bool {
    let wire = WireMessage {
        id: rand_id(),
        ts_ms: now_ms(),
        kind: WireKind::MlsCommit { group_id, commit },
    };
    let plain = bitcode::encode(&wire);
    let payload = match encrypt_payload_for_peer(&recipient, &plain) {
        Ok(p) => p,
        Err(e) => {
            *NYM_STATUS.write() = e;
            return false;
        }
    };
    pending().lock().unwrap().insert(
        wire.id,
        PendingMsg {
            to: recipient.clone(),
            payload: payload.clone(),
            attempts: 1,
            last_sent: Instant::now(),
        },
    );
    send_raw(&recipient, payload)
}

pub fn send_group_mixnet_message(
    group_id: impl Into<String>,
    text: impl Into<String>,
    recipients: Vec<String>,
) -> bool {
    let group_id = group_id.into();
    let text = text.into();
    let mls_ciphertext = match crate::crypto::mls::send_group(&group_id, text.as_bytes()) {
        Ok(c) => c,
        Err(e) => {
            *NYM_STATUS.write() = format!("Błąd MLS encrypt: {e}");
            return false;
        }
    };
    let mut ok = true;
    for to in recipients {
        let wire = WireMessage {
            id: rand_id(),
            ts_ms: now_ms(),
            kind: WireKind::GroupMsg {
                group_id: group_id.clone(),
                mls_ciphertext: mls_ciphertext.clone(),
            },
        };
        let plain = bitcode::encode(&wire);
        match encrypt_payload_for_peer(&to, &plain) {
            Ok(payload) => {
                pending().lock().unwrap().insert(
                    wire.id,
                    PendingMsg {
                        to: to.clone(),
                        payload: payload.clone(),
                        attempts: 1,
                        last_sent: Instant::now(),
                    },
                );
                ok = send_raw(&to, payload) && ok;
            }
            Err(e) => {
                *NYM_STATUS.write() = e;
                ok = false;
            }
        }
    }
    ok
}

pub fn send_mixnet_message(to: impl Into<String>, text: impl Into<String>) -> bool {
    let to = to.into();
    let text = text.into();
    let wire = WireMessage {
        id: rand_id(),
        ts_ms: now_ms(),
        kind: WireKind::Msg(text),
    };
    let plain = bitcode::encode(&wire);
    let payload = match encrypt_payload_for_peer(&to, &plain) {
        Ok(p) => p,
        Err(e) => {
            *NYM_STATUS.write() = e;
            return false;
        }
    };

    pending().lock().unwrap().insert(
        wire.id,
        PendingMsg {
            to: to.clone(),
            payload: payload.clone(),
            attempts: 1,
            last_sent: Instant::now(),
        },
    );
    send_raw(&to, payload)
}

fn send_ack(to: &str, ack_id: u64) {
    let wire = WireMessage {
        id: rand_id(),
        ts_ms: now_ms(),
        kind: WireKind::Ack(ack_id),
    };
    let plain = bitcode::encode(&wire);
    if let Ok(payload) = encrypt_payload_for_peer(to, &plain) {
        let _ = send_raw(to, payload);
    }
}

fn start_retry_loop() {
    static STARTED: OnceLock<()> = OnceLock::new();
    if STARTED.set(()).is_err() {
        return;
    }
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(Duration::from_secs(10));
            let mut resend: Vec<(String, Vec<u8>)> = Vec::new();
            {
                let mut p = pending().lock().unwrap();
                let now = Instant::now();
                p.retain(|_, msg| msg.attempts < 5);
                for (_id, msg) in p.iter_mut() {
                    if now.duration_since(msg.last_sent) >= Duration::from_secs(15) {
                        msg.attempts += 1;
                        msg.last_sent = now;
                        resend.push((msg.to.clone(), msg.payload.clone()));
                    }
                }
            }
            for (to, payload) in resend {
                let _ = send_raw(&to, payload);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_msg_roundtrip() {
        let w = WireMessage {
            id: 42,
            ts_ms: 123,
            kind: WireKind::Msg("hi".into()),
        };
        let b = bitcode::encode(&w);
        let d: WireMessage = bitcode::decode(&b).unwrap();
        assert_eq!(d.id, 42);
        match d.kind {
            WireKind::Msg(body) => assert_eq!(body, "hi"),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn wire_ack_roundtrip() {
        let w = WireMessage {
            id: 7,
            ts_ms: 1,
            kind: WireKind::Ack(42),
        };
        let b = bitcode::encode(&w);
        let d: WireMessage = bitcode::decode(&b).unwrap();
        match d.kind {
            WireKind::Ack(id) => assert_eq!(id, 42),
            _ => panic!("wrong variant"),
        }
    }
}
