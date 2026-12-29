# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Qué ajustes de Tiresias salen en el anillo de opciones de voz de NVDA.

El anillo es lo que se recorre con NVDA+Control+flechas. NVDA pregunta a cada
ajuste si va en él (``availableInSettingsRing``); aquí se guarda lo que la persona
ha elegido, en ``anillo.json``, junto al diccionario y los perfiles. Solo se
guarda lo que se aparta de lo que trae Tiresias, para que un ajuste que llegue en
otra versión salga donde deba.
"""

from __future__ import annotations

import json
import os

from logHandler import log

from . import _tiresias_diccionario as _diccionarios

NOMBRE_FICHERO = "anillo.json"


def ruta() -> str:
	return os.path.join(os.path.dirname(_diccionarios.ruta_por_defecto()), NOMBRE_FICHERO)


def leer() -> dict[str, bool]:
	"""Lo elegido: identificador → si sale en el anillo. Nunca falla."""
	try:
		with open(ruta(), encoding="utf-8-sig") as fichero:
			datos = json.load(fichero)
	except FileNotFoundError:
		return {}
	except (OSError, ValueError):
		log.warning("Tiresias: no se pudo leer la elección del anillo de opciones", exc_info=True)
		return {}
	if not isinstance(datos, dict):
		return {}
	return {ident: valor for ident, valor in datos.items() if isinstance(valor, bool)}


def guardar(elegidos: dict[str, bool]) -> None:
	"""Guarda la elección. Lanza OSError si no se puede escribir."""
	destino = ruta()
	os.makedirs(os.path.dirname(destino), exist_ok=True)
	temporal = f"{destino}.tmp"
	with open(temporal, "w", encoding="utf-8", newline="\n") as fichero:
		json.dump(elegidos, fichero, ensure_ascii=False, indent="\t", sort_keys=True)
		fichero.write("\n")
	os.replace(temporal, destino)
