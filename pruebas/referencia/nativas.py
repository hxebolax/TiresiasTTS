"""Mide cómo hablan de verdad el catalán, el gallego y el euskera, con grabaciones libres (OpenSLR 69, 76 y 77).

Uso: python -I nativas.py ca-ES medidas.json [frases] [--voces m|f|mf]
     python -I nativas.py --resumen medidas.json [...]

Para esos idiomas no hay voz de referencia. Este programa dice cada frase con Tiresias, la
casa con la grabación (alineación dinámica de sus espectros) y así sabe dónde empieza y acaba
cada sonido en boca de un hablante. De cada uno guarda lo que dura, el tono y, en las vocales, los
dos primeros formantes a media altura. `--resumen` da las medianas por sonido, con las vocales
llevadas a la escala de la voz de Tiresias. Las grabaciones se leen de los ZIP de
`adjuntos/voces_libres`, sin descomprimirlas. Variables: TIRESIAS_CLI, PROCESOS.
"""
import collections, io, json, os, subprocess, sys, tempfile, zipfile
from concurrent.futures import ProcessPoolExecutor

os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")
import numpy as np  # noqa: E402
import soundfile as sf  # noqa: E402
from scipy.fft import dct  # noqa: E402
from scipy.signal import resample_poly  # noqa: E402

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(os.path.dirname(AQUI))
CLI = os.environ.get("TIRESIAS_CLI", os.path.join(RAIZ, "target", "release", "tiresias-cli.exe"))
VOCES = os.path.join(RAIZ, "adjuntos", "voces_libres")
CARPETA = {"ca": ("slr69_ca", "ca_es"), "eu": ("slr76_eu", "eu_es"), "gl": ("slr77_gl", "gl_es")}
FS, PASO = 16000, 80  # 5 ms


def filtros(n=30, nfft=512):
    mel = lambda f: 2595 * np.log10(1 + f / 700); hz = lambda m: 700 * (10 ** (m / 2595) - 1)
    c = hz(np.linspace(mel(80), mel(7600), n + 2)); f = np.arange(nfft // 2 + 1) * FS / nfft
    return np.maximum(0, np.minimum((f - c[:-2, None]) / (c[1:-1] - c[:-2])[:, None], (c[2:, None] - f) / (c[2:] - c[1:-1])[:, None]))


MEL, VENTANA = filtros(), np.hamming(400)


def rasgos(x):
    """Coeficientes cepstrales cada 5 ms, con su variación, igualados en media y anchura."""
    x = np.append(x[0], x[1:] - 0.97 * x[:-1]); x = np.pad(x, (200, 200))
    k = np.arange(0, len(x) - 400, PASO)
    e = np.abs(np.fft.rfft(x[k[:, None] + np.arange(400)] * VENTANA, 512)) ** 2
    c = dct(np.log(e @ MEL.T + 1e-7), axis=1, norm="ortho")[:, :13]
    voz = c[:, 0] > np.quantile(c[:, 0], 0.95) - 12
    c = (c - c[voz].mean(axis=0)) / (c[voz].std(axis=0) + 1e-6); c[:, 0] = np.clip(c[:, 0], -4, 2)
    d = np.zeros_like(c); d[3:-3] = (c[6:] - c[:-6]) / 2
    return np.concatenate([c, d], axis=1)


def casar(A, B):
    """Cuadro de B (nuestra voz) que toca a cada cuadro de A (la grabación)."""
    n, m = len(A), len(B)
    cos = np.sqrt(np.maximum(0, (A ** 2).sum(1)[:, None] + (B ** 2).sum(1)[None] - 2 * A @ B.T))
    pen = (0.6, 0.0, 0.3, 0.8, 1.4)
    D = np.full(m, 1e9); D[:3] = cos[0, :3]; V = np.zeros((n, m), np.int8)
    for i in range(1, n):
        O = np.stack([np.concatenate([np.full(k, 1e9), D[:m - k]]) + p for k, p in enumerate(pen)])
        v = O.argmin(axis=0); V[i] = v; D = O[v, np.arange(m)] + cos[i]
    j = m - 1 - int(np.argmin(D[::-1][:12])); coste = D[j] / n; out = np.zeros(n, int)
    for i in range(n - 1, -1, -1): out[i] = j; j = max(0, j - int(V[i, j]))
    return out, float(coste)


def burg(x, orden):
    f, b, a = x[1:].copy(), x[:-1].copy(), np.array([1.0])
    for _ in range(orden):
        k = -2 * (f @ b) / (f @ f + b @ b + 1e-12)
        a = np.append(a, 0) + k * np.append(a, 0)[::-1]
        f, b = (f + k * b)[1:], (b + k * f)[:-1]
    return a


def formantes(x, fs, mujer):
    """F1 y F2 de un trozo de vocal, o `None` si no se ven claros."""
    tope = 11000 if mujer else 10000
    y = resample_poly(x, tope // 100, fs // 100); y = np.append(y[0], y[1:] - 0.97 * y[:-1]) * np.hanning(len(y))
    r = np.roots(burg(y, 10)); r = r[r.imag > 0]
    f = np.angle(r) * tope / 2 / np.pi; b = -np.log(np.abs(r)) * tope / np.pi
    F = sorted(q for q, w in zip(f, b) if 200 < q < 4000 and w < 500)
    return (F[0], F[1]) if len(F) >= 2 and F[0] < 1100 and F[1] < 3000 else None


def tono(x, fs, mujer):
    """Tono de un trozo de unos 40 ms por autocorrelación, o 0 si no es sonoro."""
    x = x - x.mean(); n = len(x); e = np.fft.rfft(x * np.hanning(n), 2 * n); a = np.fft.irfft(np.abs(e) ** 2)[:n]
    if a[0] <= 0: return 0.0
    v = np.fft.irfft(np.abs(np.fft.rfft(np.hanning(n), 2 * n)) ** 2)[:n]; a = a / a[0] / np.maximum(v / v[0], 0.05)
    lo, hi = int(fs / (400 if mujer else 260)), min(int(fs / (120 if mujer else 65)), int(n * 0.8))
    k = lo + int(np.argmax(a[lo:hi]))
    return fs / k if a[k] > 0.5 else 0.0


def una(a):
    idioma, ruta, nombre, texto = a; mujer = "f" in nombre[:3]
    try:
        x, fs = sf.read(io.BytesIO(zipfile.ZipFile(ruta).read(nombre + ".wav")))
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "a.wav"); b = lambda *o: subprocess.run([CLI, "-i", idioma, "-p", "frecuencia_muestreo=16000", *o, texto], capture_output=True)
            b("-o", f); y, fy = sf.read(f); S = [l.split("\t") for l in b("--segmentos").stdout.decode("utf-8", "replace").splitlines()]
    except Exception as e: return f"{type(e).__name__}"
    if fy != FS: y = resample_poly(y, FS // 50, fy // 50)
    z = resample_poly(x, 1, fs // FS) if fs % FS == 0 else resample_poly(x, FS // 50, fs // 50)
    e = np.convolve(z ** 2, np.ones(400) / 400, "same"); q = np.flatnonzero(e > e.max() * 2e-3)
    ini, fin = max(0, q[0] - 400), min(len(z), q[-1] + 400); z = z[ini:fin]
    A, B = rasgos(z), rasgos(y); J, coste = casar(A, B)
    # Instante de la grabación en que empieza cada sonido.
    t, bordes = 0.0, []
    for s in S:
        if len(s) < 5: continue
        bordes.append((s, t)); t += float(s[4])
    if abs(t / 1000 - len(y) / FS) > 0.25: return "no cuadran los tiempos"
    donde = lambda ms: ini / FS * 1000 + 5 * float(np.searchsorted(J, ms / 5))
    out, X = [], x.copy()
    for s, t0 in bordes:
        if len(s) < 9: out.append([s[0], round(donde(t0)), round(donde(t0 + float(s[4])))]); continue
        a0, a1 = donde(t0), donde(t0 + float(s[4])); c = (a0 + a1) / 2; w = [s[0], round(a0), round(a1), s[-1], round(float(s[4]), 1)]
        trozo = lambda ms: X[max(0, int((c - ms / 2) * fs / 1000)):int((c + ms / 2) * fs / 1000)]
        if s[1] in ("Vocal", "Deslizada") and a1 - a0 > 25:
            F = formantes(trozo(30), fs, mujer); w += [round(v) for v in F] if F else [0, 0]; w.append(round(tono(trozo(45), fs, mujer), 1))
        out.append(w)
    return [nombre, texto, round(coste, 2), out]


def medir(idioma, salida, n, que):
    c, p = CARPETA[idioma[:2]]; L = []
    for g, largo in (("m", "male"), ("f", "female")):
        ruta = os.path.join(VOCES, c, f"{p}_{largo}.zip"); lista = os.path.join(VOCES, c, f"line_index_{largo}.tsv")
        if g in que and os.path.exists(ruta):
            for l in open(lista, encoding="utf-8"):
                k, t = l.rstrip("\n").split("\t")[:2]
                if not any(x.isdigit() for x in t): L.append((idioma, ruta, k.strip(), t.strip()))
    np.random.default_rng(1).shuffle(L); L = [tuple(x) for x in L[:n]]
    with ProcessPoolExecutor(int(os.environ.get("PROCESOS", "12"))) as ex: R = list(ex.map(una, L, chunksize=8))
    ok = [r for r in R if isinstance(r, list)]; ok.sort(key=lambda r: r[2]); json.dump(ok, open(salida, "w", encoding="utf-8"), ensure_ascii=False)
    print(f"{idioma}: {len(ok)} frases medidas de {len(L)}; coste {np.quantile([r[2] for r in ok], (.1, .5, .9)).round(2)}; {dict(collections.Counter(r for r in R if isinstance(r, str)))}")


def resumen(rutas):
    for ruta in rutas:
        R = json.load(open(ruta, encoding="utf-8")); R = R[:int(len(R) * 0.7)]  # las peor casadas no cuentan
        V = collections.defaultdict(lambda: collections.defaultdict(list)); D = collections.defaultdict(list); T = collections.defaultdict(list)
        for nombre, _, _, L in R:
            for w in L:
                if len(w) < 5: continue
                ctx = [int(x) for x in w[3].split(",")]; k = w[0] + ("'" if ctx[8] == 1 else "")
                if w[2] - w[1] > 15: D[k].append(w[2] - w[1]); T[k].append(w[4])
                if len(w) > 6 and w[5]: V[nombre[:9]][k].append((w[5], w[6]))
        # Cada hablante se lleva a nuestra escala con sus «i», «a» y «u» tónicas.
        ancla = {"i'": (280, 2100), "a'": (660, 1450), "u'": (300, 800)}; M = collections.defaultdict(list)
        for h, v in V.items():
            if any(len(v[k]) < 5 for k in ancla): continue
            med = {k: np.median(np.array(x), axis=0) for k, x in v.items() if len(x) >= 3}
            for f in (0, 1):
                a = np.polyfit([np.log(med[k][f]) for k in ancla], [np.log(ancla[k][f]) for k in ancla], 1)
                for k, x in med.items(): M[k, f].append((np.exp(np.polyval(a, np.log(x[f]))), len(v[k])))
        print("==", os.path.basename(ruta), len(R), "frases,", len(V), "voces"); med = lambda L: np.average([x for x, _ in L], weights=[min(n, 30) for _, n in L])
        for k in sorted(D, key=lambda k: -len(D[k])):
            f = f"  F1 {med(M[k, 0]):.0f} F2 {med(M[k, 1]):.0f}" if (k, 0) in M else ""
            print(f"  {k} {len(D[k])}: dura {np.median(D[k]):.0f} ms, la nuestra {np.median(T[k]):.0f}{f}")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    a = sys.argv[1:]; que = "mf"
    if "--voces" in a: k = a.index("--voces"); que = a[k + 1]; del a[k:k + 2]
    if a[0] == "--resumen": resumen(a[1:])
    else: medir(a[0], a[1], int(a[2]) if len(a) > 2 else 10 ** 6, que)
