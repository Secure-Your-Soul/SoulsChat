# Souls

<div align="center">

![Souls Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FSouls&size=square&mode=dark&font=geist&subtitle=Mensajero+privado+en+Rust%3A+transporte+Nym+mixnet+y+cifrado+de+extremo+a+extremo+con+criptograf%C3%ADa+moderna.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FSoulsChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Souls** es un mensajero privado para comunicaciones seguras. Está construido en Rust, funciona en escritorio, móvil y web (Dioxus 0.7) y está diseñado para proteger tanto el contenido de los mensajes como los metadatos de comunicación.

Souls utiliza un modelo local-first: las identidades y los datos de conversación permanecen en tu dispositivo. Los mensajes se cifran de extremo a extremo y se transportan a través de la **mixnet de Nym**, lo que ayuda a proteger quién se comunica con quién. No hay un servidor central de chat que recopile conversaciones, y Souls no recopila **ningún dato de usuario**.

**Pila de seguridad:** híbrido X25519 + ML-KEM-1024 (preparado para post-cuántica), XChaCha20-Poly1305, BLAKE3, firmas Ed25519, sesiones 1:1 Double Ratchet (PFS/PCS) y OpenMLS para grupos.

## ¿Por qué Souls?

- **Sin servidor central de chat.** Sin base de datos de cuentas ni almacén de mensajes en manos de una empresa.
- **Sin número de teléfono ni correo electrónico.** Tu identidad es criptográfica.
- **Transporte anónimo.** La mixnet de Nym oculta quién habla con quién y reduce la fuga de metadatos.
- **Cifrado de extremo a extremo.** Los mensajes se cifran antes de salir de tu dispositivo.
- **Forward secrecy / post-compromise security.** Las sesiones 1:1 usan una capa Double Ratchet (PFS/PCS) sobre acuerdo de claves híbrido.
- **Híbrido post-cuántico.** X25519 combinado con ML-KEM-1024.
- **Local-first.** Los datos permanecen en tu dispositivo; el estado local se guarda en Fjall.
- **0 recopilación de datos.** Sin telemetría, sin analítica, sin anuncios, sin perfilado.
- **Construido en Rust.** Código nativo, auditable y con interfaz moderna.

## Funciones

- Chats 1:1 a través de la mixnet de Nym
- Mensajes E2EE (híbrido X25519 + ML-KEM-1024, XChaCha20-Poly1305)
- Firmas Ed25519 y verificación de huellas de claves
- Capa de sesión 1:1 Double Ratchet (PFS/PCS)
- Soporte de grupos MLS (OpenMLS)
- Almacenamiento local cifrado (Fjall) para estado de app/sesión
- Intercambio de claves/contactos por QR
- Aplicación multiplataforma: escritorio, móvil, web
- Arquitectura de adaptadores de plataforma (slots Nym, Matrix, Reticulum)

## Privacidad y seguridad

- **Cifrado de extremo a extremo:** el contenido solo es legible por los participantes.
- **Criptografía híbrida:** acuerdo de claves clásico + post-cuántico (X25519 + ML-KEM-1024).
- **AEAD:** XChaCha20-Poly1305 para cifrado autenticado.
- **Derivación de claves:** BLAKE3 derive_key.
- **Identidad/firmas:** Ed25519.
- **Privacidad de transporte:** la mixnet de Nym protege los metadatos de red.
- **Local-first:** sin historial central de mensajes en servidor.
- **Sin recopilación de datos:** Souls no recopila ni vende datos de usuarios.

## Cómo funciona

1. La app crea una identidad criptográfica local.
2. Los contactos intercambian claves (QR/bundle) y verifican huellas.
3. Se establece una sesión segura (acuerdo híbrido de claves + ratchet para 1:1).
4. Los mensajes se cifran localmente y se envían por la mixnet de Nym.
5. El destinatario descifra localmente; el estado se guarda en el dispositivo.

## Hoja de ruta

- Flujos completos de grupos MLS y UX de grupos
- Más adaptadores de transporte (Matrix, Reticulum y otros)
- Mejor verificación de contactos y UX de confianza
- Copias de seguridad/exportación cifradas
- Pulido móvil y builds de release

## Compilar desde el código fuente

Requisitos: Rust stable y Dioxus CLI (`dx`).

```bash
dx serve --platform desktop
dx serve --platform web
```

## Estructura del proyecto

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

## Licencia

- Principal: licencia propietaria/comercial (Secure Souls)
- Adicional: AGPL-3.0-or-later

Consulta [LICENSE.md](LICENSE.md) y [LICENSE-AGPL.md](LICENSE-AGPL.md).
