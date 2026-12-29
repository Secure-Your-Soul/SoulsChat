# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=%E4%BD%BF%E7%94%A8+Rust+%E6%9E%84%E5%BB%BA%E7%9A%84%E7%A7%81%E5%AF%86%E9%80%9A%E8%AE%AF%E5%BA%94%E7%94%A8%EF%BC%9ANym+mixnet+%E4%BC%A0%E8%BE%93%E4%B8%8E%E7%8E%B0%E4%BB%A3%E7%AB%AF%E5%88%B0%E7%AB%AF%E5%8A%A0%E5%AF%86%E3%80%82&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** 是一款用于安全通信的私密通讯应用。它使用 Rust 构建，支持桌面、移动端和 Web（Dioxus 0.7），旨在同时保护消息内容和通信元数据。

Souls 采用 local-first 模式：身份和会话数据保存在你的设备上。消息经过端到端加密，并通过 **Nym mixnet** 传输，从而帮助隐藏“谁在与谁通信”。没有中央聊天服务器收集会话内容，Souls 也**不收集任何用户数据**。

**安全栈：** 混合 X25519 + ML-KEM-1024（面向后量子）、XChaCha20-Poly1305、BLAKE3、Ed25519 签名、1:1 Double Ratchet 会话（PFS/PCS）以及用于群组的 OpenMLS。

## 为什么选择 Souls？

- **没有中央聊天服务器。** 没有企业控制的账户数据库和消息存储。
- **无需手机号或邮箱。** 你的身份基于密码学。
- **匿名传输。** Nym mixnet 隐藏通信双方关系，减少元数据泄露。
- **端到端加密。** 消息在离开设备前即完成加密。
- **前向保密 / 泄露后安全。** 1:1 会话在混合密钥协商之上使用 Double Ratchet（PFS/PCS）。
- **后量子混合方案。** X25519 与 ML-KEM-1024 组合。
- **Local-first。** 数据保留在你的设备上；本地状态存储在 Fjall 中。
- **0 数据收集。** 无遥测、无分析、无广告、无画像。
- **使用 Rust 构建。** 原生、可审计的代码与现代 UI。

## 功能

- 基于 Nym mixnet 的 1:1 聊天
- E2EE 消息（X25519 + ML-KEM-1024 混合，XChaCha20-Poly1305）
- Ed25519 签名与密钥指纹验证
- 1:1 Double Ratchet 会话层（PFS/PCS）
- MLS 群组支持（OpenMLS）
- 本地加密存储（Fjall）用于应用/会话状态
- 通过二维码交换密钥/联系人
- 多平台应用：桌面、移动端、Web
- 平台适配器架构（Nym、Matrix、Reticulum 插槽）

## 隐私与安全

- **端到端加密：** 只有参与者可以读取消息内容。
- **混合密码学：** 经典 + 后量子密钥协商（X25519 + ML-KEM-1024）。
- **AEAD：** 使用 XChaCha20-Poly1305 进行认证加密。
- **密钥派生：** BLAKE3 derive_key。
- **身份/签名：** Ed25519。
- **传输隐私：** Nym mixnet 保护网络元数据。
- **Local-first：** 没有中央服务器端消息历史。
- **不收集数据：** Souls 不收集也不出售用户数据。

## 工作原理

1. 应用在本地创建密码学身份。
2. 联系人交换密钥（二维码/密钥包）并验证指纹。
3. 建立安全会话（混合密钥协商 + 1:1 ratchet）。
4. 消息在本地加密并通过 Nym mixnet 发送。
5. 接收方在本地解密；状态保存在设备上。

## 路线图

- 完整的 MLS 群组流程与群组体验
- 更多传输适配器（Matrix、Reticulum 等）
- 更好的联系人验证与信任体验
- 加密备份/导出
- 移动端打磨与正式发布构建

## 从源码构建

要求：Rust stable 和 Dioxus CLI (`dx`)。

```bash
dx serve --platform desktop
dx serve --platform web
```

## 项目结构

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

## 许可证

- 主要：专有/商业许可证（Secure Souls）
- 附加：AGPL-3.0-or-later

参见 [LICENSE.md](LICENSE.md) 和 [LICENSE-AGPL.md](LICENSE-AGPL.md)。
