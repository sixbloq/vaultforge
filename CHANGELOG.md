# Changelog / Registro de cambios

All notable changes to VaultForge will be documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Todos los cambios notables de VaultForge se documentarán en este archivo.
El formato se basa en [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
y este proyecto sigue [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

- Clipboard support, encrypted import/export, and a `search` command are planned (see Roadmap in the README).

## [0.1.0] - 2026-12-08

### Added (English)

- Initial release: encrypted password manager CLI in Rust.
- Vault creation (`init`) with Argon2id key derivation (OWASP parameters) and AES-256-GCM encryption.
- Entry management: `add`, `list`, `show` (masked by default), `update`, `remove`.
- Secure password generator (`generate`) with styles, guaranteed character classes, and strength meter.
- Master password rotation (`change-password`) with fresh salt and re-encryption.
- Vault introspection (`info`): format version, KDF parameters, entry count.
- Atomic, owner-only (`0600`) vault writes; hidden terminal password prompts.
- Bilingual documentation (English/Spanish): READMEs, architecture docs, security and contributing guides.
- 23 unit/integration tests and GitHub Actions CI (Linux/macOS/Windows).

### Añadido (Español)

- Lanzamiento inicial: CLI de gestor de contraseñas cifrado en Rust.
- Creación de bóvedas (`init`) con derivación Argon2id (parámetros OWASP) y cifrado AES-256-GCM.
- Gestión de entradas: `add`, `list`, `show` (oculta por defecto), `update`, `remove`.
- Generador seguro de contraseñas (`generate`) con estilos, clases garantizadas y medidor de fortaleza.
- Rotación de la contraseña maestra (`change-password`) con sal nueva y recifrado.
- Inspección de la bóveda (`info`): versión de formato, parámetros KDF, número de entradas.
- Escrituras atómicas con permisos solo-propietario (`0600`); prompts ocultos en terminal.
- Documentación bilingüe (inglés/español): README, arquitectura, seguridad y guía de contribución.
- 23 tests unitarios/de integración y CI con GitHub Actions (Linux/macOS/Windows).
