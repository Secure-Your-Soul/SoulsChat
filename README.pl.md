# Souls

Souls to komunikator privacy-first w aktywnym rozwoju, budowany w Rust i Dioxus 0.7.

> Status: **dev / WIP**. API, protokół i UI szybko się zmieniają.

## Co jest teraz w dev

- Aplikacja **Dioxus 0.7** (desktop/mobile/web)
- Integracja transportu **Nym mixnet**
- Eksperymenty **E2EE**: hybryda X25519 + ML-KEM, XChaCha20-Poly1305, BLAKE3 KDF, podpisy Ed25519
- Warstwa sesji 1:1 **Double Ratchet** (kierunek PFS/PCS, WIP)
- Szkielet grup **OpenMLS** (WIP)
- Lokalny zapis stanu w **Fjall** (szyfrowane dane, WIP)
- Warstwa adapterów platform do podpinania komunikatorów/transportów (Nym teraz, sloty Matrix/Reticulum)

## Development

### Wymagania

- Rust stable
- Dioxus CLI (`dx`)

### Uruchomienie (desktop)

```bash
dx serve --platform desktop
```

### Uruchomienie (web)

```bash
dx serve --platform web
```

## Struktura projektu

```text
src/
├─ actions.rs          # Gotowce pod UI
├─ network.rs          # Przepływ wiadomości / wire
├─ state.rs            # Stan aplikacji
├─ crypto/             # E2EE, ratchet, MLS
├─ platforms/          # Adaptery transportu (Nym/Matrix/Reticulum)
├─ storage/            # Zapis fjall
├─ components/         # Komponenty UI
└─ views/              # Widoki aplikacji
```

## Bezpieczeństwo

Souls jest eksperymentalny i **nie przeszedł audytu**. Nie używaj go jeszcze do komunikacji wysokiego ryzyka.

## Licencja

- Główna: licencja własna/proprietary komercyjna (Secure Souls)
- Dodatkowa: AGPL-3.0-or-later

Zobacz [LICENSE.md](./LICENSE.md) i [LICENSE-AGPL.md](./LICENSE-AGPL.md).
