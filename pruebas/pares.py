"""Prueba dirigida de sonidos concretos.

Cada línea del fichero de casos es «frase<TAB>palabra objetivo». Se sintetiza
la frase, se transcribe con el reconocedor de voz y se comprueba si la palabra
objetivo aparece en lo reconocido. Sirve para afinar sonidos difíciles (erre,
ge suave, eñe...) sin que los enmascare el resto de la frase.

Uso:
    entorno\\python-pruebas\\Scripts\\python pruebas\\pares.py pruebas\\casos\\es_r_g.txt [--voz manto] [--velocidad 60]
"""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
import tempfile
import warnings
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from inteligibilidad import CLI, leer_wav, normalizar  # noqa: E402


def principal() -> int:
	p = argparse.ArgumentParser(description="Prueba dirigida de palabras con el reconocedor de voz")
	p.add_argument("casos")
	p.add_argument("--idioma", default="es-ES")
	p.add_argument("--voz", default="tiresias")
	p.add_argument("--velocidad", type=int, default=None)
	p.add_argument("--modelo", default="small")
	p.add_argument("--breve", action="store_true", help="solo la línea de resumen")
	a = p.parse_args()

	os.environ.setdefault("HF_HUB_DISABLE_SYMLINKS_WARNING", "1")
	warnings.filterwarnings("ignore")
	from faster_whisper import WhisperModel

	casos = []
	for linea in Path(a.casos).read_text(encoding="utf-8").splitlines():
		if linea.strip() and not linea.startswith("#"):
			frase, _, objetivo = linea.partition("\t")
			casos.append((frase.strip(), objetivo.strip()))
	modelo = WhisperModel(a.modelo, device="cpu", compute_type="int8")
	carpeta = Path(tempfile.mkdtemp(prefix="tiresias_pares_"))
	base = a.idioma.split("-")[0].lower()
	fallos = []
	for n, (frase, objetivo) in enumerate(casos):
		wav = carpeta / f"{n:03d}.wav"
		orden = [str(CLI), "-i", a.idioma, "-v", a.voz, "-o", str(wav)]
		if a.velocidad is not None:
			orden += ["-p", f"velocidad={a.velocidad}"]
		orden += ["--", frase]
		r = subprocess.run(orden, capture_output=True, text=True, encoding="utf-8")
		if r.returncode != 0:
			print(f"Fallo al sintetizar: {r.stderr}", file=sys.stderr)
			return 1
		segmentos, _ = modelo.transcribe(leer_wav(wav), language=base, beam_size=5, condition_on_previous_text=False)
		oido = " ".join(s.text for s in segmentos).strip()
		if normalizar(objetivo)[0] not in normalizar(oido):
			fallos.append((frase, objetivo, oido))
	if not a.breve:
		for frase, objetivo, oido in fallos:
			print(f"[{objetivo}] {frase}  ->  {oido}")
	print(f"{Path(a.casos).name} voz={a.voz} velocidad={a.velocidad}: {len(casos) - len(fallos)} de {len(casos)} correctas")
	return 0


if __name__ == "__main__":
	sys.exit(principal())
