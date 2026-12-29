"""Genera muestras de audio de todas las voces y de todos los idiomas.

Deja los ficheros WAV en dist/muestras y, si existe la carpeta adjuntos,
también en adjuntos/muestras. Usa la herramienta de línea de órdenes ya
compilada (target/release/tiresias-cli.exe).

Copyright (C) 2026 Héctor J. Benítez Corredera. Licencia GPL-2.0-or-later.
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
CLI = RAIZ / "target" / "release" / "tiresias-cli.exe"

PRESENTACION = (
	"Hola. Soy {nombre}, una de las voces de Tiresias, un sintetizador pensado para "
	"quienes usamos lector de pantalla. Leo números como 1.234,56, fechas como el 13/11/2026, "
	"símbolos como la arroba @ y emojis como 😀 o 👍. ¿Qué te parece cómo sueno?"
)
RAPIDA = "Así sueno cuando leo deprisa, que es como muchas personas usamos el lector de pantalla cada día."


def ejecutar(args: list[str]) -> str:
	r = subprocess.run([str(CLI), *args], capture_output=True, text=True, encoding="utf-8", errors="replace")
	if r.returncode != 0:
		raise SystemExit(f"Fallo de tiresias-cli {args}: {r.stderr}")
	return r.stdout


def principal() -> int:
	if not CLI.is_file():
		print(f"No encuentro {CLI}; compile antes con compilar.bat nucleo", file=sys.stderr)
		return 2
	destino = RAIZ / "dist" / "muestras"
	destino.mkdir(parents=True, exist_ok=True)
	voces = [linea.split("\t") for linea in ejecutar(["--voces"]).splitlines() if "\t" in linea]
	idiomas = [linea.split("\t") for linea in ejecutar(["--idiomas"]).splitlines() if "\t" in linea]
	hechos = 0
	for v in voces:
		ident, nombre = v[0], v[1]
		ejecutar(["-v", ident, "-i", "es-ES", "-o", str(destino / f"voz_{ident}.wav"), PRESENTACION.format(nombre=nombre)])
		hechos += 1
	# La voz principal a tres velocidades.
	for etiqueta, velocidad in (("normal", 50), ("rapida", 75), ("muy_rapida", 95)):
		ejecutar(["-v", voces[0][0], "-i", "es-ES", "-p", f"velocidad={velocidad}", "-o", str(destino / f"velocidad_{etiqueta}.wav"), RAPIDA])
		hechos += 1
	# Cada idioma con su propio texto de muestra (lo da el motor).
	for i in idiomas:
		codigo = i[0]
		texto = ejecutar(["-i", codigo, "--muestra"]).strip() if "--muestra" in ejecutar(["--help"]) else ""
		if not texto:
			continue
		ejecutar(["-i", codigo, "-o", str(destino / f"idioma_{codigo}.wav"), texto])
		hechos += 1
	adjuntos = RAIZ / "adjuntos"
	if adjuntos.is_dir():
		copia = adjuntos / "muestras"
		copia.mkdir(exist_ok=True)
		for f in destino.glob("*.wav"):
			shutil.copy2(f, copia / f.name)
	print(f"{hechos} muestras en {destino}")
	return 0


if __name__ == "__main__":
	sys.exit(principal())
