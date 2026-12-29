# Security Policy

## Supported versions

| Version / Branch | Supported |
|---|---|
| `dev` | Active development (security fixes applied here first) |
| `stable` | Supported when released/tagged |
| Older commits/tags | No guarantee |

## Reporting a vulnerability

Please **do not open a public issue** for security vulnerabilities.

Use one of these private channels:
- GitHub Security Advisory (preferred): open a private advisory in this repository.
- Direct contact with maintainers via the Secure-Your-Soul organization.

Include:
- affected file/module and commit/branch,
- impact (what an attacker can do),
- reproduction steps or proof of concept,
- suggested fix/mitigation (if you have one).

We will acknowledge reports as soon as possible and coordinate a fix before public disclosure.

## Security model (current)

Souls is a local-first messenger. Core goals:
- **E2EE content confidentiality/integrity**: message content is encrypted on device (X25519 + ML-KEM-1024 hybrid, XChaCha20-Poly1305, BLAKE3 KDF).
- **Authentication/signatures**: Ed25519 identity keys/signatures.
- **1:1 session security**: Double Ratchet-style session layer (`src/backend/crypto/ratchet.rs`) with forward-secrecy direction and bootstrap protection.
- **Group messaging**: MLS (OpenMLS) for group state/encryption (`src/backend/crypto/mls.rs`).
- **Metadata privacy transport**: Nym mixnet adapter (`src/backend/platforms/nym.rs`).
- **Local at-rest protection**: sensitive local state is sealed with XChaCha20-Poly1305 (`seal_local`/`open_local`) in fjall.

## Known limitations / gaps (important)

This project is under active development (`dev`). Current known gaps:
- **Bootstrap/trust is TOFU-like for first contact**: users must verify fingerprints out-of-band; unverified contacts are blocked for sending, but UX/flows need hardening.
- **Ratchet header encryption is simplified** (not a full Signal-spec header-key chain design).
- **Handshake is simplified** (not a full formal PQXDH/X3DH spec implementation).
- **Not all secrets are fully zeroized** in memory yet (partial zeroization exists).
- **No independent security audit** has been completed.
- **MLS UX/management is incomplete** (remove/update/member sync UX and full runtime hardening).
- **Platform adapters Matrix/Reticulum are placeholders**.
- **Metadata protection depends on transport configuration** (Nym) and local OPSEC; E2EE does not hide all metadata by itself.
- **Availability/DoS protections are basic** (bounded skipped keys/replay window, but more limits needed).

## Secure development practices

- No plaintext message content in logs/UI errors beyond minimal local diagnostics.
- Prefer `Result`/explicit errors over panics in runtime paths.
- Keep crypto dependencies and primitives explicit; avoid ad-hoc crypto.
- Tests must live in `tests/` (core + platform folders), not inline in `src/`.
- Read `docs/ARCHITECTURE.md` before changing `crypto/` or `network/`.

## Dependency / build hygiene

- Use `cargo check --features desktop` and `cargo test --features desktop`.
- CI runs on pushes/PRs (fmt check, clippy `-D warnings`, tests).
- Keep dependencies minimal and review crypto/network dependency changes carefully.
