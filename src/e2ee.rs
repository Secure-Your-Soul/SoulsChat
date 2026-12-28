use bitcode::{Decode, Encode};
use chacha20poly1305::{
    aead::{Aead, KeyInit, OsRng},
    XChaCha20Poly1305, XNonce,
};
use hkdf::Hkdf;
use pqcrypto_mlkem::mlkem1024;
use pqcrypto_traits::kem::{Ciphertext as _, PublicKey as _, SecretKey as _, SharedSecret as _};
use rand_core::RngCore;
use sha2::Sha512;
use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret as X25519Secret};

#[derive(Clone, Encode, Decode)]
pub struct PublicBundle {
    pub x25519: [u8; 32],
    pub mlkem: Vec<u8>,
}

#[derive(Encode, Decode)]
pub struct Envelope {
    pub ver: u8,
    pub eph_x25519: [u8; 32],
    pub kem_ct: Vec<u8>,
    pub nonce: [u8; 24],
    pub ct: Vec<u8>,
}

#[derive(Encode, Decode)]
struct IdentitySeed {
    x25519: [u8; 32],
    mlkem_pk: Vec<u8>,
    mlkem_sk: Vec<u8>,
}

pub struct Identity {
    x_secret: X25519Secret,
    pub x_public: X25519PublicKey,
    kem_pk: mlkem1024::PublicKey,
    kem_sk: mlkem1024::SecretKey,
}

impl Identity {
    pub fn generate() -> Self {
        let x_secret = X25519Secret::random_from_rng(OsRng);
        let x_public = X25519PublicKey::from(&x_secret);
        let (kem_pk, kem_sk) = mlkem1024::keypair();
        Self { x_secret, x_public, kem_pk, kem_sk }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        bitcode::encode(&IdentitySeed {
            x25519: self.x_secret.to_bytes(),
            mlkem_pk: self.kem_pk.as_bytes().to_vec(),
            mlkem_sk: self.kem_sk.as_bytes().to_vec(),
        })
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let seed: IdentitySeed = bitcode::decode(bytes).map_err(|e| e.to_string())?;
        let x_secret = X25519Secret::from(seed.x25519);
        let x_public = X25519PublicKey::from(&x_secret);
        let kem_pk = mlkem1024::PublicKey::from_bytes(&seed.mlkem_pk)
            .map_err(|_| "invalid ML-KEM public key".to_string())?;
        let kem_sk = mlkem1024::SecretKey::from_bytes(&seed.mlkem_sk)
            .map_err(|_| "invalid ML-KEM secret key".to_string())?;
        Ok(Self { x_secret, x_public, kem_pk, kem_sk })
    }

    pub fn public_bundle(&self) -> PublicBundle {
        PublicBundle {
            x25519: *self.x_public.as_bytes(),
            mlkem: self.kem_pk.as_bytes().to_vec(),
        }
    }

    pub fn public_bundle_bytes(&self) -> Vec<u8> {
        bitcode::encode(&self.public_bundle())
    }
}

fn derive_key(x_ss: &[u8; 32], kem_ss: &[u8]) -> [u8; 32] {
    let mut ikm = Vec::with_capacity(32 + kem_ss.len());
    ikm.extend_from_slice(x_ss);
    ikm.extend_from_slice(kem_ss);
    let hk = Hkdf::<Sha512>::new(None, &ikm);
    let mut okm = [0u8; 32];
    hk.expand(b"souls-hybrid-x25519-mlkem1024-xchacha20poly1305-v1", &mut okm)
        .expect("hkdf expand");
    okm
}

pub fn encrypt_for(peer: &PublicBundle, plaintext: &[u8]) -> Result<Vec<u8>, String> {
    let peer_x = X25519PublicKey::from(peer.x25519);

    let eph_secret = X25519Secret::random_from_rng(OsRng);
    let eph_public = X25519PublicKey::from(&eph_secret);
    let x_ss = eph_secret.diffie_hellman(&peer_x);

    let peer_kem = mlkem1024::PublicKey::from_bytes(&peer.mlkem)
        .map_err(|_| "invalid ML-KEM public key".to_string())?;
    let (kem_ss, kem_ct) = mlkem1024::encapsulate(&peer_kem);

    let key = derive_key(x_ss.as_bytes(), kem_ss.as_bytes());
    let cipher = XChaCha20Poly1305::new((&key).into());

    let mut nonce = [0u8; 24];
    OsRng.fill_bytes(&mut nonce);
    let ct = cipher
        .encrypt(XNonce::from_slice(&nonce), plaintext)
        .map_err(|_| "encrypt failed".to_string())?;

    let env = Envelope {
        ver: 2,
        eph_x25519: *eph_public.as_bytes(),
        kem_ct: kem_ct.as_bytes().to_vec(),
        nonce,
        ct,
    };
    Ok(bitcode::encode(&env))
}

pub fn decrypt_with(me: &Identity, payload: &[u8]) -> Result<Vec<u8>, String> {
    let env: Envelope = bitcode::decode(payload).map_err(|e| e.to_string())?;
    if env.ver != 2 {
        return Err("unsupported envelope version".into());
    }

    let peer_eph = X25519PublicKey::from(env.eph_x25519);
    let x_ss = me.x_secret.diffie_hellman(&peer_eph);

    let kem_ct = mlkem1024::Ciphertext::from_bytes(&env.kem_ct)
        .map_err(|_| "invalid ML-KEM ciphertext".to_string())?;
    let kem_ss = mlkem1024::decapsulate(&kem_ct, &me.kem_sk);

    let key = derive_key(x_ss.as_bytes(), kem_ss.as_bytes());
    let cipher = XChaCha20Poly1305::new((&key).into());
    cipher
        .decrypt(XNonce::from_slice(&env.nonce), env.ct.as_ref())
        .map_err(|_| "decrypt failed".to_string())
}

pub fn decode_public_bundle(bytes: &[u8]) -> Result<PublicBundle, String> {
    bitcode::decode(bytes).map_err(|e| e.to_string())
}
