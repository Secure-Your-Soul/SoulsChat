use crate::components::ChatAvatar;
use crate::network::send_mixnet_message;
use crate::state::NYM_MESSAGES;
use dioxus::prelude::*;
use std::collections::HashMap;

#[component]
pub fn ChatWindow(
    avatar_url: String,
    chat_id: String,
    chat_name: String,
    //chat_status: Date,
    initial_address: String,
    is_hidden: bool,
    mut drafts: Signal<HashMap<String, String>>,
    on_back: EventHandler<()>,
) -> Element {
    let mut recipient = use_signal(|| initial_address.clone());
    let mut last_loaded_chat = use_signal(|| chat_id.clone());

    if last_loaded_chat() != chat_id {
        last_loaded_chat.set(chat_id.clone());
        recipient.set(initial_address);
    }

    let current_draft = drafts()
        .get(&chat_id)
        .cloned()
        .unwrap_or_default();

    let send_chat_id = chat_id.clone();
    let send = move |_| {
        let current_text = drafts()
            .get(&send_chat_id)
            .cloned()
            .unwrap_or_default();
        let text = current_text.trim().to_string();
        let to = recipient().trim().to_string();
        if text.is_empty() || to.is_empty() {
            return;
        }
        if send_mixnet_message(to, text.clone()) {
            NYM_MESSAGES.write().push(crate::state::ChatMessage {
                chat_id: send_chat_id.clone(),
                from_me: true,
                body: text,
                ts_ms: 0,
            });
            drafts.write().remove(&send_chat_id);
        }
    };

    rsx! {
        div {
            id: "{chat_id}",
            class: if is_hidden { "chat hide" } else { "chat" },

            div {
                id: "chatHeader",
                button {
                    onclick: move |_| on_back.call(()),
                    svg {
                        xmlns: "http://www.w3.org/2000/svg",
                        view_box: "0 0 36 36",
                        height: "24px",
                        width: "24px",
                        fill: "#ffffff",
                        path {
                            d: "M7.83,13l5.6,5.6L12,20L4,12l8-8l1.43,1.4L7.83,11H20v2H7.83Z",
                        }
                    }
                }
                ChatAvatar { avatar_url }
                div {
                    id: "",
                    h2 { "{chat_name}" }
                    p { "Aktywny/a 10 minut temu" }   
                }
                button {
                    svg {
                        xmlns: "http://www.w3.org/2000/svg",
                        view_box: "0 0 36 36",
                        path {
                            d: "M19.95,21q-3.13,0-6.18-1.36T8.23,15.78q-2.5-2.5-3.86-5.55T3,4.05Q3,3.6 3.3,3.3T4.05,3H8.1Q8.45,3 8.73,3.24T9.05,3.8L9.7,7.3Q9.75,7.7 9.68,7.97T9.4,8.45L6.98,10.9q0.5,0.93 1.19,1.79t1.51,1.66q0.78,0.78 1.63,1.44T13.1,17l2.35-2.35q0.22-0.23 0.59-0.34t0.71-0.06l3.45,0.7q0.35,0.1 0.57,0.36T21,15.9v4.05q0,0.45-0.3,0.75T19.95,21Z"
                        }
                    }
                }
                button {
                    svg {
                        xmlns: "http://www.w3.org/2000/svg",
                        view_box: "0 0 36 36",
                        path {
                            d: "M4,20q-0.82,0-1.41-0.59T2,18V6Q2,5.18 2.59,4.59T4,4H16q0.82,0 1.41,0.59Q18,5.18 18,6v4.5l4-4v11l-4-4V18q0,0.82-0.59,1.41T16,20H4Z"
                        }
                    }
                }
                button {
                    svg {
                        xmlns: "http://www.w3.org/2000/svg",
                        view_box: "0 0 36 36",
                        path {
                            d: "M11,17h2V11H11v6Zm1.71-8.29Q13,8.42 13,8q0-0.43-0.29-0.71T12,7T11.29,7.29T11,8q0,0.42 0.29,0.71T12,9t0.71-0.29ZM12,22q-2.07,0-3.9-0.79q-1.82-0.79-3.17-2.14Q3.58,17.73 2.79,15.9T2,12Q2,9.92 2.79,8.1Q3.58,6.27 4.93,4.93Q6.28,3.57 8.1,2.79Q9.93,2 12,2t3.9,0.79t3.17,2.14q1.35,1.35 2.14,3.17Q22,9.92 22,12t-0.79,3.9t-2.14,3.17q-1.35,1.35-3.17,2.14T12,22Z"
                        }
                    }
                }
            }

            div {
                id: "chatMessages",
                for msg in NYM_MESSAGES().iter().filter(|m| m.chat_id == chat_id).cloned() {
                    p { "{msg.body}" }
                }
            }
            div {
                id: "chatBottom",

                input {
                    id: "chatText",
                    placeholder: "Message",
                    value: "{current_draft}",
                    oninput: move |e| {
                        drafts.write().insert(chat_id.clone(), e.value());
                    },
                }

                button { onclick: send, "Send" }
            }
        }
    }
}