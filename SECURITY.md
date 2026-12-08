# Security Policy / Política de seguridad

## English

### Supported versions

| Version | Supported |
|---|---|
| 0.1.x | ✅ |

### Reporting a vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities.

Report privately:

1. Use GitHub's **Private vulnerability reporting** on this repository
   (*Security → Report a vulnerability*), or
2. Email the maintainer (see the GitHub profile of
   [@sixbloq](https://github.com/sixbloq)).

Please include: a description, affected version(s), reproduction steps, and
impact. We aim to acknowledge reports within 7 days and to ship a fix before
public disclosure whenever possible.

### Scope notes

VaultForge is a local, single-file password manager. Reports are especially
welcome for: plaintext leakage to disk/logs, nonce reuse, KDF/cipher misuse,
permission problems on the vault file, and prompt handling that could expose
the master password (history, process list, echo).

By design, the following are **not** vulnerabilities: forgetting the master
password (there is intentionally no recovery), or compromise of a machine on
which the vault is unlocked.

---

## Español

### Versiones con soporte

| Versión | Con soporte |
|---|---|
| 0.1.x | ✅ |

### Reportar una vulnerabilidad

**No** abras una issue pública de GitHub para vulnerabilidades de seguridad.

Reporta en privado:

1. Usa el **reporte privado de vulnerabilidades** de GitHub en este
   repositorio (*Security → Report a vulnerability*), o
2. Escribe al mantenedor (consulta el perfil de GitHub de
   [@sixbloq](https://github.com/sixbloq)).

Incluye: descripción, versión(es) afectada(s), pasos de reproducción e
impacto. Procuramos acusar recibo en un plazo de 7 días y publicar una
corrección antes de la divulgación pública siempre que sea posible.

### Notas de alcance

VaultForge es un gestor local de un único archivo. Se agradecen especialmente
los reportes sobre: fuga de texto plano a disco/logs, reutilización de nonce,
mal uso del KDF/cifrado, problemas de permisos del archivo de la bóveda y
manejo de prompts que pudiera exponer la contraseña maestra (historial, lista
de procesos, eco de terminal).

Por diseño, **no** son vulnerabilidades: olvidar la contraseña maestra (no hay
recuperación intencionadamente) ni el compromiso de una máquina en la que la
bóveda está abierta.
