// Testy specyficzne dla iOS.

#[test]
fn ios_cfg_compiles() {
    let is_ios = cfg!(target_os = "ios");
    assert!(is_ios || !is_ios);
}
