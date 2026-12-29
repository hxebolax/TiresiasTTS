"""Ordena palabras por lo que se desvían los parámetros de Tiresias de los de la referencia.

Alinea en el tiempo (DTW) los cuadros de ambos motores para cada palabra y
mide la distancia media en formantes y amplitudes. Sirve para encontrar qué
sonidos o contextos conviene revisar.

Uso: python pruebas/referencia/desviacion.py fichero_de_frases.txt [n_palabras]
"""
import os, re, subprocess, sys, tempfile
import numpy as np
import quiebres as Q

D = os.path.dirname(os.path.abspath(__file__))
CLI = os.path.abspath(os.path.join(D, "..", "..", "target", "release", "tiresias-cli.exe"))
CLI = os.environ.get("TIRESIAS_CLI", CLI)
COD, IDI = os.environ.get("IDIOMA", "0x20000,es-ES").split(",")
H = "step f0 av oq tl fl di ah af f1 b1 df1 db1 f2 b2 f3 b3 f4 b4 f5 b5".split()
COLS = ["f1", "f2", "f3", "av", "af", "ah"]
ESC = np.array([150.0, 300.0, 400.0, 12.0, 12.0, 12.0])

def cuadros_ref(t):
    _, _, fr = Q.medir(t, COD)
    # Algunos idiomas de la referencia entregan un cuadro por milisegundo:
    # se toma uno de cada 5 ms para comparar con la misma cadencia.
    filas, t, sig = [], 0.0, 0.0
    for r in fr:
        d = dict(zip(H, r))
        if t >= sig:
            filas.append([float(d[c]) for c in COLS])
            sig += 5.0
        t += float(d["step"])
    m = np.array(filas)
    # La referencia añade unos 400 ms de silencio final que no forman parte del habla.
    k = len(m)
    while k > 1 and m[k - 1, 3] == 0 and m[k - 1, 4] == 0 and m[k - 1, 5] == 0:
        k -= 1
    return m[:k]

def cuadros_mio(t):
    with tempfile.TemporaryDirectory() as w:
        f = os.path.join(w, "c.txt")
        subprocess.run([CLI, "-i", IDI, "--cuadros", f, t], check=True, capture_output=True)
        rows = [l.rstrip("\n").split("\t") for l in open(f)]
    return np.array([[float(dict(zip(rows[0], r))[c]) for c in COLS] for r in rows[1:]])

def dtw(a, b):
    n, m = len(a), len(b)
    d = np.full((n + 1, m + 1), np.inf); d[0, 0] = 0
    for i in range(1, n + 1):
        ci = np.abs((b - a[i - 1]) / ESC).mean(axis=1)
        for j in range(1, m + 1):
            d[i, j] = ci[j - 1] + min(d[i - 1, j], d[i, j - 1], d[i - 1, j - 1])
    return d[n, m] / (n + m)

texto = open(sys.argv[1], encoding="utf-8").read()
palabras = sorted({w.lower() for w in re.findall(r"[a-záéíóúüñàèìòùâêîôûäößçãõœ]{3,}", texto, re.I)})
if "--frases" in sys.argv:
    sys.argv.remove("--frases")
    palabras = [l.split("|")[0].strip() for l in texto.splitlines() if l.strip() and not l.startswith("#")]
tope = int(sys.argv[2]) if len(sys.argv) > 2 else 400
res = []
for w in palabras[:tope]:
    try:
        a = cuadros_ref(w); b = cuadros_mio(w)
        if len(a) and len(b):
            res.append((dtw(a, b), len(a) * 5, len(b) * 5, w))
    except Exception:
        pass
res.sort(reverse=True)
print(f"{len(res)} palabras; desviación media {np.mean([r[0] for r in res]):.3f}; mediana {np.median([r[0] for r in res]):.3f}")
for c, da, db, w in res[:40]:
    print(f"{c:.3f}  ref {da:4d} ms  mío {db:4d} ms  {w}")
