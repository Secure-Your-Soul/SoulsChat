# Souls — roadmapa i wersjonowanie

> Dla AI/kontrybutorów: przeczytaj też `docs/ARCHITECTURE.md`.

## Aktualny status (realny)

Souls to **wczesny komunikator E2EE** (dev). Nie jest jeszcze pełnoprawnym, gotowym produkcyjnie komunikatorem.

### Co już działa (podstawa)
- Nym (transport) + adaptery platform (Nym działa, Matrix/Reticulum sloty)
- Tożsamość E2EE (X25519 + ML-KEM-1024 + Ed25519), fingerprint
- Szyfrowanie 1:1 (Double Ratchet, bootstrap hybrydowy) + podpisy
- Wire: ack/retry/anti-replay
- MLS (OpenMLS) — podstawy grup (create/join/add/send/receive), persist stanu
- Storage lokalny (fjall) + szyfrowanie at-rest (`seal_local`)
- Podstawowe UI (Dioxus), settings dla kluczy/MLS
- CI (fmt/clippy/tests), testy core

### Czego brakuje do „pełnoprawnego komunikatora”
- [ ] Pełny UX czatu 1:1 i grup (historia, statusy, wygodne flow)
- [ ] Trwała historia wiadomości w UI (persist/load konwersacji)
- [ ] Zarządzanie kontaktami (weryfikacja, refresh kluczy, UX)
- [ ] Pełny MLS UX (lista grup/członków, remove/update, commit sync UX)
- [ ] Załączniki/media
- [ ] Powiadomienia
- [ ] Multi-device / sync
- [ ] Działające adaptery Matrix/Reticulum
- [ ] Hardening produkcyjny (audyt, limitowanie, obsługa błędów UX, recovery)
- [ ] Stabilny protokół/wire compatibility (wersjonowanie migracji)

## Wersjonowanie (proponowane)

- `0.1.x` — prototyp UI + podstawowy Nym
- `0.2.x` — E2EE 1:1 + podstawowe sesje
- `0.3.x` — **aktualna linia**: ratchet/MLS podstawa, persist, CI, refactor, hardening
- `0.4.x` — pełniejszy UX czatu 1:1 (historia, statusy, kontakty)
- `0.5.x` — użyteczne grupy MLS w UI
- `0.6.x` — załączniki/powiadomienia
- `0.7.x` — Matrix/Reticulum real adapters
- `0.8.x` — multi-device/sync
- `0.9.x` — beta hardening/audyt/migracje
- `1.0.0` — dopiero gdy: stabilny protokół, pełny UX, audyt/security pass, migracje, release quality

## Zasada
Nie podbijamy do `1.0.0` przed pełnym komunikatorem i stabilnym protokołem.
