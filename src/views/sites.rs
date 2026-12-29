use crate::views::{Chats, Settings};
use dioxus::prelude::*;

#[component]
pub fn Sites() -> Element {
    rsx! {
        Chats{}
        Settings{}
    }
}
