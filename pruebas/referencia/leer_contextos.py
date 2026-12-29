"""Guarda cómo se lee cada palabra tras un artículo y tras un pronombre.

Uso: IDIOMA=0x70000,pt-BR python leer_contextos.py [--todas]

Hay palabras que se escriben igual y no suenan igual según lo que son: «o erro»
con e cerrada y «eu erro» con e abierta, «the record» y «to record», «die
Überschrift». La referencia lo decide por la palabra anterior. Escribe
`entorno/referencia/lecturas/<idioma>.ctx.tsv` con la palabra, su lectura tras
un artículo y su lectura tras un pronombre o «to». Con `--todas` pide la
lectura tras artículo de todo el vocabulario y no solo de las palabras usuales.
"""
import os, re, sys, time
from leer_referencia import SALIDA, pedir

CTX = {"en": ("the {}", "to {}"), "de": ("die {}", "sie {}"), "fr": ("le {}", "ils {}"), "it": ("il {}", "lui {}"),
       "pt": ("o {}", "ele {}"), "es": ("el {}", "él {}")}


def main():
    codigo, idioma = os.environ["IDIOMA"].split(",")
    V = [l.rstrip("\n").split("\t")[:2] for l in open(os.path.join(SALIDA, idioma + ".tsv"), encoding="utf-8")]
    usuales = [w for w, f in V if int(f) > 0]
    nom = [w for w, _ in V] if "--todas" in sys.argv else usuales
    t0, R = time.time(), [{}, {}]
    for k, (W, c) in enumerate(zip((nom, usuales), CTX[idioma[:2]])):
        # El alemán escribe los nombres con mayúscula y los lee de otro modo.
        esc = [w[0].upper() + w[1:] if idioma[:2] == "de" and k == 0 else w for w in W]
        n = c.count(" ") + 1; i = 0
        for P, L in pedir([c.format(w) for w in esc], codigo):
            for x in L or []:
                G = re.findall(r"`\[(.*?)\]", x)
                if len(G) == n: R[k][W[i]] = G[-1]
                i += 1
            if L is None: i += len(P)
    with open(os.path.join(SALIDA, idioma + ".ctx.tsv"), "w", encoding="utf-8", newline="\n") as h:
        for w in nom: h.write(f"{w}\t{R[0].get(w, '')}\t{R[1].get(w, '')}\n")
    dif = sum(1 for w in usuales if R[0].get(w) and R[1].get(w) and R[0][w] != R[1][w])
    print(f"{idioma}: {len(R[0])} y {len(R[1])} lecturas en {time.time() - t0:.0f} s; distintas {dif}", flush=True)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
