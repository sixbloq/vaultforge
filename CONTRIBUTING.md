# Contributing / Contribuir

## English

Thank you for considering a contribution to VaultForge!

### Getting started

```bash
git clone https://github.com/sixbloq/vaultforge.git
cd vaultforge
cargo build
cargo test
```

Requirements: Rust 1.74+ (`rustup`), `rustfmt` and `clippy`
(`rustup component add rustfmt clippy`).

### Workflow

1. Open an issue first for anything larger than a typo fix — it avoids
   duplicated work and lets us agree on the design.
2. Fork, branch from `main`, and make your change.
3. Keep changes focused; follow the existing module structure in `src/`.
4. Add or update tests. Cryptographic changes require tests for: wrong
   password fails, tampered ciphertext fails, no plaintext in the vault file.
5. Before opening a PR, all of these must pass locally:

   ```bash
   cargo fmt --all
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

6. Update documentation in **both languages** when behavior changes:
   `README.md` + `README.es.md`, and `docs/ARCHITECTURE.md` +
   `docs/ARCHITECTURE.es.md` when design changes. Add a `CHANGELOG.md` entry.
7. Mention `SECURITY.md` reporting for anything security-related — never put
   vulnerability details in a public PR or issue.

### Style

- `cargo fmt` is authoritative; `clippy -D warnings` must stay clean.
- Prefer typed errors (`VaultError`) in the library; `anyhow` only at the CLI edge.
- Never log, print (except explicit `--show` / `generate`), or persist a
  master or entry password outside the encrypted vault.

---

## Español

¡Gracias por considerar una contribución a VaultForge!

### Primeros pasos

```bash
git clone https://github.com/sixbloq/vaultforge.git
cd vaultforge
cargo build
cargo test
```

Requisitos: Rust 1.74+ (`rustup`), `rustfmt` y `clippy`
(`rustup component add rustfmt clippy`).

### Flujo de trabajo

1. Abre una issue primero para cualquier cosa mayor que una errata — evita
   trabajo duplicado y permite acordar el diseño.
2. Haz fork, crea una rama desde `main` y haz tu cambio.
3. Mantén los cambios focalizados; sigue la estructura de módulos existente en `src/`.
4. Añade o actualiza tests. Los cambios criptográficos requieren tests de:
   contraseña incorrecta falla, texto cifrado manipulado falla, ausencia de
   texto plano en el archivo de la bóveda.
5. Antes de abrir una PR, todo esto debe pasar en local:

   ```bash
   cargo fmt --all
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

6. Actualiza la documentación en **ambos idiomas** cuando cambie el
   comportamiento: `README.md` + `README.es.md`, y `docs/ARCHITECTURE.md` +
   `docs/ARCHITECTURE.es.md` cuando cambie el diseño. Añade una entrada en
   `CHANGELOG.md`.
7. Menciona el reporte de `SECURITY.md` para todo lo relacionado con
   seguridad — nunca pongas detalles de vulnerabilidades en una PR o issue pública.

### Estilo

- `cargo fmt` es la referencia; `clippy -D warnings` debe mantenerse limpio.
- Prefiere errores tipados (`VaultError`) en la biblioteca; `anyhow` solo en
  el borde del CLI.
- Nunca registres, imprimas (salvo `--show` / `generate` explícitos) ni
  persistas una contraseña maestra o de entrada fuera de la bóveda cifrada.
