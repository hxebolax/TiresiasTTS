# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Perfiles de voz de Tiresias.

Un perfil es una fotografía con nombre de todos los ajustes del sintetizador
(voz, idioma, velocidad, timbre, pausas, opciones de lectura…). Se guardan
todos juntos en un fichero JSON dentro de la carpeta de configuración del
usuario de NVDA, fuera de la carpeta del complemento, para que sobrevivan a las
actualizaciones.

Este módulo no importa nada de NVDA al cargarse: la ruta por defecto se calcula
en ``ruta_por_defecto``, que es la única función que consulta a NVDA.
"""

from __future__ import annotations

import json
import os
import tempfile

NOMBRE_CARPETA = "tiresias"
NOMBRE_FICHERO = "perfiles.json"

#: Versión del formato del fichero, por si cambia en el futuro.
FORMATO = 1

MAX_NOMBRE = 60

#: Códigos de error de ``validar_nombre``; el panel los traduce a mensajes.
ERROR_NOMBRE_VACIO = "nombre_vacio"
ERROR_NOMBRE_LARGO = "nombre_largo"

#: Un perfil: identificador del ajuste de NVDA → valor (entero, booleano o texto).
Perfil = dict[str, "int | bool | str"]


def ruta_por_defecto() -> str:
	"""Ruta del fichero de perfiles dentro de la configuración del usuario de NVDA."""
	try:
		import NVDAState

		base = NVDAState.WritePaths.configDir
	except (ImportError, AttributeError):
		import globalVars

		base = globalVars.appArgs.configPath
	return os.path.join(base, NOMBRE_CARPETA, NOMBRE_FICHERO)


def normalizar_nombre(nombre: str) -> str:
	"""Nombre sin caracteres de control ni espacios sobrantes."""
	limpio = "".join(c if c >= " " and c != "\x7f" else " " for c in nombre)
	return " ".join(limpio.split())


def validar_nombre(nombre: str) -> str | None:
	"""Devuelve un código de error, o None si el nombre sirve."""
	nombre = normalizar_nombre(nombre)
	if not nombre:
		return ERROR_NOMBRE_VACIO
	if len(nombre) > MAX_NOMBRE:
		return ERROR_NOMBRE_LARGO
	return None


def buscar(perfiles: dict[str, Perfil], nombre: str) -> str | None:
	"""Nombre guardado que coincide con ``nombre`` sin distinguir mayúsculas, o None."""
	buscado = normalizar_nombre(nombre).casefold()
	for existente in perfiles:
		if existente.casefold() == buscado:
			return existente
	return None


def _valor_valido(valor: object) -> bool:
	# bool es subclase de int: ambos sirven; nada de listas, None ni decimales.
	return isinstance(valor, (bool, int, str))


def _depurar(datos: object) -> dict[str, Perfil]:
	"""Se queda solo con lo que tiene forma de perfil; lo demás se descarta."""
	if not isinstance(datos, dict):
		return {}
	perfiles = datos.get("perfiles")
	if not isinstance(perfiles, dict):
		return {}
	resultado: dict[str, Perfil] = {}
	for nombre, ajustes in perfiles.items():
		if not isinstance(nombre, str) or validar_nombre(nombre) is not None or not isinstance(ajustes, dict):
			continue
		resultado[normalizar_nombre(nombre)] = {
			str(clave): valor for clave, valor in ajustes.items() if isinstance(clave, str) and _valor_valido(valor)
		}
	return resultado


def leer(ruta: str | None = None) -> dict[str, Perfil]:
	"""Lee los perfiles. Si el fichero no existe, devuelve un diccionario vacío.

	Lanza OSError si el fichero existe pero no se puede leer y ValueError si no
	contiene JSON válido.
	"""
	ruta = ruta or ruta_por_defecto()
	try:
		with open(ruta, encoding="utf-8-sig") as fichero:
			contenido = fichero.read()
	except FileNotFoundError:
		return {}
	return _depurar(json.loads(contenido))


def guardar(perfiles: dict[str, Perfil], ruta: str | None = None) -> None:
	"""Guarda los perfiles de forma atómica (temporal + sustitución).

	Lanza OSError si no se puede escribir.
	"""
	ruta = ruta or ruta_por_defecto()
	carpeta = os.path.dirname(ruta)
	os.makedirs(carpeta, exist_ok=True)
	texto = json.dumps({"formato": FORMATO, "perfiles": perfiles}, ensure_ascii=False, indent="\t", sort_keys=True)
	descriptor, temporal = tempfile.mkstemp(prefix=".perfiles-", suffix=".tmp", dir=carpeta)
	try:
		with os.fdopen(descriptor, "w", encoding="utf-8", newline="\n") as fichero:
			fichero.write(texto + "\n")
		os.replace(temporal, ruta)
	finally:
		if os.path.exists(temporal):
			os.remove(temporal)
