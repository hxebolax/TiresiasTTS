"""Sonda de inteligibilidad por palabra, con puntuación continua.

En lugar de contar palabras acertadas (medida gruesa y ruidosa), obliga al
reconocedor a seguir el texto correcto y anota la probabilidad que le da a
cada palabra. Una palabra mal pronunciada baja de probabilidad mucho antes
de llegar a reconocerse mal, de modo que la medida:

  - señala qué palabras (y por tanto qué sonidos) son las más débiles, y
  - permite comparar dos ajustes acústicos con muchas menos frases.

Puede comparar varias variantes de ajustes (TIRESIAS_AJUSTES) en una pasada.

Uso (desde la raíz, con el entorno de pruebas):

    entorno\\python-pruebas\\Scripts\\python pruebas\\sonda.py --idioma fr-FR --peores 30
    ... --idioma es-ES --variante "" --variante "R.dur=30" --variante "R.dur=30,tap.caida=-14"
    ... --idioma ca-ES --motor espeak        (referencia externa)
"""

from __future__ import annotations

import argparse
import math
import os
import subprocess
import sys
import tempfile
import warnings
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from inteligibilidad import CLI, RAIZ, leer_wav  # noqa: E402


def cargar_frases(fichero: Path) -> list[str]:
	"""Frases de texto puro: se saltan las que llevan cifras o formas alternativas."""
	frases = []
	for x in fichero.read_text(encoding="utf-8").splitlines():
		x = x.strip()
		if not x or x.startswith("#") or "|" in x or any(c.isdigit() for c in x) or "€" in x or "%" in x:
			continue
		frases.append(x.split("\t")[0])
	return frases


class Sonda:
	def __init__(self, idioma: str, modelo: str = "small", hilos: int = 8):
		warnings.filterwarnings("ignore")
		os.environ.setdefault("HF_HUB_DISABLE_SYMLINKS_WARNING", "1")
		from faster_whisper import WhisperModel
		from faster_whisper.tokenizer import Tokenizer

		self.idioma = idioma
		self.base = idioma.split("-")[0].lower()
		self.m = WhisperModel(modelo, device="cpu", compute_type="int8", cpu_threads=hilos)
		self.tok = Tokenizer(self.m.hf_tokenizer, self.m.model.is_multilingual, task="transcribe", language=self.base)
		self.carpeta = Path(tempfile.mkdtemp(prefix="tiresias_sonda_"))
		self.n = 0

	def sintetizar(self, texto: str, voz: str, ajustes: str, motor: str, velocidad=None) -> Path:
		self.n += 1
		wav = self.carpeta / f"{self.n:05d}.wav"
		entorno = dict(os.environ)
		if motor == "tiresias":
			if ajustes:
				entorno["TIRESIAS_AJUSTES"] = ajustes
			else:
				entorno.pop("TIRESIAS_AJUSTES", None)
			orden = [str(CLI), "-i", self.idioma, "-v", voz, "-o", str(wav)]
			if velocidad is not None:
				orden += ["-p", f"velocidad={velocidad}"]
			orden += ["--", texto]
		else:
			from estudio import ESPEAK, REFERENCIA

			orden = [ESPEAK, "--path", str(Path(ESPEAK).parent), "-v", REFERENCIA[self.idioma], "-w", str(wav), texto]
		r = subprocess.run(orden, capture_output=True, text=True, encoding="utf-8", env=entorno)
		if r.returncode != 0:
			raise RuntimeError(r.stderr)
		return wav

	def fichas(self, texto: str) -> list[int]:
		"""Fragmentos del texto, palabra a palabra.

		El troceador de la biblioteca separa el espacio de la palabra cuando
		esta empieza por «t», cosa que el reconocedor nunca produce y puntuaría
		con probabilidad nula. Aquí cada palabra se trocea aparte: entera si
		existe como fragmento, o con el prefijo más largo que exista."""
		hf = self.m.hf_tokenizer
		salida: list[int] = []
		for palabra in texto.strip().split():
			entera = hf.token_to_id("Ġ" + palabra)
			if entera is not None:
				salida.append(entera)
				continue
			ids = hf.encode(" " + palabra, add_special_tokens=False).ids
			if ids and hf.id_to_token(ids[0]) == "Ġ":
				ids = []
				for k in range(len(palabra) - 1, 0, -1):
					cabeza = hf.token_to_id("Ġ" + palabra[:k])
					if cabeza is not None:
						ids = [cabeza] + hf.encode(palabra[k:], add_special_tokens=False).ids
						break
			salida.extend(ids)
		return salida

	def puntuar(self, wav: Path, texto: str) -> list[tuple[str, float]]:
		"""Devuelve [(palabra, log-probabilidad media de sus fragmentos)]."""
		import ctranslate2
		import numpy as np

		audio = leer_wav(wav)
		wav.unlink(missing_ok=True)
		rasgos = self.m.feature_extractor(audio)
		marcos = rasgos.shape[-1]
		rasgos = rasgos[:, :3000]
		if rasgos.shape[-1] < 3000:
			rasgos = np.pad(rasgos, ((0, 0), (0, 3000 - rasgos.shape[-1])))
		salida = self.m.model.encode(ctranslate2.StorageView.from_array(np.ascontiguousarray(rasgos[None]).astype(np.float32)))
		fichas = self.fichas(texto)
		res = self.m.model.align(salida, self.tok.sot_sequence, [fichas], min(marcos, 3000))[0]
		probs = res.text_token_probs
		palabras: list[tuple[str, list[float]]] = []
		for f, p in zip(fichas, probs):
			t = self.tok.decode([f])
			lp = math.log(max(p, 1e-6))
			if t.startswith(" ") or not palabras:
				palabras.append((t.strip(), [lp]))
			else:
				palabras[-1] = (palabras[-1][0] + t, palabras[-1][1] + [lp])
		return [(w, sum(v) / len(v)) for w, v in palabras if any(c.isalpha() for c in w)]

	def medir(self, frases: list[str], voz="tiresias", ajustes="", motor="tiresias", velocidad=None):
		"""Media de log-probabilidad por palabra y detalle [(frase, palabra, lp)]."""
		detalle = []
		for fr in frases:
			wav = self.sintetizar(fr, voz, ajustes, motor, velocidad)
			for w, lp in self.puntuar(wav, fr):
				detalle.append((fr, w, lp))
		media = sum(x[2] for x in detalle) / max(len(detalle), 1)
		return media, detalle


def principal() -> int:
	p = argparse.ArgumentParser(description="Sonda de inteligibilidad por palabra")
	p.add_argument("--idioma", default="es-ES")
	p.add_argument("--voz", default="tiresias")
	p.add_argument("--velocidad", type=int, default=None)
	p.add_argument("--modelo", default="small")
	p.add_argument("--motor", default="tiresias", choices=["tiresias", "espeak"])
	p.add_argument("--frases", default=None)
	p.add_argument("--variante", action="append", default=None, help="ajustes TIRESIAS_AJUSTES; puede repetirse")
	p.add_argument("--peores", type=int, default=0, help="muestra las N palabras con menor probabilidad")
	p.add_argument("--hilos", type=int, default=8)
	a = p.parse_args()
	base = a.idioma.split("-")[0].lower()
	fichero = Path(a.frases) if a.frases else RAIZ / "pruebas" / "frases" / f"{base}.txt"
	frases = cargar_frases(fichero)
	s = Sonda(a.idioma, a.modelo, a.hilos)
	variantes = a.variante if a.variante is not None else [os.environ.get("TIRESIAS_AJUSTES", "")]
	for v in variantes:
		media, det = s.medir(frases, a.voz, v, a.motor, a.velocidad)
		flojas = sum(1 for x in det if x[2] < math.log(0.5))
		print(f"{a.idioma} {a.motor} [{v or 'base'}]: logprob media {media:.3f}; palabras por debajo de 0,5: {flojas} de {len(det)}", flush=True)
		if a.peores:
			for fr, w, lp in sorted(det, key=lambda x: x[2])[: a.peores]:
				print(f"   {math.exp(lp):.3f}  {w:18} {fr}")
	return 0


if __name__ == "__main__":
	sys.exit(principal())
