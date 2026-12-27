use dioxus::prelude::*;
use dioxus_i18n::tid;

#[component]
pub fn AddContact() -> Element {
    let mut is_open = use_signal(|| false);

    rsx! {
        div {
            id: "chatsNavigation",
            button {
                r#type: "button",
                aria_label: "Dodaj kontakt",
                onclick: move |_| is_open.set(true),
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    view_box: "0 0 24 24",
                    height: "28px",
                    width: "28px",
                    fill: "#ffffff",
                    path {
                        d: "M18,14V11H15V9h3V6h2V9h3v2H20v3H18ZM6.18,10.83Q5,9.65 5,8T6.18,5.18T9,4t2.83,1.18T13,8t-1.17,2.82T9,12T6.18,10.83ZM1,20V17.2q0-0.85 0.44-1.56q0.44-0.71 1.16-1.09q1.55-0.78 3.15-1.16T9,13t3.25,0.39t3.15,1.16q0.72,0.38 1.16,1.09T17,17.2V20H1Z",
                    }
                }
            }
        }

        if *is_open.read() {
            AddContactModal {
                on_close: move |_| is_open.set(false),
                on_submit: move |contact_name: String| {
                    // Tutaj obsłuż dodanie kontaktu (np. wyślij event/callback wyżej)
                    println!("Dodano kontakt: {contact_name}");
                    is_open.set(false);
                }
            }
        }
    }
}

#[component]
fn AddContactModal(
    on_close: EventHandler<()>,
    on_submit: EventHandler<String>,
) -> Element {
    let mut contact_input = use_signal(String::new);

    rsx! {
        div {
            style: "position: fixed; inset: 0; background: rgba(0, 0, 0, 0.5); display: flex; align-items: center; justify-content: center; z-index: 1009;",
            onclick: move |_| on_close.call(()),
            div {
                style: "background: #1e1e24; color: #ffffff; padding: 24px; border-radius: 12px; min-width: 320px; max-width: 90vw; display: flex; flex-direction: column; gap: 12px;",
                // Blokuje zamknięcie modala przy kliknięciu w jego wnętrze
                onclick: move |evt| evt.stop_propagation(),
                onkeydown: move |evt| {
                    if evt.key() == Key::Escape {
                        on_close.call(());
                    }
                },
                h3 { style: "margin: 0;", {tid!("add-contact-title")} }
                form {
                    style: "display: flex; flex-direction: column; gap: 12px;",
                    onsubmit: move |evt| {
                        evt.prevent_default();
                        let value = contact_input.read().trim().to_string();
                        if !value.is_empty() {
                            on_submit.call(value);
                            contact_input.set(String::new());
                        }
                    },
                    input {
                        r#type: "text",
                        placeholder: "Nazwa użytkownika lub ID",
                        value: "{contact_input}",
                        oninput: move |evt| contact_input.set(evt.value()),
                    }
                    div {
                        style: "display: flex; justify-content: flex-end; gap: 8px;",
                        button {
                            r#type: "button",
                            onclick: move |_| on_close.call(()),
                            "Anuluj"
                        }
                        button {
                            r#type: "submit",
                            "Dodaj"
                        }
                    }
                }
            }
        }
    }
}