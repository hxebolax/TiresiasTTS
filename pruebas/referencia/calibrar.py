"""Compara por clases de cuadro (vocal, fricativas...) mi sintetizador con la referencia."""
import sys, os, subprocess, tempfile, wave, numpy as np
D = os.path.dirname(os.path.abspath(__file__)); RAIZ = os.path.abspath(os.path.join(D, "..", "..")); EVV = os.path.join(RAIZ, "entorno", "referencia", "bin", "evv.exe"); REPRO = os.path.join(RAIZ, "entorno", "referencia", "bin", "reproductor.exe")
LIM = [(0, 400), (400, 800), (800, 1300), (1300, 1900), (1900, 2600), (2600, 3400), (3400, 4300), (4300, 5500)]
def leer(p):
    w = wave.open(p); return np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").astype(float)
def espectro(x, i):
    n = 256; s = x[i:i+n]
    if len(s) < n: return None
    s = np.abs(np.fft.rfft(s * np.hanning(n))) ** 2; f = np.fft.rfftfreq(n, 1 / 11025)
    return np.array([10 * np.log10(s[(f >= a) & (f < b)].sum() + 1e-3) for a, b in LIM])
tot = {}
for texto in sys.argv[1:]:
    with tempfile.TemporaryDirectory() as w:
        k = os.path.join(w, "k.txt"); r = os.path.join(w, "r.wav"); m = os.path.join(w, "m.wav")
        subprocess.run([EVV, "-L", "0x20000", "-o", r, texto], env=dict(os.environ, EVV_KLATT_TAP=k), capture_output=True)
        subprocess.run([REPRO, k, m], check=True)
        rows = [l.split("\t") for l in open(k)]; h = rows[0]; rows = rows[1:]
        g = lambda row, n: int(row[h.index(n)])
        a = leer(r); b = leer(m)
        def clase(row):
            av, af, ah = g(row, "av"), g(row, "af"), g(row, "ah")
            if af >= 55 and av == 0:
                ks = "".join(str(i + 1) for i, n in enumerate(["a1f", "a2f", "a3f", "a4f", "a5f"]) if g(row, n) > 0) + ("b" if g(row, "ab") > 0 else "")
                return "fric" + ks
            if av >= 40 and af == 0 and g(row, "tl") > 0: return "tl%02d" % g(row, "tl")
            if av >= 44 and af == 0: return "voz"
            if av == 0 and af == 0 and ah >= 30: return "asp"
            return None
        cl = [clase(x) for x in rows]
        for i in range(4, len(rows) - 6):
            if cl[i] and all(c == cl[i] for c in cl[i-(1 if cl[i].startswith('tl') else 3):i+(3 if cl[i].startswith('tl') else 6)]):
                ea = espectro(a, i * 55); eb = espectro(b, i * 55)
                if ea is not None and eb is not None: tot.setdefault(cl[i], []).append((ea, eb))
print("clase      n   " + " ".join(f"{x[0]:>5}" for x in LIM))
for c, v in sorted(tot.items()):
    A = np.array([x[0] for x in v]).mean(axis=0); B = np.array([x[1] for x in v]).mean(axis=0)
    print(f"{c:9} {len(v):3} ref " + " ".join(f"{x:5.0f}" for x in A)); print(f"{'':13} mio " + " ".join(f"{x:5.0f}" for x in B)); print(f"{'':13} dif " + " ".join(f"{x:5.1f}" for x in B - A))
