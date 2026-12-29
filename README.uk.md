# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=%D0%9F%D1%80%D0%B8%D0%B2%D0%B0%D1%82%D0%BD%D0%B8%D0%B9+%D0%BC%D0%B5%D1%81%D0%B5%D0%BD%D0%B4%D0%B6%D0%B5%D1%80+%D0%BD%D0%B0+Rust%3A+%D1%82%D1%80%D0%B0%D0%BD%D1%81%D0%BF%D0%BE%D1%80%D1%82+Nym+mixnet+%D1%96+%D0%BD%D0%B0%D1%81%D0%BA%D1%80%D1%96%D0%B7%D0%BD%D0%B5+%D1%88%D0%B8%D1%84%D1%80%D1%83%D0%B2%D0%B0%D0%BD%D0%BD%D1%8F+%D0%B7+%D1%81%D1%83%D1%87%D0%B0%D1%81%D0%BD%D0%BE%D1%8E+%D0%BA%D1%80%D0%B8%D0%BF%D1%82%D0%BE%D0%B3%D1%80%D0%B0%D1%84%D1%96%D1%94%D1%8E.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** — приватний месенджер для безпечного спілкування. Він написаний на Rust, працює на desktop, mobile та web (Dioxus 0.7) і спроєктований так, щоб захищати і вміст повідомлень, і метадані комунікації.

Souls використовує модель local-first: ідентичності та дані розмов залишаються на вашому пристрої. Повідомлення шифруються end-to-end і передаються через **mixnet Nym**, що допомагає приховати, хто з ким спілкується. Немає центрального сервера чату, який збирає розмови, і Souls не збирає **жодних даних користувачів**.

**Стек безпеки:** гібрид X25519 + ML-KEM-1024 (готовність до post-quantum), XChaCha20-Poly1305, BLAKE3, підписи Ed25519, сесії 1:1 Double Ratchet (PFS/PCS) та OpenMLS для груп.

## Чому Souls?

- **Немає центрального сервера чату.** Немає корпоративної бази акаунтів і сховища повідомлень.
- **Без номера телефону та e-mail.** Ваша ідентичність — криптографічна.
- **Анонімний транспорт.** Mixnet Nym приховує, хто з ким спілкується, і зменшує витік метаданих.
- **Наскрізне шифрування.** Повідомлення шифруються до відправлення з пристрою.
- **Forward secrecy / post-compromise security.** Сесії 1:1 використовують шар Double Ratchet (PFS/PCS) поверх гібридного узгодження ключів.
- **Post-quantum гібрид.** X25519 у поєднанні з ML-KEM-1024.
- **Local-first.** Дані залишаються на вашому пристрої; локальний стан зберігається у Fjall.
- **0 збору даних.** Без телеметрії, аналітики, реклами та профілювання.
- **Написаний на Rust.** Нативний, перевірюваний код із сучасним UI.

## Можливості

- Чати 1:1 через mixnet Nym
- E2EE-повідомлення (гібрид X25519 + ML-KEM-1024, XChaCha20-Poly1305)
- Підписи Ed25519 та перевірка відбитків ключів
- Сесійний шар 1:1 Double Ratchet (PFS/PCS)
- Підтримка груп MLS (OpenMLS)
- Локальне зашифроване сховище (Fjall) для стану застосунку/сесій
- Обмін ключами/контактами через QR
- Мультиплатформний застосунок: desktop, mobile, web
- Архітектура адаптерів платформ (слоти Nym, Matrix, Reticulum)

## Приватність і безпека

- **Наскрізне шифрування:** вміст доступний лише учасникам.
- **Гібридна криптографія:** класичне + post-quantum узгодження ключів (X25519 + ML-KEM-1024).
- **AEAD:** XChaCha20-Poly1305 для автентифікованого шифрування.
- **Виведення ключів:** BLAKE3 derive_key.
- **Ідентичність/підписи:** Ed25519.
- **Приватність транспорту:** mixnet Nym захищає мережеві метадані.
- **Local-first:** немає центральної серверної історії повідомлень.
- **Без збору даних:** Souls не збирає і не продає дані користувачів.

## Як це працює

1. Застосунок створює локальну криптографічну ідентичність.
2. Контакти обмінюються ключами (QR/bundle) і перевіряють відбитки.
3. Встановлюється захищена сесія (гібридне узгодження ключів + ratchet для 1:1).
4. Повідомлення шифруються локально і надсилаються через mixnet Nym.
5. Одержувач розшифровує локально; стан зберігається на пристрої.

## План розвитку

- Повні групові сценарії MLS та UX груп
- Більше транспортних адаптерів (Matrix, Reticulum та інші)
- Краща перевірка контактів та UX довіри
- Зашифровані резервні копії/експорт
- Доопрацювання mobile та релізні збірки

## Збірка з вихідного коду

Вимоги: Rust stable та Dioxus CLI (`dx`).

```bash
dx serve --platform desktop
dx serve --platform web
```

## Структура проєкту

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

## Ліцензія

- Основна: пропрієтарна/комерційна ліцензія (Secure Souls)
- Додаткова: AGPL-3.0-or-later

Див. [LICENSE.md](LICENSE.md) та [LICENSE-AGPL.md](LICENSE-AGPL.md).
