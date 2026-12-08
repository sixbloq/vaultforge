# 🔐 VaultForge

> [English](README.md) | **Español**

[![CI](https://github.com/sixbloq/vaultforge/actions/workflows/ci.yml/badge.svg)](https://github.com/sixbloq/vaultforge/actions/workflows/ci.yml)
[![Licencia: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.74%2B-orange.svg)](https://www.rust-lang.org/)
[![Versión](https://img.shields.io/badge/version-0.1.0-blue.svg)](#registro-de-cambios)

Un **gestor de contraseñas** seguro y cifrado, escrito en **Rust**. VaultForge
guarda todas tus credenciales en un único archivo de bóveda local, cifrado con
derivación de clave **Argon2id** y cifrado autenticado **AES-256-GCM**. Tu
contraseña maestra nunca se almacena, se transmite ni sale de tu máquina: solo
existe en tu terminal, durante la vida de un único comando.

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

## Índice

- [Características](#características)
- [Modelo de seguridad](#modelo-de-seguridad)
- [Instalación](#instalación)
- [Inicio rápido](#inicio-rápido)
- [Comandos](#comandos)
- [Ubicación de la bóveda](#ubicación-de-la-bóveda)
- [Generación de contraseñas](#generación-de-contraseñas)
- [Estructura del proyecto](#estructura-del-proyecto)
- [Desarrollo](#desarrollo)
- [Hoja de ruta](#hoja-de-ruta)
- [Limitaciones](#limitaciones)
- [Contribuir](#contribuir)
- [Política de seguridad](#política-de-seguridad)
- [Licencia](#licencia)

## Características

- 🔒 **Cifrado real** — Argon2id (parámetros recomendados por OWASP) deriva una
  clave de 32 bytes desde tu contraseña maestra; las entradas se cifran con
  AES-256-GCM usando un nonce aleatorio nuevo en cada guardado.
- 🕵️ **Sin texto plano en disco** — el archivo de la bóveda contiene solo los
  parámetros KDF, una sal, un nonce y texto cifrado. Un test de este
  repositorio demuestra que ni tu contraseña maestra ni ninguna contraseña de
  entrada aparece en el archivo.
- ⌨️ **Prompts con entrada oculta** — las contraseñas se leen desde la terminal
  con el eco desactivado (`rpassword`); nunca entran en el historial de la
  shell ni en la lista de procesos.
- 🧹 **Higiene de secretos** — las claves derivadas y los búferes descifrados
  viven en memoria gestionada con `zeroize` siempre que es práctico.
- 💾 **Escrituras atómicas y privadas** — cada guardado escribe un archivo
  temporal, hace `fsync`, aplica permisos `0600` (solo el propietario, Unix) y
  renueva el archivo con `rename`.
- 🎲 **Generador fuerte** — aleatoriedad criptográficamente segura (CSPRNG),
  clases de caracteres garantizadas, caracteres ambiguos (`l/1/I/O/0`)
  excluidos por defecto y medidor de fortaleza.
- 🧩 **Gestión completa de entradas** — crear, listar, mostrar (oculta por
  defecto), actualizar, eliminar, etiquetar y rotar tu contraseña maestra con
  una sal nueva.
- ✅ **Probado** — 23 tests unitarios y de integración, `clippy -D warnings` y
  CI en Linux, macOS y Windows.

## Modelo de seguridad

| Capa | Elección |
|---|---|
| Derivación de clave | **Argon2id**, m = 19 MiB, t = 2, p = 1 (segunda recomendación de OWASP); los parámetros se guardan en la cabecera de la bóveda |
| Cifrado | **AES-256-GCM** (cifrado autenticado, nonce aleatorio de 96 bits por guardado) |
| Sal | 16 bytes aleatorios por bóveda / por cambio de contraseña |
| Permisos del archivo | `0600` en Unix; escrituras atómicas con archivo temporal + rename |
| Prompts de contraseña | Entrada oculta en terminal (`rpassword`), nunca con eco |

**Modelo de amenazas (versión corta):** VaultForge protege tus credenciales
*en reposo* si el archivo de la bóveda es copiado o robado. No puede protegerte
si tu máquina ya está comprometida (keyloggers, inspección de memoria, una
terminal maliciosa) y **no hay recuperación de contraseña**: si olvidas la
contraseña maestra, la bóveda es irrecuperable por diseño. Consulta
[`SECURITY.md`](SECURITY.md) para la política completa y
[`docs/ARCHITECTURE.es.md`](docs/ARCHITECTURE.es.md) para el diseño en detalle.

## Instalación

### Desde el código fuente (recomendado)

Requisitos: [Rust](https://rustup.rs/) 1.74 o superior.

```bash
git clone https://github.com/sixbloq/vaultforge.git
cd vaultforge
cargo build --release
cp target/release/vaultforge ~/.local/bin/
```

### Ejecutar sin instalar

```bash
cargo run --release -- --help
```

## Inicio rápido

```bash
# 1. Crea tu bóveda (pide la contraseña maestra dos veces)
vaultforge init

# 2. Añade una entrada generando una contraseña fuerte por ti
vaultforge add --service github.com --username sixbloq --generate

# 3. Añade una entrada con una contraseña que eliges tú (oculta, con prompt)
vaultforge add --service gitlab.com --username sixbloq --url https://gitlab.com --tags dev,work

# 4. Lista las entradas (las contraseñas nunca se muestran aquí)
vaultforge list

# 5. Muestra una entrada (oculta por defecto; --show la revela)
vaultforge show github.com
vaultforge show github.com --show

# 6. Genera una contraseña sin almacenar nada
vaultforge generate --length 24
```

## Comandos

| Comando | Descripción |
|---|---|
| `vaultforge init` | Crea una bóveda nueva y vacía |
| `vaultforge add --service S --username U [--generate] [--url URL] [--notes N] [--tags a,b]` | Añade una entrada |
| `vaultforge list` | Lista servicio, usuario, fecha de actualización y etiquetas |
| `vaultforge show <consulta> [--show]` | Muestra una entrada por servicio, usuario o ID (contraseña oculta salvo `--show`) |
| `vaultforge update <consulta> [--username U] [--url URL] [--notes N] [--password \| --generate]` | Actualiza una entrada |
| `vaultforge remove <consulta> [--force]` | Elimina una entrada (pide confirmación salvo `--force`) |
| `vaultforge generate [--length N] [--style readable\|full\|alphanumeric\|simple]` | Imprime una contraseña generada; no almacena nada |
| `vaultforge info` | Muestra el formato de la bóveda, los parámetros KDF y el número de entradas |
| `vaultforge change-password` | Cambia la contraseña maestra (sal nueva y recifrado) |

Todos los comandos aceptan `--vault <RUTA>` para usar un archivo de bóveda
distinto del predeterminado (ver más abajo). Ejecuta `vaultforge --help` o
`vaultforge <comando> --help` para la referencia completa.

## Ubicación de la bóveda

Se resuelve en este orden:

1. Bandera `--vault <RUTA>`
2. Variable de entorno `$VAULTFORGE_VAULT`
3. `$XDG_CONFIG_HOME/vaultforge/vault.json`
4. `~/.config/vaultforge/vault.json`

Ejemplo:

```bash
export VAULTFORGE_VAULT="$HOME/.local/share/vaultforge/vault.json"
vaultforge --vault ~/backups/vault.json list   # sobrescritura puntual
```

Haz copia de seguridad del archivo de la bóveda como de cualquier archivo
preciado — pero ten en cuenta que quien lo obtenga podrá atacarlo sin conexión,
así que protege tanto el *archivo* como la contraseña.

## Generación de contraseñas

- Por defecto: 20 caracteres, todas las clases (minúsculas/mayúsculas/dígitos/
  símbolos), caracteres ambiguos excluidos, al menos un carácter de cada clase
  garantizado.
- `--style full` incluye los caracteres ambiguos.
- `--style alphanumeric` se limita a letras y dígitos.
- `--style simple` produce minúsculas y dígitos (p. ej. para tokens tipo PIN).

Ejemplos de salida (la fortaleza va a `stderr` para que `stdout` sea usable en scripts):

```
$ vaultforge generate --length 24
Kw{>6VNTgZxsLX3=EVQvEq%&
strength: very strong · length: 24
```

## Estructura del proyecto

```
vaultforge/
├── src/
│   ├── main.rs      # Punto de entrada CLI: prompts, comandos, salida
│   ├── cli.rs       # Definiciones de comandos/argumentos (clap)
│   ├── crypto.rs    # KDF Argon2id + cifrado/descifrado AES-256-GCM
│   ├── vault.rs     # Formato de la bóveda, entradas, persistencia atómica
│   ├── password.rs  # Generación de contraseñas + estimación de fortaleza
│   ├── error.rs     # Errores tipados (VaultError)
│   └── lib.rs       # Superficie de la biblioteca
├── tests/
│   └── integration.rs
├── docs/
│   ├── ARCHITECTURE.md
│   └── ARCHITECTURE.es.md
├── README.md / README.es.md
└── .github/workflows/ci.yml
```

## Desarrollo

```bash
cargo test                    # 23 tests (unitarios + de integración)
cargo clippy --all-targets -- -D warnings
cargo fmt --all
cargo build --release
```

CI ejecuta comprobaciones de formato, clippy y la suite de tests en Ubuntu,
macOS y Windows en cada push y pull request. Consulta [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Hoja de ruta

- [ ] Integración con el portapapeles (`show --copy`, borrado automático)
- [ ] Exportación/importación cifrada opcional entre bóvedas
- [ ] Comando `search` con filtrado por etiquetas
- [ ] Archivo de clave como segundo factor
- [ ] Binarios de release firmados en GitHub Releases

## Limitaciones

- Solo CLI — sin GUI, extensión de navegador ni sincronización en la nube (por
  diseño: un único archivo local).
- Aún sin exportación/importación en texto plano; mover la bóveda entre
  máquinas es copiar el único archivo de bóveda.
- Los prompts interactivos requieren una terminal real (TTY).
- Adecuado para uso personal; aún no auditado de forma independiente. Ver `SECURITY.md`.

## Contribuir

Las issues y pull requests son bienvenidas. Lee primero
[`CONTRIBUTING.md`](CONTRIBUTING.md) (English / Español) y nuestro
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## Política de seguridad

**No** abras una issue pública para vulnerabilidades. Consulta
[`SECURITY.md`](SECURITY.md) para las instrucciones de reporte (English / Español).

## Licencia

MIT — consulta [`LICENSE`](LICENSE). © 2026 Ignacio Saavedra.

---

<div align="center"><sub>VaultForge — tus contraseñas, cifradas antes de tocar el disco. 🔐</sub></div>
