# Tests

- `crypto/` — testy E2EE/ratchet/MLS
- `platforms/` — testy adapterów transportu (nym/matrix/reticulum)
- `network/` — testy wire/ack/retry/anti-replay

Uwaga: obecny projekt jest binarką (`Souls`), więc część testów jednostkowych jest też w `src/*` (`#[cfg(test)]`).
