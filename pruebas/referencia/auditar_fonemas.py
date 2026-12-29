"""Audita, sonido por sonido y contexto por contexto, en qué se aparta Tiresias de la referencia.

Uso: IDIOMA=0x20000,es-ES python auditar_fonemas.py [-n frases] [-t contextos] [-f fonema] [-c fichero] [--fino]

Reúne muchas frases (las de `medir_corpus.py`, o las de un fichero con `-c`),
alinea en el tiempo las dos voces y reparte los cuadros de cada segmento en
seis tramos iguales. Con eso calcula, para cada sonido en cada contexto
(sonido anterior, siguiente y si empieza palabra), la diferencia media de cada
parámetro del sintetizador. Escribe los contextos de más a menos peso (número
de apariciones por desviación) con la curva de la referencia y la de Tiresias
en los parámetros que más se apartan, que es justo lo que hay que corregir.

Los ruidos se comparan por su nivel efectivo: la amplitud de la fuente más la
ganancia de cada rama (`n2` a `n5` por los resonadores y `nb` el paso directo).
`-f G,Gh` se queda con esos sonidos y `--fino` separa los contextos por el
sonido exacto en vez de por su clase. Variables: TIRESIAS_CLI, PROCESOS.
"""
import argparse, collections, os, subprocess, tempfile
from concurrent.futures import ProcessPoolExecutor
import numpy as np
import medir_corpus as C
import melodia as M
import quiebres as Q

TRAMOS = 6
PARS = ["f1", "f2", "f3", "f4", "av", "ah", "tl", "fnz", "n2", "n3", "n4", "n5", "nb"]
ESCALA = dict(f1=120.0, f2=250.0, f3=350.0, f4=600.0, av=10.0, ah=14.0, tl=15.0, fnz=120.0, n2=14.0, n3=14.0, n4=14.0, n5=14.0, nb=14.0)
H = "step f0 av oq tl fl di ah af f1 b1 df1 db1 f2 b2 f3 b3 f4 b4 f5 b5 f6 b6 f7 b7 f8 b8 fnp bnp fnz bnz ftp btp ftz btz a1f a2f a3f a4f a5f a6f a7f a8f ab".split()


def tabla(filas, cab, referencia):
    """Matriz de un cuadro cada 5 ms con los parámetros de PARS (más el paso)."""
    ix = {c: k for k, c in enumerate(cab)}
    m = np.array([[float(x or 0) for x in f] for f in filas])
    col = lambda c: m[:, ix[c]]
    af = col("af")
    def ruido(c):
        g = col(c)
        return np.where((af > 0) & (g > 0), np.maximum(af + g - 60.0, 0.0), 0.0)
    out = np.stack([col("f1"), col("f2"), col("f3"), col("f4"), col("av"), col("ah"), col("tl"), col("fnz"),
                    ruido("a2f"), ruido("a3f"), ruido("a4f"), ruido("a5f"), ruido("ab")], axis=1)
    if not referencia:
        return out, np.arange(len(out)) * 5.0
    return out, np.concatenate([[0.0], np.cumsum(col("step"))[:-1]])


def clase(f):
    if f == "#": return "#"
    v = f[0]
    if v in "aɐɑæʌ": return "a"
    if v in "eɛiɪyøœjɥ": return "e"
    if v in "oɔuʊwə": return "o" if v != "ə" else "ə"
    if v in "mnɲŋ": return "N"
    if v in "lʎɫ": return "L"
    if v in "rɾɹʁ": return "R"
    if v in "szʃʒθfvxhçð" and f not in ("ð",): return "S"
    return "T"


def medir(t):
    try:
        runs, _, fr = Q.medir(t, M.COD, ["-s", "50"])
        ref, tr = tabla(fr, H, True)
        with tempfile.TemporaryDirectory() as w:
            f = os.path.join(w, "c.txt")
            subprocess.run([M.CLI, "-i", M.IDI, "--cuadros", f, t], check=True, capture_output=True)
            rows = [l.rstrip("\n").split("\t") for l in open(f)]
        mio, tm = tabla(rows[1:], rows[0], False)
        a, b = M._tabla(fr, M.H), M._tabla(rows[1:], rows[0])
        if len(a) > 1500 or len(b) > 1500 or len(a) < 8 or not 0.55 < len(b) / len(a) < 1.8: return None
        pares = M.camino(a, b)
        suma, cuenta = np.zeros(len(b)), np.zeros(len(b))
        for i, j in pares: suma[j] += i; cuenta[j] += 1
        mapa = suma / np.maximum(cuenta, 1)
        a_ref = lambda ms: float(np.interp(ms / 5.0, np.arange(len(mapa)), mapa)) * 5.0
        fronteras = np.cumsum([0] + [y - x for x, y in runs if y > x]).astype(float)
        filas = C.cli("--segmentos", t)
        # Con el mismo número de segmentos no hace falta alinear.
        propias = [k for k, f in enumerate(filas) if f[1] not in ("Pausa", "Cola")]
        t0, ini = 0.0, []
        for f in filas:
            ini.append(t0)
            if f[1] != "Pausa": t0 += float(f[4])
        ini.append(t0)
        out = []
        for k in propias:
            f = filas[k]
            if f[1] == "Silencio": continue
            x, y = a_ref(ini[k]), a_ref(ini[k + 1])
            x, y = fronteras[np.argmin(np.abs(fronteras - x))], fronteras[np.argmin(np.abs(fronteras - y))]
            if y - x < 8 or abs(x - a_ref(ini[k])) > 35 or abs(y - a_ref(ini[k + 1])) > 35: continue
            def tramos(m, tt, p, q):
                r = []
                for z in range(TRAMOS):
                    i0, i1 = p + (q - p) * z / TRAMOS, p + (q - p) * (z + 1) / TRAMOS
                    s = np.linspace(i0, i1, 5, endpoint=False) + (i1 - i0) / 10
                    n = np.clip(np.searchsorted(tt, s, side="right") - 1, 0, len(m) - 1)
                    r.append(m[n].mean(axis=0))
                return np.array(r)
            ant = filas[k - 1][0] if k and filas[k - 1][1] not in ("Pausa", "Cola", "Silencio") else "#"
            sig = filas[k + 1][0] if filas[k + 1][1] not in ("Pausa", "Cola", "Silencio") else "#"
            out.append((f[0], ant, sig, f[5] == "p", int(f[2]), tramos(ref, tr, x, y), tramos(mio, tm, ini[k], ini[k + 1]), y - x, ini[k + 1] - ini[k]))
        return t, out
    except Exception as e:
        return str(e)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("-n", type=int, default=400)
    p.add_argument("-t", type=int, default=30)
    p.add_argument("-f", default="")
    p.add_argument("-c")
    p.add_argument("--fino", action="store_true")
    p.add_argument("--resumen", action="store_true", help="solo la cifra global y por parámetro")
    a = p.parse_args()
    frases = [l.split("|")[0].strip() for l in open(a.c, encoding="utf-8") if l.strip() and l[0] != "#"][: a.n] if a.c else C.corpus(M.IDI, a.n)
    with ProcessPoolExecutor(int(os.environ.get("PROCESOS", "12"))) as ex:
        res = [r for r in ex.map(medir, frases, chunksize=4)]
    malas = [r for r in res if isinstance(r, str)]
    res = [r for r in res if isinstance(r, tuple)]
    esc = np.array([ESCALA[c] for c in PARS])
    grupos = collections.defaultdict(list)
    for t, segs in res:
        for fon, ant, sig, ini, ac, x, y, dx, dy in segs:
            k = (fon, ant if a.fino else clase(ant), sig if a.fino else clase(sig), ini)
            grupos[k].append((x, y, dx, dy, t))
    total = np.concatenate([[np.abs(x - y).mean(axis=0) / esc for x, y, *_ in g] for g in grupos.values()])
    print(f"{M.IDI}: {len(res)} frases, {len(malas)} errores {malas[:1]}; {len(total)} segmentos; desviación media {total.mean():.3f}")
    print("  por parámetro: " + "  ".join(f"{c} {v:.2f}" for c, v in zip(PARS, total.mean(axis=0))))
    if a.resumen: return
    filtro = set(filter(None, a.f.split(",")))
    orden = []
    for k, g in grupos.items():
        if filtro and k[0] not in filtro: continue
        X, Y = np.mean([z[0] for z in g], axis=0), np.mean([z[1] for z in g], axis=0)
        d = np.abs(X - Y).mean(axis=0) / esc
        orden.append((len(g) * d.sum(), k, g, X, Y, d))
    orden.sort(key=lambda z: -z[0])
    suma = sum(z[0] for z in orden)
    for peso, k, g, X, Y, d in orden[: a.t]:
        dx, dy = np.mean([z[2] for z in g]), np.mean([z[3] for z in g])
        print(f"\n[{k[0]}] tras {k[1]} ante {k[2]}{' (empieza palabra)' if k[3] else ''}: {len(g)} veces, {100 * peso / suma:.1f} % del total; dura {dx:.0f} / {dy:.0f} ms; p. ej. «{g[0][4][:50]}»")
        for c in np.argsort(-d)[:5]:
            if d[c] < 0.12: break
            print(f"    {PARS[c]:4s} ref " + " ".join(f"{v:5.0f}" for v in X[:, c]) + "   mío " + " ".join(f"{v:5.0f}" for v in Y[:, c]))


if __name__ == "__main__":
    main()
