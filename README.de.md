# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Privater+Messenger+in+Rust%3A+Nym-Mixnet-Transport+und+Ende-zu-Ende-Verschl%C3%BCsselung+mit+moderner+Kryptografie.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** ist ein privater Messenger für sichere Kommunikation. Er ist in Rust
gebaut, läuft auf Desktop, Mobile und Web (Dioxus 0.7) und schützt sowohl
Nachrichteninhalte als auch Kommunikationsmetadaten.

Souls arbeitet local-first: Identitäten und Gesprächsdaten bleiben auf deinem
Gerät. Nachrichten sind Ende-zu-Ende verschlüsselt und werden über das
**Nym-Mixnet** transportiert, das hilft zu verbergen, wer mit wem kommuniziert.
Es gibt keinen zentralen Chat-Server, der Gespräche sammelt, und Souls sammelt
**keine Nutzerdaten**.

**Sicherheitsstack:** Hybrid X25519 + ML-KEM-1024 (post-quantum-ready),
XChaCha20-Poly1305, BLAKE3, Ed25519-Signaturen, 1:1 Double-Ratchet-Sitzungen
(PFS/PCS) und OpenMLS für Gruppen.

## Warum Souls?

- **Kein zentraler Chat-Server.** Keine Firmen-Kontodatenbank, kein Firmen-Nachrichtenspeicher.
- **Keine Telefonnummer, keine E-Mail.** Deine Identität ist kryptografisch.
- **Anonymer Transport.** Das Nym-Mixnet verbirgt, wer mit wem spricht.
- **Ende-zu-Ende-Verschlüsselung.** Nachrichten werden verschlüsselt, bevor sie dein Gerät verlassen.
- **Forward Secrecy / Post-Compromise Security.** 1:1-Sitzungen nutzen Double Ratchet (PFS/PCS).
- **Post-Quantum-Hybrid.** X25519 kombiniert mit ML-KEM-1024.
- **Local-first.** Daten bleiben auf deinem Gerät; lokaler Zustand wird in Fjall gespeichert.
- **0 Datensammlung.** Keine Telemetrie, keine Analytics, keine Werbung, kein Profiling.
- **In Rust gebaut.** Nativer, auditierbarer Code mit moderner UI.

## Funktionen

- 1:1-Chats über Nym-Mixnet
- E2EE-Nachrichten (X25519 + ML-KEM-1024 Hybrid, XChaCha20-Poly1305)
- Ed25519-Signaturen und Fingerprint-Verifizierung
- 1:1 Double-Ratchet-Sitzungsschicht (PFS/PCS)
- MLS-Gruppenunterstützung (OpenMLS)
- Lokale verschlüsselte Speicherung (Fjall)
- QR-/Kontakt-Schlüsselaustausch
- Multiplattform: Desktop, Mobile, Web
- Plattform-Adapter-Architektur (Nym, Matrix, Reticulum)

## Datenschutz & Sicherheit

- **Ende-zu-Ende-Verschlüsselung:** Inhalte sind nur für Teilnehmer lesbar.
- **Hybride Kryptografie:** klassisch + post-quantum (X25519 + ML-KEM-1024).
- **AEAD:** XChaCha20-Poly1305.
- **Key Derivation:** BLAKE3 derive_key.
- **Identität/Signaturen:** Ed25519.
- **Transport-Privatsphäre:** Nym-Mixnet schützt Netzwerk-Metadaten.
- **Local-first:** keine zentrale serverseitige Nachrichtenhistorie.
- **Keine Datensammlung:** Souls sammelt oder verkauft keine Nutzerdaten.

## So funktioniert es

1. Die App erstellt eine lokale kryptografische Identität.
2. Kontakte tauschen Schlüssel aus (QR/Bundle) und verifizieren Fingerprints.
3. Eine sichere Sitzung wird aufgebaut (Hybrid-Key-Agreement + Ratchet für 1:1).
4. Nachrichten werden lokal verschlüsselt und über das Nym-Mixnet gesendet.
5. Der Empfänger entschlüsselt lokal; der Zustand bleibt auf dem Gerät.

## Entwicklungsplan

- Vollständige MLS-Gruppen-Flows und Gruppen-UX
- Weitere Transport-Adapter (Matrix, Reticulum und andere)
- Bessere Kontaktverifizierung und Trust-UX
- Verschlüsselte Backups/Export
- Mobile-Polish und Release-Builds

## Build aus Quellcode

Voraussetzungen: Rust stable und Dioxus CLI (`dx`).

```bash
dx serve --platform desktop
dx serve --platform web
```

## Projektstruktur

```text
src/
├─ main.rs                 # Einstiegspunkt der App
├─ backend/                # Logik / Krypto / Netzwerk / Storage
│  ├─ actions.rs           # UI-Aktionen (einfache API für UI)
│  ├─ network.rs           # Nachrichtenfluss / Wire / Ack / Retry
│  ├─ state.rs             # App-Zustand
│  ├─ crypto/
│  │  ├─ e2ee.rs           # Identität, Verschlüsselung, Signaturen
│  │  ├─ ratchet.rs        # 1:1 Double-Ratchet-Sitzungsschicht
│  │  └─ mls.rs            # MLS-Gruppenunterstützung
│  ├─ platforms/
│  │  ├─ mod.rs            # Gemeinsame Plattform-Schnittstelle / Router
│  │  ├─ nym.rs            # Nym-Adapter
│  │  ├─ matrix.rs         # Matrix-Adapter (Slot)
│  │  └─ reticulum.rs      # Reticulum-Adapter (Slot)
│  └─ storage/
│     └─ fjall_store.rs    # Lokaler Fjall-Speicher
└─ frontend/               # UI
   ├─ components/          # UI-Komponenten
   └─ views/               # App-Ansichten

docs/ARCHITECTURE.md       # Wie es funktioniert (zuerst lesen / auch für AI)
tests/core/                # Gemeinsame Tests
tests/linux|windows|android|macos|ios|web/  # Plattform-Tests
```

## Lizenz

- Primär: proprietäre/kommerzielle Lizenz (Secure Souls)
- Zusätzlich: AGPL-3.0-or-later

Siehe [LICENSE.md](LICENSE.md) und [LICENSE-AGPL.md](LICENSE-AGPL.md).
