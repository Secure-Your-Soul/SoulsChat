# Souls — jak to działa (E2EE / MLS / Nym)

> **AI / contributor: przeczytaj ten plik najpierw** przed zmianami w crypto/network.

Ten dokument tłumaczy **jak działa Souls w kodzie** (dev). Jest po to, żeby dało się to zrozumieć i rozwijać.

> Skrót: Souls nie ma centralnego serwera czatu. Wiadomości są szyfrowane na Twoim urządzeniu i wysyłane przez Nym. Serwer/transport nie widzi treści.

---

## 1. Big picture

```text
┌──────────────────────────────┐                    ┌──────────────────────────────┐
│          Urządzenie A        │                    │          Urządzenie B        │
│                              │                    │                              │
│  UI (Dioxus)                 │                    │  UI (Dioxus)                 │
│     │                        │                    │     │                        │
│  actions.rs (proste API)     │                    │  actions.rs                  │
│     │                        │                    │     │                        │
│  network.rs (wire/ack/retry) │                    │  network.rs                  │
│     │                        │                    │     │                        │
│  crypto/ (E2EE/ratchet/MLS)  │                    │  crypto/                     │
│     │                        │                    │     │                        │
│  platforms/nym.rs (adapter)  │                    │  platforms/nym.rs            │
│     └──────────┬─────────────┘                    └─────────────┬────────────────┘
│                │  zaszyfrowane bajty                           │
└────────────────┼────────────────────────────────────────────────┼────────────────┘
                 ▼                                                ▼
                        ╔══════════════════════════════╗
                        ║           Nym mixnet         ║
                        ║  (transport / prywatność     ║
                        ║   metadanych)                ║
                        ╚══════════════════════════════╝
```

### Co chroni co?

- **E2EE (crypto/)** chroni **treść** wiadomości.
- **Nym mixnet** pomaga chronić **metadane** (kto z kim, kiedy, skąd/dokąd).
- **Fjall + seal_local** chroni **lokalny stan na dysku** (at-rest).

---

## 2. Tożsamość i klucze

Plik: `src/crypto/e2ee.rs`

Każdy użytkownik ma lokalną tożsamość (`Identity`):

```text
Identity
├─ X25519 secret/public      -> uzgadnianie kluczy (DH)
├─ Ed25519 secret/public     -> podpisy / weryfikacja tożsamości
└─ ML-KEM-1024 keypair       -> post-quantum (KEM)
```

Do kontaktu publikujemy **PublicBundle** (klucze publiczne):

```text
PublicBundle
├─ x25519 public
├─ ed25519 public
├─ mlkem public key
└─ signature (Ed25519 nad bundlem)
```

### Fingerprint

Fingerprint to skrót (hash) z kluczy publicznych. Użytkownicy mogą go porównać poza aplikacją (np. QR/głos) i oznaczyć kontakt jako zweryfikowany.

```text
klucze publiczne -> hash/fingerprint -> porównanie u ludzi -> VERIFIED_PEERS
```

Ważne: `actions::send()` **blokuje wysyłkę** do niezweryfikowanego kontaktu (trust policy).

---

## 3. Wymiana kluczy (bundle)

```text
A                           B
│ kopiuje swój bundle       │
│-------------------------->│ import_peer_bundle(B widzi klucze A)
│                           │
│ kopiuje swój bundle       │
│<--------------------------│ import_peer_bundle(A widzi klucze B)
│                           │
│ porównują fingerprint      │
└────── VERIFIED ───────────┘
```

Bez poprawnego bundle nie da się bezpiecznie zestawić sesji.

---

## 4. Szyfrowanie 1:1 (Double Ratchet)

Plik: `src/crypto/ratchet.rs`

To jest warstwa dla czatów 1:1. Daje:
- **poufność** treści,
- **PFS** (forward secrecy) — kompromitacja późniejszego klucza nie odszyfruje starej historii,
- **PCS** (post-compromise security) — po wymianie nowych DH kluczy sesja może się „uleczyć”.

### 4.1 Bootstrap sesji (pierwsza wiadomość)

Nadawca ma bundle odbiorcy (X25519 + ML-KEM + Ed25519).

```text
Sender (A) zna bundle B:

1. Losuje ephemeral X25519 (eph)
2. DH1 = X25519(eph_priv, B_x25519_pub)
3. (kem_ss, kem_ct) = ML-KEM encapsulate(B_mlkem_pub)
4. root0 = BLAKE3("bootstrap-root", DH1 || kem_ss)
5. Tworzy ratchet keypair i wyprowadza klucze łańcucha
6. Wysyła pierwszą wiadomość z bootstrapem:
   - kem_ct
   - eph_x25519 pub
   - zaszyfrowany nagłówek + ciphertext
```

Odbiorca (B):

```text
1. DH1 = X25519(B_x25519_priv, eph_pub)
2. kem_ss = ML-KEM decapsulate(kem_ct)
3. root0 = ten sam (jeśli klucze pasują)
4. Odtwarza session state i odszyfrowuje wiadomość
```

To jest hybryda: klasyczny X25519 + post-quantum ML-KEM.

### 4.2 Co jest w wiadomości ratcheta

Envelope (v4) zawiera:

```text
RatchetEnvelope
├─ ver
├─ bootstrap_kem_ct?        (tylko pierwsza wiadomość)
├─ bootstrap_eph_x25519?    (tylko pierwsza wiadomość)
├─ sender_nym
├─ sender_ed25519
├─ header_nonce + header_ct (zaszyfrowany nagłówek!)
├─ nonce + ct               (zaszyfrowana treść)
└─ sig                      (podpis Ed25519)
```

Nagłówek (po odszyfrowaniu):

```text
RatchetHeader
├─ dh_pub   (aktualny publiczny klucz ratcheta nadawcy)
├─ pn       (liczba wiadomości w poprzednim łańcuchu)
└─ n        (numer wiadomości w bieżącym łańcuchu)
```

### 4.3 DH ratchet (uproszczony obraz)

```text
A wysyła                        B odbiera
  │                               │
  │ msg(n=0, dh_pub=A1) ---------->│
  │                               │ robi DH ratchet (nowy klucz)
  │                               │
  │<---------- msg(n=0, dh_pub=B1)│ B odpowiada nowym dh_pub
  │ robi DH ratchet               │
  │                               │
  │ msg(n=0, dh_pub=A2) ---------->│ kolejny krok
```

Każdy krok DH zmienia root/chain keys -> świeże klucze wiadomości.

### 4.4 Anti-replay / skipped messages

Jeśli wiadomości przyjdą nie po kolei:
- odbiorca może wyliczyć brakujące klucze i zapisać je jako `skipped`.
- limity (`MAX_SKIP`, `MAX_SKIPPED_KEYS`) chronią przed DoS.

Dodatkowo:
- podpis wiadomości jest sprawdzany,
- bootstrap nie nadpisuje istniejącej sesji (ochrona przed resetem/replay).

---

## 5. Wire / transport (network.rs)

Plik: `src/network.rs`

Po zaszyfrowaniu E2EE treść jest pakowana jako `WireMessage`:

```text
WireKind
├─ Msg(text)
├─ Ack(id)
├─ GroupMsg { group_id, mls_ciphertext }
├─ MlsWelcome { welcome }
└─ MlsCommit { group_id, commit }
```

### Przepływ wysyłki

```text
tekst
  -> WireMessage (id, ts, kind)
  -> bitcode encode
  -> E2EE/ratchet encrypt
  -> send_raw przez Nym
  -> zapis do pending (dla retry/ack)
```

### Odbiór

```text
bajty z Nym
  -> ratchet decrypt (albo bootstrap init)
  -> bitcode decode WireMessage
  -> match WireKind
     - Msg      => pokaż wiadomość + wyślij Ack
     - Ack      => usuń z pending
     - GroupMsg => przekaż do MLS
     - Welcome  => join_group
     - Commit   => przetwórz commit
```

### Retry / ACK

```text
A -> Msg(id=42) -> B
A zapisuje pending[42]

B -> Ack(42) -> A
A usuwa pending[42]

brak ACK po czasie => retry (do limitu)
```

---

## 6. MLS (grupy)

Plik: `src/crypto/mls.rs`

MLS (OpenMLS) jest używany do grup.

### Pojęcia

- **KeyPackage** — publiczny pakiet członka, potrzebny żeby dodać go do grupy.
- **Welcome** — wiadomość pozwalająca nowemu członkowi dołączyć.
- **Commit** — zmiana stanu grupy (np. dodanie członka), którą inni członkowie muszą przetworzyć.

### Flow dodania członka (auto-invite)

```text
Admin (A)                         Nowy członek (B)
   │                                   │
   │<----- KeyPackage B (hex) ---------│
   │                                   │
   │ add_member()                      │
   │  -> commit + welcome              │
   │                                   │
   │----- Welcome (E2EE przez Nym) --->│ join_group()
   │----- Commit do innych członków -->│ (aktualizacja grupy)
```

W kodzie: `actions::mls_add_and_invite_nym()`.

### Wysyłka grupowa

```text
tekst -> MLS encrypt (group state) -> GroupMsg -> E2EE do członków -> Nym
```

MLS szyfruje treść grupową, a transport nadal leci przez nasz wire + Nym.

---

## 7. Storage (fjall)

Pliki: `src/storage/fjall_store.rs`, `src/crypto/e2ee.rs`, `src/crypto/mls.rs`

Lokalne dane są zapisywane w fjall.

Wrażliwe dane są pakowane jako:

```text
plaintext -> bitcode -> seal_local(XChaCha20-Poly1305, key z identity) -> fjall
```

Przykłady:
- `e2ee_sessions` — sesje ratcheta
- `mls_group_ids` — lista grup
- `mls_group_members` — członkowie grup
- `mls_provider_storage` — storage OpenMLS

---

## 8. Platformy / adaptery

Pliki: `src/platforms/*.rs`

Cel: UI i logika nie powinny być przyklejone na stałe do Nym.

```text
ChatTarget / PeerId
        │
        ▼
   actions/network
        │
        ▼
  Platform adapter
   ├─ Nym (działa)
   ├─ Matrix (slot)
   └─ Reticulum (slot)
```

To pozwala dopinać kolejne transporty bez przepisywania całej aplikacji.

---

## 9. Główne pliki (mapa)

```text
src/main.rs                    - punkt startowy (łączy frontend + backend)

src/backend/                   - logika / crypto / sieć / storage
  actions.rs                   - proste API dla UI (send, verify, mls...)
  state.rs                     - globalny stan Dioxus
  network.rs                   - wire, ack/retry, odbiór/wysyłka, integracja Nym
  crypto/e2ee.rs               - tożsamość, bundle, podpisy, seal_local, init
  crypto/ratchet.rs            - sesja 1:1, DH ratchet, encrypt/decrypt
  crypto/mls.rs                - grupy MLS, key package/welcome/commit
  platforms/*                  - adaptery transportów (nym/matrix/reticulum)
  storage/*                    - fjall

src/frontend/                  - UI
  views/*                      - ekrany
  components/*                 - komponenty

docs/ARCHITECTURE.md           - ten dokument (AI: czytaj najpierw)
tests/                         - testy (core + foldery platformowe)
```

---

## 10. Co jest „max security” u nas dziś

- hybryda X25519 + ML-KEM-1024
- XChaCha20-Poly1305 (AEAD)
- BLAKE3 derive_key
- podpisy Ed25519
- Double Ratchet 1:1 (PFS/PCS kierunek)
- szyfrowane nagłówki ratcheta (header encryption, wersja uproszczona)
- blokada wysyłki do niezweryfikowanego kontaktu
- anti-replay + limity skipped keys
- lokalny storage szyfrowany at-rest

## 11. Czego jeszcze nie ma / co można dopracować

- pełny, formalny PQXDH/X3DH zgodny ze spec (obecnie bootstrap uproszczony)
- pełny Signal-style header key chain (mamy uproszczoną rotację)
- pełne zeroize wszystkich sekretów
- pełny MLS UX (członkowie, usuwanie, błędy, synchronizacja)
- więcej testów end-to-end i restart scenarios

---

## 12. Testy

Uruchomienie:

```bash
cargo test --features desktop
```

Aktualne testy (szybkie, lokalne, w `tests/`):
- `tests/core/` — testy wspólne (crypto/ratchet/mls/network)
  - `e2ee.rs` — podpis/weryfikacja bundle, `seal_local/open_local`, fingerprint
  - `ratchet.rs` — roundtrip 1:1 + odpowiedź, odrzucenie sfałszowanego ciphertextu, restore stanu sesji
  - `mls.rs` — create/add/join/send/receive (MLS flow)
  - `network.rs` — roundtrip wire `Msg/Ack`, pending/ack remove
- `tests/linux/`, `tests/windows/`, `tests/android/`, `tests/macos/`, `tests/ios/`, `tests/web/` — testy specyficzne dla platform

Do dopisania:
- pełny e2e (2 identity + wymiana bundle + restart procesu)
- persist/load fjall dla sesji i MLS
- trust policy z runtime context
- retry/timeout behavior

---

## 13. Mini słownik

- **E2EE**: end-to-end encryption — szyfruje nadawca, odszyfrowuje odbiorca.
- **DH**: Diffie-Hellman — uzgadnianie wspólnego sekretu.
- **KEM**: mechanizm enkapsulacji klucza (tu ML-KEM, post-quantum).
- **AEAD**: szyfrowanie + integralność/autentyczność (tu XChaCha20-Poly1305).
- **PFS**: utrata klucza teraz nie ujawnia starych wiadomości.
- **PCS**: po kompromitacji sesja może wrócić do bezpieczeństwa po kolejnych krokach.
- **ACK**: potwierdzenie dostarczenia/przetworzenia wiadomości.
