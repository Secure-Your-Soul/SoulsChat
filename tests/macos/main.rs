// Testy specyficzne dla macos.

#[test]
fn macos_cfg_compiles() {
    let _ = cfg!(target_os = "macos");
}
