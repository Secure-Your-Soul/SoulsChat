# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Prywatny+k%C5%8Dmunikator+we+Rust%3A+transport+Nym+mixnet+i+szyfrowanie+end-to-end+ze+nowoczesn%C5%8Dm+kryptografij%C5%8Dm.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** to prywatny kōmunikator do bezpiecznyj kōmunikacyje. Je zbudowany we
Rust, funguje na desktopie, mobile i web (Dioxus 0.7) i je zrobiony tak, żeby
chrōnić treść wiadōmości i metadane kōmunikacyje.

Souls funguje w modelu local-first: tożsamości i dane rozmōw ôstajōm na
Twojim urządzeniu. Wiadōmości sōm szyfrowane end-to-end i przesyłane bez
**Nym mixnet**, co pōmogo chrōnić informacyjŏ, fto z kim sie kōmunikuje. Niy ma
centralnego serwera czatu, co zbiyro rozmowy, a Souls niy zbiyro **żodnych
danych używŏczōw**.

**Stos bezpieczeństwa:** hybryda X25519 + ML-KEM-1024 (gotowość post-quantum),
XChaCha20-Poly1305, BLAKE3, podpisy Ed25519, sesyje 1:1 Double Ratchet
(PFS/PCS) i OpenMLS dlo grup.

## Po co Souls?

- **Niy ma centralnego serwera czatu.** Żodnyj firmowyj bazy kōnt i żodnego
  firmowego magazynu wiadōmości.
- **Bez numeru telefōnu i bez e-maila.** Twoja tożsamość je kryptograficznŏ.
- **Anōnimowy transport.** Nym mixnet skrywo, fto z kim godo.
- **Szyfrowanie end-to-end.** Wiadōmości sōm szyfrowane, zanim ôpuszczōm urządzenie.
- **Forward secrecy / post-compromise security.** Sesyje 1:1 używajōm Double Ratchet (PFS/PCS).
- **Hybryda post-quantum ready.** X25519 je skuplowany z ML-KEM-1024.
- **Local-first.** Dane ôstajōm na Twojim urządzeniu; lokalny stan je w Fjall.
- **0 zbiyraniŏ danych.** Bez telemetrije, bez analityki, bez reklam, bez profilowaniŏ.
- **Zbudowany we Rust.** Natywny, audytowalny kod ze nowoczesnym UI.

## Funkcyje

- Czaty 1:1 bez Nym mixnet
- Wiadōmości E2EE (hybryda X25519 + ML-KEM-1024, XChaCha20-Poly1305)
- Podpisy Ed25519 i weryfikacyjŏ fingerprintōw kluczy
- Warstwa sesyji 1:1 Double Ratchet (PFS/PCS)
- Ôbsuga grup MLS (OpenMLS)
- Lokalny zaszyfrowany zapis stanu aplikacyje/sesyji (Fjall)
- Wymiynianie kluczy/kōntaktōw bez QR
- Aplikacyjŏ wieloplatformowŏ: desktop, mobile, web
- Architektura adapterōw platform (sloty Nym, Matrix, Reticulum)

## Prywatność i bezpieczeństwo

- **Szyfrowanie end-to-end:** treść wiadōmości je czytelnŏ ino dlo uczestnikōw.
- **Kryptografijŏ hybrydowŏ:** klasyczne + post-quantum uzgadnianie kluczy (X25519 + ML-KEM-1024).
- **AEAD:** XChaCha20-Poly1305.
- **Wyprowadzanie kluczy:** BLAKE3 derive_key.
- **Tożsamość/podpisy:** Ed25519.
- **Prywatność transportu:** Nym mixnet chrōni metadane neca.
- **Local-first:** żodnyj centralnyj historyje wiadōmości po strōnie serwera.
- **Bez zbiyraniŏ danych:** Souls niy zbiyro i niy przedowo danych używŏczōw.

## Jak to funguje

1. Aplikacyjŏ tworzōm lokalnõ tożsamość kryptograficznõ.
2. Kōntakty wymiyniajōm klucze (QR/bundle) i weryfikujōm fingerprinty.
3. Tworzōm sie bezpiecznŏ sesyjŏ (hybrydowe uzgodnianie kluczy + ratchet dlo 1:1).
4. Wiadōmości sōm szyfrowane lokalnie i wysyłane bez Nym mixnet.
5. Ôdbiyrŏcz ôdszyfrowuje lokalnie; stan ôstoje na urządzeniu.

## Plan rozwoju

- Połne flow grup MLS i UX grup
- Wiyncyj adapterōw transportu (Matrix, Reticulum i inksze)
- Lepszŏ weryfikacyjŏ kōntaktōw i UX zaufaniŏ
- Zaszyfrowane backupy/eksport
- Dopracowanie mobile i buildy release

## Zbuduj ze źrōdłōw

Wymŏganiŏ: Rust stable i Dioxus CLI (`dx`).

```bash
dx serve --platform desktop
dx serve --platform web
```

## Struktura projektu

```text
src/
├─ main.rs                 # Punkt sztartowy aplikacyje
├─ backend/                # Logika / crypto / nec / storage
│  ├─ actions.rs           # Gotowce pod UI (proste API dlo UI)
│  ├─ network.rs           # Przepływ wiadōmości / wire / ack / retry
│  ├─ state.rs             # Stan aplikacyje
│  ├─ crypto/
│  │  ├─ e2ee.rs           # Tożsamość, szyfrowanie, podpisy
│  │  ├─ ratchet.rs        # Warstwa sesyji 1:1 Double Ratchet
│  │  └─ mls.rs            # Ôbsuga grup MLS
│  ├─ platforms/
│  │  ├─ mod.rs            # Spōlny interfejs platform / router
│  │  ├─ nym.rs            # Adapter Nym
│  │  ├─ matrix.rs         # Adapter Matrix (slot)
│  │  └─ reticulum.rs      # Adapter Reticulum (slot)
│  └─ storage/
│     └─ fjall_store.rs    # Lokalny zapis Fjall
└─ frontend/               # UI
   ├─ components/          # Kōmpōnenty UI
   └─ views/               # Widoki aplikacyje

docs/ARCHITECTURE.md       # Jak to funguje (czytej piyrsze / AI tyż)
tests/core/                # Spōlne testy
tests/linux|windows|android|macos|ios|web/  # Testy pod platformy
```

## Licyncyjŏ

- Głōwnŏ: włŏsnŏ licyncyjŏ proprietary/kōmercyjnŏ (Secure Souls)
- Dodatkowŏ: AGPL-3.0-or-later

Ôbŏcz [LICENSE.md](LICENSE.md) i [LICENSE-AGPL.md](LICENSE-AGPL.md).
