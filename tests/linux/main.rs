// Testy specyficzne dla Linux.

#[test]
fn linux_target_is_detected_on_linux() {
    #[cfg(target_os = "linux")]
    assert!(cfg!(target_os = "linux"));
    #[cfg(not(target_os = "linux"))]
    assert!(true);
}
