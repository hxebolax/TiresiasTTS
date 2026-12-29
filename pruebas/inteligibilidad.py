"""Prueba objetiva de inteligibilidad de Tiresias.

Sintetiza las frases de pruebas/frases/<idioma>.txt con la herramienta de
línea de órdenes, las transcribe con un reconocedor de voz (faster-whisper)
y calcula el porcentaje de palabras mal reconocidas. No sustituye al oído
de una persona, pero detecta de inmediato fonemas rotos o reglas de
pronunciación equivocadas, y permite comparar cambios.

Uso (desde la raíz del proyecto, con el entorno de pruebas):

    entorno\\python-pruebas\\Scripts\\python pruebas\\inteligibilidad.py --idioma es-ES
    ... --voz manto --velocidad 70 --modelo small --detalle
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
import tempfile
import unicodedata
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
CLI = RAIZ / "target" / "release" / "tiresias-cli.exe"
# Voz de referencia: código de cada idioma y carpeta del programa que lo habla.
COD = {
	"es-ES": "0x20000", "es-MX": "0x20001", "en-US": "0x10000", "en-GB": "0x10001", "de-DE": "0x40000",
	"fr-FR": "0x30000", "it-IT": "0x50000", "pt-BR": "0x70000", "fr-CA": "0x30001", "fi-FI": "0x90000",
}
EN_OTRA = ("fr-CA", "fi-FI")


def orden_referencia(idioma: str, texto: str, wav, velocidad: int | None = None, *mas: str) -> list[str]:
	"""Orden que hace hablar a la voz de referencia (véase `pruebas/referencia/LEEME.md`)."""
	exe = RAIZ / "entorno" / "referencia" / ("bin_mas" if idioma in EN_OTRA else "bin") / "evv.exe"
	vel = [] if velocidad is None else ["-s", str(velocidad)]
	return [str(exe), "-L", COD[idioma], *vel, *mas, "-o", str(wav), texto.encode("cp1252", "replace").decode("cp1252")]


def normalizar(texto: str, sin_tildes: bool = True) -> list[str]:
	"""Minúsculas, sin puntuación y, opcionalmente, sin tildes."""
	t = texto.lower().replace("’", "'")
	if sin_tildes:
		t = "".join(c for c in unicodedata.normalize("NFD", t) if unicodedata.category(c) != "Mn")
	t = re.sub(r"[^\w' ]+", " ", t)
	return t.split()


def leer_wav(ruta: Path):
	"""Lee un WAV mono de 16 bits y lo devuelve a 16 kHz en coma flotante."""
	import wave

	import numpy as np

	with wave.open(str(ruta), "rb") as w:
		fm = w.getframerate()
		datos = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").astype(np.float32) / 32768.0
	if fm != 16000 and len(datos) > 1:
		n = int(len(datos) * 16000 / fm)
		# Filtro sencillo contra el solapamiento antes de bajar la frecuencia.
		if fm > 16000:
			k = max(1, int(round(fm / 16000)))
			datos = np.convolve(datos, np.ones(k, dtype=np.float32) / k, mode="same")
		datos = np.interp(np.linspace(0, len(datos) - 1, n), np.arange(len(datos)), datos).astype(np.float32)
	# Medio segundo de silencio alrededor ayuda al reconocedor con frases cortas.
	relleno = np.zeros(8000, dtype=np.float32)
	return np.concatenate([relleno, datos, relleno])


def distancia(a: list[str], b: list[str]) -> int:
	"""Distancia de edición entre dos listas de palabras."""
	prev = list(range(len(b) + 1))
	for i, x in enumerate(a, 1):
		act = [i]
		for j, y in enumerate(b, 1):
			act.append(min(prev[j] + 1, act[j - 1] + 1, prev[j - 1] + (x != y)))
		prev = act
	return prev[-1]


def principal() -> int:
	p = argparse.ArgumentParser(description="Prueba de inteligibilidad con reconocimiento de voz")
	p.add_argument("--idioma", default="es-ES")
	p.add_argument("--voz", default="tiresias")
	p.add_argument("--referencia", action="store_true", help="usa la voz de referencia (entorno/referencia/bin/evv.exe) en vez de Tiresias")
	p.add_argument("--velocidad", type=int, default=None)
	p.add_argument("--param", action="append", default=[], help="clave=valor; puede repetirse")
	p.add_argument("--modelo", default="small")
	p.add_argument("--frases", default=None, help="fichero de frases (una por línea)")
	p.add_argument("--detalle", action="store_true", help="muestra cada frase y lo reconocido")
	p.add_argument("--guardar", default=None, help="carpeta donde conservar los WAV")
	a = p.parse_args()

	if not CLI.is_file():
		print(f"No encuentro {CLI}; compile antes con compilar.bat nucleo", file=sys.stderr)
		return 2
	base = a.idioma.split("-")[0].lower()
	fichero = Path(a.frases) if a.frases else RAIZ / "pruebas" / "frases" / f"{base}.txt"
	if not fichero.is_file():
		print(f"No encuentro el fichero de frases {fichero}", file=sys.stderr)
		return 2
	frases = [x.strip() for x in fichero.read_text(encoding="utf-8").splitlines() if x.strip() and not x.startswith("#")]

	import os
	import warnings

	os.environ.setdefault("HF_HUB_DISABLE_SYMLINKS_WARNING", "1")
	warnings.filterwarnings("ignore")
	from faster_whisper import WhisperModel

	modelo = WhisperModel(a.modelo, device="cpu", compute_type="int8")
	carpeta = Path(a.guardar) if a.guardar else Path(tempfile.mkdtemp(prefix="tiresias_"))
	carpeta.mkdir(parents=True, exist_ok=True)
	errores = 0
	total = 0
	for n, frase in enumerate(frases):
		# «texto | lo que debe oírse» permite probar números y símbolos.
		escrito, _, esperado = frase.partition("|")
		esperado = (esperado or escrito).strip()
		wav = carpeta / f"{base}_{n:03d}.wav"
		orden = [str(CLI), "-i", a.idioma, "-v", a.voz, "-o", str(wav)]
		if a.velocidad is not None:
			orden += ["-p", f"velocidad={a.velocidad}"]
		for par in a.param:
			orden += ["-p", par]
		orden.append(escrito.strip())
		if a.referencia:
			orden = orden_referencia(a.idioma, escrito.strip(), wav, a.velocidad)
		r = subprocess.run(orden, capture_output=True, text=True, encoding="utf-8", errors="replace")
		if r.returncode != 0:
			print(f"Fallo al sintetizar: {r.stderr}", file=sys.stderr)
			return 1
		segmentos, _ = modelo.transcribe(leer_wav(wav), language=base, beam_size=5, condition_on_previous_text=False)
		oido = " ".join(s.text for s in segmentos)
		hip = normalizar(oido)
		# Varias formas válidas separadas por «||» (números con cifras o letras).
		formas = [normalizar(x) for x in esperado.split("||")] + [normalizar(escrito)]
		ref = min(formas, key=lambda f: distancia(f, hip))
		d = distancia(ref, hip)
		errores += d
		total += len(ref)
		if a.detalle or d:
			print(f"[{d}] {esperado}\n     -> {oido.strip()}")
	tasa = 100.0 * errores / max(total, 1)
	print(f"\n{a.idioma} voz={a.voz} velocidad={a.velocidad}: {errores} errores en {total} palabras ({tasa:.1f} %)")
	return 0


if __name__ == "__main__":
	sys.exit(principal())
