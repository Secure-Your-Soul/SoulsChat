# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=%D0%9F%D1%80%D0%B8%D0%B2%D0%B0%D1%82%D0%BD%D1%8B%D0%B9+%D0%BC%D0%B5%D1%81%D1%81%D0%B5%D0%BD%D0%B4%D0%B6%D0%B5%D1%80+%D0%BD%D0%B0+Rust%3A+%D1%82%D1%80%D0%B0%D0%BD%D1%81%D0%BF%D0%BE%D1%80%D1%82+Nym+mixnet+%D0%B8+%D1%81%D0%BA%D0%B2%D0%BE%D0%B7%D0%BD%D0%BE%D0%B5+%D1%88%D0%B8%D1%84%D1%80%D0%BE%D0%B2%D0%B0%D0%BD%D0%B8%D0%B5+%D1%81+%D1%81%D0%BE%D0%B2%D1%80%D0%B5%D0%BC%D0%B5%D0%BD%D0%BD%D0%BE%D0%B9+%D0%BA%D1%80%D0%B8%D0%BF%D1%82%D0%BE%D0%B3%D1%80%D0%B0%D1%84%D0%B8%D0%B5%D0%B9.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** — приватный мессенджер для безопасного общения. Он написан на Rust, работает на desktop, mobile и web (Dioxus 0.7) и спроектирован так, чтобы защищать и содержимое сообщений, и метаданные коммуникации.

Souls использует модель local-first: идентичности и данные переписок остаются на вашем устройстве. Сообщения шифруются end-to-end и передаются через **mixnet Nym**, что помогает скрыть, кто с кем общается. Нет центрального сервера чата, который собирает переписки, и Souls не собирает **никаких данных пользователей**.

**Стек безопасности:** гибрид X25519 + ML-KEM-1024 (готовность к post-quantum), XChaCha20-Poly1305, BLAKE3, подписи Ed25519, сессии 1:1 Double Ratchet (PFS/PCS) и OpenMLS для групп.

## Почему Souls?

- **Нет центрального сервера чата.** Нет корпоративной базы аккаунтов и хранилища сообщений.
- **Без номера телефона и e-mail.** Ваша личность — криптографическая.
- **Анонимный транспорт.** Mixnet Nym скрывает, кто с кем общается, и снижает утечку метаданных.
- **Сквозное шифрование.** Сообщения шифруются до отправки с устройства.
- **Forward secrecy / post-compromise security.** Сессии 1:1 используют слой Double Ratchet (PFS/PCS) поверх гибридного согласования ключей.
- **Post-quantum гибрид.** X25519 в сочетании с ML-KEM-1024.
- **Local-first.** Данные остаются на вашем устройстве; локальное состояние хранится в Fjall.
- **0 сбора данных.** Без телеметрии, аналитики, рекламы и профилирования.
- **Написан на Rust.** Нативный, проверяемый код с современным UI.

## Возможности

- Чаты 1:1 через mixnet Nym
- E2EE-сообщения (гибрид X25519 + ML-KEM-1024, XChaCha20-Poly1305)
- Подписи Ed25519 и проверка отпечатков ключей
- Сессионный слой 1:1 Double Ratchet (PFS/PCS)
- Поддержка групп MLS (OpenMLS)
- Локальное зашифрованное хранилище (Fjall) для состояния приложения/сессий
- Обмен ключами/контактами через QR
- Мультиплатформенное приложение: desktop, mobile, web
- Архитектура адаптеров платформ (слоты Nym, Matrix, Reticulum)

## Приватность и безопасность

- **Сквозное шифрование:** содержимое доступно только участникам.
- **Гибридная криптография:** классическое + post-quantum согласование ключей (X25519 + ML-KEM-1024).
- **AEAD:** XChaCha20-Poly1305 для аутентифицированного шифрования.
- **Выведение ключей:** BLAKE3 derive_key.
- **Идентичность/подписи:** Ed25519.
- **Приватность транспорта:** mixnet Nym защищает сетевые метаданные.
- **Local-first:** нет центральной серверной истории сообщений.
- **Без сбора данных:** Souls не собирает и не продаёт данные пользователей.

## Как это работает

1. Приложение создаёт локальную криптографическую идентичность.
2. Контакты обмениваются ключами (QR/bundle) и проверяют отпечатки.
3. Устанавливается защищённая сессия (гибридное согласование ключей + ratchet для 1:1).
4. Сообщения шифруются локально и отправляются через mixnet Nym.
5. Получатель расшифровывает локально; состояние хранится на устройстве.

## Планы развития

- Полные групповые сценарии MLS и UX групп
- Больше транспортных адаптеров (Matrix, Reticulum и другие)
- Улучшенная проверка контактов и UX доверия
- Зашифрованные резервные копии/экспорт
- Доработка mobile и релизные сборки

## Сборка из исходников

Требования: Rust stable и Dioxus CLI (`dx`).

```bash
dx serve --platform desktop
dx serve --platform web
```

## Структура проекта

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

## Лицензия

- Основная: проприетарная/коммерческая лицензия (Secure Souls)
- Дополнительная: AGPL-3.0-or-later

См. [LICENSE.md](LICENSE.md) и [LICENSE-AGPL.md](LICENSE-AGPL.md).
