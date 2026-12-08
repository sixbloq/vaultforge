#!/usr/bin/env bash
# VaultForge — example session / sesión de ejemplo
# NOTE: prompts are interactive (hidden terminal input). Run in a real terminal.
# NOTA: los prompts son interactivos (entrada oculta). Ejecuta en una terminal real.
set -euo pipefail

VAULT="${VAULTFORGE_VAULT:-$HOME/.config/vaultforge/vault.json}"

# 1. Create / Crea tu bóveda
vaultforge --vault "$VAULT" init

# 2. Add entries / Añade entradas
vaultforge --vault "$VAULT" add --service github.com --username sixbloq \
  --url https://github.com --tags dev,work --generate

vaultforge --vault "$VAULT" add --service gitlab.com --username sixbloq \
  --url https://gitlab.com --tags dev

# 3. List and show (masked) / Lista y muestra (oculta)
vaultforge --vault "$VAULT" list
vaultforge --vault "$VAULT" show github.com

# 4. Reveal explicitly / Revela explícitamente
vaultforge --vault "$VAULT" show github.com --show

# 5. Generate without storing / Genera sin almacenar
vaultforge generate --length 24 --style readable

# 6. Rotate the master password / Rota la contraseña maestra
# vaultforge --vault "$VAULT" change-password
