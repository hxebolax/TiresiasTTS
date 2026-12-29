"""Compara la inteligibilidad de varias configuraciones a varias velocidades.

Uso: python pruebas/comparar_velocidades.py idioma velocidades config [config...]
     python pruebas/comparar_velocidades.py es-ES 50,104,120 referencia "" "claridad=70"

Cada configuración es «referencia» (la voz de referencia) o los parámetros de
Tiresias separados por comas (vacío = valores iniciales). Carga una sola vez el
reconocedor (en la tarjeta gráfica si se puede) y escribe el porcentaje de
palabras mal reconocidas. Un reconocedor no es una persona ciega entrenada: solo
sirve para comparar. Variables: TIRESIAS_CLI, MODELO.
"""
import os, subprocess, sys, tempfile, warnings
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import inteligibilidad as I

warnings.filterwarnings("ignore")
CLI = os.environ.get("TIRESIAS_CLI", str(I.CLI))


def main():
	idioma, vels, configs = sys.argv[1], [int(x) for x in sys.argv[2].split(",")], sys.argv[3:]
	base = idioma.split("-")[0]
	frases = [l.strip() for l in open(I.RAIZ / "pruebas" / "frases" / f"{base}.txt", encoding="utf-8") if l.strip() and not l.startswith("#")]
	from faster_whisper import WhisperModel
	nombre = os.environ.get("MODELO", "large-v3-turbo")
	try:
		modelo = WhisperModel(nombre, device="cuda", compute_type="float16", local_files_only=True)
		list(modelo.transcribe(__import__("numpy").zeros(16000, "float32"), language=base)[0])
	except Exception as e:
		print("sin tarjeta gráfica:", str(e)[:80])
		modelo = WhisperModel("small", device="cpu", compute_type="int8", local_files_only=True)
	with tempfile.TemporaryDirectory() as w:
		for v in vels:
			for k, c in enumerate(configs):
				def hacer(n):
					t = frases[n].partition("|")[0].strip(); wav = os.path.join(w, f"{v}_{k}_{n}.wav")
					if c == "referencia":
						orden = I.orden_referencia(idioma, t, wav, v, "-R", "2")
					else:
						orden = [CLI, "-i", idioma, "-p", f"velocidad={v}", "-o", wav]
						for p in filter(None, c.split(",")): orden += ["-p", p]
						orden.append(t)
					subprocess.run(orden, capture_output=True, check=True)
					return wav
				with ThreadPoolExecutor(4) as ex: wavs = list(ex.map(hacer, range(len(frases))))
				mal = total = 0
				for f, wav in zip(frases, wavs):
					escrito, _, esperado = f.partition("|")
					oido = I.normalizar(" ".join(s.text for s in modelo.transcribe(I.leer_wav(Path(wav)), language=base, beam_size=5, condition_on_previous_text=False)[0]))
					formas = [I.normalizar(x) for x in (esperado or escrito).split("||")] + [I.normalizar(escrito)]
					ref = min(formas, key=lambda x: I.distancia(x, oido))
					mal += min(I.distancia(ref, oido), len(ref)); total += len(ref)
				print(f"{idioma} velocidad {v:3d}  {c or 'inicial':28s} {100 * mal / total:5.1f} % ({mal} de {total})", flush=True)


main()
