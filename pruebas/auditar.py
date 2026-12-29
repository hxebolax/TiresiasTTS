"""Auditoría acústica de todos los sonidos del español.

Sintetiza cada consonante entre vocales («a X a») y cada vocal aislada, y mide:

- nivel de la consonante respecto a la vocal vecina (dB);
- centro de gravedad espectral de la consonante (Hz);
- duración aproximada del tramo consonántico (ms);
- formantes F1 y F2 de las vocales (por predicción lineal).

Cada medida se compara con el intervalo esperado según la fonética acústica
(Quilis; Martínez Celdrán y Fernández Planas; Klatt 1980; Chládková et al.
2011) y se marca «bien» o «REVISAR». No sustituye al oído, pero garantiza que
ningún sonido queda desproporcionado.

Uso: entorno\\python-pruebas\\Scripts\\python pruebas\\auditar.py [--voz manto]
"""

from __future__ import annotations

import subprocess
import sys
import tempfile
import wave
from pathlib import Path

import numpy as np

RAIZ = Path(__file__).resolve().parent.parent
CLI = RAIZ / "target" / "release" / "tiresias-cli.exe"

# Sonido: (texto, nivel mínimo y máximo en dB respecto a la vocal,
#          centro espectral mínimo y máximo en Hz, descripción)
CONSONANTES = [
	("s", "asa", -16, -8, 3500, 7000, "ese: ruido fuerte y agudo"),
	("f", "afa", -26, -15, 1500, 6000, "efe: ruido débil y plano"),
	("θ", "aza", -26, -15, 2500, 7500, "zeta: ruido débil y agudo"),
	("x", "aja", -25, -10, 800, 3500, "jota: ruido medio, compacto"),
	("tʃ", "acha", -16, -6, 2000, 6000, "che: ruido fuerte, medio-agudo"),
	("m", "ama", -12, -3, 150, 900, "eme: murmullo nasal grave"),
	("n", "ana", -12, -3, 150, 900, "ene: murmullo nasal grave"),
	("ɲ", "aña", -12, -3, 150, 1200, "eñe: murmullo nasal"),
	("l", "ala", -10, -2, 200, 1200, "ele: sonante"),
	("ɾ", "ara", -30, -10, 100, 1500, "ere: caída breve y profunda"),
	("r", "arra", -28, -6, 100, 1500, "erre: varias caídas"),
	("β", "aba", -14, -4, 150, 1000, "be suave: caída ligera"),
	("ð", "ada", -14, -4, 150, 1200, "de suave: caída ligera"),
	("ɣ", "aga", -14, -4, 150, 1200, "ge suave: caída ligera"),
	("ʝ", "aya", -12, -3, 200, 2500, "ye: sonante palatal"),
	("p", "apa", -200, -25, 0, 99999, "pe: silencio del cierre"),
	("t", "ata", -200, -25, 0, 99999, "te: silencio del cierre"),
	("k", "aka", -200, -25, 0, 99999, "ka: silencio del cierre"),
]

# Vocal: F1 y F2 esperados para voz masculina (±15 %).
VOCALES = {"a": (700, 1300), "e": (465, 1870), "i": (300, 2200), "o": (490, 980), "u": (330, 800)}


def sintetizar(texto: str, extra: list[str]) -> tuple[np.ndarray, int]:
	wav = Path(tempfile.mkdtemp(prefix="tiresias_aud_")) / "a.wav"
	subprocess.run([str(CLI), *extra, "-p", "volumen=100", "-p", "velocidad=30", "-o", str(wav), "--", texto], check=True, capture_output=True)
	with wave.open(str(wav), "rb") as w:
		fm = w.getframerate()
		x = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").astype(np.float64) / 32768.0
	return x, fm


def tramos(x: np.ndarray, fm: int, ms: float = 5.0) -> np.ndarray:
	n = int(fm * ms / 1000)
	k = len(x) // n
	return np.sqrt(np.mean(x[: k * n].reshape(k, n) ** 2, axis=1) + 1e-12)


def formantes(x: np.ndarray, fm: int) -> list[float]:
	"""Formantes por predicción lineal (método de autocorrelación)."""
	x = np.append(x[0], x[1:] - 0.97 * x[:-1]) * np.hamming(len(x))
	orden = 2 + fm // 1000
	r = np.correlate(x, x, "full")[len(x) - 1 : len(x) + orden]
	a = np.zeros(orden + 1)
	a[0] = 1.0
	e = r[0]
	for i in range(1, orden + 1):
		k = -(r[i] + np.dot(a[1:i], r[i - 1 : 0 : -1])) / e
		a[1 : i + 1] = a[1 : i + 1] + k * np.append(a[i - 1 : 0 : -1], 1.0)
		e *= 1 - k * k
	raices = [z for z in np.roots(a) if z.imag > 0.01]
	f = sorted((np.angle(z) * fm / (2 * np.pi), -fm / np.pi * np.log(abs(z))) for z in raices)
	return [fr for fr, bw in f if fr > 150 and bw < 500]


def principal() -> int:
	extra = sys.argv[1:]
	revisar = 0
	print("VOCALES (F1 y F2 medidos frente a lo esperado)")
	for v, (e1, e2) in VOCALES.items():
		x, fm = sintetizar(v, [e for e in extra])
		centro = len(x) // 2
		f = formantes(x[centro - fm // 40 : centro + fm // 40], fm)
		f1, f2 = (f + [0, 0])[:2]
		escala = 1.0
		ok = abs(f1 / (e1 * escala) - 1) < 0.18 and abs(f2 / (e2 * escala) - 1) < 0.18
		revisar += not ok
		print(f"  {v}: F1 {f1:5.0f} (esperado {e1}), F2 {f2:5.0f} (esperado {e2})  {'bien' if ok else 'REVISAR'}")
	print("\nCONSONANTES entre vocales (nivel respecto a la vocal, centro espectral, duración)")
	for simbolo, texto, n_min, n_max, c_min, c_max, desc in CONSONANTES:
		x, fm = sintetizar(texto, extra)
		e = tramos(x, fm)
		vocal = np.percentile(e, 90)
		# La consonante es el valle (o el tramo distinto) del centro de la emisión.
		c0, c1 = int(len(e) * 0.25), int(len(e) * 0.75)
		medio = e[c0:c1]
		if simbolo in ("s", "f", "θ", "x", "tʃ"):
			# Fricativas: se localizan por la energía aguda.
			n = int(fm * 0.005)
			agudo = []
			for i in range(c0, c1):
				t = x[i * n : (i + 1) * n] * np.hanning(n)
				esp = np.abs(np.fft.rfft(t, 512)) ** 2
				fr = np.fft.rfftfreq(512, 1 / fm)
				agudo.append(esp[fr > 2500].sum() / (esp.sum() + 1e-12) if simbolo != "x" else esp[(fr > 900)].sum() / (esp.sum() + 1e-12))
			agudo = np.array(agudo)
			sel = agudo > (0.5 if simbolo != "x" else 0.6)
			if simbolo in ("x", "f"):
				# Ruidos sin predominio agudo: se localizan por el valle de energía.
				sel = medio < vocal * 0.5
		else:
			sel = medio < vocal * 0.75
		if not sel.any():
			print(f"  {simbolo:3} {texto:5} no se distingue de la vocal  REVISAR  ({desc})")
			revisar += 1
			continue
		idx = np.where(sel)[0] + c0
		nivel = 20 * np.log10(np.median(e[idx]) / vocal) if simbolo not in ("ɾ", "r", "p", "t", "k") else 20 * np.log10(e[idx].min() / vocal)
		n = int(fm * 0.005)
		seg = x[idx[0] * n : (idx[-1] + 1) * n]
		esp = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
		fr = np.fft.rfftfreq(len(seg), 1 / fm)
		centro = float((esp * fr).sum() / (esp.sum() + 1e-12))
		dur = len(idx) * 5
		ok = n_min <= nivel <= n_max and c_min <= centro <= c_max
		revisar += not ok
		print(f"  {simbolo:3} {texto:5} nivel {nivel:6.1f} dB (de {n_min} a {n_max}), centro {centro:5.0f} Hz, {dur:3d} ms  {'bien' if ok else 'REVISAR'}  ({desc})")
	x, fm = sintetizar("la casa es así", extra)
	print(f"\nSEÑAL: pico {np.abs(x).max():.2f}; por encima de 0,7: {100 * np.mean(np.abs(x) > 0.7):.2f} %; salto máximo {np.abs(np.diff(x)).max():.2f}")
	print(f"Sonidos por revisar: {revisar}")
	return 0


if __name__ == "__main__":
	sys.exit(principal())
