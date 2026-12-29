use super::{PlatformCommand, PlatformEvent, PlatformKind, TransportAdapter};
use std::path::PathBuf;
use tokio::sync::mpsc;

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
