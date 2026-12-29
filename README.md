# Souls

Souls is a privacy-first messenger in active development, built with Rust and Dioxus 0.7.

> Status: **dev / WIP**. APIs, protocol details, and UI are changing quickly.

## What is in dev now

- **Dioxus 0.7** app (desktop/mobile/web targets)
- **Nym mixnet** transport integration
- **E2EE** experiments: X25519 + ML-KEM hybrid, XChaCha20-Poly1305, BLAKE3 KDF, Ed25519 signatures
- **1:1 ratchet** session layer (PFS/PCS-oriented, WIP)
- **OpenMLS** group skeleton (WIP)
- **Fjall** local encrypted state storage (WIP)
- **Platform adapter layer** for plugging multiple messengers/transports (Nym now, Matrix/Reticulum slots)

## Development

### Requirements

- Rust stable
- Dioxus CLI (`dx`)

### Run (desktop)

```bash
dx serve --platform desktop
```

### Run (web)

```bash
dx serve --platform web
```

## Project structure

```text
src/
├─ actions.rs          # UI-ready actions
├─ network.rs          # Messaging flow / wire handling
├─ state.rs            # App state
├─ crypto/             # E2EE, ratchet, MLS
├─ platforms/          # Transport adapters (Nym/Matrix/Reticulum)
├─ storage/            # Fjall storage
├─ components/         # UI components
└─ views/              # App views
```

## Security notice

Souls is experimental and has **not** been audited. Do not rely on it for high-risk communication yet.

## License

- Primary: proprietary/commercial license (Secure Souls)
- Additional: AGPL-3.0-or-later

See [LICENSE.md](./LICENSE.md) and [LICENSE-AGPL.md](./LICENSE-AGPL.md).
