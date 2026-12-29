// Testy specyficzne dla windows.

#[test]
fn windows_cfg_compiles() {
    let _ = cfg!(target_os = "windows");
}
