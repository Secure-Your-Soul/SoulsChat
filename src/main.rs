use assets_embed::{FAVICON_BYTES, MAIN_CSS};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use dioxus_i18n::prelude::*;
use include_dir::{include_dir, Dir};
use state::start_mixnet;
use sys_locale::get_locale;
use views::{Chats, Navbar};

use crate::views::chats::ActiveChatSignal;

mod assets_embed;
mod components;
mod network;
mod state;
mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Navbar)]
        #[route("/")]
        Chats {},
}

static LOCALES: Dir = include_dir!("$CARGO_MANIFEST_DIR/locales");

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
        "[Desktop Entry]\nType=Application\nName=SoulsChat\nExec=\"{}\" %u\nIcon=souls\nCategories=Network;InstantMessaging;\nMimeType=x-scheme-handler/souls;\nTerminal=false\n",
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

#[component]
fn App() -> Element {
    let initial_link = use_hook(|| std::env::args().find(|arg| arg.starts_with("souls://")));

    if let Some(link) = &initial_link {
        if let Some(addr) = link.strip_prefix("souls://chat/") {
            println!("Otwieram czat z adresem: {addr}");
        }
    }

    use_context_provider(|| ActiveChatSignal(Signal::new(None)));
    let favicon_href = format!("data:image/x-icon;base64,{}", STANDARD.encode(FAVICON_BYTES));

    use_init_i18n(|| {
        let system_lang = get_locale()
            .and_then(|l| l.parse().ok())
            .unwrap_or_else(|| "en-US".parse().unwrap());

        let mut config = I18nConfig::new(system_lang)
            .with_fallback("en-US".parse().unwrap());

        for file in LOCALES.files() {
            if let (Some(stem), Some(content)) = (file.path().file_stem(), file.contents_utf8()) {
                if let Ok(lang) = stem.to_string_lossy().parse() {
                    config = config.with_locale((lang, content));
                }
            }
        }

        config
    });

    use_hook(|| {
        start_mixnet();
    });

    rsx! {
        document::Link { rel: "icon", href: "{favicon_href}" }
        style { {MAIN_CSS} }

        Router::<Route> {}
    }
}