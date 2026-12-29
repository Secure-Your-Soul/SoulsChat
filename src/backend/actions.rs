use crate::crypto::e2ee;
use crate::network;
use crate::platforms::{PeerId, PlatformKind};
use crate::state::{NYM_ADDRESS, NYM_STATUS, VERIFIED_PEERS};
use dioxus::prelude::ReadableExt;

// Gotowce pod UI: UI wybiera platformę/adres, a reszta idzie tym samym API.

pub fn peer(platform: PlatformKind, address: impl Into<String>) -> PeerId {
    PeerId {
        platform,
        address: address.into(),
    }
}

#[must_use]
pub fn my_address(platform: &PlatformKind) -> String {
    match platform {
        PlatformKind::Nym => NYM_ADDRESS.read().clone(),
        _ => String::new(), // TODO: adresy innych platform
    }
}

#[must_use]
pub fn status() -> String {
    NYM_STATUS.read().clone()
}
pub fn set_status(msg: impl Into<String>) {
    *NYM_STATUS.write() = msg.into();
}

/// # Errors
/// Returns an error if the operation fails.
pub fn export_e2ee_key_hex() -> Result<String, String> {
    e2ee::export_my_bundle_bytes()
        .map(|b| e2ee::to_hex(&b))
        .ok_or_else(|| "Brak tożsamości E2EE".into())
}

/// # Errors
/// Returns an error if the operation fails.
pub fn import_contact_key(contact: &PeerId, key_hex: &str) -> Result<String, String> {
    let bytes = e2ee::from_hex(key_hex)?;
    let bundle = e2ee::decode_public_bundle(&bytes)?;
    let fp = e2ee::fingerprint_bundle(&bundle);
    e2ee::import_peer_bundle(contact.address.clone(), &bytes)?;
    Ok(fp)
}

pub fn mark_verified(contact: &PeerId) {
    VERIFIED_PEERS.write().insert(contact.address.clone(), true);
}
#[must_use]
pub fn is_verified(contact: &PeerId) -> bool {
    VERIFIED_PEERS
        .read()
        .get(&contact.address)
        .copied()
        .unwrap_or(false)
}

pub enum ChatTarget {
    Direct(PeerId),
    Group {
        group_id: String,
        recipients: Vec<PeerId>,
    },
}

// Jedna funkcja do UI: podajesz cel i tekst.
#[must_use]
pub fn send(target: &ChatTarget, text: &str) -> bool {
    match target {
        ChatTarget::Direct(contact) => {
            if !is_verified(contact) {
                set_status(
                    "Ostrzeżenie: kontakt niezweryfikowany (fingerprint). Wysyłam, ale zweryfikuj tożsamość.",
                );
            }
            match contact.platform {
                PlatformKind::Nym => network::send_mixnet_message(contact.address.clone(), text),
                _ => false, // TODO: router dla innych platform
            }
        }
        ChatTarget::Group {
            group_id,
            recipients,
        } => {
            let nym_recipients: Vec<String> = recipients
                .iter()
                .filter(|p| p.platform == PlatformKind::Nym)
                .map(|p| p.address.clone())
                .collect();
            network::send_group_mixnet_message(group_id, text, nym_recipients)
        }
    }
}

// Alias kompatybilny
#[must_use]
pub fn send_message(contact: &PeerId, text: &str) -> bool {
    send(&ChatTarget::Direct(contact.clone()), text)
}
#[must_use]
pub fn send_group(group_id: &str, text: &str, recipients: Vec<PeerId>) -> bool {
    let ok = send(
        &ChatTarget::Group {
            group_id: group_id.to_string(),
            recipients,
        },
        text,
    );
    if ok {
        crate::network::persist_mls_best_effort();
    }
    ok
}

/// Wyślij do grupy MLS używając zapisanych członków (Nym).
#[must_use]
pub fn mls_send_group_auto(group_id: &str, text: &str) -> bool {
    let members = mls_group_members(group_id);
    let recipients: Vec<PeerId> = members
        .into_iter()
        .map(|a| PeerId {
            platform: PlatformKind::Nym,
            address: a,
        })
        .collect();
    send_group(group_id, text, recipients)
}

// MLS / grupy (niezależne od UI)
/// # Errors
/// Returns an error if the operation fails.
pub fn mls_my_key_package_hex() -> Result<String, String> {
    crate::crypto::mls::my_key_package().map(|b| e2ee::to_hex(&b))
}
pub fn mls_create_group(name: &str) -> Result<String, String> {
    let id = crate::crypto::mls::create_group(name)?;
    crate::state::MLS_GROUP_MEMBERS
        .write()
        .entry(id.clone())
        .or_default();
    crate::network::persist_mls_best_effort();
    Ok(id)
}
#[must_use]
pub fn mls_group_members(group_id: &str) -> Vec<String> {
    crate::state::MLS_GROUP_MEMBERS
        .read()
        .get(group_id)
        .cloned()
        .unwrap_or_default()
}
/// # Errors
/// Returns an error if the operation fails.
pub fn mls_add_member(group_id: &str, key_package_hex: &str) -> Result<(Vec<u8>, Vec<u8>), String> {
    let bytes = e2ee::from_hex(key_package_hex)?;
    crate::crypto::mls::add_member(group_id, &bytes)
}
pub fn mls_add_member_hex(
    group_id: &str,
    key_package_hex: &str,
) -> Result<(String, String), String> {
    let (commit, welcome) = mls_add_member(group_id, key_package_hex)?;
    Ok((e2ee::to_hex(&commit), e2ee::to_hex(&welcome)))
}
/// # Errors
/// Returns an error if the operation fails.
pub fn mls_join_group(welcome_hex: &str) -> Result<String, String> {
    let bytes = e2ee::from_hex(welcome_hex)?;
    let gid = crate::crypto::mls::join_group(&bytes)?;
    crate::state::MLS_GROUP_MEMBERS
        .write()
        .entry(gid.clone())
        .or_default();
    crate::network::persist_mls_best_effort();
    Ok(gid)
}

/// # Errors
/// Returns an error if the operation fails.
/// Dodaj członka i wyślij mu Welcome przez Nym (auto-flow).
pub fn mls_add_and_invite_nym(
    group_id: &str,
    key_package_hex: &str,
    recipient_nym: &str,
) -> Result<(), String> {
    let (commit, welcome) = mls_add_member(group_id, key_package_hex)?;
    // wyślij welcome do nowego członka
    if !network::send_mls_welcome(recipient_nym.to_string(), welcome) {
        return Err("Nie udało się wysłać MLS Welcome".into());
    }
    // rozślij commit do istniejących członków grupy
    let members = mls_group_members(group_id);
    for m in members {
        if m != recipient_nym {
            let _ = network::send_mls_commit(m, group_id.to_string(), commit.clone());
        }
    }
    // zapisz członka
    let mut map = crate::state::MLS_GROUP_MEMBERS.write();
    let entry = map.entry(group_id.to_string()).or_default();
    if !entry.iter().any(|x| x == recipient_nym) {
        entry.push(recipient_nym.to_string());
    }
    drop(map);
    crate::network::persist_mls_best_effort();
    Ok(())
}

#[must_use]
pub fn mls_send_commit_nym(recipient_nym: &str, group_id: &str, commit: Vec<u8>) -> bool {
    network::send_mls_commit(recipient_nym.to_string(), group_id.to_string(), commit)
}
