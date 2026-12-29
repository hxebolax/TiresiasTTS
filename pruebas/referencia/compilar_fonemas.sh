#!/usr/bin/env bash
# Compila `fonemas.exe` y `palabras.exe` (véase la carpeta fonemas) contra las bibliotecas que
# deja `compilar_referencia.sh`. Uso, desde la carpeta de la referencia:
#   bash compilar_fonemas.sh biblioteca.a salida.exe
set -euo pipefail
AQUI="$(cd "$(dirname "$0")" && pwd)"
R="${REFERENCIA:-$AQUI/../../entorno/referencia}/openevv"
INCS="-I$R/include"
for d in "$R/src" $(ls -d "$R"/src/*/ "$R"/src/*/*/); do INCS="$INCS -I${d%/}"; done
${CC:-gcc} -O2 -w -DECI_STATIC $INCS "$AQUI/fonemas/fonemas.c" "$R/lib/eci_api.c" "$1" -static -o "$2"

# `palabras.exe` va al lado: necesita que el intérprete avise al salir de cada regla.
T="$(mktemp -d)"
awk '/^int delta_rule_trace = -1;/{print; print "void (*evv_al_salir)(delta_state *d, const char *regla, int32_t que);"; next}
     /^    delta_rule_here = was;/{print; print "    if (evv_al_salir) evv_al_salir(state, r->name, answer);"; next} {print}' "$R/src/delta/delta_rules.c" > "$T/delta_rules_aviso.c"
${CC:-gcc} -O2 -w -fno-strict-aliasing -std=gnu99 -DEVV_ARENA=1 -DECI_STATIC $INCS "$AQUI/fonemas/palabras.c" "$T/delta_rules_aviso.c" "$R/lib/eci_api.c" "$1" -static -o "$(dirname "$2")/palabras.exe"
rm -rf "$T"
