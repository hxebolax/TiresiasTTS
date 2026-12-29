#!/usr/bin/env bash
# Compila bin61/evv61.exe y bin61/fonemas61.exe (la lectura, con la salida de fonemas.exe). evv61.exe es la biblioteca de medida 6.1 de Reloq-C (copia local en reloq61/) con la
# línea de órdenes de evv.exe y con la traza de tramos (EVV_ARRAY_TAP) y de nombres de sonido.
# Aprovecha los objetos de compilar_reloq61.sh; solo vuelve a compilar los tres ficheros de la traza.
set -euo pipefail
AQUI="$(cd "$(dirname "$0")" && pwd)"
R="$AQUI/reloq61"; V="$R/openevv61"; BIN="$AQUI/bin61"; OBJ="$R/obj"; CC="${CC:-gcc}"
[ -f "$OBJ/objetos.rsp" ] || { echo "falta compilar antes con compilar_reloq61.sh" >&2; exit 1; }
cd "$V"
DIRS="rom/jajp rom/cjk rom/greek src $(ls -d src/*/ src/*/*/ | sed 's:/$::')"
INC="-Iinclude -I../include"
for d in $DIRS; do INC="$INC -I$d"; done
for l in $(ls lang); do INC="$INC -Ilang/$l"; done
F="-std=gnu11 -fno-strict-aliasing -ffp-contract=off -ffunction-sections -fdata-sections -DEVV_ARENA=1 -DEVV_NO_BYTECODE -DEVV_ROM_JAJP -DRELOQ61_PARAMETERS_ONLY=1 -w $INC"
O="$(echo "$OBJ" | sed 's:^/\([a-z]\)/:\1\:/:')"
$CC -O2 $F -DSONDA_FON -DEVV_RULE_DIAGNOSTICS -c src/eci/bridge/eci_arraygen.c -o "$OBJ/fon__eci_arraygen.o"
$CC -O2 $F -DSONDA_FON -c src/eci/bridge/eci_deltacb.c -o "$OBJ/fon__eci_deltacb.o"
$CC -O2 $F -DSONDA_FON -c src/reloq61_bridge.c -o "$OBJ/fon__reloq61_bridge.o"
sed "s:src__eci__bridge__eci_arraygen\.o:fon__eci_arraygen.o:; s:src__eci__bridge__eci_deltacb\.o:fon__eci_deltacb.o:; s:src__reloq61_bridge\.o:fon__reloq61_bridge.o:" "$OBJ/objetos.rsp" > "$OBJ/objetos_fon.rsp"
$CC -O2 $F "$AQUI/evv61.c" "$AQUI/suplentes61.c" @"$OBJ/objetos_fon.rsp" -static -Wl,--gc-sections -lm -o "$BIN/evv61.exe"
$CC -O2 $F "$AQUI/fonemas61.c" "$AQUI/suplentes61.c" @"$OBJ/objetos.rsp" -static -Wl,--gc-sections -lm -o "$BIN/fonemas61.exe"
echo "hecho: $BIN/evv61.exe y $BIN/fonemas61.exe"
