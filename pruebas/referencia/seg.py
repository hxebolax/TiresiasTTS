"""Resumen por segmento de los puntos de quiebre de la referencia (solo medición)."""
import sys, quiebres as Q
ORDEN = "f1 f2 f3 f4 f5 b1 b2 b3 b4 b5 av ah af a1f a2f a3f a4f a5f ab fnp fnz tl oq di".split()
def resumen(texto, idioma="0x20000", extra=(), solo=None):
    runs, gaps, frames = Q.medir(texto, idioma, extra)
    runs = [r for r in runs if r[1] > r[0]]
    print(f"== {texto}: " + " ".join(str(b - a) for a, b in runs))
    ult = {}
    for n, (a, b) in enumerate(runs):
        if solo is not None and n not in solo: 
            for par in ORDEN:
                for at, span, v0, v1 in gaps.get(par, []):
                    if a <= at < b: ult[par] = v1
            continue
        partes = []
        for par in ORDEN:
            L = [g for g in gaps.get(par, []) if a <= g[0] < b and g[1] > 0]
            s = []
            for at, span, v0, v1 in L:
                if v0 == v1 and ult.get(par) == v0: 
                    continue
                ini = "" if ult.get(par) == v0 else f"{v0}"
                s.append(f"{at-a}+{span}:{ini}>{v1}" if v0 != v1 else f"{at-a}+{span}:={v0}")
                ult[par] = v1
            if s: partes.append(f"{par}[" + " ".join(s) + "]")
        print(f"  #{n} {b-a:3d}ms " + " ".join(partes))
if __name__ == "__main__":
    args = sys.argv[1:]; idioma = "0x20000"; extra = []; solo = None
    while args and args[0].startswith("-"):
        if args[0] == "-L": idioma = args[1]
        elif args[0] == "-n": solo = {int(x) for x in args[1].split(",")}
        else: extra += args[:2]
        args = args[2:]
    for t in args: resumen(t, idioma, extra, solo)
