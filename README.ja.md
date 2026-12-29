# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Rust%E8%A3%BD%E3%81%AE%E3%83%97%E3%83%A9%E3%82%A4%E3%83%99%E3%83%BC%E3%83%88%E3%83%A1%E3%83%83%E3%82%BB%E3%83%B3%E3%82%B8%E3%83%A3%E3%83%BC%EF%BC%9ANym+mixnet%E8%BB%A2%E9%80%81%E3%81%A8%E7%8F%BE%E4%BB%A3%E7%9A%84%E3%81%AA%E7%AB%AF%E6%9C%AB%E9%96%93%E6%9A%97%E5%8F%B7%E5%8C%96%E3%80%82&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** は、安全なコミュニケーションのためのプライベートメッセンジャーです。Rust で構築され、デスクトップ・モバイル・Web（Dioxus 0.7）で動作し、メッセージ内容と通信メタデータの両方を保護するよう設計されています。

Souls は local-first モデルを採用しています。ID と会話データはあなたの端末に残ります。メッセージはエンドツーエンドで暗号化され、**Nym mixnet** を通じて送信されるため、「誰が誰と通信しているか」を保護しやすくなります。会話を収集する中央チャットサーバーはなく、Souls は**ユーザーデータを一切収集しません**。

**セキュリティスタック：** ハイブリッド X25519 + ML-KEM-1024（ポスト量子対応）、XChaCha20-Poly1305、BLAKE3、Ed25519 署名、1:1 Double Ratchet セッション（PFS/PCS）、グループ向け OpenMLS。

## なぜ Souls？

- **中央チャットサーバーなし。** 企業が所有するアカウントDBやメッセージ保存はありません。
- **電話番号もメールも不要。** あなたのIDは暗号学的に管理されます。
- **匿名トランスポート。** Nym mixnet が「誰が誰と話しているか」を隠し、メタデータ漏えいを抑えます。
- **エンドツーエンド暗号化。** メッセージは端末を離れる前に暗号化されます。
- **前方秘匿性 / 侵害後安全性。** 1:1 セッションはハイブリッド鍵合意の上に Double Ratchet（PFS/PCS）を採用。
- **ポスト量子ハイブリッド。** X25519 と ML-KEM-1024 を組み合わせ。
- **Local-first。** データは端末に保存され、ローカル状態は Fjall に保持されます。
- **データ収集ゼロ。** テレメトリ、分析、広告、プロファイリングなし。
- **Rust 製。** 監査しやすいネイティブコードとモダンな UI。

## 機能

- Nym mixnet 経由の 1:1 チャット
- E2EE メッセージ（X25519 + ML-KEM-1024 ハイブリッド、XChaCha20-Poly1305）
- Ed25519 署名と鍵フィンガープリント検証
- 1:1 Double Ratchet セッション層（PFS/PCS）
- MLS グループ対応（OpenMLS）
- アプリ/セッション状態のローカル暗号化保存（Fjall）
- QR による鍵/連絡先交換
- マルチプラットフォーム：デスクトップ、モバイル、Web
- プラットフォームアダプター構成（Nym、Matrix、Reticulum スロット）

## プライバシーとセキュリティ

- **エンドツーエンド暗号化：** 内容は参加者のみが読めます。
- **ハイブリッド暗号：** 古典 + ポスト量子の鍵合意（X25519 + ML-KEM-1024）。
- **AEAD：** 認証付き暗号 XChaCha20-Poly1305。
- **鍵導出：** BLAKE3 derive_key。
- **ID/署名：** Ed25519。
- **トランスポートのプライバシー：** Nym mixnet がネットワークメタデータを保護。
- **Local-first：** 中央サーバー側のメッセージ履歴なし。
- **データ収集なし：** Souls はユーザーデータを収集・販売しません。

## 仕組み

1. アプリがローカルで暗号学的 ID を作成します。
2. 連絡先同士が鍵（QR/バンドル）を交換し、フィンガープリントを確認します。
3. 安全なセッションを確立します（ハイブリッド鍵合意 + 1:1 ratchet）。
4. メッセージはローカルで暗号化され、Nym mixnet 経由で送信されます。
5. 受信者がローカルで復号し、状態は端末に保存されます。

## ロードマップ

- MLS グループの完全なフローとグループ UX
- 追加のトランスポートアダプター（Matrix、Reticulum など）
- 連絡先検証と信頼 UX の改善
- 暗号化バックアップ/エクスポート
- モバイル改善とリリースビルド

## ソースからビルド

必要環境：Rust stable と Dioxus CLI (`dx`)。

```bash
dx serve --platform desktop
dx serve --platform web
```

## プロジェクト構成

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

## ライセンス

- 主ライセンス：プロプライエタリ/商用ライセンス（Secure Souls）
- 追加：AGPL-3.0-or-later

[LICENSE.md](LICENSE.md) および [LICENSE-AGPL.md](LICENSE-AGPL.md) を参照してください。
