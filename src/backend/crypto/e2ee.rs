use argon2::Argon2;
use bitcode::{Decode, Encode};
use blake3;
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, AeadCore, KeyInit, OsRng},
};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use pqcrypto_mlkem::mlkem1024;
use pqcrypto_traits::kem::{Ciphertext as _, PublicKey as _, SecretKey as _, SharedSecret as _};
use rand_core::RngCore;
use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret as X25519Secret};
use zeroize::Zeroize;

#[derive(Clone, Encode, Decode)]
pub struct PublicBundle {
    pub x25519: [u8; 32],
    pub mlkem: Vec<u8>,
    pub ed25519: [u8; 32],
    pub sig: Vec<u8>, // podpis nad (x25519 || mlkem || ed25519)
}

#[derive(Encode, Decode)]
pub struct Envelope {
    pub ver: u8,
    pub eph_x25519: [u8; 32],
    pub kem_ct: Vec<u8>,
    pub nonce: [u8; 24],
    pub ct: Vec<u8>,
    pub sender_ed25519: [u8; 32],
    pub sig: Vec<u8>, // podpis nad całą kopertą (bez sig)
}

#[derive(Encode, Decode)]
struct IdentitySeed {
    x25519: [u8; 32],
    mlkem_pk: Vec<u8>,
    mlkem_sk: Vec<u8>,
    ed25519: [u8; 32],
}

#[derive(Encode, Decode)]
struct EncryptedIdentityFile {
    ver: u8,
    salt: [u8; 16],
    nonce: [u8; 24],
    ct: Vec<u8>,
}

pub struct Identity {
    x_secret: X25519Secret,
    pub x_public: X25519PublicKey,
    kem_pk: mlkem1024::PublicKey,
    kem_sk: mlkem1024::SecretKey,
    sign: SigningKey,
    pub verify: VerifyingKey,
}

impl Identity {
    #[must_use]
    pub fn generate() -> Self {
        let x_secret = X25519Secret::random_from_rng(OsRng);
        let x_public = X25519PublicKey::from(&x_secret);
        let (kem_public, kem_secret) = mlkem1024::keypair();
        let mut ed_seed = [0u8; 32];
        OsRng.fill_bytes(&mut ed_seed);
        let sign = SigningKey::from_bytes(&ed_seed);
        let verify = sign.verifying_key();
        Self {
            x_secret,
            x_public,
            kem_pk: kem_public,
            kem_sk: kem_secret,
            sign,
            verify,
        }
    }

    /// # Errors
    /// Returns an error if the operation fails.
    fn from_seed(seed: &IdentitySeed) -> Result<Self, String> {
        let x_secret = X25519Secret::from(seed.x25519);
        let x_public = X25519PublicKey::from(&x_secret);
        let kem_public = mlkem1024::PublicKey::from_bytes(&seed.mlkem_pk)
            .map_err(|_| "invalid ML-KEM public key".to_string())?;
        let kem_secret = mlkem1024::SecretKey::from_bytes(&seed.mlkem_sk)
            .map_err(|_| "invalid ML-KEM secret key".to_string())?;
        let sign = SigningKey::from_bytes(&seed.ed25519);
        let verify = sign.verifying_key();
        Ok(Self {
            x_secret,
            x_public,
            kem_pk: kem_public,
            kem_sk: kem_secret,
            sign,
            verify,
        })
    }

    fn to_seed(&self) -> IdentitySeed {
        IdentitySeed {
            x25519: self.x_secret.to_bytes(),
            mlkem_pk: self.kem_pk.as_bytes().to_vec(),
            mlkem_sk: self.kem_sk.as_bytes().to_vec(),
            ed25519: self.sign.to_bytes(),
        }
    }

    /// # Errors
    /// Returns an error if the operation fails.
    pub fn to_encrypted_bytes(&self, password: &str) -> Result<Vec<u8>, String> {
        let mut salt = [0u8; 16];
        OsRng.fill_bytes(&mut salt);
        let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
        let mut nonce = <[u8; 24]>::from(nonce);

        let mut key = [0u8; 32];
        Argon2::default()
            .hash_password_into(password.as_bytes(), &salt, &mut key)
            .map_err(|e| e.to_string())?;

        let cipher = XChaCha20Poly1305::new((&key).into());
        let plain = bitcode::encode(&self.to_seed());
        let ct = cipher
            .encrypt(XNonce::from_slice(&nonce), plain.as_ref())
            .map_err(|_| "encrypt identity failed".to_string())?;

        Ok(bitcode::encode(&EncryptedIdentityFile {
            ver: 1,
            salt,
            nonce,
            ct,
        }))
    }

    /// # Errors
    /// Returns an error if the operation fails.
    pub fn from_encrypted_bytes(bytes: &[u8], password: &str) -> Result<Self, String> {
        let file: EncryptedIdentityFile = bitcode::decode(bytes).map_err(|e| e.to_string())?;
        if file.ver != 1 {
            return Err("unsupported identity file version".into());
        }
        let mut key = [0u8; 32];
        Argon2::default()
            .hash_password_into(password.as_bytes(), &file.salt, &mut key)
            .map_err(|e| e.to_string())?;
        let cipher = XChaCha20Poly1305::new((&key).into());
        let plain = cipher
            .decrypt(XNonce::from_slice(&file.nonce), file.ct.as_ref())
            .map_err(|_| "wrong password or corrupted identity".to_string())?;
        let seed: IdentitySeed = bitcode::decode(&plain).map_err(|e| e.to_string())?;
        Self::from_seed(&seed)
    }

    #[must_use]
    pub fn public_bundle(&self) -> PublicBundle {
        let mut bundle = PublicBundle {
            x25519: *self.x_public.as_bytes(),
            mlkem: self.kem_pk.as_bytes().to_vec(),
            ed25519: self.verify.to_bytes(),
            sig: Vec::new(),
        };
        let msg = bundle_signing_bytes(&bundle);
        bundle.sig = self.sign.sign(&msg).to_bytes().to_vec();
        bundle
    }

    #[must_use]
    pub fn public_bundle_bytes(&self) -> Vec<u8> {
        bitcode::encode(&self.public_bundle())
    }

    #[must_use]
    pub fn fingerprint(&self) -> String {
        let b = self.public_bundle();
        fingerprint_from_parts(&b.x25519, &b.mlkem, &b.ed25519)
    }
}

fn bundle_signing_bytes(b: &PublicBundle) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&b.x25519);
    out.extend_from_slice(&b.mlkem);
    out.extend_from_slice(&b.ed25519);
    out
}

fn envelope_signing_bytes(e: &Envelope) -> Vec<u8> {
    let mut out = Vec::new();
    out.push(e.ver);
    out.extend_from_slice(&e.eph_x25519);
    out.extend_from_slice(&e.kem_ct);
    out.extend_from_slice(&e.nonce);
    out.extend_from_slice(&e.ct);
    out.extend_from_slice(&e.sender_ed25519);
    out
}

fn derive_key(x_ss: &[u8; 32], kem_ss: &[u8]) -> [u8; 32] {
    let mut ikm = Vec::with_capacity(32 + kem_ss.len());
    ikm.extend_from_slice(x_ss);
    ikm.extend_from_slice(kem_ss);
    let key = blake3::derive_key("souls-hybrid-x25519-mlkem1024-xchacha20poly1305-v3", &ikm);
    ikm.zeroize();
    key
}

/// # Errors
/// Returns an error if the operation fails.
pub fn verify_public_bundle(bundle: &PublicBundle) -> Result<(), String> {
    let vk =
        VerifyingKey::from_bytes(&bundle.ed25519).map_err(|_| "invalid ed25519 key".to_string())?;
    let sig = Signature::from_slice(&bundle.sig).map_err(|_| "invalid signature".to_string())?;
    vk.verify(&bundle_signing_bytes(bundle), &sig)
        .map_err(|_| "invalid bundle signature".to_string())
}

/// # Errors
/// Returns an error if the operation fails.
pub fn encrypt_for(
    peer: &PublicBundle,
    me: &Identity,
    plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    verify_public_bundle(peer)?;
    let peer_x = X25519PublicKey::from(peer.x25519);

    let eph_secret = X25519Secret::random_from_rng(OsRng);
    let eph_public = X25519PublicKey::from(&eph_secret);
    let x_ss = eph_secret.diffie_hellman(&peer_x);

    let peer_kem = mlkem1024::PublicKey::from_bytes(&peer.mlkem)
        .map_err(|_| "invalid ML-KEM public key".to_string())?;
    let (kem_ss, kem_ct) = mlkem1024::encapsulate(&peer_kem);

    let mut key = derive_key(x_ss.as_bytes(), kem_ss.as_bytes());
    let cipher = XChaCha20Poly1305::new((&key).into());
    key.zeroize();

    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let nonce = <[u8; 24]>::from(nonce);
    let ct = cipher
        .encrypt(XNonce::from_slice(&nonce), plaintext)
        .map_err(|_| "encrypt failed".to_string())?;

    let mut env = Envelope {
        ver: 2,
        eph_x25519: *eph_public.as_bytes(),
        kem_ct: kem_ct.as_bytes().to_vec(),
        nonce,
        ct,
        sender_ed25519: me.verify.to_bytes(),
        sig: Vec::new(),
    };
    env.sig = me
        .sign
        .sign(&envelope_signing_bytes(&env))
        .to_bytes()
        .to_vec();
    Ok(bitcode::encode(&env))
}

/// # Errors
/// Returns an error if the operation fails.
pub fn decrypt_with(me: &Identity, payload: &[u8]) -> Result<Vec<u8>, String> {
    let env: Envelope = bitcode::decode(payload).map_err(|e| e.to_string())?;
    if env.ver != 2 {
        return Err("unsupported envelope version".into());
    }

    let sender_vk = VerifyingKey::from_bytes(&env.sender_ed25519)
        .map_err(|_| "invalid sender key".to_string())?;
    let sig = Signature::from_slice(&env.sig).map_err(|_| "invalid signature".to_string())?;
    sender_vk
        .verify(&envelope_signing_bytes(&env), &sig)
        .map_err(|_| "invalid message signature".to_string())?;

    let peer_eph = X25519PublicKey::from(env.eph_x25519);
    let x_ss = me.x_secret.diffie_hellman(&peer_eph);

    let kem_ct = mlkem1024::Ciphertext::from_bytes(&env.kem_ct)
        .map_err(|_| "invalid ML-KEM ciphertext".to_string())?;
    let kem_ss = mlkem1024::decapsulate(&kem_ct, &me.kem_sk);

    let mut key = derive_key(x_ss.as_bytes(), kem_ss.as_bytes());
    let cipher = XChaCha20Poly1305::new((&key).into());
    key.zeroize();
    cipher
        .decrypt(XNonce::from_slice(&env.nonce), env.ct.as_ref())
        .map_err(|_| "decrypt failed".to_string())
}

/// # Errors
/// Returns an error if the operation fails.
pub fn kem_encapsulate(peer_mlkem: &[u8]) -> Result<([u8; 32], Vec<u8>), String> {
    let peer_kem = mlkem1024::PublicKey::from_bytes(peer_mlkem)
        .map_err(|_| "invalid ML-KEM public key".to_string())?;
    let (kem_ss, kem_ct) = mlkem1024::encapsulate(&peer_kem);
    let mut ss = [0u8; 32];
    let bytes = kem_ss.as_bytes();
    ss.copy_from_slice(&bytes[..32]);
    Ok((ss, kem_ct.as_bytes().to_vec()))
}

/// # Errors
/// Returns an error if the operation fails.
pub fn kem_decapsulate(me: &Identity, kem_ct_bytes: &[u8]) -> Result<[u8; 32], String> {
    let kem_ct = mlkem1024::Ciphertext::from_bytes(kem_ct_bytes)
        .map_err(|_| "invalid ML-KEM ciphertext".to_string())?;
    let kem_ss = mlkem1024::decapsulate(&kem_ct, &me.kem_sk);
    let mut ss = [0u8; 32];
    let bytes = kem_ss.as_bytes();
    ss.copy_from_slice(&bytes[..32]);
    Ok(ss)
}

#[must_use]
pub fn sign_with_identity(me: &Identity, msg: &[u8]) -> Vec<u8> {
    me.sign.sign(msg).to_bytes().to_vec()
}

/// # Errors
/// Returns an error if the operation fails.
pub fn verify_ed25519(pubkey: &[u8; 32], msg: &[u8], sig_bytes: &[u8]) -> Result<(), String> {
    let vk = VerifyingKey::from_bytes(pubkey).map_err(|_| "invalid ed25519 key".to_string())?;
    let sig = Signature::from_slice(sig_bytes).map_err(|_| "invalid signature".to_string())?;
    vk.verify(msg, &sig)
        .map_err(|_| "invalid signature".to_string())
}

impl Identity {
    #[must_use]
    pub fn verifying_key_bytes(&self) -> [u8; 32] {
        self.verify.to_bytes()
    }
    #[must_use]
    pub fn x25519_public_bytes(&self) -> [u8; 32] {
        *self.x_public.as_bytes()
    }
    #[must_use]
    pub fn x25519_secret_bytes(&self) -> [u8; 32] {
        self.x_secret.to_bytes()
    }
    #[must_use]
    pub fn mlkem_public_bytes(&self) -> Vec<u8> {
        self.kem_pk.as_bytes().to_vec()
    }

    #[must_use]
    pub fn storage_key(&self) -> [u8; 32] {
        // lokalny klucz do szyfrowania stanu na dysku (wyprowadzony z sekretu tożsamości)
        blake3::derive_key("souls-local-storage-v1", &self.x_secret.to_bytes())
    }
}

/// # Errors
/// Returns an error if the operation fails.
pub fn seal_local(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, String> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let nonce = <[u8; 24]>::from(nonce);
    let ct = cipher
        .encrypt(XNonce::from_slice(&nonce), plaintext)
        .map_err(|_| "seal failed".to_string())?;
    let mut out = Vec::with_capacity(24 + ct.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    Ok(out)
}

/// # Errors
/// Returns an error if the operation fails.
pub fn open_local(key: &[u8; 32], data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 24 {
        return Err("sealed data too short".into());
    }
    let (nonce, ct) = data.split_at(24);
    let cipher = XChaCha20Poly1305::new(key.into());
    cipher
        .decrypt(XNonce::from_slice(nonce), ct)
        .map_err(|_| "open failed".to_string())
}

/// # Errors
/// Returns an error if the operation fails.
pub fn decode_public_bundle(bytes: &[u8]) -> Result<PublicBundle, String> {
    let b: PublicBundle = bitcode::decode(bytes).map_err(|e| e.to_string())?;
    verify_public_bundle(&b)?;
    Ok(b)
}

#[must_use]
pub fn fingerprint_from_parts(x25519: &[u8; 32], mlkem: &[u8], ed25519: &[u8; 32]) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"souls-fp-v2");
    hasher.update(x25519);
    hasher.update(mlkem);
    hasher.update(ed25519);
    let out = hasher.finalize();
    to_hex(&out.as_bytes()[..16])
}

#[must_use]
pub fn fingerprint_bundle(bundle: &PublicBundle) -> String {
    fingerprint_from_parts(&bundle.x25519, &bundle.mlkem, &bundle.ed25519)
}

#[must_use]
pub fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// # Errors
/// Returns an error if the operation fails.
pub fn from_hex(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return Err("invalid hex length".into());
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i < bytes.len() {
        let hi = (bytes[i] as char).to_digit(16).ok_or("invalid hex")?;
        let lo = (bytes[i + 1] as char).to_digit(16).ok_or("invalid hex")?;
        let byte = u8::try_from((hi << 4) | lo).map_err(|_| "invalid hex")?;
        out.push(byte);
        i += 2;
    }
    Ok(out)
}

use crate::state::{E2EE_IDENTITY, PEER_BUNDLES, SESSIONS};
use dioxus::prelude::ReadableExt;
use std::path::PathBuf;

fn e2ee_identity_path() -> PathBuf {
    if let Some(proj_dirs) =
        directories::ProjectDirs::from("com", "securesouls", crate::state::APP_NAME)
    {
        proj_dirs.data_local_dir().join("identity.e2ee")
    } else {
        PathBuf::from("./data/identity.e2ee")
    }
}

fn local_identity_password() -> String {
    let key_path = e2ee_identity_path().with_file_name(".localkey");
    if let Ok(bytes) = std::fs::read(&key_path) {
        if let Ok(s) = String::from_utf8(bytes) {
            let s = s.trim().to_string();
            if !s.is_empty() {
                return s;
            }
        }
    }
    let mut buf = [0u8; 32];
    OsRng.fill_bytes(&mut buf);
    let pw = to_hex(&buf);
    if let Some(parent) = key_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&key_path, &pw);
    pw
}

pub fn init_e2ee(password: &str) {
    if E2EE_IDENTITY.read().is_some() {
        return;
    }
    let path = e2ee_identity_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let identity = if let Ok(bytes) = std::fs::read(&path) {
        Identity::from_encrypted_bytes(&bytes, password).unwrap_or_else(|_| {
            let id = Identity::generate();
            let _ = std::fs::write(&path, id.to_encrypted_bytes(password).unwrap_or_default());
            id
        })
    } else {
        let id = Identity::generate();
        if let Ok(bytes) = id.to_encrypted_bytes(password) {
            let _ = std::fs::write(&path, bytes);
        }
        id
    };
    let _ = crate::crypto::mls::init_mls(&identity.x25519_public_bytes());
    *E2EE_IDENTITY.write() = Some(identity);
}

pub fn init_e2ee_default() {
    let pw = local_identity_password();
    init_e2ee(&pw);
}

#[must_use]
pub fn export_my_bundle_bytes() -> Option<Vec<u8>> {
    E2EE_IDENTITY
        .read()
        .as_ref()
        .map(Identity::public_bundle_bytes)
}

/// # Errors
/// Returns an error if the operation fails.
pub fn import_peer_bundle(nym_address: impl Into<String>, bytes: &[u8]) -> Result<(), String> {
    let bundle = decode_public_bundle(bytes)?;
    PEER_BUNDLES.write().insert(nym_address.into(), bundle);
    Ok(())
}

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
/// # Errors
/// Returns an error if the operation fails.
pub fn persist_sessions_to_db(db_path: &std::path::Path) -> Result<(), String> {
    let key = {
        let id = E2EE_IDENTITY.read();
        let Some(id) = id.as_ref() else {
            return Ok(());
        };
        id.storage_key()
    };
    let sessions = SESSIONS.read().clone();
    let plain = bitcode::encode(&sessions);
    let sealed = seal_local(&key, &plain)?;
    let store = crate::storage::fjall_store::Store::open(db_path).map_err(|e| e.to_string())?;
    store
        .save(b"e2ee_sessions", &sealed, true)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
pub fn persist_mls_best_effort_to_db(db_path: &std::path::Path) {
    let key = {
        let id = E2EE_IDENTITY.read();
        let Some(id) = id.as_ref() else {
            return;
        };
        id.storage_key()
    };
    let _ = crate::crypto::mls::persist_mls_state_to_db(db_path, &key);
}

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
pub fn load_mls_best_effort_from_db(db_path: &std::path::Path) {
    let key = {
        let id = E2EE_IDENTITY.read();
        let Some(id) = id.as_ref() else {
            return;
        };
        id.storage_key()
    };
    let _ = crate::crypto::mls::load_mls_state_from_db(db_path, &key);
}

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
/// # Errors
/// Returns an error if the operation fails.
pub fn load_sessions_from_db(db_path: &std::path::Path) -> Result<(), String> {
    let key = {
        let id = E2EE_IDENTITY.read();
        let Some(id) = id.as_ref() else {
            return Ok(());
        };
        id.storage_key()
    };
    let store = crate::storage::fjall_store::Store::open(db_path).map_err(|e| e.to_string())?;
    let Some(sealed): Option<Vec<u8>> = store.read(b"e2ee_sessions").map_err(|e| e.to_string())?
    else {
        return Ok(());
    };
    let plain = open_local(&key, &sealed)?;
    let sessions: std::collections::HashMap<String, crate::crypto::ratchet::SessionState> =
        bitcode::decode(&plain).map_err(|e| e.to_string())?;
    *SESSIONS.write() = sessions;
    Ok(())
}
