// Testy specyficzne dla android.

#[test]
fn android_cfg_compiles() {
    let _ = cfg!(target_os = "android");
}
