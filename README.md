# 🔐 VaultForge

> **English** | [Español](README.es.md)

[![CI](https://github.com/sixbloq/vaultforge/actions/workflows/ci.yml/badge.svg)](https://github.com/sixbloq/vaultforge/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.74%2B-orange.svg)](https://www.rust-lang.org/)
[![Version](https://img.shields.io/badge/version-0.1.0-blue.svg)](#changelog)

A secure, encrypted **password manager** written in **Rust**. VaultForge stores
all your credentials in a single local vault file, encrypted with
**Argon2id** key derivation and **AES-256-GCM** authenticated encryption.
Your master password is never stored, transmitted, or sent anywhere — it
exists only in your terminal, for the lifetime of one command.

```
$ vaultforge add --service github.com --username sixbloq --generate
Master password: ********
Generated password: *pdxHDqN)NMP4#g&eUiv
Strength: very strong
Entry 'github.com' added.

$ vaultforge show github.com
Master password: ********
Service:   github.com
Username:  sixbloq
Password:  ••••••••
URL:       https://github.com
Strength:  very strong (re-run with --show to reveal)
```

---

## Table of contents

- [Features](#features)
- [Security model](#security-model)
- [Installation](#installation)
- [Quick start](#quick-start)
- [Commands](#commands)
- [Vault location](#vault-location)
- [Password generation](#password-generation)
- [Project structure](#project-structure)
- [Development](#development)
- [Roadmap](#roadmap)
- [Limitations](#limitations)
- [Contributing](#contributing)
- [Security policy](#security-policy)
- [License](#license)

## Features

- 🔒 **Real encryption** — Argon2id (OWASP-recommended parameters) derives a
  32-byte key from your master password; entries are encrypted with AES-256-GCM
  using a fresh random nonce on every save.
- 🕵️ **No plaintext on disk** — the vault file contains only KDF parameters, a
  salt, a nonce and ciphertext. A test in this repository proves that neither
  your master password nor any entry password appears in the file.
- ⌨️ **Hidden password prompts** — passwords are read from the terminal with
  echo disabled (`rpassword`); they never enter shell history or process lists.
- 🧹 **Secret hygiene** — derived keys and decrypted buffers are held in
  `zeroize`-managed memory where practical.
- 💾 **Atomic, private writes** — every save writes a temporary file, fsyncs
  it, sets `0600` permissions (owner-only, Unix), and renames it over the vault.
- 🎲 **Strong generator** — cryptographically secure randomness, guaranteed
  character classes, ambiguous characters (`l/1/I/O/0`) excluded by default,
  and a strength meter.
- 🧩 **Full entry management** — add, list, show (masked by default), update,
  remove, tag, and rotate your master password with a fresh salt.
- ✅ **Tested** — 23 unit and integration tests, `clippy -D warnings`, and CI
  on Linux, macOS and Windows.

## Security model

| Layer | Choice |
|---|---|
| Key derivation | **Argon2id**, m = 19 MiB, t = 2, p = 1 (OWASP second recommendation); parameters are stored in the vault header |
| Encryption | **AES-256-GCM** (authenticated encryption, 96-bit random nonce per save) |
| Salt | 16 random bytes per vault / per password change |
| File permissions | `0600` on Unix; atomic temp-file + rename writes |
| Password prompts | Hidden terminal input (`rpassword`), never echoed |

**Threat model (short version):** VaultForge protects your credentials *at
rest* if the vault file is copied or stolen. It cannot protect you if your
machine is already compromised (keyloggers, memory inspection, a malicious
terminal), and there is **no password recovery**: forget the master password
and the vault is unrecoverable by design. See [`SECURITY.md`](SECURITY.md)
for the full policy and [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for
the design in depth.

## Installation

### From source (recommended)

Requirements: [Rust](https://rustup.rs/) 1.74 or newer.

```bash
git clone https://github.com/sixbloq/vaultforge.git
cd vaultforge
cargo build --release
cp target/release/vaultforge ~/.local/bin/
```

### Run without installing

```bash
cargo run --release -- --help
```

## Quick start

```bash
# 1. Create your vault (prompts for a master password twice)
vaultforge init

# 2. Add an entry, generating a strong password for you
vaultforge add --service github.com --username sixbloq --generate

# 3. Add an entry with a password you choose (prompted, hidden)
vaultforge add --service gitlab.com --username sixbloq --url https://gitlab.com --tags dev,work

# 4. List entries (passwords are never shown here)
vaultforge list

# 5. Show one entry (masked by default; --show reveals)
vaultforge show github.com
vaultforge show github.com --show

# 6. Generate a password without storing anything
vaultforge generate --length 24
```

## Commands

| Command | Description |
|---|---|
| `vaultforge init` | Create a new, empty vault |
| `vaultforge add --service S --username U [--generate] [--url URL] [--notes N] [--tags a,b]` | Add an entry |
| `vaultforge list` | List service, username, updated date and tags |
| `vaultforge show <query> [--show]` | Show an entry by service, username or ID (password masked unless `--show`) |
| `vaultforge update <query> [--username U] [--url URL] [--notes N] [--password \| --generate]` | Update an entry |
| `vaultforge remove <query> [--force]` | Remove an entry (asks for confirmation unless `--force`) |
| `vaultforge generate [--length N] [--style readable\|full\|alphanumeric\|simple]` | Print a generated password; stores nothing |
| `vaultforge info` | Show vault format, KDF parameters and entry count |
| `vaultforge change-password` | Change the master password (fresh salt, re-encryption) |

Every command accepts `--vault <PATH>` to use a vault file other than the
default (see below). Run `vaultforge --help` or `vaultforge <command> --help`
for the full reference.

## Vault location

Resolved in this order:

1. `--vault <PATH>` flag
2. `$VAULTFORGE_VAULT` environment variable
3. `$XDG_CONFIG_HOME/vaultforge/vault.json`
4. `~/.config/vaultforge/vault.json`

Example:

```bash
export VAULTFORGE_VAULT="$HOME/.local/share/vaultforge/vault.json"
vaultforge --vault ~/backups/vault.json list   # one-off override
```

Back up the vault file like any precious file — but note that anyone who
obtains it can attack it offline, so protect the *file* as well as the password.

## Password generation

- Default: 20 characters, all classes (lower/upper/digits/symbols), ambiguous
  characters excluded, at least one character from every class guaranteed.
- `--style full` includes ambiguous characters.
- `--style alphanumeric` restricts to letters and digits.
- `--style simple` produces lowercase letters and digits (e.g. for PIN-like tokens).

Example outputs (scores shown on stderr so stdout stays script-friendly):

```
$ vaultforge generate --length 24
Kw{>6VNTgZxsLX3=EVQvEq%&
strength: very strong · length: 24
```

## Project structure

```
vaultforge/
├── src/
│   ├── main.rs      # CLI entry point: prompts, commands, output
│   ├── cli.rs       # clap command/argument definitions
│   ├── crypto.rs    # Argon2id KDF + AES-256-GCM encrypt/decrypt
│   ├── vault.rs     # vault format, entries, atomic persistence
│   ├── password.rs  # password generation + strength estimation
│   ├── error.rs     # typed errors (VaultError)
│   └── lib.rs       # library surface
├── tests/
│   └── integration.rs
├── docs/
│   ├── ARCHITECTURE.md
│   └── ARCHITECTURE.es.md
├── README.md / README.es.md
└── .github/workflows/ci.yml
```

## Development

```bash
cargo test                    # 23 tests (unit + integration)
cargo clippy --all-targets -- -D warnings
cargo fmt --all
cargo build --release
```

CI runs format checks, clippy and the test suite on Ubuntu, macOS and Windows
for every push and pull request. See [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Roadmap

- [ ] Clipboard integration (`show --copy`, auto-clear)
- [ ] Optional encrypted export/import between vaults
- [ ] `search` command with tag filtering
- [ ] Keyfile as a second factor
- [ ] Signed release binaries in GitHub Releases

## Limitations

- CLI only — no GUI, browser extension, or cloud sync (by design: one local file).
- No plaintext export/import yet; moving vaults between machines is a matter of
  copying the single vault file.
- Interactive prompts require a real terminal (TTY).
- Suitable for personal use; not yet independently audited. See `SECURITY.md`.

## Contributing

Issues and pull requests are welcome. Please read [`CONTRIBUTING.md`](CONTRIBUTING.md)
(English / Español) and our [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) first.

## Security policy

Please do **not** open a public issue for vulnerabilities. See
[`SECURITY.md`](SECURITY.md) for reporting instructions (English / Español).

## License

MIT — see [`LICENSE`](LICENSE). © 2026 Ignacio Saavedra.

---

<div align="center"><sub>VaultForge — your passwords, encrypted before they ever touch the disk. 🔐</sub></div>
