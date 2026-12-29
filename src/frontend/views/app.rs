use crate::crypto::e2ee::init_e2ee_default;
use crate::network::start_mixnet;
use crate::views::chats::ActiveChatSignal;
use crate::views::{Navbar, Sites};
use dioxus::prelude::*;
use dioxus_i18n::prelude::*;
use include_dir::{Dir, include_dir};
use sys_locale::get_locale;

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
use std::sync::Arc;

#[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
use crate::storage::fjall_store::Store as DbStore;

static FAVICON: Asset = asset!("/assets/favicon.ico");
static APP_CSS: Asset = asset!("/assets/app.css");
static LOCALES: Dir = include_dir!("$CARGO_MANIFEST_DIR/locales");

#[component]
pub fn App() -> Element {
    #[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
    {
        let store = use_hook(|| {
            let path = if let Some(proj_dirs) =
                directories::ProjectDirs::from("com", "securesouls", crate::state::APP_NAME)
            {
                proj_dirs.data_local_dir().join("souls.fjall")
            } else {
                std::path::PathBuf::from("./data/souls.fjall")
            };

            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }

            eprintln!("[db] opening database: {}", path.display());
            let db = match DbStore::open(&path) {
                Ok(db) => db,
                Err(e) => {
                    let msg = e.to_string();
                    if msg.contains("InvalidVersion") {
                        let backup = path.with_extension("fjall.v2.bak");
                        eprintln!(
                            "[db] incompatible DB version ({}), moving old DB to {}",
                            msg,
                            backup.display()
                        );
                        let _ = std::fs::rename(&path, &backup);
                        DbStore::open(&path).unwrap_or_else(|e2| {
                            panic!(
                                "failed to open Store after DB migration at {}: {e2}",
                                path.display()
                            )
                        })
                    } else {
                        panic!("failed to open Store at {}: {e}", path.display())
                    }
                }
            };
            eprintln!("[db] database ready: {}", path.display());
            Arc::new(db)
        });
        use_context_provider(|| store);
    }

    let initial_link = use_hook(|| std::env::args().find(|arg| arg.starts_with("souls://")));

    if let Some(link) = &initial_link
        && let Some(addr) = link.strip_prefix("souls://chat/")
    {
        println!("Otwieram czat z adresem: {addr}");
    }

    use_context_provider(|| ActiveChatSignal(Signal::new(None)));

    use_init_i18n(|| {
        let fallback = "en-US".parse().unwrap_or_default();
        let system_lang = get_locale()
            .and_then(|l| l.parse().ok())
            .unwrap_or(fallback);

        let mut config =
            I18nConfig::new(system_lang).with_fallback("en-US".parse().unwrap_or_default());

        for file in LOCALES.files() {
            if let (Some(stem), Some(content)) = (file.path().file_stem(), file.contents_utf8())
                && let Ok(lang) = stem.to_string_lossy().parse()
            {
                config = config.with_locale((lang, content));
            }
        }

        config
    });

    use_hook(|| {
        init_e2ee_default();
        #[cfg(all(feature = "storage", not(target_arch = "wasm32")))]
        {
            let path = if let Some(proj_dirs) =
                directories::ProjectDirs::from("com", "securesouls", crate::state::APP_NAME)
            {
                proj_dirs.data_local_dir().join("souls.fjall")
            } else {
                std::path::PathBuf::from("./data/souls.fjall")
            };
            let _ = crate::crypto::e2ee::load_sessions_from_db(&path);
            crate::network::load_mls_best_effort();
        }
        start_mixnet();
    });

    rsx! {
        document::Link { rel: "icon", href: "{FAVICON}" }
        document::Stylesheet { href: APP_CSS }

        header {

        }
        main {
            Sites{}
        }
        footer {
            Navbar{}
        }
    }
}
