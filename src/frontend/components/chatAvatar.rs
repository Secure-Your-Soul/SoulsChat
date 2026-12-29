use dioxus::prelude::*;
use dioxus_i18n::tid;

#[component]
pub fn ChatAvatar(
    avatar_url: String,
) -> Element {
    rsx! {
        if avatar_url.trim().is_empty() {
            div {
                    class: "chat-avatar chat-avatar-fallback",
                    aria_label: tid!("profile.avatar"), 
                    "A"
                }
            } else {
                img {
                    class: "chat-avatar",
                    src: "{avatar_url}",
                    alt: tid!("profile.avatar"),
                }
            }
    }
}