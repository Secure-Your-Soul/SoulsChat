# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Prywatny+komunikator+w+Rust%3A+transport+Nym+mixnet+i+szyfrowanie+end-to-end+nowoczesn%C4%85+kryptografi%C4%85.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** to prywatny komunikator do bezpiecznej komunikacji. Jest zbudowany w
Rust, działa na desktopie, mobile i web (Dioxus 0.7) i został zaprojektowany
tak, aby chronić zarówno treść wiadomości, jak i metadane komunikacji.

Souls działa w modelu local-first: tożsamości i dane rozmów pozostają na
Twoim urządzeniu. Wiadomości są szyfrowane end-to-end i przesyłane przez
**Nym mixnet**, co pomaga chronić informację, kto z kim się komunikuje. Nie ma
centralnego serwera czatu zbierającego rozmowy, a Souls nie zbiera **żadnych
danych użytkowników**.

**Stos bezpieczeństwa:** hybryda X25519 + ML-KEM-1024 (gotowość post-quantum),
XChaCha20-Poly1305, BLAKE3, podpisy Ed25519, sesje 1:1 Double Ratchet
(PFS/PCS) oraz OpenMLS dla grup.

## Dlaczego Souls?

- **Brak centralnego serwera czatu.** Brak firmowej bazy kont i brak firmowego
  magazynu wiadomości.
- **Bez numeru telefonu i bez e-maila.** Twoja tożsamość jest kryptograficzna.
- **Anonimowy transport.** Nym mixnet ukrywa, kto z kim rozmawia i ogranicza
  wyciek metadanych.
- **Szyfrowanie end-to-end.** Wiadomości są szyfrowane zanim opuszczą urządzenie.
- **Forward secrecy / post-compromise security.** Sesje 1:1 używają warstwy
  Double Ratchet (PFS/PCS) na bazie hybrydowego uzgodnienia kluczy.
- **Hybryda post-quantum ready.** X25519 jest łączony z ML-KEM-1024.
- **Local-first.** Dane zostają na Twoim urządzeniu; stan lokalny jest
  przechowywany w Fjall.
- **0 zbierania danych.** Bez telemetrii, bez analityki, bez reklam, bez
  profilowania.
- **Zbudowany w Rust.** Natywny, audytowalny kod z nowoczesnym UI.

## Funkcje

- Czaty 1:1 przez Nym mixnet
- Wiadomości E2EE (hybryda X25519 + ML-KEM-1024, XChaCha20-Poly1305)
- Podpisy Ed25519 i weryfikacja fingerprintów kluczy
- Warstwa sesji 1:1 Double Ratchet (PFS/PCS)
- Obsługa grup MLS (OpenMLS)
- Lokalny szyfrowany zapis stanu aplikacji/sesji (Fjall)
- Wymiana kluczy/kontaktów przez QR
- Aplikacja wieloplatformowa: desktop, mobile, web
- Architektura adapterów platform (sloty Nym, Matrix, Reticulum)

## Prywatność i bezpieczeństwo

- **Szyfrowanie end-to-end:** treść wiadomości jest czytelna tylko dla
  uczestników rozmowy.
- **Kryptografia hybrydowa:** klasyczne + post-quantum uzgadnianie kluczy
  (X25519 + ML-KEM-1024).
- **AEAD:** XChaCha20-Poly1305 do szyfrowania uwierzytelnionego.
- **Wyprowadzanie kluczy:** BLAKE3 derive_key.
- **Tożsamość/podpisy:** Ed25519.
- **Prywatność transportu:** Nym mixnet chroni metadane sieciowe.
- **Local-first:** brak centralnej historii wiadomości po stronie serwera.
- **Brak zbierania danych:** Souls nie zbiera i nie sprzedaje danych
  użytkowników.

## Jak to działa

1. Aplikacja tworzy lokalną tożsamość kryptograficzną.
2. Kontakty wymieniają klucze (QR/bundle) i weryfikują fingerprinty.
3. Ustanawiana jest bezpieczna sesja (hybrydowe uzgodnienie kluczy + ratchet dla 1:1).
4. Wiadomości są szyfrowane lokalnie i wysyłane przez Nym mixnet.
5. Odbiorca odszyfrowuje lokalnie; stan jest przechowywany na urządzeniu.

## Plan rozwoju

- Pełne flow grup MLS i UX grup
- Więcej adapterów transportu (Matrix, Reticulum i inne)
- Lepsza weryfikacja kontaktów i UX zaufania
- Szyfrowane backupy/eksport
- Dopracowanie mobile i buildy release

## Build ze źródeł

Wymagania: Rust stable i Dioxus CLI (`dx`).

```bash
dx serve --platform desktop
dx serve --platform web
```

## Struktura projektu

```text
src/
├─ main.rs                 # Punkt startowy aplikacji
├─ backend/                # Logika / crypto / sieć / storage
│  ├─ actions.rs           # Gotowce pod UI (proste API dla UI)
│  ├─ network.rs           # Przepływ wiadomości / wire / ack / retry
│  ├─ state.rs             # Stan aplikacji
│  ├─ crypto/
│  │  ├─ e2ee.rs           # Tożsamość, szyfrowanie, podpisy
│  │  ├─ ratchet.rs        # Warstwa sesji 1:1 Double Ratchet
│  │  └─ mls.rs            # Obsługa grup MLS
│  ├─ platforms/
│  │  ├─ mod.rs            # Wspólny interfejs platform / router
│  │  ├─ nym.rs            # Adapter Nym
│  │  ├─ matrix.rs         # Adapter Matrix (slot)
│  │  └─ reticulum.rs      # Adapter Reticulum (slot)
│  └─ storage/
│     └─ fjall_store.rs    # Lokalny zapis Fjall
└─ frontend/               # UI
   ├─ components/          # Komponenty UI
   └─ views/               # Widoki aplikacji

docs/ARCHITECTURE.md       # Jak to działa (czytaj najpierw / AI też)
tests/core/                # Testy wspólne
tests/linux|windows|android|macos|ios|web/  # Testy per platforma
```

## Licencja

- Główna: licencja własna/proprietary komercyjna (Secure Souls)
- Dodatkowa: AGPL-3.0-or-later

Zobacz [LICENSE.md](LICENSE.md) i [LICENSE-AGPL.md](LICENSE-AGPL.md).
