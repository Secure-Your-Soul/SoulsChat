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

pub mod matrix;
pub mod nym;
pub mod reticulum;

pub use matrix::MatrixAdapter;
pub use nym::NymAdapter;
pub use reticulum::ReticulumAdapter;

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
