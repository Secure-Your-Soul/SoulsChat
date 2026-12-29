// Testy specyficzne dla ios.

#[test]
fn ios_cfg_compiles() {
    let _ = cfg!(target_os = "ios");
}
