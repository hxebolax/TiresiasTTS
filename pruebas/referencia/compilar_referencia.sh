#!/usr/bin/env bash
# Compila evv.exe (openevv, consola) con mingw gcc en Windows, sin make.
# Equivale a:  make win RULES=bytecode LANGS="lang/eses lang/esus lang/enus"
# pero solo para build/evv.exe, usando el gcc nativo en lugar del cruzado.
#
# Uso (git-bash):
#   bash compilar_evv.sh                      # eses esus enus
#   LANGS="eses" bash compilar_evv.sh         # solo español de España
#   JOBS=8 bash compilar_evv.sh
# El primer idioma de LANGS es el idioma por omisión del ejecutable.
set -euo pipefail

AQUI="$(cd "$(dirname "$0")" && pwd)"
REPO="$AQUI/openevv"
BIN="$AQUI/bin"
LANGS="${LANGS:-eses esus enus}"
JOBS="${JOBS:-$(nproc 2>/dev/null || echo 4)}"
CC="${CC:-gcc}"
AR="${AR:-ar}"
PY="${PY:-python}"
OPT="${OPT:--O2}"

export PYTHONUTF8=1 PYTHONIOENCODING=utf-8
unset LANG LC_ALL 2>/dev/null || true

cd "$REPO"
SUF="$(echo $LANGS | tr ' ' '-')"
BUILD="build"
OBJ="$BUILD/objwin-bytecode/$SUF"
mkdir -p "$OBJ" "$BIN"

# --- 1. Generadores en Python (lo que hace `make rulecode` + diccionario) ---
for t in $LANGS; do
    l="lang/$t"
    [ -d "$l" ] || { echo "no existe $l" >&2; exit 1; }
    if [ ! -f "$l/delta_rules_$t.c" ] || [ -n "${REGENERAR:-}" ]; then
        echo "== reglas de $t"
        "$PY" tools/rules/entrysig.py record "$l"
        if [ -f "$l/letters" ]; then
            "$PY" tools/rules/letters.py write "$t" > /dev/null
        fi
        EVV_NOTATION_LANG="$t" "$PY" tools/rules/notation.py build > /dev/null
    fi
    if [ ! -f "$l/delta_builtin_$t.c" ] || [ -n "${REGENERAR:-}" ]; then
        echo "== diccionario de $t"
        "$PY" tools/module/builtindict.py write "$l"
    fi
done

# --- 2. Lista de idiomas (lo que el Makefile escribe como LANGLIST) ---
LL="$BUILD/delta_langs_$(echo $LANGS | tr ' ' '_').c"
{
    echo '#include "delta_lang.h"'
    for t in $LANGS; do
        echo "extern delta_language delta_lang_$t;"
        echo "void delta_lang_bind_$t(void);"
    done
    echo 'const delta_language *const delta_languages[] = {'
    for t in $LANGS; do echo "    &delta_lang_$t,"; done
    echo '    0,'
    echo '};'
    echo 'void delta_lang_bind_all(void)'
    echo '{'
    for t in $LANGS; do echo "    delta_lang_bind_$t();"; done
    echo '}'
} > "$LL.tmp"
cmp -s "$LL.tmp" "$LL" 2>/dev/null && rm "$LL.tmp" || mv "$LL.tmp" "$LL"

# --- 3. Fuentes: motor + idiomas, capa win32, reglas como bytecode ---
SRCDIRS="src $(ls -d src/*/ src/*/*/ | sed 's:/$::')"
INCS="-Iinclude"
for d in $SRCDIRS; do INCS="$INCS -I$d"; done
for t in $LANGS; do INCS="$INCS -Ilang/$t -Irom/$t"; done

SOURCES=""
for d in $SRCDIRS; do
    for f in "$d"/*.c; do
        [ -f "$f" ] || continue
        case "$f" in */port_posix.c) continue;; esac
        SOURCES="$SOURCES $f"
    done
done
for t in $LANGS; do
    for f in lang/$t/*.c; do
        case "$(basename "$f")" in
            delta_rules_c[0-9][0-9]_*.c) continue;;   # reglas como C: no (RULES=bytecode)
        esac
        SOURCES="$SOURCES $f"
    done
    for f in rom/$t/*.c; do [ -f "$f" ] && SOURCES="$SOURCES $f"; done
done
SOURCES="$SOURCES $LL"

ROMDEFS=""
case " $LANGS " in *" jajp "*) ROMDEFS="-DEVV_ROM_JAJP";; esac

CFLAGS="$OPT -fno-strict-aliasing -std=gnu99 $INCS -w \
 -Werror=implicit-function-declaration -Werror=int-conversion \
 -Werror=incompatible-pointer-types -DEVV_ARENA=1 $ROMDEFS"

# --- 4. Compilar en paralelo (solo lo que cambió) ---
compila() {
    src="$1"; o="$OBJ/$(basename "${src%.c}").o"
    if [ ! -f "$o" ] || [ "$src" -nt "$o" ]; then
        $CC $CFLAGS -c "$src" -o "$o" || { echo "FALLO: $src" >&2; exit 255; }
    fi
}
export -f compila
export CC CFLAGS OBJ
echo "== compilando $(echo $SOURCES | wc -w) fuentes con $JOBS procesos"
printf '%s\n' $SOURCES | xargs -P "$JOBS" -I{} bash -c 'compila {}'

# --- 5. Biblioteca y enlace ---
LIB="$BUILD/libevv-win-$SUF.a"
rm -f "$LIB"
OBJS=""
for s in $SOURCES; do OBJS="$OBJS $OBJ/$(basename "${s%.c}").o"; done
printf '%s\n' $OBJS > "$OBJ/objs.rsp"
$AR rcs "$LIB" @"$OBJ/objs.rsp"
$CC $CFLAGS cli/evv.c "$LIB" -static -o "$BUILD/evv.exe"
cp "$BUILD/evv.exe" "$BIN/evv.exe"
echo "hecho: $BIN/evv.exe"
"$BIN/evv.exe" -L list
