// Testy specyficzne dla web.

#[test]
fn web_cfg_compiles() {
    let _ = cfg!(target_arch = "wasm32");
}
