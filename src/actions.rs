use crate::e2ee;
use crate::mls_group;
use crate::network;
use crate::state::{NYM_ADDRESS, NYM_STATUS, VERIFIED_PEERS};
use dioxus::prelude::{ReadableExt, WritableExt};

// Gotowce pod UI (łatwe do podpięcia pod dowolny przycisk/komponent).

pub fn my_nym_address() -> String { NYM_ADDRESS.read().clone() }
pub fn status() -> String { NYM_STATUS.read().clone() }
pub fn set_status(msg: impl Into<String>) { *NYM_STATUS.write() = msg.into(); }

pub fn copyable_my_e2ee_key_hex() -> Result<String, String> {
    e2ee::export_my_bundle_bytes().map(|b| e2ee::to_hex(&b)).ok_or_else(|| "Brak tożsamości E2EE".into())
}

pub fn import_contact_e2ee_key(nym: &str, hex: &str) -> Result<String, String> {
    let bytes = e2ee::from_hex(hex)?;
    let bundle = e2ee::decode_public_bundle(&bytes)?;
    let fp = e2ee::fingerprint_bundle(&bundle);
    e2ee::import_peer_bundle(nym.to_string(), &bytes)?;
    Ok(fp)
}

pub fn mark_contact_verified(nym: &str) { VERIFIED_PEERS.write().insert(nym.to_string(), true); }
pub fn is_contact_verified(nym: &str) -> bool { VERIFIED_PEERS.read().get(nym).copied().unwrap_or(false) }

pub fn send_chat(to_nym: &str, text: &str) -> bool { network::send_mixnet_message(to_nym, text) }

pub fn mls_my_key_package_hex() -> Result<String, String> { mls_group::my_key_package().map(|b| e2ee::to_hex(&b)) }
pub fn mls_create_group(name: &str) -> Result<String, String> { mls_group::create_group(name) }
pub fn mls_add_member(group_id: &str, key_package_hex: &str) -> Result<(Vec<u8>, Vec<u8>), String> {
    let bytes = e2ee::from_hex(key_package_hex)?; mls_group::add_member(group_id, &bytes)
}
pub fn mls_join_group(welcome_hex: &str) -> Result<String, String> {
    let bytes = e2ee::from_hex(welcome_hex)?; mls_group::join_group(&bytes)
}
pub fn mls_send_group(group_id: &str, text: &str, recipients: Vec<String>) -> bool {
    network::send_group_mixnet_message(group_id, text, recipients)
}
