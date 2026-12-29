use super::{PlatformCommand, PlatformEvent, PlatformKind, TransportAdapter};
use std::path::PathBuf;
use tokio::sync::mpsc;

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
            let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            else {
                eprintln!("Nie udało się utworzyć Tokio runtime");
                return;
            };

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
