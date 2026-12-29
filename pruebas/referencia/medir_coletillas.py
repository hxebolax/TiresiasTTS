"""Mide ante qué palabras acorta la voz de referencia la pausa de la coma.

Uso: IDIOMA=0x20000,es-ES python medir_coletillas.py "Abre la ventana" candidatas.txt salida.tsv [--medio ", y luego la puerta."] [--vistas previa.tsv]

Tras una coma la referencia calla 147 ms, pero solo 48 si lo que sigue es, ello
solo, una de ciertas palabras: un vocativo («señor», «madre»), una fórmula
(«por favor», «ahora») o un verbo de decir («dijo»). No hay regla que las
adivine, así que se le pregunta: con cada candidata se dice «Portadora,
candidata.» y se mira cuánto tarda en volver la voz tras la portadora. Las que
acortan la pausa se prueban otra vez en medio de la frase («Portadora,
candidata, y luego la puerta.»), porque unas la acortan siempre y otras solo
si con ellas acaba la frase.

`candidatas.txt` lleva una por línea, de una o de varias palabras: sirven las
más frecuentes de la lengua y las que aparecen tras una coma en los textos.
La salida tiene, por candidata, los ms al final de la frase y, si se probó, en
medio; al acabar se escriben las dos líneas («siempre:» y «final:») que van en
`nucleo/datos/coletillas.txt`. Con `--vistas` no se repiten las de una medida
anterior.

Variables: IDIOMA y PROCESOS, como en `ritmo.py`.
"""
import argparse, collections, os, sys
from concurrent.futures import ThreadPoolExecutor

import ritmo

PROCESOS = int(os.environ.get("PROCESOS", "6"))
# Cuánto más corta que la normal ha de ser la pausa para contarla como acortada.
MARGEN = 60


def medir(portadora, candidatas, fin):
    """Por candidata, los ms de cola y pausa tras la portadora; -1 si no se pudo medir."""
    base, _ = ritmo.referencia(portadora + ".", 50)
    sitio = len(base) - 1

    def una(w):
        try:
            r, _ = ritmo.referencia(f"{portadora}, {w}{fin}", 50)
            return round(r[sitio]) if len(r) > sitio + 1 else -1
        except Exception:
            return -1

    with ThreadPoolExecutor(PROCESOS) as ex:
        return list(ex.map(una, candidatas))


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    a = argparse.ArgumentParser()
    a.add_argument("portadora")
    a.add_argument("candidatas")
    a.add_argument("salida")
    a.add_argument("--medio", default=", y luego la puerta.", help="con qué sigue la frase para probarlas en medio")
    a.add_argument("--vistas", help="salida de una medida anterior: sus candidatas no se repiten")
    o = a.parse_args()
    C = list(dict.fromkeys(l.strip() for l in open(o.candidatas, encoding="utf-8") if l.strip()))
    vistas = {}
    if o.vistas and os.path.exists(o.vistas):
        vistas = {l.split("\t")[0]: l.rstrip("\n").split("\t")[1:] for l in open(o.vistas, encoding="utf-8") if l.strip()}
    nuevas = [w for w in C if w not in vistas]
    final = dict(zip(nuevas, medir(o.portadora, nuevas, ".")))
    # La pausa normal: la más larga de las que se repiten.
    veces = collections.Counter(v for v in final.values() if v > 0)
    normal = max((v for v, n in veces.items() if n >= max(2, len(nuevas) // 10)), default=180)
    cortas = [w for w in nuevas if 0 < final[w] <= normal - MARGEN]
    medio = dict(zip(cortas, medir(o.portadora, cortas, o.medio)))
    with open(o.salida, "w", encoding="utf-8", newline="\n") as f:
        for w in C:
            f.write("\t".join([w, *vistas[w]] if w in vistas else [w, str(final[w]), str(medio.get(w, ""))]) + "\n")
    siempre = [w for w in cortas if 0 < medio[w] <= normal - MARGEN]
    al_final = [w for w in cortas if w not in siempre]
    print(f"{ritmo.IDI}: {len(nuevas)} candidatas; pausa normal {normal} ms; {len(cortas)} la acortan: {len(siempre)} siempre y {len(al_final)} solo al final")
    print("siempre: " + " | ".join(sorted(x.lower() for x in siempre)))
    print("final: " + " | ".join(sorted(x.lower() for x in al_final)))


if __name__ == "__main__":
    main()
