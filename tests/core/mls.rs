use souls::crypto::mls::{self, GroupRuntime, MlsIdentity, SoulsMlsProvider};
use std::collections::HashMap;

fn setup() {
    let mut g = mls::groups().lock().unwrap();
    if g.is_none() {
        *g = Some(GroupRuntime {
            provider: SoulsMlsProvider::default(),
            identity: MlsIdentity::new(b"test-identity").unwrap(),
            groups: HashMap::new(),
        });
    }
}

#[test]
fn mls_create_add_join_send_receive() {
    setup();
    let gid = mls::create_group("test").unwrap();
    let bob_provider = SoulsMlsProvider::default();
    let bob = MlsIdentity::new(b"bob").unwrap();
    let bob_kp = bob.key_package_bytes(&bob_provider).unwrap();

    let (_commit, welcome) = mls::add_member(&gid, &bob_kp).unwrap();

    let mut bob_group = mls::join_from_welcome(&bob_provider, &welcome).unwrap();
    let bob_gid = bob_group
        .group_id()
        .as_slice()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    assert_eq!(bob_gid, gid);

    let ct = mls::send_group(&gid, b"hello group").unwrap();
    let pt = mls::decrypt_group_message(&bob_provider, &mut bob_group, &ct).unwrap();
    assert_eq!(pt, Some(b"hello group".to_vec()));
}
