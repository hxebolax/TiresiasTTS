"""Análisis objetivo de la señal: niveles, saturación y chasquidos.

Sintetiza un texto y mide, en tramos de 10 ms, el nivel, la proporción de
energía aguda y los saltos entre muestras. Sirve para detectar saturación del
limitador, chisporroteos y desequilibrios entre consonantes y vocales.

Uso: entorno\\python-pruebas\\Scripts\\python pruebas\\analizar.py "texto" [opciones de tiresias-cli]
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


def principal() -> int:
	texto = sys.argv[1]
	wav = Path(tempfile.mkdtemp(prefix="tiresias_an_")) / "a.wav"
	subprocess.run([str(CLI), *sys.argv[2:], "-o", str(wav), "--", texto], check=True, capture_output=True)
	with wave.open(str(wav), "rb") as w:
		fm = w.getframerate()
		x = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").astype(np.float64) / 32768.0
	n = fm // 100
	print(f"{len(x) / fm:.2f} s a {fm} Hz; pico {np.abs(x).max():.3f}; eficaz {np.sqrt(np.mean(x**2)):.3f}")
	print(f"muestras por encima de 0,70 (zona del limitador): {100 * np.mean(np.abs(x) > 0.70):.2f} %")
	print(f"muestras por encima de 0,95: {100 * np.mean(np.abs(x) > 0.95):.3f} %")
	d = np.abs(np.diff(x))
	print(f"salto máximo entre muestras: {d.max():.3f}; saltos mayores de 0,5: {int(np.sum(d > 0.5))}")
	print("tramo  eficaz  agudos%  pico  salto")
	for i in range(0, len(x) - n, n):
		t = x[i : i + n]
		esp = np.abs(np.fft.rfft(t * np.hanning(n))) ** 2
		f = np.fft.rfftfreq(n, 1 / fm)
		agudos = esp[f > 3000].sum() / max(esp.sum(), 1e-12)
		barra = "#" * int(40 * np.sqrt(np.mean(t**2)))
		print(f"{i / fm * 1000:5.0f}  {np.sqrt(np.mean(t**2)):.3f}  {100 * agudos:5.1f}  {np.abs(t).max():.2f}  {np.abs(np.diff(t)).max():.2f} {barra}")
	return 0


if __name__ == "__main__":
	sys.exit(principal())
