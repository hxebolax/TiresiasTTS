"""Estudio comparado de inteligibilidad por idioma.

Mide todas las variantes de idioma a la vez (un proceso por idioma) y, si se
pide, mide también un sintetizador de referencia instalado en el sistema
(eSpeak NG) con las mismas frases y el mismo reconocedor. La referencia solo
se escucha y se mide desde fuera: sirve para saber qué parte del error es
del reconocedor y de las frases, y qué parte es nuestra.

Además de la tasa de error, guarda en un JSON cada frase, lo reconocido y
las palabras de referencia que no se reconocieron, con su transcripción
fonética, para poder buscar qué sonidos fallan más.

Uso (desde la raíz, con el entorno de pruebas):

    entorno\\python-pruebas\\Scripts\\python pruebas\\estudio.py --salida pruebas\\audio\\estudio.json
    ... --idiomas fr-FR ca-ES --referencia --voz manto
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from inteligibilidad import CLI, RAIZ, leer_wav, normalizar  # noqa: E402

TODOS = ["es-ES", "es-MX", "en-US", "en-GB", "pt-BR", "pt-PT", "fr-FR", "fr-CA", "it-IT", "de-DE", "fi-FI", "ca-ES", "gl-ES", "eu-ES"]
# Voz del sintetizador de referencia para cada variante.
REFERENCIA = {
	"es-ES": "es", "es-MX": "es-419", "en-US": "en-us", "en-GB": "en-gb", "pt-BR": "pt-br", "pt-PT": "pt",
	"fr-FR": "fr", "fr-CA": "fr", "it-IT": "it", "de-DE": "de", "fi-FI": "fi", "ca-ES": "ca", "eu-ES": "eu",
}


def _buscar_espeak() -> str:
	"""Ruta del ejecutable real de eSpeak NG (no el lanzador de scoop)."""
	for c in (Path.home() / "scoop/apps/espeak-ng/current/eSpeak NG/espeak-ng.exe", Path("C:/Program Files/eSpeak NG/espeak-ng.exe")):
		if c.is_file():
			return str(c)
	return shutil.which("espeak-ng") or "espeak-ng"


ESPEAK = _buscar_espeak()


def alinear(ref: list[str], hip: list[str]) -> tuple[int, list[tuple[str, str]]]:
	"""Distancia de edición y lista de (palabra esperada, lo oído en su lugar)."""
	n, m = len(ref), len(hip)
	d = [[0] * (m + 1) for _ in range(n + 1)]
	for i in range(n + 1):
		d[i][0] = i
	for j in range(m + 1):
		d[0][j] = j
	for i in range(1, n + 1):
		for j in range(1, m + 1):
			d[i][j] = min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + (ref[i - 1] != hip[j - 1]))
	fallos = []
	i, j = n, m
	while i > 0 or j > 0:
		if i > 0 and j > 0 and d[i][j] == d[i - 1][j - 1] + (ref[i - 1] != hip[j - 1]):
			if ref[i - 1] != hip[j - 1]:
				fallos.append((ref[i - 1], hip[j - 1]))
			i, j = i - 1, j - 1
		elif i > 0 and d[i][j] == d[i - 1][j] + 1:
			fallos.append((ref[i - 1], ""))
			i -= 1
		else:
			fallos.append(("", hip[j - 1]))
			j -= 1
	fallos.reverse()
	return d[n][m], fallos


def medir(idioma: str, motor: str, voz: str, velocidad, modelo_nombre: str, ajustes: str) -> dict:
	import warnings

	os.environ.setdefault("HF_HUB_DISABLE_SYMLINKS_WARNING", "1")
	if ajustes:
		os.environ["TIRESIAS_AJUSTES"] = ajustes
	warnings.filterwarnings("ignore")
	from faster_whisper import WhisperModel

	base = idioma.split("-")[0].lower()
	fichero = RAIZ / "pruebas" / "frases" / f"{base}.txt"
	frases = [x.strip() for x in fichero.read_text(encoding="utf-8").splitlines() if x.strip() and not x.startswith("#")]
	modelo = WhisperModel(modelo_nombre, device="cpu", compute_type="int8", cpu_threads=4)
	carpeta = Path(tempfile.mkdtemp(prefix="tiresias_est_"))
	errores = total = 0
	detalle = []
	for n, frase in enumerate(frases):
		escrito, _, esperado = frase.partition("|")
		escrito = escrito.strip()
		esperado = (esperado or escrito).strip()
		wav = carpeta / f"{n:03d}.wav"
		if motor == "tiresias":
			orden = [str(CLI), "-i", idioma, "-v", voz, "-o", str(wav)]
			if velocidad is not None:
				orden += ["-p", f"velocidad={velocidad}"]
			orden += ["--", escrito]
		else:
			orden = [ESPEAK, "--path", str(Path(ESPEAK).parent), "-v", REFERENCIA[idioma], "-w", str(wav), escrito]
		r = subprocess.run(orden, capture_output=True, text=True, encoding="utf-8")
		if r.returncode != 0 or not wav.is_file():
			return {"idioma": idioma, "motor": motor, "fallo": r.stderr}
		segmentos, _ = modelo.transcribe(leer_wav(wav), language=base, beam_size=5, condition_on_previous_text=False)
		oido = " ".join(s.text for s in segmentos).strip()
		hip = normalizar(oido)
		formas = [normalizar(x) for x in esperado.split("||")] + [normalizar(escrito)]
		mejor = min((alinear(f, hip) + (f,) for f in formas), key=lambda x: x[0])
		errores += mejor[0]
		total += len(mejor[2])
		if mejor[0]:
			detalle.append({"frase": escrito, "oido": oido, "errores": mejor[0], "fallos": mejor[1]})
	shutil.rmtree(carpeta, ignore_errors=True)
	return {"idioma": idioma, "motor": motor, "voz": voz, "errores": errores, "total": total,
		"tasa": round(100.0 * errores / max(total, 1), 1), "detalle": detalle}


def principal() -> int:
	p = argparse.ArgumentParser(description="Estudio comparado de inteligibilidad")
	p.add_argument("--idiomas", nargs="*", default=TODOS)
	p.add_argument("--voz", default="tiresias")
	p.add_argument("--velocidad", type=int, default=None)
	p.add_argument("--modelo", default="small")
	p.add_argument("--referencia", action="store_true", help="mide también eSpeak NG como referencia externa")
	p.add_argument("--solo-referencia", action="store_true")
	p.add_argument("--salida", default=None, help="fichero JSON con el detalle")
	p.add_argument("--procesos", type=int, default=6)
	a = p.parse_args()
	ajustes = os.environ.get("TIRESIAS_AJUSTES", "")
	tareas = []
	for i in a.idiomas:
		if not a.solo_referencia:
			tareas.append((i, "tiresias"))
		if (a.referencia or a.solo_referencia) and i in REFERENCIA:
			tareas.append((i, "espeak"))
	resultados = []
	with ProcessPoolExecutor(max_workers=a.procesos) as ex:
		futuros = [ex.submit(medir, i, m, a.voz, a.velocidad, a.modelo, ajustes) for i, m in tareas]
		for f in futuros:
			r = f.result()
			resultados.append(r)
			if "fallo" in r:
				print(f"{r['idioma']:6} {r['motor']:8} FALLO {r['fallo'][:200]}")
			else:
				print(f"{r['idioma']:6} {r['motor']:8} {r['errores']:3} de {r['total']:3}  {r['tasa']:5.1f} %", flush=True)
	if a.salida:
		Path(a.salida).parent.mkdir(parents=True, exist_ok=True)
		Path(a.salida).write_text(json.dumps(resultados, ensure_ascii=False, indent=1), encoding="utf-8")
	return 0


if __name__ == "__main__":
	sys.exit(principal())
