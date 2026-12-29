use crate::views::App;

// Backend (logika, crypto, sieć, storage)
#[allow(dead_code)]
#[path = "backend/actions.rs"]
mod actions;
#[path = "backend/state.rs"]
mod state;
#[path = "backend/network.rs"]
mod network;
#[allow(dead_code)]
#[path = "backend/crypto/mod.rs"]
mod crypto;
#[allow(dead_code)]
#[path = "backend/platforms/mod.rs"]
mod platforms;
#[allow(dead_code)]
#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
#[path = "backend/storage/mod.rs"]
mod storage;
#[cfg(not(all(feature = "storage", not(target_arch = "wasm32"))))]
mod storage { pub mod fjall_store {} } // placeholder; not used

// Frontend (UI)
#[path = "frontend/components/mod.rs"]
mod components;
#[path = "frontend/views/mod.rs"]
mod views;

#[cfg(target_os = "linux")]
fn register_souls_scheme() {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let exec_path = std::env::var_os("APPIMAGE")
        .or_else(|| std::env::current_exe().ok().map(Into::into));
    let Some(exec_path) = exec_path else {
        return;
    };

    let apps_dir = std::path::PathBuf::from(home).join(".local/share/applications");
    if std::fs::create_dir_all(&apps_dir).is_err() {
        return;
    }

    let desktop_path = apps_dir.join("souls.desktop");
    let content = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec=\"{}\" %u\nIcon=souls\nCategories=Network;InstantMessaging;\nMimeType=x-scheme-handler/souls;\nTerminal=false\n",
        crate::state::APP_NAME,
        exec_path.to_string_lossy()
    );

    if std::fs::write(&desktop_path, content).is_ok() {
        let _ = std::process::Command::new("xdg-mime")
            .args(["default", "souls.desktop", "x-scheme-handler/souls"])
            .status();
        let _ = std::process::Command::new("update-desktop-database")
            .arg(&apps_dir)
            .status();
    }
}

fn main() {
    #[cfg(target_os = "linux")]
    register_souls_scheme();

    dioxus::launch(App);
}