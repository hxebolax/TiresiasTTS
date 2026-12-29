"""Compara dos WAV por bandas (dB) y por tramos de 20 ms."""
import sys, wave, numpy as np
def leer(p):
    w = wave.open(p); fm = w.getframerate(); x = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").astype(float); return fm, x
def bandas(x, fm):
    n = 256; h = np.hanning(n); out = []
    for i in range(0, len(x) - n, 128):
        s = np.abs(np.fft.rfft(x[i:i+n] * h)) ** 2
        f = np.fft.rfftfreq(n, 1 / fm)
        out.append([10 * np.log10(s[(f >= a) & (f < b)].sum() + 1e-3) for a, b in LIM])
    return np.array(out)
LIM = [(0, 400), (400, 800), (800, 1300), (1300, 1900), (1900, 2600), (2600, 3400), (3400, 4300), (4300, 5500)]
fa, a = leer(sys.argv[1]); fb, b = leer(sys.argv[2])
n = min(len(a), len(b)); a = a[:n]; b = b[:n]
print(f"muestras {n}  pico {abs(a).max():.0f} / {abs(b).max():.0f}  rms {np.sqrt((a**2).mean()):.0f} / {np.sqrt((b**2).mean()):.0f}")
A = bandas(a, fa); B = bandas(b, fb)
act = (A.max(axis=1) > 55) & (B.max(axis=1) > 20)
d = (B - A)[act]
print("bandas Hz   :", " ".join(f"{x[0]:>5}" for x in LIM))
print("dif media dB:", " ".join(f"{x:5.1f}" for x in d.mean(axis=0)))
print("dif |abs| dB:", " ".join(f"{x:5.1f}" for x in np.abs(d).mean(axis=0)))
if len(sys.argv) > 3:
    for i in range(0, len(A), 4):
        print(f"{i*128*1000//fa:5d} ms  ref " + " ".join(f"{x:4.0f}" for x in A[i]) + "  | mio " + " ".join(f"{x:4.0f}" for x in B[i]))
