use crate::components::{ChatAvatar, ChatsStory};
use crate::views::{AddContact, ChatWindow};
use dioxus::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct ActiveChatSignal(pub Signal<Option<String>>);

#[derive(Clone, PartialEq, Debug)]
pub struct NavSnapshot {
    pub tab: &'static str,
    pub active_chat: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct NavHistory {
    pub entries: Vec<NavSnapshot>,
    pub pos: usize,
}

impl NavHistory {
    pub fn new(initial: NavSnapshot) -> Self {
        Self {
            entries: vec![initial],
            pos: 0,
        }
    }

    pub fn current(&self) -> &NavSnapshot {
        &self.entries[self.pos]
    }

    pub fn push(&mut self, next: NavSnapshot) {
        if self.current() == &next {
            return;
        }
        if self.pos + 1 < self.entries.len() {
            self.entries.truncate(self.pos + 1);
        }
        self.entries.push(next);
        self.pos = self.entries.len() - 1;
    }

    pub fn go_back(&mut self) -> bool {
        if self.pos > 0 {
            self.pos -= 1;
            true
        } else {
            false
        }
    }

    pub fn go_forward(&mut self) -> bool {
        if self.pos + 1 < self.entries.len() {
            self.pos += 1;
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Copy)]
pub struct NavHistorySignal(pub Signal<NavHistory>);

#[derive(Clone, PartialEq)]
struct ChatItem {
    id: &'static str,
    name: &'static str,
    nym_address: &'static str,
    last_message: &'static str,
    time: &'static str,
    avatar_url: &'static str,
}

#[component]
fn Chat_bar(
    id: String,
    name: String,
    last_message: String,
    time: String,
    avatar_url: String,
    on_open: EventHandler<String>,
) -> Element {
    let chat_id = id.clone();

    rsx! {
        div {
            class: "chat-bar",
            onclick: move |_| {
                on_open.call(chat_id.clone());
            },
            ChatAvatar { avatar_url }
            div { class: "chat-info",
                h1 { "{name}" }
                p { "{last_message}" }
            }
            p { class: "chat-time", "{time}" }
        }
    }
}

#[component]
pub fn Chats() -> Element {
    let mut active_chat = match try_use_context::<ActiveChatSignal>() {
        Some(ctx) => ctx.0,
        None => use_context_provider(|| ActiveChatSignal(Signal::new(None))).0,
    };
    let mut nav_history = match try_use_context::<NavHistorySignal>() {
        Some(ctx) => ctx.0,
        None => {
            use_context_provider(|| {
                NavHistorySignal(Signal::new(NavHistory::new(NavSnapshot {
                    tab: "chats",
                    active_chat: active_chat(),
                })))
            })
            .0
        }
    };
    let drafts = use_signal(HashMap::<String, String>::new);

    let open_chat = move |chat_id: String| {
        active_chat.set(Some(chat_id.clone()));
        nav_history.write().push(NavSnapshot {
            tab: "chats",
            active_chat: Some(chat_id),
        });
    };

    let go_back_step = Callback::new(move |_| {
        if nav_history.write().go_back() {
            let snap = nav_history().current().clone();
            active_chat.set(snap.active_chat);
        } else if active_chat().is_some() {
            active_chat.set(None);
            nav_history.write().push(NavSnapshot {
                tab: "chats",
                active_chat: None,
            });
        }
    });

    let go_forward_step = Callback::new(move |_| {
        if nav_history.write().go_forward() {
            let snap = nav_history().current().clone();
            active_chat.set(snap.active_chat);
        }
    });

    use_effect(move || {
        spawn(async move {
            let mut ev = document::eval(
                r#"
                if (!window.__soulsNavBound) {
                    window.__soulsNavBound = true;
                    window.addEventListener("mouseup", (e) => {
                        if (e.button === 3) {
                            e.preventDefault();
                            dioxus.send("back");
                        } else if (e.button === 4) {
                            e.preventDefault();
                            dioxus.send("forward");
                        }
                    }, true);
                    window.addEventListener("keydown", (e) => {
                        if (e.key === "Escape" || e.key === "BrowserBack") {
                            e.preventDefault();
                            dioxus.send("back");
                        }
                    }, true);
                }
                "#,
            );

            while let Ok(msg) = ev.recv::<String>().await {
                match msg.as_str() {
                    "back" => go_back_step.call(()),
                    "forward" => go_forward_step.call(()),
                    _ => {}
                }
            }
        });
    });

    let chats = [
        ChatItem {
            id: "chat-emilia",
            name: "Emilia",
            nym_address: "",
            last_message: "Emilia: Hey how are you?",
            time: "02:34",
            avatar_url: "https://ocdn.eu/pulscms-transforms/1/we6k9kpTURBXy9mZDE3MmE5NzM1MzdiMjgyOWRiNWIyYTcwNGM3YzdhZi5qcGeSlQPNAQsAzQQqzQJYkwXNBA7NAkjeAAGhMAU",
        },
        ChatItem {
            id: "chat-emiliaa",
            name: "Emiliaa",
            nym_address: "",
            last_message: "Emilia: Hey how are you?",
            time: "02:35",
            avatar_url: "https://cdn.pixabay.com/photo/2017/03/02/20/25/woman-2112292_1280.jpg",
        },
        ChatItem {
            id: "chat-emiliaaa",
            name: "Emiliaaa",
            nym_address: "",
            last_message: "Emilia: Hey how are you?",
            time: "02:35",
            avatar_url: "",
        },
    ];

    let current_chat_id = active_chat();
    let selected_chat = current_chat_id
        .as_deref()
        .and_then(|id| chats.iter().find(|c| c.id == id));

    let has_selected_chat = selected_chat.is_some();

    let mut last_chat = use_signal(|| None::<ChatItem>);

    if let Some(chat) = selected_chat.cloned() {
        let should_update = last_chat()
            .as_ref()
            .map(|prev| prev.id != chat.id)
            .unwrap_or(true);
        if should_update {
            last_chat.set(Some(chat));
        }
    }

    let displayed_chat = last_chat();
    let win_id = displayed_chat
        .as_ref()
        .map(|c| c.id.to_string())
        .unwrap_or_default();
    let win_name = displayed_chat
        .as_ref()
        .map(|c| c.name.to_string())
        .unwrap_or_default();
    let win_addr = displayed_chat
        .as_ref()
        .map(|c| c.nym_address.to_string())
        .unwrap_or_default();
    let win_avatar_url = displayed_chat
        .as_ref()
        .map(|c| c.avatar_url.to_string())
        .unwrap_or_default();

    rsx! {
        div {
            class: "chats-root",
            ChatsStory{}
            div {
                class: if has_selected_chat { "chat-view hide" } else { "chat-view" },

                for chat in &chats {
                    Chat_bar {
                        id: chat.id.to_string(),
                        name: chat.name.to_string(),
                        last_message: chat.last_message.to_string(),
                        time: chat.time.to_string(),
                        avatar_url: chat.avatar_url.to_string(),
                        on_open: open_chat,
                    }
                }
                AddContact {}
            }

            ChatWindow {
                avatar_url: win_avatar_url,
                chat_id: win_id,
                chat_name: win_name,
                initial_address: win_addr,
                is_hidden: !has_selected_chat,
                drafts: drafts,
                on_back: move |_| go_back_step.call(()),
            }
        }
    }
}
