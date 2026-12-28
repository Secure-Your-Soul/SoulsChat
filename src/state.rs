use crate::e2ee::{self, Identity, PublicBundle};
use crate::network::{run_nym_backend, NetCommand, NetEvent};
use dioxus::prelude::*;
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::sync::mpsc;

pub const APP_NAME: &str = env!("CARGO_PKG_NAME");

pub static NYM_ADDRESS: GlobalSignal<String> = Signal::global(|| String::from("..."));
pub static NYM_STATUS: GlobalSignal<String> = Signal::global(|| String::from("Start..."));

#[derive(Clone, PartialEq)]
pub struct ChatMessage {
    pub chat_id: String,
    pub from_me: bool,
    pub body: String,
    pub ts_ms: i64,
}

pub static NYM_MESSAGES: GlobalSignal<Vec<ChatMessage>> = Signal::global(Vec::new);
pub static NYM_CMD_TX: GlobalSignal<Option<mpsc::UnboundedSender<NetCommand>>> =
    Signal::global(|| None);
pub static E2EE_IDENTITY: GlobalSignal<Option<Identity>> = Signal::global(|| None);
pub static PEER_BUNDLES: GlobalSignal<HashMap<String, PublicBundle>> = Signal::global(HashMap::new);

fn e2ee_identity_path() -> PathBuf {
    if let Some(proj_dirs) = directories::ProjectDirs::from("com", "securesouls", APP_NAME) {
        proj_dirs.data_local_dir().join("identity.e2ee")
    } else {
        PathBuf::from("./data/identity.e2ee")
    }
}

pub fn init_e2ee() {
    if E2EE_IDENTITY.read().is_some() {
        return;
    }

    let path = e2ee_identity_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let identity = if let Ok(bytes) = std::fs::read(&path) {
        Identity::from_bytes(&bytes).unwrap_or_else(|_| Identity::generate())
    } else {
        let id = Identity::generate();
        let _ = std::fs::write(&path, id.to_bytes());
        id
    };

    *E2EE_IDENTITY.write() = Some(identity);
}

pub fn export_my_bundle_bytes() -> Option<Vec<u8>> {
    E2EE_IDENTITY.read().as_ref().map(|id| id.public_bundle_bytes())
}

pub fn import_peer_bundle(nym_address: impl Into<String>, bytes: &[u8]) -> Result<(), String> {
    let bundle = e2ee::decode_public_bundle(bytes)?;
    PEER_BUNDLES.write().insert(nym_address.into(), bundle);
    Ok(())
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

    let payload = match e2ee::encrypt_for(&peer, text.as_bytes()) {
        Ok(p) => p,
        Err(e) => {
            *NYM_STATUS.write() = format!("Błąd szyfrowania: {e}");
            return false;
        }
    };

    tx.send(NetCommand::SendMessage { to, payload }).is_ok()
}

pub fn start_mixnet() {

    if NYM_CMD_TX.read().is_some() {
        return;
    }

    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<NetCommand>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<NetEvent>();

    *NYM_CMD_TX.write() = Some(cmd_tx);

    let storage_dir =
        if let Some(proj_dirs) = directories::ProjectDirs::from("com", "securesouls", APP_NAME) {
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
                        // MVP: próbujemy odszyfrować znanymi kluczami kontaktów
                        let peers = PEER_BUNDLES.read().clone();
                        let mut decrypted = None;
                        for (peer_addr, _) in peers.iter() {
                            if let Ok(bytes) = e2ee::decrypt_with(id, &payload) {
                                decrypted = Some((peer_addr.clone(), String::from_utf8_lossy(&bytes).to_string()));
                                break;
                            }
                        }
                        if let Some((peer_addr, plain)) = decrypted {
                            chat_id = peer_addr;
                            body = plain;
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