# Souls

> Status: dev / WIP. This translation may lag behind the main README. See [README.md](./README.md) or [README.pl.md](./README.pl.md) for the current dev status.



<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Messenger+privato+in+Rust%3A+crittografia+end-to-end+MLS+sulla+mixnet+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSouls%2Fstable%2Flogo.jpg&overlay=0.6)

[![GitHub Stars](https://www.shieldcn.dev/github/stars/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/stargazers)
[![GitHub Forks](https://www.shieldcn.dev/github/forks/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/forks)
[![Watchers](https://www.shieldcn.dev/github/watchers/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/watchers)
[![Branches](https://www.shieldcn.dev/github/branches/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/branches)
[![Contributors](https://www.shieldcn.dev/github/contributors/Secure-Your-Soul/Souls?theme=emerald&variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/graphs/contributors)
[![Last commit](https://www.shieldcn.dev/github/last-commit/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/commits/stable/)
[![Open issues](https://www.shieldcn.dev/github/open-issues/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/issues)
[![Open PRs](https://www.shieldcn.dev/github/open-prs/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/pulls)
[![Merged PRs](https://www.shieldcn.dev/github/merged-prs/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/pulls?q=is%3Apr+state%3Amerged)
[![Release](https://www.shieldcn.dev/github/release/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/releases/latest)
[![CI](https://www.shieldcn.dev/github/ci/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/actions/workflows/ci.yml?query=branch%3Astable)
[![License](https://www.shieldcn.dev/github/license/Secure-Your-Soul/Souls?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/Souls/blob/stable/LICENSE.md)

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

**Messaggistica privata che ti appartiene.** Local-first: identità, contatti e cronologia restano sul tuo dispositivo. I messaggi viaggiano sulla **mixnet Nym** e sono cifrati end-to-end con **MLS (OpenMLS)** - nessun server applicativo può leggerli, venderli o perderli.

Costruito in Rust + [Dioxus 0.7](https://dioxuslabs.com) per desktop, Android e web.

## Perché Souls?
- **Nessun account, nessun numero, nessuna e-mail.** La tua identità è una chiave sul tuo dispositivo.
- **Trasporto anonimo.** La mixnet Nym nasconde chi parla con chi.
- **Crittografia end-to-end con forward secrecy** (MLS).
- **Storage local-first.** Database binario compatto, opzionalmente cifrato con password.
- **Media senza gonfiare il database.** Immagini, GIF, video e audio compressi in un **worker WASM Rust**.
- **La tua lingua.** 12+ lingue UI, dimensione font in px, temi.

## Funzionalità
- **Chat 1:1, gruppi MLS, canali**
- **Media inline, anteprima file/testo/JSON, fullscreen con zoom**
- **Rispondi/cita, modifica, elimina, stato consegna**
- **Storie (testo o foto/video, TTL)**
- **Card wallet, dati sensibili, identità multiple**
- **Inviti QR (`souls://chat/<nym address>`), appunti, deep link**

## Screenshot

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="Souls lock screen" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="Souls onboarding" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="Souls contacts" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="Souls profile" />
</div>

## Esecuzione

Requisiti: [Rust](https://rustup.rs) (stable) + target `wasm32-unknown-unknown`.

```sh
# desktop
dx serve --platform desktop

# web (browser)
dx serve --platform web

# Android (needs the Dioxus Android toolchain + NDK, see docs/android.md)
dx serve --platform android
```

## Pacchetti e release

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS (Windows), `.apk` (Android arm64) - [`.github/workflows/release.yml`](.github/workflows/release.yml).
- **Flathub**: `flatpak/pl.secureyoursoul.Souls.yml`.

## Come funziona (breve)

1. Ogni dispositivo crea un'identità MLS e pubblica il suo key package.
2. Aggiungi un contatto tramite indirizzo Nym o QR.
3. Un handshake MLS stabilisce un segreto condiviso; ogni messaggio è un ciphertext MLS inviato sulla mixnet Nym.
4. Tutto è salvato localmente; il database può essere cifrato a riposo.

Nessuna registrazione. Nessuna directory utenti. Nessun server da compromettere.

## Architettura

| Layer | Technology |
|---|---|
| UI | Dioxus 0.7 (Rust, desktop/Android/web) |
| E2E crypto | OpenMLS (RFC 9420) |
| Transport | Nym SDK (`mixnet`) |
| Storage | local postcard DB + blob files; optional whole-DB encryption |
| Media compression | Rust `image` + `webp` + `ravif` (AVIF) in WASM worker |

## Sicurezza e privacy

- Crittografia end-to-end.
- Privacy del trasporto: la mixnet nasconde i metadati.
- Nessuna telemetria, nessuna analytics, nessun tracker.

Vedi [docs/threat-model.md](docs/threat-model.md) e [SECURITY.md](SECURITY.md).

## Contribuire

Contributi tramite issue e pull request - vedi [CONTRIBUTING.md](CONTRIBUTING.md). `stable` è protetta.

## Supporta il progetto

Souls è sviluppato in modo aperto. Se ti aiuta, puoi sponsorizzare: **[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)**.

## Licenza

GNU Affero General Public License v3.0 o successiva (`AGPL-3.0-or-later`) - vedi [LICENSE.md](LICENSE.md).