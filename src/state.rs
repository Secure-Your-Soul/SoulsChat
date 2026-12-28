use crate::network::{run_nym_backend, NetCommand, NetEvent};
use dioxus::prelude::*;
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

pub fn send_mixnet_message(to: impl Into<String>, text: impl Into<String>) -> bool {
    if let Some(tx) = NYM_CMD_TX.read().as_ref() {
        tx.send(NetCommand::SendMessage {
            to: to.into(),
            text: text.into(),
        })
        .is_ok()
    } else {
        false
    }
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
                NetEvent::IncomingMessage { text } => {
                    NYM_MESSAGES.write().push(ChatMessage {
                        chat_id: "unknown".to_string(),
                        from_me: false,
                        body: text,
                        ts_ms: 0,
                    });
                }
            }
        }
    });
}