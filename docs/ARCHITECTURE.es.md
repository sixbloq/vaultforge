# VaultForge — Arquitectura

> [English](ARCHITECTURE.md) | **Español**

## Visión general

VaultForge es un CLI de un único binario en Rust más una pequeña biblioteca.
Todos los secretos viven en un único archivo de bóveda JSON. El archivo nunca
contiene credenciales en texto plano: es un *sobre* (parámetros KDF + sal +
nonce + texto cifrado) cuyo texto cifrado se descifra a un documento JSON de
entradas.

```
┌─────────────┐   contraseña maestra ┌──────────────────┐
│  terminal   │ ───────────────────► │ Argon2id (KDF)   │──► clave 256 bits
│  (rpassword)│                      │ sal + parámetros │    (zeroized)
└─────────────┘                      └──────────────────┘
                                            │
                                            ▼
                              ┌───────────────────────┐
                              │ AES-256-GCM (nonce    │
                              │ nuevo en cada guardado)│
                              └───────────────────────┘
                                            │
                    JSON en claro ──────────┤
                    { entries: [...] }      ▼
                              vault.json (0600, escritura atómica)
```

## Módulos

| Módulo | Responsabilidad |
|---|---|
| `crypto` | Derivación de clave Argon2id (`derive_key`), cifrado/descifrado AES-256-GCM, generación de sal/nonce nuevos, utilidades base64 |
| `vault` | Formato del sobre en disco (v1), `Entry`/`VaultData`, crear/abrir/guardar, escrituras atómicas, resolución de la ruta por defecto, `change-password` (sal nueva) |
| `password` | Generación de contraseñas CSPRNG (clases garantizadas, política de caracteres ambiguos), estimación de fortaleza, ocultación de longitud fija |
| `error` | Errores tipados `VaultError` (contraseña incorrecta, no encontrado, duplicado, bóveda inválida, …) |
| `cli` | Definiciones de argumentos (clap derive) |
| `main` | Flujo interactivo: prompts ocultos, despacho de comandos, salida legible |

## Formato de la bóveda (versión 1)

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

El texto cifrado se descifra a:

```json
{ "entries": [ { "id": "uuid", "service": "…", "username": "…",
                 "password": "…", "url": "…", "notes": "…",
                 "tags": ["…"], "created_at": "…Z", "updated_at": "…Z" } ] }
```

Notas de diseño:

- **Los parámetros viajan con la bóveda.** Como `m_cost`/`t_cost`/`p_cost` y la
  sal se guardan en la cabecera, el KDF puede reforzarse en una versión futura
  y las bóvedas antiguas seguirán abriéndose.
- **Nonce nuevo en cada guardado.** Reutilizar un nonce en AES-GCM es
  catastrófico; se genera un nonce aleatorio de 96 bits para cada cifrado y la
  reutilización es imposible en operación normal.
- **Contraseña incorrecta = fallo de autenticación.** GCM no puede distinguir
  una clave incorrecta de una manipulación, y nosotros tampoco: ambos casos
  aparecen como `VaultError::WrongPassword`.
- **Escrituras atómicas.** Guardar = escribir archivo temporal → `fsync` →
  `chmod 0600` (Unix) → `rename`. Un fallo a mitad de guardado no puede
  corromper la bóveda anterior.
- **Sal nueva al cambiar la contraseña.** `change-password` re-deriva con una
  sal nueva, así la contraseña antigua no puede descifrar el archivo nuevo
  aunque se filtre.

## Propiedades de seguridad y no-objetivos

Garantizado (por construcción + tests):

- Ninguna contraseña de entrada ni la maestra aparece en el archivo (probado).
- Abrir con contraseña incorrecta o con texto cifrado manipulado falla (probado).
- Los servicios duplicados se rechazan sin distinguir mayúsculas (probado).
- Las contraseñas generadas siempre cumplen las clases pedidas (probado).

No-objetivos explícitos para v0.1:

- Protección frente a una máquina comprometida (keyloggers, extracción de
  memoria, terminal maliciosa, miradas indiscretas sobre `--show`).
- Recuperación de contraseña, sincronización en la nube, autocompletado en el
  navegador, gestión del portapapeles.
- Auditoría criptográfica independiente — los parámetros siguen la guía
  pública (recomendación Argon2id de OWASP) pero el código no ha sido auditado.

## Estrategia de pruebas

- **Tests unitarios** por módulo: ida y vuelta criptográfica / clave
  incorrecta / manipulación / unicidad de nonce; cobertura de clases del
  generador y exclusión de ambiguos; ciclo de vida de la bóveda, rechazo de
  duplicados, cambio de contraseña, ausencia de texto plano.
- **Tests de integración**: ciclo de vida completo vía biblioteca, más el
  binario compilado (`generate`, superficie de `--help`).
- **Prueba manual con PTY**: flujo CLI completo a través de una
  pseudo-terminal (`init → add --generate → list → show → show --show → info`,
  contraseña incorrecta rechazada, modo de archivo `0600`).
- **CI**: `cargo fmt --check`, `clippy -D warnings`, `cargo test` en
  Linux/macOS/Windows.
