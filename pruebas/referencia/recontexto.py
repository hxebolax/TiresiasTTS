"""Pone al día el contexto de los sonidos de unas medidas, sin volver a medir la voz de referencia.

Uso: IDIOMA=0x40000,de-DE python recontexto.py entrada.json salida.json

Las medidas de `medir_plantillas.py` llevan el contexto que daba el motor el día
que se tomaron. Si después cambia lo que el motor sabe de cada sonido (qué
palabras destacan, por ejemplo), basta con volver a preguntárselo a él.
Variables: TIRESIAS_CLI, PROCESOS.
"""
import json, os, sys
from concurrent.futures import ThreadPoolExecutor
import medir_corpus as C
import medir_plantillas as P
import melodia as M

# Rasgos que pueden cambiar de una versión del motor a otra: no sirven para reconocer un sonido.
CAMBIAN = {9, 20, 34, 35, 39, 47, *range(48, 57)}


def poner(d):
    frase, L = d
    segs = [s for s in C.cli("--segmentos", frase) if not P.mudo(s) and len(s) > 8]
    ctx = [[int(x) for x in s[8].split(",")] for s in segs]
    fijo = lambda c: [x for i, x in enumerate(c[:48]) if i not in CAMBIAN]
    out, k = [], 0
    for x in L:
        while k < len(segs) and not (int(segs[k][7]) == x[0] and fijo(ctx[k]) == fijo(x[2])): k += 1
        if k == len(segs): return None
        out.append([x[0], x[1], ctx[k], *x[3:]]); k += 1
    return [frase, out]


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    D = json.load(open(sys.argv[1], encoding="utf-8"))
    with ThreadPoolExecutor(int(os.environ.get("PROCESOS", "18"))) as ex: R = list(ex.map(poner, D))
    ok = [r for r in R if r]
    json.dump(ok, open(sys.argv[2], "w", encoding="utf-8"), ensure_ascii=False)
    n = sum(a[2] != b[2] for d, r in zip(D, R) if r for a, b in zip(d[1], r[1]))
    print(f"{M.IDI}: {len(ok)} de {len(D)} frases; {n} sonidos con otro contexto de {sum(len(r[1]) for r in ok)}")


if __name__ == "__main__":
    main()
