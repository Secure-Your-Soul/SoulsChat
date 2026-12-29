use std::path::PathBuf;
use tokio::sync::mpsc;

/// Jeden wspólny interfejs pod platformy transportowe.
/// E2EE jest wyżej (warstwa wiadomości), a platforma tylko przenosi bajty.

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PlatformKind {
    Nym,
    Matrix,
    Reticulum,
    Custom(String),
}

impl PlatformKind {
    pub fn as_str(&self) -> &str {
        match self {
            PlatformKind::Nym => "nym",
            PlatformKind::Matrix => "matrix",
            PlatformKind::Reticulum => "reticulum",
            PlatformKind::Custom(s) => s.as_str(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PeerId {
    pub platform: PlatformKind,
    pub address: String, // np. nym address / matrix user+room / reticulum destination
}

#[derive(Debug, Clone)]
pub struct WirePacket {
    pub to: PeerId,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone)]
pub enum PlatformCommand {
    Send(WirePacket),
    // przyszłość: JoinRoom, CreateRoom, FetchKeys, Presence itd.
}

#[derive(Debug, Clone)]
pub enum PlatformEvent {
    Ready {
        platform: PlatformKind,
        local_address: String,
    },
    Incoming {
        platform: PlatformKind,
        from: String,
        payload: Vec<u8>,
    },
    Status {
        platform: PlatformKind,
        message: String,
    },
    Error {
        platform: PlatformKind,
        message: String,
    },
}

pub trait TransportAdapter: Send + Sync {
    fn kind(&self) -> PlatformKind;
    fn start(
        &self,
        storage_dir: PathBuf,
        cmd_rx: mpsc::UnboundedReceiver<PlatformCommand>,
        event_tx: mpsc::UnboundedSender<PlatformEvent>,
    );
}

/// =======================
/// NYM (działające)
/// =======================
pub struct NymAdapter;

impl TransportAdapter for NymAdapter {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Nym
    }

    fn start(
        &self,
        storage_dir: PathBuf,
        mut cmd_rx: mpsc::UnboundedReceiver<PlatformCommand>,
        event_tx: mpsc::UnboundedSender<PlatformEvent>,
    ) {
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Nie udało się utworzyć Tokio runtime");

            rt.block_on(async move {
                let _ = event_tx.send(PlatformEvent::Status { platform: PlatformKind::Nym, message: "Przygotowywanie magazynu...".into() });
                if let Err(e) = std::fs::create_dir_all(&storage_dir) {
                    let _ = event_tx.send(PlatformEvent::Error { platform: PlatformKind::Nym, message: format!("Błąd tworzenia katalogu: {e}") });
                    return;
                }
                let storage_paths = match nym_sdk::mixnet::StoragePaths::new_from_dir(&storage_dir) {
                    Ok(p) => p,
                    Err(e) => { let _ = event_tx.send(PlatformEvent::Error { platform: PlatformKind::Nym, message: format!("Błąd StoragePaths: {e}") }); return; }
                };
                let _ = event_tx.send(PlatformEvent::Status { platform: PlatformKind::Nym, message: "Budowanie klienta Nym...".into() });
                let builder = match nym_sdk::mixnet::MixnetClientBuilder::new_with_default_storage(storage_paths).await {
                    Ok(b) => b,
                    Err(e) => { let _ = event_tx.send(PlatformEvent::Error { platform: PlatformKind::Nym, message: format!("Błąd magazynu klienta: {e}") }); return; }
                };
                let disconnected = match builder.build() {
                    Ok(c) => c,
                    Err(e) => { let _ = event_tx.send(PlatformEvent::Error { platform: PlatformKind::Nym, message: format!("Błąd budowy klienta: {e}") }); return; }
                };
                let _ = event_tx.send(PlatformEvent::Status { platform: PlatformKind::Nym, message: "Łączenie z mixnetem...".into() });
                let mut client = match disconnected.connect_to_mixnet().await {
                    Ok(c) => c,
                    Err(e) => { let _ = event_tx.send(PlatformEvent::Error { platform: PlatformKind::Nym, message: format!("Błąd połączenia z mixnetem: {e}") }); return; }
                };
                let _ = event_tx.send(PlatformEvent::Ready { platform: PlatformKind::Nym, local_address: client.nym_address().to_string() });

                use futures::StreamExt;
                loop {
                    tokio::select! {
                        Some(msg) = client.next() => {
                            let from = "unknown".to_string(); // nym sender anonimowy; identyfikacja po E2EE
                            let _ = event_tx.send(PlatformEvent::Incoming { platform: PlatformKind::Nym, from, payload: msg.message });
                        }
                        Some(cmd) = cmd_rx.recv() => {
                            match cmd {
                                PlatformCommand::Send(packet) => {
                                    if let Ok(recipient) = packet.to.address.trim().parse::<nym_sdk::mixnet::Recipient>() {
                                        let _ = nym_sdk::mixnet::MixnetMessageSender::send_plain_message(&client, recipient, packet.payload).await;
                                    } else {
                                        let _ = event_tx.send(PlatformEvent::Error { platform: PlatformKind::Nym, message: "Niepoprawny adres odbiorcy".into() });
                                    }
                                }
                            }
                        }
                    }
                }
            });
        });
    }
}

/// =======================
/// MATRIX (szkielet do podpięcia)
/// =======================
pub struct MatrixAdapter {
    pub homeserver: String,
}

impl TransportAdapter for MatrixAdapter {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Matrix
    }
    fn start(
        &self,
        _storage_dir: PathBuf,
        _cmd_rx: mpsc::UnboundedReceiver<PlatformCommand>,
        event_tx: mpsc::UnboundedSender<PlatformEvent>,
    ) {
        let _ = event_tx.send(PlatformEvent::Status {
            platform: PlatformKind::Matrix,
            message: format!("Matrix adapter (TODO): {}", self.homeserver),
        });
        // TODO: matrix-rust-sdk login/sync/send/receive
    }
}

/// =======================
/// RETICULUM (szkielet do podpięcia)
/// =======================
pub struct ReticulumAdapter;

impl TransportAdapter for ReticulumAdapter {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Reticulum
    }
    fn start(
        &self,
        _storage_dir: PathBuf,
        _cmd_rx: mpsc::UnboundedReceiver<PlatformCommand>,
        event_tx: mpsc::UnboundedSender<PlatformEvent>,
    ) {
        let _ = event_tx.send(PlatformEvent::Status {
            platform: PlatformKind::Reticulum,
            message: "Reticulum adapter (TODO)".into(),
        });
        // TODO: reticulum-rs destination/link/send/receive
    }
}

/// Pomocniczy router: można zarejestrować wiele adapterów.
#[derive(Default)]
pub struct PlatformRouter {
    txs: std::collections::HashMap<String, mpsc::UnboundedSender<PlatformCommand>>,
}

impl PlatformRouter {
    pub fn new() -> Self {
        Self {
            txs: std::collections::HashMap::new(),
        }
    }

    pub fn register(&mut self, kind: &PlatformKind, tx: mpsc::UnboundedSender<PlatformCommand>) {
        self.txs.insert(kind.as_str().to_string(), tx);
    }

    pub fn send(&self, packet: WirePacket) -> bool {
        let key = packet.to.platform.as_str();
        self.txs
            .get(key)
            .map(|tx| tx.send(PlatformCommand::Send(packet)).is_ok())
            .unwrap_or(false)
    }
}

use std::sync::{Mutex, OnceLock};
pub fn router() -> &'static Mutex<PlatformRouter> {
    static R: OnceLock<Mutex<PlatformRouter>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(PlatformRouter::new()))
}
