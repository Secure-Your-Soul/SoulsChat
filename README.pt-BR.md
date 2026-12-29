# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Mensageiro+privado+em+Rust%3A+transporte+Nym+mixnet+e+criptografia+de+ponta+a+ponta+moderna.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** é um mensageiro privado para comunicação segura. É construído em Rust, roda em desktop, mobile e web (Dioxus 0.7) e foi projetado para proteger tanto o conteúdo das mensagens quanto os metadados de comunicação.

O Souls usa um modelo local-first: identidades e dados de conversa ficam no seu dispositivo. As mensagens são criptografadas de ponta a ponta e transportadas pela **mixnet da Nym**, o que ajuda a proteger quem se comunica com quem. Não há servidor central de chat coletando conversas, e o Souls não coleta **nenhum dado de usuário**.

**Pilha de segurança:** híbrido X25519 + ML-KEM-1024 (pronto para pós-quântico), XChaCha20-Poly1305, BLAKE3, assinaturas Ed25519, sessões 1:1 Double Ratchet (PFS/PCS) e OpenMLS para grupos.

## Por que o Souls?

- **Sem servidor central de chat.** Sem banco de contas e sem armazenamento de mensagens de uma empresa.
- **Sem número de telefone, sem e-mail.** Sua identidade é criptográfica.
- **Transporte anônimo.** A mixnet da Nym oculta quem fala com quem e reduz vazamento de metadados.
- **Criptografia de ponta a ponta.** As mensagens são criptografadas antes de sair do seu dispositivo.
- **Forward secrecy / post-compromise security.** Sessões 1:1 usam uma camada Double Ratchet (PFS/PCS) sobre acordo de chaves híbrido.
- **Híbrido pós-quântico.** X25519 combinado com ML-KEM-1024.
- **Local-first.** Os dados ficam no seu dispositivo; o estado local é salvo no Fjall.
- **0 coleta de dados.** Sem telemetria, sem analytics, sem anúncios, sem perfilamento.
- **Construído em Rust.** Código nativo, auditável, com UI moderna.

## Recursos

- Chats 1:1 pela mixnet da Nym
- Mensagens E2EE (híbrido X25519 + ML-KEM-1024, XChaCha20-Poly1305)
- Assinaturas Ed25519 e verificação de fingerprint de chaves
- Camada de sessão 1:1 Double Ratchet (PFS/PCS)
- Suporte a grupos MLS (OpenMLS)
- Armazenamento local criptografado (Fjall) para estado do app/sessão
- Troca de chaves/contatos por QR
- App multiplataforma: desktop, mobile, web
- Arquitetura de adaptadores de plataforma (slots Nym, Matrix, Reticulum)

## Privacidade e segurança

- **Criptografia de ponta a ponta:** o conteúdo só pode ser lido pelos participantes.
- **Criptografia híbrida:** acordo de chaves clássico + pós-quântico (X25519 + ML-KEM-1024).
- **AEAD:** XChaCha20-Poly1305 para criptografia autenticada.
- **Derivação de chaves:** BLAKE3 derive_key.
- **Identidade/assinaturas:** Ed25519.
- **Privacidade de transporte:** a mixnet da Nym protege metadados de rede.
- **Local-first:** sem histórico central de mensagens no servidor.
- **Sem coleta de dados:** o Souls não coleta nem vende dados de usuários.

## Como funciona

1. O app cria uma identidade criptográfica local.
2. Contatos trocam chaves (QR/bundle) e verificam fingerprints.
3. Uma sessão segura é estabelecida (acordo híbrido de chaves + ratchet para 1:1).
4. As mensagens são criptografadas localmente e enviadas pela mixnet da Nym.
5. O destinatário descriptografa localmente; o estado fica no dispositivo.

## Roteiro

- Fluxos completos de grupos MLS e UX de grupos
- Mais adaptadores de transporte (Matrix, Reticulum e outros)
- Melhor verificação de contatos e UX de confiança
- Backups/exportação criptografados
- Polimento mobile e builds de release

## Compilar a partir do código-fonte

Requisitos: Rust stable e Dioxus CLI (`dx`).

```bash
dx serve --platform desktop
dx serve --platform web
```

## Estrutura do projeto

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

## Licença

- Principal: licença proprietária/comercial (Secure Souls)
- Adicional: AGPL-3.0-or-later

Veja [LICENSE.md](LICENSE.md) e [LICENSE-AGPL.md](LICENSE-AGPL.md).
