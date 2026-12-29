// Testy specyficzne dla macOS.

#[test]
fn macos_cfg_compiles() {
    let is_macos = cfg!(target_os = "macos");
    assert!(is_macos || !is_macos);
}
