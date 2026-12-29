use souls::crypto::e2ee::Identity;
use souls::crypto::ratchet::{
    RatchetEnvelope, SessionState, decrypt_message, encrypt_message, init_session_as_receiver,
    init_session_as_sender,
};

#[test]
fn ratchet_roundtrip() {
    let a = Identity::generate();
    let b = Identity::generate();
    let b_bundle = b.public_bundle();
    let mut sa = init_session_as_sender(&a, "b".into(), &b_bundle).unwrap();
    let msg = b"hello";
    let env_bytes = encrypt_message(&a, "a", &mut sa, msg).unwrap();
    let env_dec: RatchetEnvelope = bitcode::decode(&env_bytes).unwrap();
    let (mut sb, _header) = init_session_as_receiver(
        &b,
        "a".into(),
        &a.public_bundle(),
        env_dec.bootstrap_kem_ct.as_ref().unwrap(),
        env_dec.bootstrap_eph_x25519.as_ref().unwrap(),
        &env_dec.header_nonce,
        &env_dec.header_ct,
    )
    .unwrap();
    let (_from, pt) = decrypt_message(&b, &mut sb, &env_bytes).unwrap();
    assert_eq!(pt, msg);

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
    let (mut sb, _header) = init_session_as_receiver(
        &b,
        "a".into(),
        &a.public_bundle(),
        env_dec.bootstrap_kem_ct.as_ref().unwrap(),
        env_dec.bootstrap_eph_x25519.as_ref().unwrap(),
        &env_dec.header_nonce,
        &env_dec.header_ct,
    )
    .unwrap();
    let mut tampered: RatchetEnvelope = bitcode::decode(&env_bytes).unwrap();
    if let Some(last) = tampered.ct.last_mut() {
        *last ^= 1;
    }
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
    let (mut sb, _) = init_session_as_receiver(
        &b,
        "a".into(),
        &a.public_bundle(),
        env_dec.bootstrap_kem_ct.as_ref().unwrap(),
        env_dec.bootstrap_eph_x25519.as_ref().unwrap(),
        &env_dec.header_nonce,
        &env_dec.header_ct,
    )
    .unwrap();
    let (_from, pt) = decrypt_message(&b, &mut sb, &env_bytes).unwrap();
    assert_eq!(pt, b"hello");

    let sa_bytes = bitcode::encode(&sa);
    let sb_bytes = bitcode::encode(&sb);
    let mut sa2: SessionState = bitcode::decode(&sa_bytes).unwrap();
    let mut sb2: SessionState = bitcode::decode(&sb_bytes).unwrap();

    let env2 = encrypt_message(&a, "a", &mut sa2, b"after restart").unwrap();
    let (_from, pt2) = decrypt_message(&b, &mut sb2, &env2).unwrap();
    assert_eq!(pt2, b"after restart");
}
