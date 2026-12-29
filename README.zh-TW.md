# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=%E4%BD%BF%E7%94%A8+Rust+%E6%A7%8B%E5%BB%BA%E7%9A%84%E7%A7%81%E5%AF%86%E9%80%9A%E8%A8%8A%E6%87%89%E7%94%A8%EF%BC%9ANym+mixnet+%E5%82%B3%E8%BC%B8%E8%88%87%E7%8F%BE%E4%BB%A3%E7%AB%AF%E5%88%B0%E7%AB%AF%E5%8A%A0%E5%AF%86%E3%80%82&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** 是一款用於安全通訊的私密通訊應用。它使用 Rust 構建，支援桌面、行動裝置與 Web（Dioxus 0.7），旨在同時保護訊息內容與通訊中繼資料。

Souls 採用 local-first 模式：身分與對話資料保留在你的裝置上。訊息經過端到端加密，並透過 **Nym mixnet** 傳輸，協助隱藏「誰在與誰通訊」。沒有中央聊天伺服器蒐集對話內容，Souls 也**不蒐集任何使用者資料**。

**安全堆疊：** 混合 X25519 + ML-KEM-1024（面向後量子）、XChaCha20-Poly1305、BLAKE3、Ed25519 簽章、1:1 Double Ratchet 會話（PFS/PCS）以及用於群組的 OpenMLS。

## 為什麼選擇 Souls？

- **沒有中央聊天伺服器。** 沒有企業控制的帳號資料庫與訊息儲存。
- **不需要電話號碼或電子郵件。** 你的身分基於密碼學。
- **匿名傳輸。** Nym mixnet 隱藏通訊雙方關係，降低中繼資料洩漏。
- **端到端加密。** 訊息在離開裝置前即完成加密。
- **前向保密 / 洩露後安全。** 1:1 會話在混合金鑰協商之上使用 Double Ratchet（PFS/PCS）。
- **後量子混合方案。** X25519 與 ML-KEM-1024 組合。
- **Local-first。** 資料保留在你的裝置上；本地狀態儲存在 Fjall 中。
- **0 資料蒐集。** 無遙測、無分析、無廣告、無側寫。
- **使用 Rust 構建。** 原生、可稽核的程式碼與現代 UI。

## 功能

- 基於 Nym mixnet 的 1:1 聊天
- E2EE 訊息（X25519 + ML-KEM-1024 混合，XChaCha20-Poly1305）
- Ed25519 簽章與金鑰指紋驗證
- 1:1 Double Ratchet 會話層（PFS/PCS）
- MLS 群組支援（OpenMLS）
- 本地加密儲存（Fjall）用於應用/會話狀態
- 透過 QR 碼交換金鑰/聯絡人
- 多平台應用：桌面、行動裝置、Web
- 平台轉接器架構（Nym、Matrix、Reticulum 插槽）

## 隱私與安全

- **端到端加密：** 只有參與者可以讀取訊息內容。
- **混合密碼學：** 傳統 + 後量子金鑰協商（X25519 + ML-KEM-1024）。
- **AEAD：** 使用 XChaCha20-Poly1305 進行驗證加密。
- **金鑰衍生：** BLAKE3 derive_key。
- **身分/簽章：** Ed25519。
- **傳輸隱私：** Nym mixnet 保護網路中繼資料。
- **Local-first：** 沒有中央伺服器端訊息歷史。
- **不蒐集資料：** Souls 不蒐集也不販售使用者資料。

## 運作方式

1. 應用在本地建立密碼學身分。
2. 聯絡人交換金鑰（QR/金鑰包）並驗證指紋。
3. 建立安全會話（混合金鑰協商 + 1:1 ratchet）。
4. 訊息在本地加密並透過 Nym mixnet 傳送。
5. 接收方在本地解密；狀態保存在裝置上。

## 路線圖

- 完整的 MLS 群組流程與群組體驗
- 更多傳輸轉接器（Matrix、Reticulum 等）
- 更好的聯絡人驗證與信任體驗
- 加密備份/匯出
- 行動端打磨與正式發佈版本

## 從原始碼建置

需求：Rust stable 與 Dioxus CLI (`dx`)。

```bash
dx serve --platform desktop
dx serve --platform web
```

## 專案結構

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

## 授權條款

- 主要：專有/商業授權（Secure Souls）
- 附加：AGPL-3.0-or-later

請參閱 [LICENSE.md](LICENSE.md) 與 [LICENSE-AGPL.md](LICENSE-AGPL.md)。
