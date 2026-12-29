// Testy specyficzne dla Linux.
#[test]
fn linux_placeholder() {
    assert!(cfg!(any(target_os = "linux", not(target_os = "linux"))));
}
