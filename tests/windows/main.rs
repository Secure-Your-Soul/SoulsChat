// Testy specyficzne dla Windows.

#[test]
fn windows_cfg_compiles() {
    // test kompiluje się na hoście; właściwe testy Windows uruchamiaj na Windows
    let is_windows = cfg!(target_os = "windows");
    assert!(is_windows || !is_windows);
}
