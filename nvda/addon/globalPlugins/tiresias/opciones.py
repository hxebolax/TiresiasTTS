# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Opciones propias del complemento y estado de sus actualizadores.

Se guardan en ficheros JSON dentro de la carpeta ``tiresias`` de la
configuración del usuario de NVDA, junto al diccionario y los perfiles: fuera
de la carpeta del complemento, para que sobrevivan a las actualizaciones, y
fuera de ``nvda.ini``, para no dejar nada en la configuración de NVDA.

- ``opciones.json``: lo que la persona elige en la pestaña «Actualizaciones».
  Lo lee también ``installTasks.py`` al desinstalar (clave ``borrarAlDesinstalar``).
- ``actualizacion.json``: cuándo se buscó por última vez, cuándo toca la búsqueda
  siguiente, los fallos seguidos y la versión que se pidió omitir.

Las lecturas nunca fallan: un fichero dañado se aparta con la extensión
``.danado`` y se usan los valores iniciales. Las escrituras son atómicas.
"""

from __future__ import annotations

import json
import os
import tempfile

from logHandler import log
from synthDrivers import _tiresias_diccionario as _diccionarios

FICHERO_OPCIONES = "opciones.json"
FICHERO_ESTADO = "actualizacion.json"

#: Valores iniciales, los mismos que usa Limpia NVDA: buscar versiones nuevas e
#: idiomas sin preguntar, y no borrar nada al desinstalar si no se pide.
POR_DEFECTO: dict[str, bool] = {
	"buscarActualizaciones": True,
	"actualizarRecursos": True,
	"borrarAlDesinstalar": False,
}


def carpeta() -> str:
	"""Carpeta de datos del complemento en la configuración del usuario de NVDA."""
	return os.path.dirname(_diccionarios.ruta_por_defecto())


def ruta(nombre: str) -> str:
	return os.path.join(carpeta(), nombre)


def puede_escribir() -> bool:
	"""False cuando NVDA no debe tocar el disco (pantallas seguras, copia temporal del instalador…)."""
	try:
		import NVDAState

		return bool(NVDAState.shouldWriteToDisk())
	except (ImportError, AttributeError):
		return True


def leer_json(nombre: str) -> dict:
	"""Lee un fichero de datos. Devuelve un diccionario vacío si no existe o está dañado."""
	destino = ruta(nombre)
	try:
		with open(destino, encoding="utf-8-sig") as fichero:
			datos = json.load(fichero)
	except FileNotFoundError:
		return {}
	except (OSError, ValueError):
		log.warning(f"Tiresias: {nombre} no se puede leer; se aparta y se usan los valores iniciales", exc_info=True)
		try:
			if puede_escribir():
				os.replace(destino, destino + ".danado")
		except OSError:
			log.debugWarning(f"Tiresias: no se pudo apartar {nombre}", exc_info=True)
		return {}
	return datos if isinstance(datos, dict) else {}


def escribir_json(nombre: str, datos: dict) -> bool:
	"""Guarda un fichero de datos de forma atómica. Devuelve False si no se pudo."""
	if not puede_escribir():
		return False
	destino = ruta(nombre)
	temporal = None
	try:
		os.makedirs(os.path.dirname(destino), exist_ok=True)
		descriptor, temporal = tempfile.mkstemp(prefix=".datos-", suffix=".tmp", dir=os.path.dirname(destino))
		with os.fdopen(descriptor, "w", encoding="utf-8", newline="\n") as fichero:
			json.dump(datos, fichero, ensure_ascii=False, indent="\t", sort_keys=True)
			fichero.write("\n")
		os.replace(temporal, destino)
		return True
	except OSError:
		log.error(f"Tiresias: no se pudo guardar {nombre}", exc_info=True)
		return False
	finally:
		if temporal is not None and os.path.exists(temporal):
			try:
				os.remove(temporal)
			except OSError:
				log.debugWarning("Tiresias: no se pudo borrar un fichero temporal", exc_info=True)


def opciones() -> dict[str, bool]:
	"""Opciones actuales: las guardadas, completadas con los valores iniciales."""
	guardadas = leer_json(FICHERO_OPCIONES)
	# Solo valen los booleanos de verdad: cualquier otra cosa es un fichero retocado a mano.
	return {clave: guardadas[clave] if isinstance(guardadas.get(clave), bool) else defecto for clave, defecto in POR_DEFECTO.items()}


def guardar_opciones(cambios: dict[str, bool]) -> bool:
	"""Cambia las opciones indicadas y las guarda. Devuelve False si no se pudo escribir."""
	nuevas = opciones()
	for clave, valor in cambios.items():
		if clave in POR_DEFECTO:
			nuevas[clave] = bool(valor)
	return escribir_json(FICHERO_OPCIONES, nuevas)


def estado() -> dict:
	"""Estado de los actualizadores (última comprobación, versión omitida, revisión de idiomas)."""
	return leer_json(FICHERO_ESTADO)


def guardar_estado(**cambios) -> bool:
	return escribir_json(FICHERO_ESTADO, {**estado(), **cambios})
