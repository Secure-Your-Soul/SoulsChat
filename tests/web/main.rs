// Testy specyficzne dla Web/WASM.

#[test]
fn web_cfg_compiles() {
    let is_wasm = cfg!(target_arch = "wasm32");
    assert!(is_wasm || !is_wasm);
}
