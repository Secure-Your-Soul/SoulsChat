# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Messenger+privato+in+Rust%3A+trasporto+Nym+mixnet+e+crittografia+end-to-end+moderna.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

[![GitHub Stars](https://www.shieldcn.dev/github/stars/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/stargazers)
[![GitHub Forks](https://www.shieldcn.dev/github/forks/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/forks)
[![Watchers](https://www.shieldcn.dev/github/watchers/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/watchers)
[![Branches](https://www.shieldcn.dev/github/branches/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/branches)
[![Contributors](https://www.shieldcn.dev/github/contributors/Secure-Your-Soul/SoulsChat?theme=emerald&variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/graphs/contributors)
[![Last commit](https://www.shieldcn.dev/github/last-commit/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/commits/stable/)
[![Open issues](https://www.shieldcn.dev/github/open-issues/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/issues)
[![Open PRs](https://www.shieldcn.dev/github/open-prs/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/pulls)
[![Merged PRs](https://www.shieldcn.dev/github/merged-prs/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/pulls?q=is%3Apr+state%3Amerged)
[![Release](https://www.shieldcn.dev/github/release/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/releases/latest)
[![CI](https://www.shieldcn.dev/github/ci/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/actions/workflows/ci.yml?query=branch%3Astable)
[![License](https://www.shieldcn.dev/github/license/Secure-Your-Soul/SoulsChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/SoulsChat/blob/stable/LICENSE.md)

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.pl.md">Polski</a> |
  <a href="README.pt-BR.md">Português (Brasil)</a> |
  <a href="README.ru.md">Русский</a> |
  <a href="README.szl.md">Ślōnski</a> |
  <a href="README.uk.md">Українська</a> |
  <a href="README.zh-CN.md">中文（简体）</a> |
  <a href="README.zh-TW.md">中文（繁體）</a>
</p>

</div>

**Souls** è un messenger privato per comunicazioni sicure. È costruito in Rust, funziona su desktop, mobile e web (Dioxus 0.7) ed è progettato per proteggere sia il contenuto dei messaggi sia i metadati di comunicazione.

Souls usa un modello local-first: identità e dati delle conversazioni restano sul tuo dispositivo. I messaggi sono cifrati end-to-end e trasportati tramite la **mixnet Nym**, che aiuta a proteggere chi comunica con chi. Non esiste un server centrale di chat che raccoglie le conversazioni e Souls non raccoglie **alcun dato utente**.

**Stack di sicurezza:** ibrido X25519 + ML-KEM-1024 (pronto per il post-quantum), XChaCha20-Poly1305, BLAKE3, firme Ed25519, sessioni 1:1 Double Ratchet (PFS/PCS) e OpenMLS per i gruppi.

## Perché Souls?

- **Nessun server centrale di chat.** Nessun database account e nessun archivio messaggi aziendale.
- **Nessun numero di telefono, nessuna e-mail.** La tua identità è crittografica.
- **Trasporto anonimo.** La mixnet Nym nasconde chi parla con chi e riduce la fuga di metadati.
- **Crittografia end-to-end.** I messaggi vengono cifrati prima di lasciare il dispositivo.
- **Forward secrecy / post-compromise security.** Le sessioni 1:1 usano un livello Double Ratchet (PFS/PCS) sopra un accordo chiavi ibrido.
- **Ibrido post-quantum.** X25519 combinato con ML-KEM-1024.
- **Local-first.** I dati restano sul tuo dispositivo; lo stato locale è salvato in Fjall.
- **0 raccolta dati.** Nessuna telemetria, nessuna analisi, nessuna pubblicità, nessuna profilazione.
- **Costruito in Rust.** Codice nativo, verificabile, con UI moderna.

## Funzionalità

- Chat 1:1 tramite mixnet Nym
- Messaggi E2EE (ibrido X25519 + ML-KEM-1024, XChaCha20-Poly1305)
- Firme Ed25519 e verifica fingerprint delle chiavi
- Livello sessione 1:1 Double Ratchet (PFS/PCS)
- Supporto gruppi MLS (OpenMLS)
- Archiviazione locale cifrata (Fjall) per stato app/sessione
- Scambio chiavi/contatti via QR
- App multipiattaforma: desktop, mobile, web
- Architettura adapter di piattaforma (slot Nym, Matrix, Reticulum)

## Privacy e sicurezza

- **Crittografia end-to-end:** il contenuto è leggibile solo dai partecipanti.
- **Crittografia ibrida:** accordo chiavi classico + post-quantum (X25519 + ML-KEM-1024).
- **AEAD:** XChaCha20-Poly1305 per cifratura autenticata.
- **Derivazione chiavi:** BLAKE3 derive_key.
- **Identità/firme:** Ed25519.
- **Privacy del trasporto:** la mixnet Nym protegge i metadati di rete.
- **Local-first:** nessuna cronologia messaggi centrale lato server.
- **Nessuna raccolta dati:** Souls non raccoglie né vende dati utente.

## Come funziona

1. L'app crea un'identità crittografica locale.
2. I contatti scambiano chiavi (QR/bundle) e verificano i fingerprint.
3. Viene stabilita una sessione sicura (accordo chiavi ibrido + ratchet per 1:1).
4. I messaggi vengono cifrati localmente e inviati tramite mixnet Nym.
5. Il destinatario decifra localmente; lo stato resta sul dispositivo.

## Piano di sviluppo

- Flussi completi gruppi MLS e UX gruppi
- Più adapter di trasporto (Matrix, Reticulum e altri)
- Migliore verifica contatti e UX fiducia
- Backup/esportazione cifrati
- Rifinitura mobile e build di release

## Compilare dal sorgente

Requisiti: Rust stable e Dioxus CLI (`dx`).

```bash
dx serve --platform desktop
dx serve --platform web
```

## Struttura del progetto

```text
src/
├─ main.rs                 # App entrypoint
├─ backend/                # Logic / crypto / network / storage
│  ├─ actions.rs           # UI-ready actions (simple API for UI)
│  ├─ network.rs           # Message flow / wire / ack / retry
│  ├─ state.rs             # App state
│  ├─ crypto/
│  │  ├─ e2ee.rs           # Identity, encryption, signatures
│  │  ├─ ratchet.rs        # 1:1 Double Ratchet session layer
│  │  └─ mls.rs            # MLS group support
│  ├─ platforms/
│  │  ├─ mod.rs            # Shared platform interface / router
│  │  ├─ nym.rs            # Nym adapter
│  │  ├─ matrix.rs         # Matrix adapter (slot)
│  │  └─ reticulum.rs      # Reticulum adapter (slot)
│  └─ storage/
│     └─ fjall_store.rs    # Local Fjall storage
└─ frontend/               # UI
   ├─ components/          # UI components
   └─ views/               # App views

docs/ARCHITECTURE.md       # How it works (read first / AI should read this)
tests/core/                # Core tests
tests/linux|windows|android|macos|ios|web/  # Platform tests
```

## Licenza

- Principale: licenza proprietaria/commerciale (Secure Souls)
- Aggiuntiva: AGPL-3.0-or-later

Vedi [LICENSE.md](LICENSE.md) e [LICENSE-AGPL.md](LICENSE-AGPL.md).
