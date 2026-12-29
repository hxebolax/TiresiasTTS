#!/usr/bin/env bash
# Compila y pasa la prueba dirigida. Uso: pruebas/medir_pares.sh fichero_de_casos [opciones de pares.py]
cd "$(dirname "$0")/.." || exit 1
cargo build --release 2>&1 | grep -E "^(warning|error)" -A8 | head -60
PYTHONUTF8=1 HF_HUB_DISABLE_SYMLINKS_WARNING=1 entorno/python-pruebas/Scripts/python.exe pruebas/pares.py "$@" 2>&1 | grep -v -i "warn\|symlink\|HF_\|developer\|degraded\|limitations\|^$"
