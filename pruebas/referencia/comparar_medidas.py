"""Compara las duraciones del motor con unas medidas guardadas de la voz de referencia.

Uso: IDIOMA=0x20000,es-ES python comparar_medidas.py [-v] [--umbral ms] medidas.json...

`medir_plantillas.py` guarda lo que dura cada sonido en la referencia, con el
emparejamiento exacto. Aquí se pregunta al motor lo que dura hoy cada uno de
esos sonidos (`tiresias-cli --segmentos`) y se comparan las dos cifras.

- No hace falta llamar otra vez a la referencia: las mismas medidas sirven para
  comparar todas las versiones del motor que se quiera (`TIRESIAS_CLI`).
- No se equivoca al emparejar, como le pasa a `ritmo.py` con las consonantes y
  las vocales largas del finés.
- Solo mira los sonidos que se midieron. Las pausas y las colas las comprueban
  `ritmo.py`, `medir_colas.py` y `medir_coletillas.py`.

Para que la comparación valga, las frases de las medidas no deben ser las que
se usaron al aprender las tablas. Con `-v` enseña las frases con algún sonido
que se aparta el umbral o más (15 ms si no se dice otro).
Variables: TIRESIAS_CLI, PROCESOS.
"""
import collections, json, os, sys
from concurrent.futures import ThreadPoolExecutor
import medir_corpus as C
import medir_plantillas as P
import melodia as M
from recontexto import CAMBIAN


def comparar(d):
    """Por cada sonido medido de la frase: (símbolo, clase, ms en la referencia, ms en el motor)."""
    frase, L = d
    try:
        segs = [s for s in C.cli("--segmentos", frase) if not P.mudo(s) and len(s) > 8]
    except Exception:
        return frase, None
    ctx = [[int(x) for x in s[8].split(",")] for s in segs]
    fijo = lambda c: [x for i, x in enumerate(c[:48]) if i not in CAMBIAN]
    out, k = [], 0
    for x in L:
        while k < len(segs) and not (int(segs[k][7]) == x[0] and fijo(ctx[k]) == fijo(x[2])): k += 1
        if k == len(segs): return frase, None
        s = segs[k]; k += 1
        clase = ("vocal tónica" if s[2] != "0" else "vocal átona") if s[1] == "Vocal" else s[1].lower()
        out.append((x[1], clase, float(x[4]), float(s[4])))
    return frase, out


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    a = sys.argv[1:]
    ver = "-v" in a
    if ver: a.remove("-v")
    umbral = 15.0
    if "--umbral" in a:
        i = a.index("--umbral"); umbral = float(a[i + 1]); del a[i:i + 2]
    for ruta in a:
        D = json.load(open(ruta, encoding="utf-8"))
        with ThreadPoolExecutor(int(os.environ.get("PROCESOS", "12"))) as ex: R = list(ex.map(comparar, D))
        bien = [(f, r) for f, r in R if r]
        S = [x for _, r in bien for x in r]
        if not S:
            print(f"{M.IDI} {os.path.basename(ruta)}: ninguna frase se pudo emparejar"); continue
        err = [abs(m - r) for _, _, r, m in S]
        malas = [(f, r) for f, r in bien if any(abs(m - q) >= umbral for _, _, q, m in r)]
        print(f"{M.IDI} {os.path.basename(ruta)}: {len(bien)} frases ({len(R) - len(bien)} sin emparejar), {len(S)} sonidos; "
              f"error medio {sum(err) / len(err):.2f} ms; sonidos a {umbral:.0f} ms o más {100 * sum(e >= umbral for e in err) / len(err):.2f} %; "
              f"frases con alguno {100 * len(malas) / len(bien):.1f} %")
        clases = collections.defaultdict(list)
        for _, c, r, m in S: clases[c].append((r, m))
        print("   " + "; ".join(f"{c} {sum(abs(m - r) for r, m in v) / len(v):.2f} ({len(v)})" for c, v in sorted(clases.items(), key=lambda kv: -len(kv[1]))))
        if ver:
            for f, r in malas:
                print(f"   {f[:50]:50} " + " ".join(f"{s}:{q:.0f}/{m:.0f}" for s, _, q, m in r if abs(m - q) >= umbral))


if __name__ == "__main__":
    main()
