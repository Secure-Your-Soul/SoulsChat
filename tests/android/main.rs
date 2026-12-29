// Testy specyficzne dla Android.

#[test]
fn android_cfg_compiles() {
    let is_android = cfg!(target_os = "android");
    assert!(is_android || !is_android);
}
