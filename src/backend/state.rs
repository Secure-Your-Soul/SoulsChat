use crate::crypto::e2ee::{Identity, PublicBundle};
use crate::crypto::ratchet::SessionState;
use dioxus::prelude::*;
use std::collections::HashMap;
use tokio::sync::mpsc;

use crate::network::NetCommand;

pub const APP_NAME: &str = env!("CARGO_PKG_NAME");

pub static NYM_ADDRESS: GlobalSignal<String> = Signal::global(|| String::from("..."));
pub static NYM_STATUS: GlobalSignal<String> = Signal::global(|| String::from("Start..."));

#[derive(Clone, PartialEq, Eq)]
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
pub static SESSIONS: GlobalSignal<HashMap<String, SessionState>> = Signal::global(HashMap::new);
pub static VERIFIED_PEERS: GlobalSignal<HashMap<String, bool>> = Signal::global(HashMap::new); // nym -> verified
pub static SEEN_MSG_IDS: GlobalSignal<std::collections::HashSet<u64>> =
    Signal::global(std::collections::HashSet::new);
#[allow(dead_code)]
pub static MLS_GROUPS: GlobalSignal<HashMap<String, Vec<u8>>> = Signal::global(HashMap::new); // group_id_hex -> serialized placeholder/state marker
pub static MLS_GROUP_MEMBERS: GlobalSignal<HashMap<String, Vec<String>>> =
    Signal::global(HashMap::new); // group_id_hex -> member nym addresses
