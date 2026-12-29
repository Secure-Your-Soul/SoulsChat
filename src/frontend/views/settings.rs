use crate::components::GenerateQRcode;
use crate::crypto::e2ee;
use crate::crypto::e2ee::{
    decode_public_bundle, export_my_bundle_bytes, fingerprint_bundle, import_peer_bundle,
};
use crate::state::{NYM_ADDRESS, NYM_STATUS, VERIFIED_PEERS};
use dioxus::prelude::*;
use dioxus_i18n::tid;

#[component]
pub fn Settings() -> Element {
    let mut peer_addr = use_signal(String::new);
    let mut peer_bundle_hex = use_signal(String::new);
    let mut key_status = use_signal(String::new);
    let mut group_id = use_signal(String::new);
    let mut group_input_hex = use_signal(String::new);
    let mut member_nym = use_signal(String::new);

    let copy_my_bundle = move |_| {
        if let Some(bytes) = export_my_bundle_bytes() {
            let hex = e2ee::to_hex(&bytes);
            spawn(async move {
                let js = format!("navigator.clipboard.writeText({hex:?}).catch(() => {{}});");
                let _ = document::eval(&js);
            });
            key_status.set("Skopiowano mój klucz E2EE (hex)".into());
        } else {
            key_status.set("Brak tożsamości E2EE".into());
        }
    };

    let import_key = move |_| {
        let addr = peer_addr().trim().to_string();
        let hex = peer_bundle_hex().trim().to_string();
        if addr.is_empty() || hex.is_empty() {
            key_status.set("Podaj adres Nym i klucz E2EE kontaktu".into());
            return;
        }
        match e2ee::from_hex(&hex).and_then(|bytes| {
            let bundle = decode_public_bundle(&bytes)?;
            let fp = fingerprint_bundle(&bundle);
            import_peer_bundle(addr.clone(), &bytes)?;
            Ok::<_, String>(fp)
        }) {
            Ok(fp) => key_status.set(format!(
                "Zaimportowano klucz E2EE kontaktu. Fingerprint: {fp} (porównaj na żywo!)"
            )),
            Err(e) => key_status.set(format!("Błąd importu klucza: {e}")),
        }
    };

    let mark_verified = move |_| {
        let addr = peer_addr().trim().to_string();
        if addr.is_empty() {
            key_status.set("Podaj adres Nym kontaktu".into());
            return;
        }
        VERIFIED_PEERS.write().insert(addr.clone(), true);
        key_status.set(format!("Oznaczono jako zweryfikowany: {addr}"));
    };

    rsx! {
        div {
            id: "Settings",

            GenerateQRcode { qr_data: "{NYM_ADDRESS}" }
            p { "Status: {NYM_STATUS}" }

            div { style: "margin-top:12px; display:flex; flex-direction:column; gap:8px; width:100%;",
                h3 { "E2EE" }
                button { r#type: "button", onclick: copy_my_bundle, "Kopiuj mój klucz E2EE" }
                input {
                    r#type: "text",
                    placeholder: "Adres Nym kontaktu",
                    value: "{peer_addr}",
                    oninput: move |e| peer_addr.set(e.value()),
                }
                textarea {
                    placeholder: "Klucz E2EE kontaktu (hex, bitcode)",
                    value: "{peer_bundle_hex}",
                    oninput: move |e| peer_bundle_hex.set(e.value()),
                }
                button { r#type: "button", onclick: import_key, "Importuj klucz kontaktu" }
                button { r#type: "button", onclick: mark_verified, "Oznacz kontakt jako zweryfikowany (po porównaniu fingerprintu)" }
                p { "{key_status}" }
            }

            div { style: "margin-top:12px; display:flex; flex-direction:column; gap:8px; width:100%;",
                h3 { "Grupy (MLS)" }
                button { r#type: "button", onclick: move |_| {
                    match crate::actions::mls_my_key_package_hex() {
                        Ok(hex) => { let js = format!("navigator.clipboard.writeText({hex:?}).catch(() => {{}});"); spawn(async move { let _ = document::eval(&js); }); key_status.set("Skopiowano MLS KeyPackage (hex)".into()); }
                        Err(e) => key_status.set(format!("Błąd KeyPackage: {e}")),
                    }
                }, "Kopiuj mój MLS KeyPackage" }
                input { r#type: "text", placeholder: "Group ID (hex)", value: "{group_id}", oninput: move |e| group_id.set(e.value()) }
                input { r#type: "text", placeholder: "Nym adres członka (do auto-invite)", value: "{member_nym}", oninput: move |e| member_nym.set(e.value()) }
                textarea { placeholder: "MLS KeyPackage/Welcome (hex)", value: "{group_input_hex}", oninput: move |e| group_input_hex.set(e.value()) }
                button { r#type: "button", onclick: move |_| {
                    match crate::actions::mls_create_group("souls-group") {
                        Ok(id) => { group_id.set(id.clone()); key_status.set(format!("Utworzono grupę MLS: {id}")); }
                        Err(e) => key_status.set(format!("Błąd tworzenia grupy: {e}")),
                    }
                }, "Utwórz grupę MLS" }
                button { r#type: "button", onclick: move |_| {
                    let gid = group_id().trim().to_string();
                    let recipient = member_nym().trim().to_string();
                    if recipient.is_empty() {
                        match e2ee::from_hex(group_input_hex().trim()).and_then(|bytes| crate::crypto::mls::add_member(&gid, &bytes)) {
                            Ok((commit, welcome)) => key_status.set(format!("Dodano członka. Commit {}B, Welcome {}B (podaj Nym członka dla auto-invite)", commit.len(), welcome.len())),
                            Err(e) => key_status.set(format!("Błąd add_member: {e}")),
                        }
                    } else {
                        match crate::actions::mls_add_and_invite_nym(&gid, group_input_hex().trim(), &recipient) {
                            Ok(()) => key_status.set("Dodano członka i wysłano Welcome (auto-invite)".into()),
                            Err(e) => key_status.set(format!("Błąd auto-invite: {e}")),
                        }
                    }
                }, "Dodaj członka + wyślij Welcome" }
                button { r#type: "button", onclick: move |_| {
                    match crate::actions::mls_join_group(group_input_hex().trim()) {
                        Ok(id) => { group_id.set(id.clone()); key_status.set(format!("Dołączono do grupy MLS: {id}")); }
                        Err(e) => key_status.set(format!("Błąd join_group: {e}")),
                    }
                }, "Dołącz z Welcome (hex)" }
            }

            button {
                r#type: "button",
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    view_box: "0 0 24 24",
                    path {
                        d: "M5.85,17.1q1.27-0.98 2.85-1.54T12,15t3.3,0.56t2.85,1.54q0.88-1.03 1.36-2.33T20,12q0-3.33-2.34-5.66T12,4Q8.68,4 6.34,6.34T4,12q0,1.47 0.49,2.78q0.49,1.3 1.36,2.33Zm3.66-5.11Q8.5,10.98 8.5,9.5q0-1.48 1.01-2.49T12,6t2.49,1.01T15.5,9.5t-1.01,2.49T12,13q-1.47,0-2.49-1.01ZM12,22q-2.07,0-3.9-0.79q-1.82-0.79-3.17-2.14Q3.58,17.73 2.79,15.9T2,12Q2,9.92 2.79,8.1Q3.58,6.27 4.93,4.93Q6.28,3.57 8.1,2.79Q9.93,2 12,2t3.9,0.79t3.17,2.14q1.35,1.35 2.14,3.17Q22,9.92 22,12t-0.79,3.9t-2.14,3.17q-1.35,1.35-3.17,2.14T12,22Z"
                    }
                }
                span { { tid!("account") } }
            }

            button {
                r#type: "button",
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    view_box: "0 0 24 24",
                    path {
                        d: "M12,22q-2.05,0-3.88-0.79Q6.3,20.43 4.94,19.06Q3.58,17.7 2.79,15.88T2,12Q2,9.92 2.81,8.1q0.81-1.83 2.2-3.17Q6.4,3.57 8.25,2.79T12.2,2q2,0 3.78,0.69t3.11,1.9t2.13,2.88Q22,9.13 22,11.05q0,2.88-1.75,4.41T16,17H14.15q-0.22,0-0.31,0.13T13.75,17.4q0,0.3 0.38,0.86t0.38,1.29q0,1.25-0.69,1.85T12,22ZM7.58,12.58Q8,12.15 8,11.5T7.58,10.43T6.5,10T5.43,10.43T5,11.5t0.43,1.07T6.5,13t1.08-0.43Zm3-4Q11,8.15 11,7.5T10.58,6.43T9.5,6T8.43,6.43T8,7.5T8.43,8.57T9.5,9t1.08-0.43Zm5,0Q16,8.15 16,7.5T15.58,6.43T14.5,6T13.43,6.43T13,7.5t0.43,1.07T14.5,9t1.08-0.43Zm3,4Q19,12.15 19,11.5t-0.43-1.08T17.5,10t-1.07,0.42T16,11.5t0.43,1.07T17.5,13t1.07-0.43Z"
                    }
                }
                span { { tid!("appearance") } }
            }
        }
    }
}
