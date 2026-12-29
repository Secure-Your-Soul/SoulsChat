use super::{TransportAdapter, PlatformKind, PlatformCommand, PlatformEvent};
use std::path::PathBuf;
use tokio::sync::mpsc;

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
