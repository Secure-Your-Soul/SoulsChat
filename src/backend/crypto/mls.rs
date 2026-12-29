use openmls::prelude::*;
use openmls_basic_credential::SignatureKeyPair;
use openmls_memory_storage::MemoryStorage;
use openmls_rust_crypto::RustCrypto;
use openmls_traits::OpenMlsProvider;
use tls_codec::{Deserialize as TlsDeserialize, Serialize as TlsSerialize};

#[derive(Default, Debug)]
pub struct SoulsMlsProvider {
    crypto: RustCrypto,
    pub(crate) storage: MemoryStorage,
}

impl OpenMlsProvider for SoulsMlsProvider {
    type CryptoProvider = RustCrypto;
    type RandProvider = RustCrypto;
    type StorageProvider = MemoryStorage;
    fn storage(&self) -> &Self::StorageProvider {
        &self.storage
    }
    fn crypto(&self) -> &Self::CryptoProvider {
        &self.crypto
    }
    fn rand(&self) -> &Self::RandProvider {
        &self.crypto
    }
}

// MLS (OpenMLS 0.10) dla grup 1:1 i wieloosobowych.
// Stan grupy jest trzymany przez provider/storage OpenMLS.

pub struct MlsIdentity {
    pub signer: SignatureKeyPair,
    pub credential_with_key: CredentialWithKey,
    pub ciphersuite: Ciphersuite,
}

impl MlsIdentity {
    #[must_use]
    pub fn new(identity: &[u8]) -> Self {
        let ciphersuite = Ciphersuite::MLS_128_DHKEMX25519_CHACHA20POLY1305_SHA256_Ed25519;
        let credential = BasicCredential::new(identity.to_vec());
        let signature_keys =
            SignatureKeyPair::new(ciphersuite.signature_algorithm()).expect("signature keypair");
        let credential_with_key = CredentialWithKey {
            credential: credential.into(),
            signature_key: signature_keys.public().into(),
        };
        Self {
            signer: signature_keys,
            credential_with_key,
            ciphersuite,
        }
    }

    /// # Errors
    /// Returns an error if the operation fails.
    pub fn key_package_bytes(&self, provider: &SoulsMlsProvider) -> Result<Vec<u8>, String> {
        let kp = KeyPackage::builder()
            .build(
                self.ciphersuite,
                provider,
                &self.signer,
                self.credential_with_key.clone(),
            )
            .map_err(|e| format!("{e:?}"))?;
        kp.key_package()
            .tls_serialize_detached()
            .map_err(|e| format!("{e:?}"))
    }
}

/// # Errors
/// Returns an error if the operation fails.
fn build_group(
    provider: &SoulsMlsProvider,
    me: &MlsIdentity,
    _group_id: &[u8],
) -> Result<MlsGroup, String> {
    MlsGroup::builder()
        .ciphersuite(me.ciphersuite)
        .use_ratchet_tree_extension(true)
        .build(provider, &me.signer, me.credential_with_key.clone())
        .map_err(|e| format!("{e:?}"))
}

/// # Errors
/// Returns an error if the operation fails.
pub fn add_member_from_key_package(
    provider: &SoulsMlsProvider,
    group: &mut MlsGroup,
    signer: &SignatureKeyPair,
    key_package_bytes: &[u8],
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let kp =
        KeyPackageIn::tls_deserialize(&mut &key_package_bytes[..]).map_err(|e| format!("{e:?}"))?;
    let kp = kp
        .validate(provider.crypto(), ProtocolVersion::default())
        .map_err(|e| format!("{e:?}"))?;
    let (commit, welcome, _info) = group
        .add_members(provider, signer, &[kp])
        .map_err(|e| format!("{e:?}"))?;
    group
        .merge_pending_commit(provider)
        .map_err(|e| format!("{e:?}"))?;
    Ok((
        commit
            .tls_serialize_detached()
            .map_err(|e| format!("{e:?}"))?,
        welcome
            .tls_serialize_detached()
            .map_err(|e| format!("{e:?}"))?,
    ))
}

/// # Errors
/// Returns an error if the operation fails.
pub fn join_from_welcome(
    provider: &SoulsMlsProvider,
    welcome_bytes: &[u8],
) -> Result<MlsGroup, String> {
    let welcome_in =
        MlsMessageIn::tls_deserialize(&mut &welcome_bytes[..]).map_err(|e| format!("{e:?}"))?;
    let welcome = match welcome_in.extract() {
        MlsMessageBodyIn::Welcome(w) => w,
        _ => return Err("expected welcome".into()),
    };
    StagedWelcome::new_from_welcome(provider, &MlsGroupJoinConfig::default(), welcome, None)
        .map_err(|e| format!("{e:?}"))?
        .into_group(provider)
        .map_err(|e| format!("{e:?}"))
}

/// # Errors
/// Returns an error if the operation fails.
pub fn encrypt_group_message(
    provider: &SoulsMlsProvider,
    group: &mut MlsGroup,
    signer: &SignatureKeyPair,
    plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    let msg = group
        .create_message(provider, signer, plaintext)
        .map_err(|e| format!("{e:?}"))?;
    msg.tls_serialize_detached().map_err(|e| format!("{e:?}"))
}

/// # Errors
/// Returns an error if the operation fails.
pub fn decrypt_group_message(
    provider: &SoulsMlsProvider,
    group: &mut MlsGroup,
    msg_bytes: &[u8],
) -> Result<Option<Vec<u8>>, String> {
    let msg_in =
        MlsMessageIn::tls_deserialize(&mut &msg_bytes[..]).map_err(|e| format!("{e:?}"))?;
    let protocol = match msg_in.extract() {
        MlsMessageBodyIn::PrivateMessage(m) => ProtocolMessage::from(m),
        MlsMessageBodyIn::PublicMessage(m) => ProtocolMessage::from(m),
        _ => return Ok(None),
    };
    let processed = group
        .process_message(provider, protocol)
        .map_err(|e| format!("{e:?}"))?;
    match processed.into_content() {
        ProcessedMessageContent::ApplicationMessage(app) => Ok(Some(app.into_bytes())),
        _ => Ok(None),
    }
}

use dioxus::prelude::ReadableExt;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub struct GroupRuntime {
    pub provider: SoulsMlsProvider,
    pub identity: MlsIdentity,
    pub groups: HashMap<String, MlsGroup>, // group_id hex
}

pub fn groups() -> &'static Mutex<Option<GroupRuntime>> {
    static G: OnceLock<Mutex<Option<GroupRuntime>>> = OnceLock::new();
    G.get_or_init(|| Mutex::new(None))
}

#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
pub fn persist_mls_state_to_db(
    db_path: &std::path::Path,
    storage_key: &[u8; 32],
) -> Result<(), String> {
    let (ids, values) = {
        let g = groups()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(rt) = g.as_ref() else {
            return Ok(());
        };
        let ids: Vec<String> = rt.groups.keys().cloned().collect();
        let values: std::collections::HashMap<Vec<u8>, Vec<u8>> = rt
            .provider
            .storage
            .values
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        (ids, values)
    };
    // odczyt stanu UI poza lockiem MLS
    let members = crate::state::MLS_GROUP_MEMBERS.read().clone();

    let sealed = crate::crypto::e2ee::seal_local(storage_key, &bitcode::encode(&ids))?;
    let sealed2 = crate::crypto::e2ee::seal_local(storage_key, &bitcode::encode(&members))?;
    let sealed3 = crate::crypto::e2ee::seal_local(storage_key, &bitcode::encode(&values))?;

    let store = crate::storage::fjall_store::Store::open(db_path).map_err(|e| e.to_string())?;
    store
        .save(b"mls_group_ids", &sealed, true)
        .map_err(|e| e.to_string())?;
    store
        .save(b"mls_group_members", &sealed2, true)
        .map_err(|e| e.to_string())?;
    store
        .save(b"mls_provider_storage", &sealed3, true)
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_mls_state_from_db(
    db_path: &std::path::Path,
    storage_key: &[u8; 32],
) -> Result<Vec<String>, String> {
    let store = crate::storage::fjall_store::Store::open(db_path).map_err(|e| e.to_string())?;
    let Some(sealed): Option<Vec<u8>> = store.read(b"mls_group_ids").map_err(|e| e.to_string())?
    else {
        return Ok(vec![]);
    };
    let plain = crate::crypto::e2ee::open_local(storage_key, &sealed)?;
    let ids: Vec<String> = bitcode::decode(&plain).map_err(|e| e.to_string())?;

    if let Some(sealed2) = store
        .read::<Vec<u8>>(b"mls_group_members")
        .map_err(|e| e.to_string())?
        && let Ok(plain2) = crate::crypto::e2ee::open_local(storage_key, &sealed2)
        && let Ok(members) =
            bitcode::decode::<std::collections::HashMap<String, Vec<String>>>(&plain2)
    {
        *crate::state::MLS_GROUP_MEMBERS.write() = members;
    }

    // załaduj storage OpenMLS do providera (jeśli zainicjalizowany)
    if let Some(sealed3) = store
        .read::<Vec<u8>>(b"mls_provider_storage")
        .map_err(|e| e.to_string())?
        && let Ok(plain3) = crate::crypto::e2ee::open_local(storage_key, &sealed3)
        && let Ok(values) = bitcode::decode::<std::collections::HashMap<Vec<u8>, Vec<u8>>>(&plain3)
    {
        let mut g = groups()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(rt) = g.as_mut() {
            *rt.provider
                .storage
                .values
                .write()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = values;
            // odtwórz grupy po id
            for id in &ids {
                if rt.groups.contains_key(id) {
                    continue;
                }
                let gid =
                    openmls::group::GroupId::from_slice(&hex_to_bytes(id).unwrap_or_default());
                if let Ok(Some(grp)) = MlsGroup::load(rt.provider.storage(), &gid) {
                    rt.groups.insert(id.clone(), grp);
                }
            }
        }
    }
    Ok(ids)
}

fn hex_to_bytes(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

pub fn init_mls(identity_bytes: &[u8]) {
    let mut g = groups()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if g.is_none() {
        *g = Some(GroupRuntime {
            provider: SoulsMlsProvider::default(),
            identity: MlsIdentity::new(identity_bytes),
            groups: HashMap::new(),
        });
    }
}

/// # Errors
/// Returns an error if the operation fails.
pub fn my_key_package() -> Result<Vec<u8>, String> {
    let mut g = groups()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let rt = g.as_mut().ok_or("MLS not initialized")?;
    rt.identity.key_package_bytes(&rt.provider)
}

/// # Errors
/// Returns an error if the operation fails.
pub fn create_group(group_name: &str) -> Result<String, String> {
    let mut g = groups()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let rt = g.as_mut().ok_or("MLS not initialized")?;
    let group = build_group(&rt.provider, &rt.identity, group_name.as_bytes())?;
    let id = hex(group.group_id().as_slice());
    rt.groups.insert(id.clone(), group);
    Ok(id)
}

/// # Errors
/// Returns an error if the operation fails.
pub fn add_member(
    group_id_hex: &str,
    key_package_bytes: &[u8],
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let mut g = groups()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let rt = g.as_mut().ok_or("MLS not initialized")?;
    let group = rt.groups.get_mut(group_id_hex).ok_or("group not found")?;
    add_member_from_key_package(&rt.provider, group, &rt.identity.signer, key_package_bytes)
}

/// # Errors
/// Returns an error if the operation fails.
pub fn join_group(welcome_bytes: &[u8]) -> Result<String, String> {
    let mut g = groups()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let rt = g.as_mut().ok_or("MLS not initialized")?;
    let group = join_from_welcome(&rt.provider, welcome_bytes)?;
    let id = hex(group.group_id().as_slice());
    rt.groups.insert(id.clone(), group);
    Ok(id)
}

/// # Errors
/// Returns an error if the operation fails.
pub fn send_group(group_id_hex: &str, plaintext: &[u8]) -> Result<Vec<u8>, String> {
    let mut g = groups()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let rt = g.as_mut().ok_or("MLS not initialized")?;
    let group = rt.groups.get_mut(group_id_hex).ok_or("group not found")?;
    encrypt_group_message(&rt.provider, group, &rt.identity.signer, plaintext)
}

/// # Errors
/// Returns an error if the operation fails.
pub fn receive_group(group_id_hex: &str, msg_bytes: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let mut g = groups()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let rt = g.as_mut().ok_or("MLS not initialized")?;
    let group = rt.groups.get_mut(group_id_hex).ok_or("group not found")?;
    decrypt_group_message(&rt.provider, group, msg_bytes)
}
