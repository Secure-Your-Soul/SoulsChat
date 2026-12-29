# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSoulsChat&size=square&mode=dark&font=geist&subtitle=Privacy-first+messenger+in+Rust+%2B+Dioxus.+Nym+transport%2C+E2EE+and+MLS+experiments+%28dev%2FWIP%29.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Private messaging, built in the open.** Souls is a privacy-first messenger in
active development: local-first, Rust-native, and designed for anonymous
transport and end-to-end encryption.

> **Status: dev / WIP.** APIs, protocol details, and UI are changing quickly.

Built in Rust + [Dioxus 0.7](https://dioxuslabs.com) for desktop, mobile and
web.

## What is in dev now

- **Dioxus 0.7** app (desktop/mobile/web targets)
- **Nym mixnet** transport integration
- **E2EE experiments**: X25519 + ML-KEM hybrid, XChaCha20-Poly1305, BLAKE3 KDF, Ed25519 signatures
- **1:1 ratchet** session layer (PFS/PCS-oriented, WIP)
- **OpenMLS** group skeleton (WIP)
- **Fjall** local encrypted state storage (WIP)
- **Platform adapter layer** for plugging multiple messengers/transports (Nym now, Matrix/Reticulum slots)

## Build from source

Requirements: Rust stable and Dioxus CLI (`dx`).

```bash
dx serve --platform desktop   # desktop app
dx serve --platform web       # web preview
```

## Project structure

```text
src/
├─ actions.rs          # UI-ready actions
├─ network.rs          # Messaging flow / wire handling
├─ state.rs            # App state
├─ crypto/             # E2EE, ratchet, MLS
├─ platforms/          # Transport adapters (Nym/Matrix/Reticulum)
├─ storage/            # Fjall storage
├─ components/         # UI components
└─ views/              # App views
```

## Security

Souls is experimental and has **not** been audited. Do not rely on it yet for
high-risk communication.

## License

- Primary: proprietary/commercial license (Secure Souls)
- Additional: AGPL-3.0-or-later

See [LICENSE.md](LICENSE.md) and [LICENSE-AGPL.md](LICENSE-AGPL.md).
