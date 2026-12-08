# VaultForge — Architecture

> **English** | [Español](ARCHITECTURE.es.md)

## Overview

VaultForge is a single-binary Rust CLI plus a small library crate. All secrets
live in one JSON vault file. The file never contains plaintext credentials:
it is an *envelope* (KDF parameters + salt + nonce + ciphertext) whose
ciphertext decrypts to a JSON document of entries.

```
┌─────────────┐   master password   ┌──────────────────┐
│  terminal   │ ──────────────────► │ Argon2id (KDF)   │──► 256-bit key
│  (rpassword)│                     │ salt + params    │    (zeroized)
└─────────────┘                     └──────────────────┘
                                            │
                                            ▼
                              ┌───────────────────────┐
                              │ AES-256-GCM (fresh    │
                              │ nonce every save)     │
                              └───────────────────────┘
                                            │
                    plaintext JSON ─────────┤
                    { entries: [...] }      ▼
                              vault.json (0600, atomic write)
```

## Modules

| Module | Responsibility |
|---|---|
| `crypto` | Argon2id key derivation (`derive_key`), AES-256-GCM `encrypt`/`decrypt`, fresh salt/nonce generation, base64 helpers |
| `vault` | On-disk envelope format (v1), `Entry`/`VaultData`, create/open/save, atomic writes, default path resolution, `change-password` (fresh salt) |
| `password` | CSPRNG password generation (guaranteed classes, ambiguous-char policy), strength estimation, fixed-length masking |
| `error` | Typed `VaultError` (wrong password, not found, duplicate, invalid vault, …) |
| `cli` | clap-derived argument definitions |
| `main` | Interactive flow: hidden prompts, command dispatch, human-readable output |

## Vault format (version 1)

```json
{
  "version": 1,
  "kdf": {
    "algorithm": "argon2id",
    "salt": "<base64, 16 bytes>",
    "m_cost": 19456, "t_cost": 2, "p_cost": 1, "key_len": 32
  },
  "nonce": "<base64, 12 bytes>",
  "ciphertext": "<base64 AES-256-GCM output>"
}
```

The ciphertext decrypts to:

```json
{ "entries": [ { "id": "uuid", "service": "…", "username": "…",
                 "password": "…", "url": "…", "notes": "…",
                 "tags": ["…"], "created_at": "…Z", "updated_at": "…Z" } ] }
```

Design notes:

- **Parameters travel with the vault.** Because `m_cost`/`t_cost`/`p_cost` and
  the salt are stored in the header, the KDF can be strengthened in a future
  release and old vaults remain openable.
- **Fresh nonce on every save.** AES-GCM nonce reuse is catastrophic; a new
  96-bit random nonce is generated for each encryption, and nonce (re)use is
  impossible in normal operation.
- **Wrong password = authentication failure.** GCM cannot distinguish a wrong
  key from tampering, and neither do we: both surface as
  `VaultError::WrongPassword`.
- **Atomic writes.** Save = write temp file → `fsync` → `chmod 0600` (Unix) →
  `rename`. A crash mid-save cannot corrupt the previous vault.
- **Fresh salt on password change.** `change-password` re-derives with a new
  salt, so the old password cannot decrypt the new file even if it leaks.

## Security properties and non-goals

Guaranteed (by construction + tests):

- No entry password or master password appears in the vault file (tested).
- Wrong-password and tampered-ciphertext opens fail (tested).
- Duplicate services are rejected case-insensitively (tested).
- Generated passwords always satisfy the requested character classes (tested).

Explicit non-goals for v0.1:

- Protection against a compromised machine (keyloggers, memory scraping,
  malicious terminal, shoulder surfing of `--show` output).
- Password recovery, cloud sync, browser autofill, clipboard management.
- Independent cryptographic audit — parameters follow public guidance
  (OWASP Argon2id recommendation) but the code has not been audited.

## Testing strategy

- **Unit tests** per module: crypto round-trip / wrong-key / tamper / nonce
  uniqueness; generator class coverage and ambiguous-char exclusion; vault
  lifecycle, duplicate rejection, password change, plaintext-absence.
- **Integration tests**: library lifecycle end-to-end, plus the compiled
  binary (`generate`, `--help` surface).
- **Manual PTY test**: full CLI flow driven through a pseudo-terminal
  (`init → add --generate → list → show → show --show → info`, wrong password
  rejected, file mode `0600`).
- **CI**: `cargo fmt --check`, `clippy -D warnings`, `cargo test` on
  Linux/macOS/Windows.
