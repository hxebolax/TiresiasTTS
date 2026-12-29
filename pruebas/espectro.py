"""Espectro por bandas de la consonante de «a X a», para comparar fricativas.

Mide, en bandas de 1 kHz, el nivel del tramo consonántico respecto al nivel
total de la vocal vecina. Acepta ficheros WAV ya hechos (por ejemplo,
grabaciones o salidas de otros programas usadas solo como referencia de
medida) o textos que sintetiza con Tiresias.

Uso:
    python pruebas\\espectro.py asa afa aza aja        (sintetiza con Tiresias)
    python pruebas\\espectro.py --wav ref_asa.wav ...  (mide ficheros)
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


def leer(ruta: str) -> tuple[np.ndarray, int]:
	with wave.open(ruta, "rb") as w:
		fm, canales = w.getframerate(), w.getnchannels()
		x = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").astype(np.float64) / 32768.0
	if canales > 1:
		x = x.reshape(-1, canales).mean(axis=1)
	return x, fm


def medir(x: np.ndarray, fm: int, nombre: str) -> None:
	n = int(fm * 0.005)
	k = len(x) // n
	e = np.sqrt(np.mean(x[: k * n].reshape(k, n) ** 2, axis=1) + 1e-12)
	activo = np.where(e > e.max() * 0.02)[0]
	if len(activo) < 10:
		print(f"{nombre}: sin señal")
		return
	ini, fin = activo[0], activo[-1]
	vocal = np.percentile(e[ini:fin], 90)
	# Consonante: tramo central con energía menor que la mitad de la vocal.
	c0 = ini + (fin - ini) // 5
	c1 = fin - (fin - ini) // 5
	sel = [i for i in range(c0, c1) if e[i] < vocal * 0.28]
	sel = sel[3:-3] if len(sel) > 10 else sel
	if not sel:
		print(f"{nombre}: no encuentro la consonante")
		return
	seg = x[sel[0] * n : (sel[-1] + 1) * n]
	voc = x[ini * n : sel[0] * n]
	fr = np.fft.rfftfreq(4096, 1 / fm)

	def bandas(s: np.ndarray) -> np.ndarray:
		# Promedio de espectros de potencia de ventanas de 20 ms.
		v = int(fm * 0.02)
		pot = np.zeros(len(fr))
		c = 0
		for i in range(0, max(len(s) - v, 1), v // 2):
			t = s[i : i + v]
			if len(t) < v:
				break
			pot += np.abs(np.fft.rfft(t * np.hanning(v), 4096)) ** 2
			c += 1
		pot /= max(c, 1)
		return np.array([pot[(fr >= b) & (fr < b + 1000)].sum() for b in range(0, 11000, 1000)])

	pc, pv = bandas(seg), bandas(voc)
	total_v = pv.sum() + 1e-18
	niveles = 10 * np.log10(pc / total_v + 1e-12)
	centro = (pc * (np.arange(11) * 1000 + 500)).sum() / (pc.sum() + 1e-18)
	global_db = 10 * np.log10(pc.sum() / total_v + 1e-12)
	texto = " ".join(f"{v:5.0f}" for v in niveles)
	print(f"{nombre:16} dur {len(sel) * 5:3d} ms  nivel {global_db:6.1f} dB  centro {centro:5.0f} Hz | {texto}")


def principal() -> int:
	args = sys.argv[1:]
	print(" " * 16 + "bandas de 1 kHz (0-1, 1-2, ... 10-11), dB respecto a la vocal")
	if args[:1] == ["--wav"]:
		for ruta in args[1:]:
			x, fm = leer(ruta)
			medir(x, fm, Path(ruta).stem)
		return 0
	extra = []
	while args and args[0].startswith("-"):
		extra += args[:2]
		args = args[2:]
	for texto in args:
		wav = Path(tempfile.mkdtemp(prefix="tiresias_esp_")) / "a.wav"
		subprocess.run([str(CLI), *extra, "-p", "volumen=100", "-p", "velocidad=30", "-o", str(wav), "--", texto], check=True, capture_output=True)
		x, fm = leer(str(wav))
		medir(x, fm, texto)
	return 0


if __name__ == "__main__":
	sys.exit(principal())
