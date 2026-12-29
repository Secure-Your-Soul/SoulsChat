// Testy specyficzne dla Linux.

#[test]
fn linux_target_compiles() {
    // Test uruchamia się na hoście; właściwe testy Linux uruchamiaj na Linux.
    let _ = cfg!(target_os = "linux");
}
