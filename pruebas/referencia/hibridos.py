"""Averigua qué parte de la voz se entiende peor que en la referencia.

Uso: python hibridos.py de-DE [-n 100] [ref f0 formantes voz ruido todo tiempo ...]

Mezcla cuadros de la referencia y de Tiresias, los pasa todos por el
sintetizador de Tiresias (`reproductor`) y puntúa cada mezcla con el mismo
reconocedor que `pruebas/comprension.py`:

- `ref`: todo de la referencia;
- `f0`, `formantes`, `voz`, `ruido`: la referencia con ese grupo de Tiresias;
- `sin_f0`, `sin_formantes`...: Tiresias con ese grupo de la referencia;
- `todo`: todos los grupos de Tiresias, con los tiempos de la referencia;
- `tiempo`: Tiresias tal cual, con sus propias duraciones.

La mezcla en que la nota se dispara señala el grupo que hay que afinar. Con
`--palabras` lista las palabras en que más pierde cada mezcla.
"""
import argparse, os, subprocess, sys, tempfile
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path
import numpy as np

AQUI = Path(__file__).resolve().parent
sys.path[:0] = [str(AQUI), str(AQUI.parent)]
import comprension as K  # noqa: E402
import melodia as M  # noqa: E402
import quiebres as Q  # noqa: E402

REPRODUCTOR = K.RAIZ / "entorno" / "referencia" / "bin" / "reproductor.exe"
GRUPOS = {
    "f0": ["f0"],
    "formantes": "f1 f2 f3 f4 f5".split(),
    "anchos": "b1 b2 b3 b4 fnz".split(),
    "voz": "av oq tl di ah".split(),
    "ruido": "af a1f a2f a3f a4f a5f ab".split(),
}


def cada5(filas, cab):
    """Un cuadro cada 5 ms, sin el silencio final."""
    st = cab.index("step"); out, t, sig = [], 0.0, 0.0
    for r in filas:
        if t >= sig: out.append(r); sig += 5.0
        t += float(r[st])
    ix = [cab.index(c) for c in ("av", "ah", "af")]
    while len(out) > 1 and all(float(out[-1][i]) == 0 for i in ix): out.pop()
    return out


def mezclas(a):
    texto, cod, idi, cli, vel, cuales, carpeta, n = a
    _, _, fr = Q.medir(texto, cod, ["-s", str(vel)])
    with tempfile.TemporaryDirectory() as w:
        kt = os.path.join(w, "k.txt")
        subprocess.run([Q.evv(cod), "-L", cod, "-s", str(vel), "-o", os.path.join(w, "x.wav"), texto.encode("cp1252", "replace").decode("cp1252")],
                       env=dict(os.environ, EVV_KLATT_TAP=kt), capture_output=True)
        cab = open(kt).readline().rstrip("\n").split("\t")
        f = os.path.join(w, "c.txt")
        subprocess.run([cli, "-i", idi, "-p", f"velocidad={vel}", "--cuadros", f, texto], check=True, capture_output=True)
        mias = [l.rstrip("\n").split("\t") for l in open(f)]
    cm = mias[0]; ref, mio = cada5(fr, cab), cada5(mias[1:], cm)
    A = np.array([[float(r[cab.index(c)]) for c in M.COLS] for r in ref]); B = np.array([[float(r[cm.index(c)]) for c in M.COLS] for r in mio])
    pares = np.array(M.camino(A, B)); cuenta = np.maximum(np.bincount(pares[:, 0], minlength=len(A)), 1)
    mapa = np.rint(np.bincount(pares[:, 0], weights=pares[:, 1], minlength=len(A)) / cuenta).astype(int)
    salen = []
    for m in cuales:
        if m == "tiempo":
            # Los cuadros de Tiresias, completados con las columnas que no usa.
            filas = [list(ref[0]) for _ in mio]; de = range(len(mio)); grupos = list(GRUPOS)
        else:
            filas = [list(r) for r in ref]; de = mapa
            grupos = {"ref": [], "todo": list(GRUPOS)}.get(m) if m in ("ref", "todo") else [g for g in GRUPOS if (g != m[4:] if m.startswith("sin_") else g == m)]
        for r, j in zip(filas, de):
            r[cab.index("step")] = "5"
            for g in grupos:
                for c in GRUPOS[g]: r[cab.index(c)] = mio[j][cm.index(c)]
        k, wav = os.path.join(carpeta, f"{m}_{n}.k"), os.path.join(carpeta, f"{m}_{n}.wav")
        # Un poco de silencio al final, como en las dos voces.
        cola = list(filas[-1])
        for c in ("av", "ah", "af"): cola[cab.index(c)] = "0"
        open(k, "w").write("\n".join("\t".join(r) for r in [cab] + filas + [cola] * 40) + "\n")
        subprocess.run([str(REPRODUCTOR), k, wav, "22050"], check=True, capture_output=True); os.unlink(k)
        salen.append(wav)
    return salen


def principal():
    p = argparse.ArgumentParser(); p.add_argument("idioma"); p.add_argument("cuales", nargs="*")
    p.add_argument("-n", type=int, default=100); p.add_argument("-s", type=int, default=50); p.add_argument("--palabras", action="store_true")
    p.add_argument("--cli", default=os.environ.get("TIRESIAS_CLI", str(K.I.CLI)))
    a = p.parse_args(); cuales = a.cuales or ["ref", "f0", "formantes", "anchos", "voz", "ruido", "todo", "tiempo"]
    frases = K.frases_sin_sentido(a.idioma, a.n)
    with tempfile.TemporaryDirectory() as w:
        with ProcessPoolExecutor(20) as ex:
            R = list(ex.map(mezclas, [(t, K.I.COD[a.idioma], a.idioma, a.cli, a.s, cuales, w, n) for n, t in enumerate(frases)]))
        juez = K.Puntuador(a.idioma); primera = None
        with ThreadPoolExecutor(juez.obreros) as ex:
            for k, m in enumerate(cuales):
                res = list(ex.map(lambda n: juez.palabras(Path(R[n][k]), frases[n]), range(len(frases)))); notas = np.array([K.nota(r) for r in res])
                if primera is None: primera = (res, notas)
                d = notas - primera[1]
                print(f"{a.idioma} {m:14s} nota {notas.mean():6.1f}  diferencia {d.mean():+6.1f} ± {d.std(ddof=1) / len(d) ** .5:.1f}", flush=True)
                if a.palabras and k:
                    peor = sorted(((y[1] - x[1], x[0], f) for f, r, r0 in zip(frases, res, primera[0]) for x, y in zip(r, r0)), reverse=True)[:15]
                    print("    " + "; ".join(f"{p} {d:.1f} ({f})" for d, p, f in peor))


if __name__ == "__main__":
    principal()
