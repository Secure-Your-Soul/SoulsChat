# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSoulsChat&size=square&mode=dark&font=geist&subtitle=Komunikator+privacy-first+w+Rust+%2B+Dioxus.+Transport+Nym%2C+eksperymenty+E2EE+i+MLS+%28dev%2FWIP%29.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Prywatny komunikator tworzony otwarcie.** Souls to komunikator privacy-first
w aktywnym rozwoju: local-first, natywnie w Rust i zaprojektowany pod anonimowy
transport oraz szyfrowanie end-to-end.

> **Status: dev / WIP.** API, protokół i UI szybko się zmieniają.

Zbudowany w Rust + [Dioxus 0.7](https://dioxuslabs.com) na desktop, mobile i web.

## Co jest teraz w dev

- Aplikacja **Dioxus 0.7** (desktop/mobile/web)
- Integracja transportu **Nym mixnet**
- Eksperymenty **E2EE**: hybryda X25519 + ML-KEM, XChaCha20-Poly1305, BLAKE3 KDF, podpisy Ed25519
- Warstwa sesji 1:1 **Double Ratchet** (kierunek PFS/PCS, WIP)
- Szkielet grup **OpenMLS** (WIP)
- Lokalny zapis stanu w **Fjall** (szyfrowane dane, WIP)
- Warstwa adapterów platform do podpinania komunikatorów/transportów (Nym teraz, sloty Matrix/Reticulum)

## Build ze źródeł

Wymagania: Rust stable i Dioxus CLI (`dx`).

```bash
dx serve --platform desktop   # aplikacja desktop
dx serve --platform web       # podgląd web
```

## Struktura projektu

```text
src/
├─ actions.rs          # Gotowce pod UI
├─ network.rs          # Przepływ wiadomości / wire
├─ state.rs            # Stan aplikacji
├─ crypto/             # E2EE, ratchet, MLS
├─ platforms/          # Adaptery transportu (Nym/Matrix/Reticulum)
├─ storage/            # Zapis fjall
├─ components/         # Komponenty UI
└─ views/              # Widoki aplikacji
```

## Bezpieczeństwo

Souls jest eksperymentalny i **nie przeszedł audytu**. Nie używaj go jeszcze do
komunikacji wysokiego ryzyka.

## Licencja

- Główna: licencja własna/proprietary komercyjna (Secure Souls)
- Dodatkowa: AGPL-3.0-or-later

Zobacz [LICENSE.md](LICENSE.md) i [LICENSE-AGPL.md](LICENSE-AGPL.md).
