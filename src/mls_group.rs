use openmls::prelude::*;
use openmls_basic_credential::SignatureKeyPair;
use openmls_rust_crypto::OpenMlsRustCrypto;
use tls_codec::{Deserialize as TlsDeserialize, Serialize as TlsSerialize};

// MLS (OpenMLS 0.10) dla grup 1:1 i wieloosobowych.
// Stan grupy jest trzymany przez provider/storage OpenMLS.

pub struct MlsIdentity {
    pub signer: SignatureKeyPair,
    pub credential_with_key: CredentialWithKey,
    pub ciphersuite: Ciphersuite,
}

impl MlsIdentity {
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

    pub fn key_package_bytes(&self, provider: &OpenMlsRustCrypto) -> Result<Vec<u8>, String> {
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

pub fn create_group(
    provider: &OpenMlsRustCrypto,
    me: &MlsIdentity,
    group_id: &[u8],
) -> Result<MlsGroup, String> {
    MlsGroup::builder()
        .ciphersuite(me.ciphersuite)
        .build(provider, &me.signer, me.credential_with_key.clone())
        .map_err(|e| format!("{e:?}"))
        .and_then(|mut g| {
            // OpenMLS 0.10 builder may not take group_id directly; keep default/new id for now.
            let _ = group_id;
            Ok(g)
        })
}

pub fn add_member_from_key_package(
    provider: &OpenMlsRustCrypto,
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

pub fn join_from_welcome(
    provider: &OpenMlsRustCrypto,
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

pub fn encrypt_group_message(
    provider: &OpenMlsRustCrypto,
    group: &mut MlsGroup,
    signer: &SignatureKeyPair,
    plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    let msg = group
        .create_message(provider, signer, plaintext)
        .map_err(|e| format!("{e:?}"))?;
    msg.tls_serialize_detached().map_err(|e| format!("{e:?}"))
}

pub fn decrypt_group_message(
    provider: &OpenMlsRustCrypto,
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
