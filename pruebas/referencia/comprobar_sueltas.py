"""Compara cómo se dicen solas las palabras pequeñas: «them», «was», «según».

Uso: IDIOMA=0x10000,en-US REFERENCIA=reloq python comprobar_sueltas.py

Toma las palabras de `fuerza_<idioma>.bin`, las que cambian según la frase, y
apunta las que las dos voces leen distinto cuando van solas, como al leer
palabra a palabra. Variables: TIRESIAS_CLI, PROCESOS.
"""
import os, struct, sys
import comparar_frases as CF
import melodia as M

DATOS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "nucleo", "datos")


def palabras(idioma):
    d = open(os.path.join(DATOS, f"fuerza_{idioma.replace('-', '_')}.bin"), "rb").read(); i = 7
    for _ in range(struct.unpack_from("<H", d, 5)[0]):
        n = d[i]; w = d[i + 1:i + 1 + n].decode(); raiz, = struct.unpack_from("<H", d, i + 1 + n); i += 3 + n
        if raiz != 65535: yield w


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    CF.cf.PROCESOS = int(os.environ.get("PROCESOS", "4")); CF.cf.CLI = M.CLI
    P = list(palabras(M.IDI)); mal = 0
    for texto, _, S, N in CF.leer(P, M.COD, M.IDI):
        suya = CF.sin_nivel(S, M.IDI)
        if suya != N: mal += 1; print(f"  {texto}: {' '.join(suya)} / {' '.join(N)}")
    print(f"{M.IDI}: {len(P)} palabras, {mal} distintas")


if __name__ == "__main__": main()
