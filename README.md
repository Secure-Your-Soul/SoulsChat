# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Private+messenger+in+Rust%3A+Nym+mixnet+transport+and+end-to-end+encryption+with+modern+crypto.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** is a private messenger for secure communication. It is built in Rust,
runs on desktop, mobile and web (Dioxus 0.7), and is designed to protect both
message content and communication metadata.

Souls uses a local-first model: identities and conversation data stay on your
device. Messages are end-to-end encrypted and transported through the **Nym
mixnet**, which helps protect who is communicating with whom. There is no
central chat server collecting conversations, and Souls collects **no user
data**.

**Security stack:** hybrid X25519 + ML-KEM-1024 (post-quantum-ready),
XChaCha20-Poly1305, BLAKE3, Ed25519 signatures, 1:1 Double Ratchet sessions
(PFS/PCS), and OpenMLS for groups.

## Why Souls?

- **No central chat server.** No account database, no message store owned by a
  company.
- **No phone number, no e-mail required.** Your identity is cryptographic.
- **Anonymous transport.** Nym mixnet hides who talks to whom and reduces
  metadata leakage.
- **End-to-end encryption.** Messages are encrypted before leaving your device.
- **Forward secrecy / post-compromise security direction.** 1:1 sessions use a
  Double Ratchet layer (PFS/PCS) on top of hybrid key agreement.
- **Post-quantum-ready hybrid.** X25519 is combined with ML-KEM-1024.
- **Local-first.** Data stays on your device; local state is stored in Fjall.
- **0 data collection.** No telemetry, no analytics, no ads, no profiling.
- **Built in Rust.** Small, auditable native codebase with a modern UI.

## Features

- 1:1 chats over Nym mixnet
- End-to-end encrypted messages (X25519 + ML-KEM-1024 hybrid, XChaCha20-Poly1305)
- Ed25519 signatures and key fingerprint verification
- 1:1 Double Ratchet session layer (PFS/PCS)
- MLS group support (OpenMLS)
- Local encrypted storage (Fjall) for app/session state
- QR/contact key exchange flow
- Multi-platform app: desktop, mobile, web
- Platform adapter architecture (Nym, Matrix, Reticulum slots)

## Privacy & Security

- **End-to-end encryption:** message content is readable only by participants.
- **Hybrid cryptography:** classical + post-quantum key agreement (X25519 + ML-KEM-1024).
- **AEAD:** XChaCha20-Poly1305 for authenticated encryption.
- **Key derivation:** BLAKE3 derive_key.
- **Identity/signatures:** Ed25519.
- **Transport privacy:** Nym mixnet protects network metadata.
- **Local-first storage:** no central server-side message history.
- **No data collection:** Souls does not collect or sell user data.

## How it works

1. The app creates a local cryptographic identity.
2. Contacts exchange keys (QR/key bundle) and verify fingerprints.
3. A secure session is established (hybrid key agreement + ratchet for 1:1).
4. Messages are encrypted locally and sent through Nym mixnet.
5. The recipient decrypts locally; state is stored on device.

## Roadmap

- Full MLS group flows and group UX
- More transport adapters (Matrix, Reticulum and others)
- Better contact verification and trust UX
- Encrypted backups/export
- Mobile polish and release builds

## Build from source

Requirements: Rust stable and Dioxus CLI (`dx`).

```bash
dx serve --platform desktop
dx serve --platform web
```

## Project structure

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

## License

- Primary: proprietary/commercial license (Secure Souls)
- Additional: AGPL-3.0-or-later

See [LICENSE.md](LICENSE.md) and [LICENSE-AGPL.md](LICENSE-AGPL.md).
