use souls::crypto::e2ee::{
    Identity, fingerprint_bundle, open_local, seal_local, verify_public_bundle,
};

#[test]
fn bundle_sign_and_verify() {
    let id = Identity::generate();
    let b = id.public_bundle();
    assert!(verify_public_bundle(&b).is_ok());
}

#[test]
fn seal_open_roundtrip() {
    let id = Identity::generate();
    let key = id.storage_key();
    let msg = b"secret state";
    let sealed = seal_local(&key, msg).unwrap();
    let opened = open_local(&key, &sealed).unwrap();
    assert_eq!(opened, msg);
}

#[test]
fn fingerprint_stable() {
    let id = Identity::generate();
    let b = id.public_bundle();
    let f1 = fingerprint_bundle(&b);
    let f2 = fingerprint_bundle(&b);
    assert_eq!(f1, f2);
    assert!(!f1.is_empty());
}
