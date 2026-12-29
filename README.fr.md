# Souls

> Status: dev / WIP. This translation may lag behind the main README. See [README.md](./README.md) or [README.pl.md](./README.pl.md) for the current dev status.



<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Messagerie+priv%C3%A9e+en+Rust+%3A+chiffrement+de+bout+en+bout+MLS+sur+le+mixnet+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSouls%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Messagerie privée qui vous appartient.** Local-first : identités, contacts et historique restent sur votre appareil. Les messages transitent par le **mixnet Nym** et sont chiffrés de bout en bout avec **MLS (OpenMLS)** - aucun serveur applicatif ne peut les lire, les vendre ou les perdre.

Construit en Rust + [Dioxus 0.7](https://dioxuslabs.com) pour bureau, Android et web.

## Pourquoi Souls ?
- **Pas de compte, pas de numéro, pas d'e-mail.** Votre identité est une clé sur votre appareil.
- **Transport anonyme.** Le mixnet Nym masque qui parle à qui.
- **Chiffrement de bout en bout avec forward secrecy** (MLS).
- **Stockage local-first.** Base binaire compacte, optionnellement chiffrée par mot de passe.
- **Médias sans gonfler la base.** Images, GIF, vidéo et audio compressés dans un **worker WASM Rust**.
- **Votre langue.** 12+ langues, taille de police en px, thèmes.

## Fonctionnalités
- **Chats 1:1, groupes MLS, canaux**
- **Médias intégrés, aperçu fichiers/texte/JSON, plein écran avec zoom**
- **Répondre/citer, modifier, supprimer, statut de livraison**
- **Stories (texte ou photo/vidéo, TTL)**
- **Cartes wallet, données sensibles, identités multiples**
- **Invitations QR (`souls://chat/<nym address>`), presse-papiers, deep links**

## Captures d'écran

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="Souls lock screen" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="Souls onboarding" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="Souls contacts" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="Souls profile" />
</div>

## Lancer

Prérequis : [Rust](https://rustup.rs) (stable) + cible `wasm32-unknown-unknown`.

```sh
# desktop
dx serve --platform desktop

# web (browser)
dx serve --platform web

# Android (needs the Dioxus Android toolchain + NDK, see docs/android.md)
dx serve --platform android
```

## Paquets et versions

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS (Windows), `.apk` (Android arm64) - [`.github/workflows/release.yml`](.github/workflows/release.yml).
- **Flathub**: `flatpak/pl.secureyoursoul.Souls.yml`.

## Comment ça marche (court)

1. Chaque appareil crée une identité MLS et publie son key package.
2. Vous ajoutez un contact par adresse Nym ou QR.
3. Un handshake MLS établit un secret partagé ; chaque message est un ciphertext MLS envoyé via le mixnet Nym.
4. Tout est stocké localement ; la base peut être chiffrée au repos.

Pas d'inscription. Pas d'annuaire. Pas de serveur à compromettre.

## Architecture

| Layer | Technology |
|---|---|
| UI | Dioxus 0.7 (Rust, desktop/Android/web) |
| E2E crypto | OpenMLS (RFC 9420) |
| Transport | Nym SDK (`mixnet`) |
| Storage | local postcard DB + blob files; optional whole-DB encryption |
| Media compression | Rust `image` + `webp` + `ravif` (AVIF) in WASM worker |

## Sécurité et confidentialité

- Chiffrement de bout en bout.
- Confidentialité du transport : le mixnet masque les métadonnées.
- Pas de télémétrie, pas d'analytics, pas de trackers.

Voir [docs/threat-model.md](docs/threat-model.md) et [SECURITY.md](SECURITY.md).

## Contribuer

Contributions via issues et pull requests - voir [CONTRIBUTING.md](CONTRIBUTING.md). `stable` est protégée.

## Soutenir le projet

Souls est développé en open source. Si cela vous aide, vous pouvez sponsoriser : **[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)**.

## Licence

GNU Affero General Public License v3.0 ou ultérieure (`AGPL-3.0-or-later`) - voir [LICENSE.md](LICENSE.md).