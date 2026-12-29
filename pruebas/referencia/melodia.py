"""Mide cuánto se aparta la melodía (f0) de Tiresias de la de la referencia.

Uso: melodia.py [-s velocidad] [-p tono] [-P inflexion] [-v] [-c corpus.txt] [frase...]

Sin opciones recorre `melodia_corpus.txt` en cuatro condiciones (velocidad 50 y
104, con tono 65 e inflexión 30 y 35, escala clásica) y da, para cada una:

- el error cuadrático medio del f0 en semitonos (media de las frases y global),
- el sesgo medio (semitonos; positivo = Tiresias más agudo),
- la diferencia media, en Hz, del f0 con que acaba la voz de cada frase y
  cuántas frases acaban dentro de +-5 Hz.

Los cuadros de ambos motores se alinean en el tiempo (DTW) usando los
formantes y las amplitudes, no el f0, de modo que las diferencias de duración
no cuentan y las de melodía sí. Solo se comparan los cuadros con voz en los dos.
Con -v lista las frases de peor a mejor. Con frases en la línea de órdenes mide
solo esas. Variables: TIRESIAS_CLI e IDIOMA=<código referencia>,<código Tiresias>.
"""
import math, os, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import quiebres as Q

D = os.path.dirname(os.path.abspath(__file__))
CLI = os.environ.get("TIRESIAS_CLI", os.path.abspath(os.path.join(D, "..", "..", "target", "release", "tiresias-cli.exe")))
COD, IDI = os.environ.get("IDIOMA", "0x20000,es-ES").split(",")
H = "step f0 av oq tl fl di ah af f1 b1 df1 db1 f2 b2 f3 b3 f4 b4 f5 b5".split()
COLS = ["f0", "f1", "f2", "f3", "av", "af", "ah"]
ESC = np.array([150.0, 300.0, 400.0, 12.0, 12.0, 12.0])


def _tabla(filas, cab):
    ix = [cab.index(c) for c in COLS]
    ist = cab.index("step") if "step" in cab else None
    out, t, sig = [], 0.0, 0.0
    for r in filas:
        if t >= sig:
            out.append([float(r[i]) for i in ix])
            sig += 5.0
        t += float(r[ist]) if ist is not None else 5.0
    m = np.array(out) if out else np.zeros((0, len(COLS)))
    k = len(m)
    while k > 1 and m[k - 1, 4] == 0 and m[k - 1, 5] == 0 and m[k - 1, 6] == 0:
        k -= 1
    return m[:k]


def cuadros(texto, vel, tono, infl):
    """Cuadros cada 5 ms (f0 en décimas de Hz, f1, f2, f3, av, af, ah) de la referencia y de Tiresias."""
    # En francés las dos voces hablan cuatro puntos más agudo (`Rasgos::tono`).
    agudo = 4 if int(COD, 16) >> 16 == 3 else 0
    _, _, fr = Q.medir(texto, COD, ["-s", str(vel), "-p", str(tono + agudo), "-P", str(infl)])
    ref = _tabla(fr, H)
    with tempfile.TemporaryDirectory() as w:
        f = os.path.join(w, "c.txt")
        subprocess.run([CLI, "-i", IDI, "-p", f"velocidad={vel}", "-p", f"tono={50 + tono - 65}", "-p", f"entonacion={50 + infl - 30}", "--cuadros", f, texto], check=True, capture_output=True)
        rows = [l.rstrip("\n").split("\t") for l in open(f)]
    return ref, _tabla(rows[1:], rows[0])


def camino(a, b):
    """Alineación temporal (DTW) por formantes y amplitudes; devuelve pares (i, j)."""
    n, m = len(a), len(b)
    A, B = a[:, 1:] / ESC, b[:, 1:] / ESC
    c = np.abs(A[:, None, :] - B[None, :, :]).mean(axis=2)
    d = np.full((n + 1, m + 1), np.inf)
    d[0, 0] = 0
    for i in range(1, n + 1):
        fila, ant = d[i], d[i - 1]
        ci = c[i - 1]
        for j in range(1, m + 1):
            x = ant[j - 1]
            if ant[j] < x: x = ant[j]
            if fila[j - 1] < x: x = fila[j - 1]
            fila[j] = ci[j - 1] + x
    i, j, pares = n, m, []
    while i > 0 and j > 0:
        pares.append((i - 1, j - 1))
        k = np.argmin((d[i - 1, j - 1], d[i - 1, j], d[i, j - 1]))
        if k == 0: i -= 1; j -= 1
        elif k == 1: i -= 1
        else: j -= 1
    return pares[::-1]


def medir(texto, vel, tono, infl):
    """(suma de cuadrados en st, suma en st, n, f0 final ref, f0 final mío)."""
    ref, mio = cuadros(texto, vel, tono, infl)
    if not len(ref) or not len(mio):
        return None
    s2 = s1 = 0.0
    n = 0
    for i, j in camino(ref, mio):
        if ref[i, 4] > 0 and mio[j, 4] > 0 and ref[i, 0] > 0 and mio[j, 0] > 0:
            st = 12.0 * math.log2(mio[j, 0] / ref[i, 0])
            s2 += st * st; s1 += st; n += 1
    vr = ref[ref[:, 4] > 0, 0]; vm = mio[mio[:, 4] > 0, 0]
    if n == 0 or not len(vr) or not len(vm):
        return None
    return s2, s1, n, vr[-1] / 10.0, vm[-1] / 10.0


def corpus(fichero):
    return [l.split("|")[0].strip() for l in open(fichero, encoding="utf-8") if l.strip() and not l.startswith("#")]


def informe(frases, vel, tono, infl, detalle=False):
    with ThreadPoolExecutor(max_workers=8) as ex:
        res = list(ex.map(lambda t: medir(t, vel, tono, infl), frases))
    filas = [(math.sqrt(r[0] / r[2]), r[1] / r[2], r[4] - r[3], t) for t, r in zip(frases, res) if r]
    S2 = sum(r[0] for r in res if r); S1 = sum(r[1] for r in res if r); N = sum(r[2] for r in res if r)
    fin = [abs(f[2]) for f in filas]
    print(f"velocidad {vel:3d} tono {tono} inflexión {infl}: {len(filas)} frases; "
          f"ECM medio {np.mean([f[0] for f in filas]):.2f} st (global {math.sqrt(S2 / N):.2f}); sesgo {S1 / N:+.2f} st; "
          f"final: dif. media {np.mean(fin):.1f} Hz, dentro de 5 Hz {sum(1 for x in fin if x <= 5)}/{len(fin)}")
    if detalle:
        for e, s, f, t in sorted(filas, reverse=True):
            print(f"  {e:5.2f} st  sesgo {s:+5.2f}  final {f:+6.1f} Hz  {t}")
    return filas


if __name__ == "__main__":
    a = sys.argv[1:]
    cond, detalle, fichero = {}, False, os.path.join(D, "melodia_corpus.txt")
    while a and a[0].startswith("-"):
        if a[0] == "-v": detalle = True; a = a[1:]
        elif a[0] == "-c": fichero = a[1]; a = a[2:]
        elif a[0] in ("-s", "-p", "-P"): cond[a[0]] = int(a[1]); a = a[2:]
        else: raise SystemExit("opción desconocida " + a[0])
    frases = a or corpus(fichero)
    if cond:
        informe(frases, cond.get("-s", 50), cond.get("-p", 65), cond.get("-P", 30), detalle)
    else:
        for vel in (50, 104):
            for infl in (30, 35):
                informe(frases, vel, 65, infl, detalle)
