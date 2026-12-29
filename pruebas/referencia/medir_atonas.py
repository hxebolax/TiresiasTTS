"""Mide lo que duran en catalán las palabras átonas dichas solas («la», «el», «que»).

Uso: IDIOMA=0x140000,ca-ES REFERENCIA=reloq python medir_atonas.py medidas.json salida.json [veces]

Reloq-C las dice con la vocal entera y Tiresias con la neutra, así que
`medir_plantillas.py` no las toma: los nombres no casan. Pero quien lee palabra
a palabra las oye a todas horas, y sin medida propia salían tres veces más
cortas. De la referencia solo se toma la duración; la forma de la vocal es la
de otra vocal neutra tónica de `medidas.json`, la de contexto más parecido.
`veces` repite cada una para que pesen frente a las demás.

Con punto Reloq-C las acorta («la.», 68 ms; «la», 155). Como el contexto de las
dos es el mismo, se mide sin signo, que es como las manda el lector de pantalla.
Variables: TIRESIAS_CLI, PROCESOS.
"""
import collections, json, os, sys
from concurrent.futures import ThreadPoolExecutor
import medir_corpus as C
import medir_plantillas as P
import melodia as M
import quiebres as Q

PALABRAS = "me te la el de que en per amb les els del al se em et es pel dels als pels ens us ne".split()
SIGNOS = ("", ",", "?", "!", ";", ":")


def una(a):
    texto, vocales = a
    duran = [t[1] - t[0] for t in Q.medir(texto, M.COD)[0]]
    segs = [s for s in C.cli("--segmentos", texto) if not P.mudo(s) and len(s) > 8]
    # La referencia añade el silencio del final.
    if len(duran) not in (len(segs), len(segs) + 1): return None
    sale = []
    for k, s in enumerate(segs):
        if s[0] != "ʌ" or s[2] != "1": continue
        ctx = [int(v) for v in s[8].split(",")]
        suya = min(vocales.get(ctx[0]) or max(vocales.values(), key=len), key=lambda r: sum(x != y for x, y in zip(r[2], ctx)))
        sale.append([k, "ʌ", ctx, 1, duran[k], *suya[5:]])
    return [texto, sale] if sale else None


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    medidas, salida = sys.argv[1:3]; veces = int(sys.argv[3]) if len(sys.argv) > 3 else 8
    vocales = collections.defaultdict(list)
    for _, L in json.load(open(medidas, encoding="utf-8")):
        for r in L:
            if r[1] == "ʌ" and r[3] == 1: vocales[r[2][0]].append(r)
    with ThreadPoolExecutor(int(os.environ.get("PROCESOS", "8"))) as ex:
        R = [r for r in ex.map(una, [(p + s, vocales) for p in PALABRAS for s in SIGNOS]) if r]
    json.dump(R * veces, open(salida, "w", encoding="utf-8"), ensure_ascii=False)
    print(len(R), "medidas")


if __name__ == "__main__": main()
