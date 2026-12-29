# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Messagerie+priv%C3%A9e+en+Rust+%3A+transport+Nym+mixnet+et+chiffrement+de+bout+en+bout+avec+une+cryptographie+moderne.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** est une messagerie privée pour des communications sécurisées. Elle est développée en Rust, fonctionne sur ordinateur, mobile et web (Dioxus 0.7) et est conçue pour protéger à la fois le contenu des messages et les métadonnées de communication.

Souls adopte un modèle local-first : les identités et les données de conversation restent sur votre appareil. Les messages sont chiffrés de bout en bout et transitent par le **mixnet Nym**, ce qui aide à protéger qui communique avec qui. Il n'y a pas de serveur central de messagerie collectant les conversations, et Souls ne collecte **aucune donnée utilisateur**.

**Pile de sécurité :** hybride X25519 + ML-KEM-1024 (prêt pour le post-quantique), XChaCha20-Poly1305, BLAKE3, signatures Ed25519, sessions 1:1 Double Ratchet (PFS/PCS) et OpenMLS pour les groupes.

## Pourquoi Souls ?

- **Pas de serveur central de chat.** Pas de base de comptes ni de stockage de messages détenu par une entreprise.
- **Pas de numéro de téléphone ni d'e-mail.** Votre identité est cryptographique.
- **Transport anonyme.** Le mixnet Nym masque qui parle à qui et réduit les fuites de métadonnées.
- **Chiffrement de bout en bout.** Les messages sont chiffrés avant de quitter votre appareil.
- **Confidentialité persistante / sécurité post-compromission.** Les sessions 1:1 utilisent une couche Double Ratchet (PFS/PCS) au-dessus d'un accord de clés hybride.
- **Hybride post-quantique.** X25519 combiné avec ML-KEM-1024.
- **Local-first.** Les données restent sur votre appareil ; l'état local est stocké dans Fjall.
- **0 collecte de données.** Pas de télémétrie, pas d'analytique, pas de publicité, pas de profilage.
- **Construit en Rust.** Code natif, auditable, avec une interface moderne.

## Fonctionnalités

- Chats 1:1 via le mixnet Nym
- Messages E2EE (hybride X25519 + ML-KEM-1024, XChaCha20-Poly1305)
- Signatures Ed25519 et vérification d'empreintes de clés
- Couche de session 1:1 Double Ratchet (PFS/PCS)
- Support des groupes MLS (OpenMLS)
- Stockage local chiffré (Fjall) pour l'état de l'app/session
- Échange de clés/contacts par QR
- Application multiplateforme : desktop, mobile, web
- Architecture d'adaptateurs de plateforme (slots Nym, Matrix, Reticulum)

## Confidentialité et sécurité

- **Chiffrement de bout en bout :** le contenu n'est lisible que par les participants.
- **Cryptographie hybride :** accord de clés classique + post-quantique (X25519 + ML-KEM-1024).
- **AEAD :** XChaCha20-Poly1305 pour le chiffrement authentifié.
- **Dérivation de clés :** BLAKE3 derive_key.
- **Identité/signatures :** Ed25519.
- **Confidentialité du transport :** le mixnet Nym protège les métadonnées réseau.
- **Local-first :** pas d'historique central des messages côté serveur.
- **Aucune collecte de données :** Souls ne collecte ni ne vend les données utilisateur.

## Comment ça marche

1. L'application crée une identité cryptographique locale.
2. Les contacts échangent des clés (QR/bundle) et vérifient les empreintes.
3. Une session sécurisée est établie (accord de clés hybride + ratchet pour le 1:1).
4. Les messages sont chiffrés localement et envoyés via le mixnet Nym.
5. Le destinataire déchiffre localement ; l'état reste sur l'appareil.

## Feuille de route

- Flux de groupes MLS complets et UX de groupe
- Plus d'adaptateurs de transport (Matrix, Reticulum et autres)
- Meilleure vérification des contacts et UX de confiance
- Sauvegardes/export chiffrés
- Finitions mobile et builds de release

## Compiler depuis les sources

Prérequis : Rust stable et Dioxus CLI (`dx`).

```bash
dx serve --platform desktop
dx serve --platform web
```

## Structure du projet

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

## Licence

- Principale : licence propriétaire/commerciale (Secure Souls)
- Additionnelle : AGPL-3.0-or-later

Voir [LICENSE.md](LICENSE.md) et [LICENSE-AGPL.md](LICENSE-AGPL.md).
