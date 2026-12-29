#!/usr/bin/env bash
# Compila el núcleo y mide la inteligibilidad. Uso: pruebas/medir.sh [opciones de inteligibilidad.py]
cd "$(dirname "$0")/.." || exit 1
cargo build --release 2>&1 | grep -E "^(warning|error)" -A8 | head -60
PYTHONUTF8=1 HF_HUB_DISABLE_SYMLINKS_WARNING=1 entorno/python-pruebas/Scripts/python.exe pruebas/inteligibilidad.py "$@" 2>&1 | grep -v -i "warn\|symlink\|HF_\|developer\|degraded\|limitations\|^$" | tail -45
