"""Transcribe uno o varios WAV con el reconocedor de voz y muestra lo que entiende.

Uso: entorno\\python-pruebas\\Scripts\\python pruebas\\oir.py [--idioma es] fichero.wav [...]
"""

from __future__ import annotations

import os
import sys
import warnings
import wave
from pathlib import Path

import numpy as np


def cargar(ruta: str):
	with wave.open(ruta, "rb") as w:
		fm, canales = w.getframerate(), w.getnchannels()
		d = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").astype(np.float32) / 32768.0
	if canales > 1:
		d = d.reshape(-1, canales).mean(axis=1)
	if fm != 16000:
		k = max(1, int(round(fm / 16000)))
		if k > 1:
			d = np.convolve(d, np.ones(k, dtype=np.float32) / k, mode="same")
		n = int(len(d) * 16000 / fm)
		d = np.interp(np.linspace(0, len(d) - 1, n), np.arange(len(d)), d).astype(np.float32)
	return d


def principal() -> int:
	args = sys.argv[1:]
	idioma = "es"
	if args[:1] == ["--idioma"]:
		idioma = args[1]
		args = args[2:]
	os.environ.setdefault("HF_HUB_DISABLE_SYMLINKS_WARNING", "1")
	warnings.filterwarnings("ignore")
	from faster_whisper import WhisperModel

	modelo = WhisperModel("small", device="cpu", compute_type="int8")
	for ruta in args:
		segmentos, _ = modelo.transcribe(cargar(ruta), language=idioma, beam_size=5, condition_on_previous_text=False)
		print(f"{Path(ruta).name}: {' '.join(s.text.strip() for s in segmentos)}")
	return 0


if __name__ == "__main__":
	sys.exit(principal())
