use crate::crypto::e2ee::{self, Identity, PublicBundle};
use bitcode::{Decode, Encode};
use chacha20poly1305::{aead::{Aead, KeyInit, OsRng}, XChaCha20Poly1305, XNonce};
use rand_core::RngCore;
use std::collections::HashMap;
use zeroize::Zeroize;
use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret as X25519Secret};

// Double Ratchet 1:1 (uproszczony, ale z DH ratchet + symmetric ratchet + skipped keys).
// Bootstrap: X25519 eph + ML-KEM-1024 -> root key. Potem PFS/PCS przez DH ratchet.

#[derive(Clone, Encode, Decode)]
pub struct RatchetHeader {
    pub dh_pub: [u8; 32],
    pub pn: u32,
    pub n: u32,
}

#[derive(Clone, Encode, Decode)]
pub struct RatchetEnvelope {
    pub ver: u8,
    // Bootstrap tylko w pierwszej wiadomości od nadawcy sesji
    pub bootstrap_kem_ct: Option<Vec<u8>>,
    pub bootstrap_eph_x25519: Option<[u8; 32]>,
    pub sender_nym: String,
    pub sender_ed25519: [u8; 32],
    pub header_nonce: [u8; 24],
    pub header_ct: Vec<u8>,
    pub nonce: [u8; 24],
    pub ct: Vec<u8>,
    pub sig: Vec<u8>,
}

#[derive(Clone, Encode, Decode)]
pub struct SessionState {
    pub peer_nym: String,
    pub peer_ed25519: [u8; 32],
    pub peer_x25519_identity: [u8; 32],
    pub peer_mlkem: Vec<u8>,
    pub verified: bool,

    pub root_key: [u8; 32],
    pub send_chain_key: Option<[u8; 32]>,
    pub recv_chain_key: Option<[u8; 32]>,
    pub send_ratchet_priv: [u8; 32],
    pub send_ratchet_pub: [u8; 32],
    pub recv_ratchet_pub: Option<[u8; 32]>,
    pub ns: u32,
    pub nr: u32,
    pub pn: u32,
    pub skipped: HashMap<([u8; 32], u32), [u8; 32]>,
    // bootstrap do dołączenia przy pierwszej wysyłce
    pub pending_bootstrap_kem_ct: Option<Vec<u8>>,
    pub pending_bootstrap_eph_x25519: Option<[u8; 32]>,
    // klucze szyfrowania nagłówków (aktualny i następny dla DH ratchet)
    pub recv_header_key: [u8; 32],
    pub send_header_key: [u8; 32],
    pub next_header_key: [u8; 32],
}

fn kdf_root(root_key: &[u8; 32], dh_out: &[u8; 32]) -> ([u8; 32], [u8; 32]) {
    let mut ikm = [0u8; 64];
    ikm[..32].copy_from_slice(root_key);
    ikm[32..].copy_from_slice(dh_out);
    let out = blake3::derive_key("souls-ratchet-root-v1", &ikm);
    let rk = blake3::derive_key("souls-ratchet-root-rk", &out);
    let ck = blake3::derive_key("souls-ratchet-root-ck", &out);
    (rk, ck)
}

fn kdf_chain(chain_key: &[u8; 32]) -> ([u8; 32], [u8; 32]) {
    let ck = blake3::derive_key("souls-ratchet-chain-ck", chain_key);
    let mk = blake3::derive_key("souls-ratchet-chain-mk", chain_key);
    (ck, mk)
}

fn header_key(root_key: &[u8; 32]) -> [u8; 32] {
    blake3::derive_key("souls-ratchet-header-v1", root_key)
}

fn encrypt_header(hk: &[u8; 32], header: &RatchetHeader) -> Result<([u8;24], Vec<u8>), String> {
    let bytes = bitcode::encode(header);
    aead_encrypt(hk, &bytes, b"souls-header")
}

fn decrypt_header(hk: &[u8; 32], nonce: &[u8;24], ct: &[u8]) -> Result<RatchetHeader, String> {
    let pt = aead_decrypt(hk, nonce, ct, b"souls-header")?;
    bitcode::decode(&pt).map_err(|e| e.to_string())
}

fn dh(priv_bytes: &[u8; 32], pub_bytes: &[u8; 32]) -> [u8; 32] {
    let sk = X25519Secret::from(*priv_bytes);
    let pk = X25519PublicKey::from(*pub_bytes);
    sk.diffie_hellman(&pk).to_bytes()
}

fn rand_x25519() -> ([u8; 32], [u8; 32]) {
    let sk = X25519Secret::random_from_rng(OsRng);
    let pk = X25519PublicKey::from(&sk);
    (sk.to_bytes(), pk.to_bytes())
}

fn aead_encrypt(key: &[u8; 32], plaintext: &[u8], ad: &[u8]) -> Result<([u8; 24], Vec<u8>), String> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let mut nonce = [0u8; 24];
    OsRng.fill_bytes(&mut nonce);
    let ct = cipher.encrypt(XNonce::from_slice(&nonce), chacha20poly1305::aead::Payload { msg: plaintext, aad: ad })
        .map_err(|_| "encrypt failed".to_string())?;
    Ok((nonce, ct))
}

fn aead_decrypt(key: &[u8; 32], nonce: &[u8; 24], ct: &[u8], ad: &[u8]) -> Result<Vec<u8>, String> {
    let cipher = XChaCha20Poly1305::new(key.into());
    cipher.decrypt(XNonce::from_slice(nonce), chacha20poly1305::aead::Payload { msg: ct, aad: ad })
        .map_err(|_| "decrypt failed".to_string())
}

fn header_ad(sender_nym: &str, sender_ed25519: &[u8; 32], header: &RatchetHeader) -> Vec<u8> {
    let mut ad = Vec::new();
    ad.extend_from_slice(sender_nym.as_bytes());
    ad.extend_from_slice(sender_ed25519);
    ad.extend_from_slice(&header.dh_pub);
    ad.extend_from_slice(&header.pn.to_le_bytes());
    ad.extend_from_slice(&header.n.to_le_bytes());
    ad
}

fn signed_msg(env: &RatchetEnvelope, header: &RatchetHeader) -> Vec<u8> {
    let mut msg = Vec::new();
    msg.push(env.ver);
    if let Some(ct) = &env.bootstrap_kem_ct { msg.extend_from_slice(ct); }
    if let Some(eph) = &env.bootstrap_eph_x25519 { msg.extend_from_slice(eph); }
    msg.extend_from_slice(env.sender_nym.as_bytes());
    msg.extend_from_slice(&env.sender_ed25519);
    msg.extend_from_slice(&header_ad(&env.sender_nym, &env.sender_ed25519, header));
    msg.extend_from_slice(&env.header_nonce);
    msg.extend_from_slice(&env.header_ct);
    msg.extend_from_slice(&env.nonce);
    msg.extend_from_slice(&env.ct);
    msg
}

pub fn init_session_as_sender(_me: &Identity, peer_nym: String, peer: &PublicBundle) -> Result<SessionState, String> {
    e2ee::verify_public_bundle(peer)?;

    let (eph_priv, eph_pub) = rand_x25519();
    let x_ss = dh(&eph_priv, &peer.x25519);
    let (kem_ss, kem_ct) = e2ee::kem_encapsulate(&peer.mlkem)?;
    let mut ikm = [0u8; 64];
    ikm[..32].copy_from_slice(&x_ss);
    ikm[32..].copy_from_slice(&kem_ss);
    let root0 = blake3::derive_key("souls-bootstrap-root-v1", &ikm);
    let hk0 = blake3::derive_key("souls-ratchet-hk0-v1", &root0);
    let hk1 = blake3::derive_key("souls-ratchet-hk1-v1", &root0);
    ikm.zeroize();

    let (sr_priv, sr_pub) = rand_x25519();
    let dh_out = dh(&sr_priv, &peer.x25519);
    let (root_key, send_chain_key) = kdf_root(&root0, &dh_out);

    Ok(SessionState {
        peer_nym,
        peer_ed25519: peer.ed25519,
        peer_x25519_identity: peer.x25519,
        peer_mlkem: peer.mlkem.clone(),
        verified: false,
        root_key,
        send_chain_key: Some(send_chain_key),
        recv_chain_key: None,
        send_ratchet_priv: sr_priv,
        send_ratchet_pub: sr_pub,
        recv_ratchet_pub: Some(peer.x25519),
        ns: 0,
        nr: 0,
        pn: 0,
        skipped: HashMap::new(),
        pending_bootstrap_kem_ct: Some(kem_ct),
        pending_bootstrap_eph_x25519: Some(eph_pub),
        recv_header_key: hk0,
        send_header_key: hk0,
        next_header_key: hk1,
    })
}

pub fn init_session_as_receiver(me: &Identity, sender_nym: String, sender_bundle: &PublicBundle, bootstrap_kem_ct: &[u8], bootstrap_eph_x25519: &[u8; 32], header_nonce: &[u8;24], header_ct: &[u8]) -> Result<(SessionState, RatchetHeader), String> {
    e2ee::verify_public_bundle(sender_bundle)?;
    let my_x_priv = me.x25519_secret_bytes();
    let x_ss = dh(&my_x_priv, bootstrap_eph_x25519);
    let kem_ss = e2ee::kem_decapsulate(me, bootstrap_kem_ct)?;
    let mut ikm = [0u8; 64];
    ikm[..32].copy_from_slice(&x_ss);
    ikm[32..].copy_from_slice(&kem_ss);
    let root0 = blake3::derive_key("souls-bootstrap-root-v1", &ikm);
    let hk0 = blake3::derive_key("souls-ratchet-hk0-v1", &root0);
    let hk1 = blake3::derive_key("souls-ratchet-hk1-v1", &root0);
    ikm.zeroize();

    let header = decrypt_header(&hk0, header_nonce, header_ct).or_else(|_| decrypt_header(&hk1, header_nonce, header_ct))?;
    let sender_ratchet_pub = header.dh_pub;

    // receiver: ma nasz identity x25519 jako startowy "ratchet" klucz (parowany z tym co sender użył)
    let my_ratchet_priv = me.x25519_secret_bytes();
    let _my_ratchet_pub = me.x25519_public_bytes();
    let dh_out = dh(&my_ratchet_priv, &sender_ratchet_pub);
    let (root_key, recv_chain_key) = kdf_root(&root0, &dh_out);

    // przygotuj klucz wysyłania na następną turę
    let (new_priv, new_pub) = rand_x25519();
    let dh_out2 = dh(&new_priv, &sender_ratchet_pub);
    let (root_key2, send_chain_key) = kdf_root(&root_key, &dh_out2);

    Ok((SessionState {
        peer_nym: sender_nym,
        peer_ed25519: sender_bundle.ed25519,
        peer_x25519_identity: sender_bundle.x25519,
        peer_mlkem: sender_bundle.mlkem.clone(),
        verified: false,
        root_key: root_key2,
        send_chain_key: Some(send_chain_key),
        recv_chain_key: Some(recv_chain_key),
        send_ratchet_priv: new_priv,
        send_ratchet_pub: new_pub,
        recv_ratchet_pub: Some(sender_ratchet_pub),
        ns: 0,
        nr: 0,
        pn: 0,
        skipped: HashMap::new(),
        pending_bootstrap_kem_ct: None,
        pending_bootstrap_eph_x25519: None,
        recv_header_key: hk0,
        send_header_key: hk0,
        next_header_key: hk1,
    }, header))
}

pub fn encrypt_message(me: &Identity, my_nym: &str, st: &mut SessionState, plaintext: &[u8]) -> Result<Vec<u8>, String> {
    let ck = st.send_chain_key.ok_or("missing send chain (init session)")?;
    let (ck2, mk) = kdf_chain(&ck);
    st.send_chain_key = Some(ck2);

    let header = RatchetHeader { dh_pub: st.send_ratchet_pub, pn: st.pn, n: st.ns };
    st.ns += 1;

    let (header_nonce, header_ct) = encrypt_header(&st.send_header_key, &header)?;
    let mut env = RatchetEnvelope {
        ver: 4,
        bootstrap_kem_ct: st.pending_bootstrap_kem_ct.take(),
        bootstrap_eph_x25519: st.pending_bootstrap_eph_x25519.take(),
        sender_nym: my_nym.to_string(),
        sender_ed25519: me.verifying_key_bytes(),
        header_nonce,
        header_ct,
        nonce: [0u8; 24],
        ct: Vec::new(),
        sig: Vec::new(),
    };
    let ad = header_ad(&env.sender_nym, &env.sender_ed25519, &header);
    let (nonce, ct) = aead_encrypt(&mk, plaintext, &ad)?;
    let mut mkz = mk;
    mkz.zeroize();
    env.nonce = nonce;
    env.ct = ct;
    env.sig = e2ee::sign_with_identity(me, &signed_msg(&env, &header));
    Ok(bitcode::encode(&env))
}

const MAX_SKIP: u32 = 1000;
const MAX_SKIPPED_KEYS: usize = 2000;

fn skip_message_keys(st: &mut SessionState, until: u32) -> Result<(), String> {
    if st.nr > until { return Ok(()); }
    if until - st.nr > MAX_SKIP { return Err("too many skipped messages".into()); }
    let mut ck = st.recv_chain_key.ok_or("missing recv chain")?;
    while st.nr < until {
        let (ck2, mk) = kdf_chain(&ck);
        ck = ck2;
        if let Some(dh_pub) = st.recv_ratchet_pub {
            if st.skipped.len() >= MAX_SKIPPED_KEYS {
                if let Some(k) = st.skipped.keys().next().cloned() { st.skipped.remove(&k); }
            }
            st.skipped.insert((dh_pub, st.nr), mk);
        }
        st.nr += 1;
    }
    st.recv_chain_key = Some(ck);
    Ok(())
}

fn dh_ratchet(st: &mut SessionState, header: &RatchetHeader) -> Result<(), String> {
    st.pn = st.ns;
    st.ns = 0;
    st.nr = 0;
    st.recv_ratchet_pub = Some(header.dh_pub);

    let dh_out = dh(&st.send_ratchet_priv, &header.dh_pub);
    let (rk, recv_ck) = kdf_root(&st.root_key, &dh_out);
    st.root_key = rk;
    st.recv_chain_key = Some(recv_ck);

    let (new_priv, new_pub) = rand_x25519();
    st.send_ratchet_priv = new_priv;
    st.send_ratchet_pub = new_pub;

    let dh_out2 = dh(&st.send_ratchet_priv, &header.dh_pub);
    let (rk2, send_ck) = kdf_root(&st.root_key, &dh_out2);
    st.root_key = rk2;
    st.send_chain_key = Some(send_ck);
    Ok(())
}

fn rotate_header_keys(st: &mut SessionState) {
    st.recv_header_key = st.next_header_key;
    st.send_header_key = blake3::derive_key("souls-ratchet-hk-send-v1", &st.root_key);
    st.next_header_key = blake3::derive_key("souls-ratchet-hk-next-v1", &st.root_key);
}

pub fn decrypt_message(_me: &Identity, st: &mut SessionState, payload: &[u8]) -> Result<(String, Vec<u8>), String> {
    let env: RatchetEnvelope = bitcode::decode(payload).map_err(|e| e.to_string())?;
    if env.ver != 4 { return Err("unsupported ratchet envelope version".into()); }
    if env.sender_ed25519 != st.peer_ed25519 {
        return Err("sender key does not match session peer (identity changed)".into());
    }

    let (header, used_next_hk) = match decrypt_header(&st.recv_header_key, &env.header_nonce, &env.header_ct) {
        Ok(h) => (h, false),
        Err(_) => (decrypt_header(&st.next_header_key, &env.header_nonce, &env.header_ct)?, true),
    };
    e2ee::verify_ed25519(&env.sender_ed25519, &signed_msg(&env, &header), &env.sig)?;

    if let Some(mk) = st.skipped.remove(&(header.dh_pub, header.n)) {
        let ad = header_ad(&env.sender_nym, &env.sender_ed25519, &header);
        let pt = aead_decrypt(&mk, &env.nonce, &env.ct, &ad)?;
        return Ok((env.sender_nym.clone(), pt));
    }

    if Some(header.dh_pub) != st.recv_ratchet_pub {
        if st.recv_chain_key.is_some() {
            skip_message_keys(st, header.pn)?;
        }
        dh_ratchet(st, &header)?;
        if used_next_hk { rotate_header_keys(st); }
    }

    skip_message_keys(st, header.n)?;
    let ck = st.recv_chain_key.ok_or("missing recv chain")?;
    let (ck2, mk) = kdf_chain(&ck);
    st.recv_chain_key = Some(ck2);
    st.nr += 1;

    let ad = header_ad(&env.sender_nym, &env.sender_ed25519, &header);
    let pt = aead_decrypt(&mk, &env.nonce, &env.ct, &ad)?;
    Ok((env.sender_nym, pt))
}

pub fn session_fingerprint(st: &SessionState) -> String {
    e2ee::fingerprint_from_parts(&st.peer_x25519_identity, &st.peer_mlkem, &st.peer_ed25519)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::e2ee::Identity;

    #[test]
    fn ratchet_roundtrip() {
        let a = Identity::generate();
        let b = Identity::generate();
        let b_bundle = b.public_bundle();
        let mut sa = init_session_as_sender(&a, "b".into(), &b_bundle).unwrap();
        let msg = b"hello";
        let env_bytes = encrypt_message(&a, "a", &mut sa, msg).unwrap();
        // receiver init
        let env_dec: RatchetEnvelope = bitcode::decode(&env_bytes).unwrap();
        let (mut sb, _header) = init_session_as_receiver(&b, "a".into(), &a.public_bundle(), env_dec.bootstrap_kem_ct.as_ref().unwrap(), env_dec.bootstrap_eph_x25519.as_ref().unwrap(), &env_dec.header_nonce, &env_dec.header_ct).unwrap();
        let (_from, pt) = decrypt_message(&b, &mut sb, &env_bytes).unwrap();
        assert_eq!(pt, msg);

        // reply direction
        let env2 = encrypt_message(&b, "b", &mut sb, b"pong").unwrap();
        let (_from2, pt2) = decrypt_message(&a, &mut sa, &env2).unwrap();
        assert_eq!(pt2, b"pong");
    }

    #[test]
    fn ratchet_rejects_tampered_ciphertext() {
        let a = Identity::generate();
        let b = Identity::generate();
        let b_bundle = b.public_bundle();
        let mut sa = init_session_as_sender(&a, "b".into(), &b_bundle).unwrap();
        let env_bytes = encrypt_message(&a, "a", &mut sa, b"hello").unwrap();
        let env_dec: RatchetEnvelope = bitcode::decode(&env_bytes).unwrap();
        let (mut sb, _header) = init_session_as_receiver(&b, "a".into(), &a.public_bundle(), env_dec.bootstrap_kem_ct.as_ref().unwrap(), env_dec.bootstrap_eph_x25519.as_ref().unwrap(), &env_dec.header_nonce, &env_dec.header_ct).unwrap();
        let mut tampered: RatchetEnvelope = bitcode::decode(&env_bytes).unwrap();
        if let Some(last) = tampered.ct.last_mut() { *last ^= 1; }
        let tampered_bytes = bitcode::encode(&tampered);
        assert!(decrypt_message(&b, &mut sb, &tampered_bytes).is_err());
    }

    #[test]
    fn ratchet_survives_state_restore() {
        let a = Identity::generate();
        let b = Identity::generate();
        let b_bundle = b.public_bundle();
        let mut sa = init_session_as_sender(&a, "b".into(), &b_bundle).unwrap();
        let env_bytes = encrypt_message(&a, "a", &mut sa, b"hello").unwrap();
        let env_dec: RatchetEnvelope = bitcode::decode(&env_bytes).unwrap();
        let (mut sb, _) = init_session_as_receiver(&b, "a".into(), &a.public_bundle(), env_dec.bootstrap_kem_ct.as_ref().unwrap(), env_dec.bootstrap_eph_x25519.as_ref().unwrap(), &env_dec.header_nonce, &env_dec.header_ct).unwrap();
        let (_from, pt) = decrypt_message(&b, &mut sb, &env_bytes).unwrap();
        assert_eq!(pt, b"hello");

        // "restart" - serialize/deserialize states
        let sa_bytes = bitcode::encode(&sa);
        let sb_bytes = bitcode::encode(&sb);
        let mut sa2: SessionState = bitcode::decode(&sa_bytes).unwrap();
        let mut sb2: SessionState = bitcode::decode(&sb_bytes).unwrap();

        let env2 = encrypt_message(&a, "a", &mut sa2, b"after restart").unwrap();
        let (_from, pt2) = decrypt_message(&b, &mut sb2, &env2).unwrap();
        assert_eq!(pt2, b"after restart");
    }
}
