# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Diccionario de pronunciación del motor Tiresias.

El diccionario es un fichero de texto UTF-8 con una entrada por línea,
«palabra=texto que se dirá». Las líneas vacías y las que empiezan por «#» se
ignoran. Se guarda en la carpeta de configuración del usuario de NVDA, fuera de
la carpeta del complemento, para que sobreviva a las actualizaciones.

Este módulo no importa nada de NVDA al cargarse: la ruta por defecto se calcula
en ``ruta_por_defecto``, que es la única función que consulta a NVDA.
"""

from __future__ import annotations

import os
import tempfile

#: Límites que aplica el motor (``Config::cargar_diccionario``): lo que los
#: supere se descartaría en silencio, así que se valida antes.
MAX_PALABRA = 64
MAX_TEXTO = 256

NOMBRE_CARPETA = "tiresias"
NOMBRE_FICHERO = "diccionario.txt"

#: Códigos de error de ``validar``; el panel los traduce a mensajes.
ERROR_PALABRA_VACIA = "palabra_vacia"
ERROR_TEXTO_VACIO = "texto_vacio"
ERROR_PALABRA_LARGA = "palabra_larga"
ERROR_TEXTO_LARGO = "texto_largo"
ERROR_PALABRA_IGUAL = "palabra_con_igual"
ERROR_PALABRA_ALMOHADILLA = "palabra_con_almohadilla"

Entrada = tuple[str, str]


def ruta_por_defecto() -> str:
	"""Ruta del diccionario dentro de la configuración del usuario de NVDA."""
	try:
		import NVDAState

		base = NVDAState.WritePaths.configDir
	except (ImportError, AttributeError):
		import globalVars

		base = globalVars.appArgs.configPath
	return os.path.join(base, NOMBRE_CARPETA, NOMBRE_FICHERO)


def _limpiar(texto: str) -> str:
	"""Quita saltos de línea y caracteres de control: cada entrada es una línea."""
	return "".join(c if c >= " " and c != "\x7f" else " " for c in texto).strip()


def normalizar(palabra: str, texto: str) -> Entrada:
	"""Devuelve la entrada como la guardará el fichero y la verá el motor.

	El motor compara las palabras sin distinguir mayúsculas, así que la palabra
	se guarda en minúsculas.
	"""
	return _limpiar(palabra).lower(), _limpiar(texto)


def validar(palabra: str, texto: str) -> str | None:
	"""Devuelve un código de error, o None si la entrada es válida."""
	palabra, texto = normalizar(palabra, texto)
	if not palabra:
		return ERROR_PALABRA_VACIA
	if not texto:
		return ERROR_TEXTO_VACIO
	if "=" in palabra:
		return ERROR_PALABRA_IGUAL
	if palabra.startswith("#"):
		return ERROR_PALABRA_ALMOHADILLA
	if len(palabra) > MAX_PALABRA:
		return ERROR_PALABRA_LARGA
	if len(texto) > MAX_TEXTO:
		return ERROR_TEXTO_LARGO
	return None


def analizar(contenido: str) -> list[Entrada]:
	"""Convierte el texto de un diccionario en entradas válidas y sin repetir.

	Sigue el criterio del motor: si una palabra aparece dos veces, vale la
	última. Admite también los diccionarios de Eloquence («palabra», tabulador y
	texto). Las líneas mal formadas se descartan.
	"""
	entradas: dict[str, str] = {}
	for linea in contenido.splitlines():
		linea = linea.strip()
		# Los diccionarios de Eloquence separan con un tabulador.
		separador = "\t" if "\t" in linea else "="
		if not linea or linea.startswith("#") or separador not in linea:
			continue
		palabra, texto = linea.split(separador, 1)
		if "`" in texto:
			# Fonemas u órdenes de Eloquence: aquí se oirían como letras.
			continue
		if validar(palabra, texto) is not None:
			continue
		palabra, texto = normalizar(palabra, texto)
		entradas.pop(palabra, None)
		entradas[palabra] = texto
	return list(entradas.items())


def a_texto(entradas: list[Entrada]) -> str:
	"""Texto del diccionario tal como lo espera ``trs_diccionario``."""
	return "".join(f"{palabra}={texto}\n" for palabra, texto in entradas)


def leer(ruta: str | None = None) -> list[Entrada]:
	"""Lee el diccionario. Si el fichero no existe, devuelve una lista vacía.

	Lanza OSError si el fichero existe pero no se puede leer.
	"""
	ruta = ruta or ruta_por_defecto()
	try:
		with open(ruta, encoding="utf-8-sig", errors="replace") as fichero:
			return analizar(fichero.read())
	except FileNotFoundError:
		return []


def guardar(entradas: list[Entrada], ruta: str | None = None) -> None:
	"""Guarda el diccionario de forma atómica (temporal + sustitución).

	Así un corte de corriente o un fallo a mitad de la escritura no deja un
	diccionario truncado. Lanza OSError si no se puede escribir.
	"""
	ruta = ruta or ruta_por_defecto()
	carpeta = os.path.dirname(ruta)
	os.makedirs(carpeta, exist_ok=True)
	descriptor, temporal = tempfile.mkstemp(prefix=".diccionario-", suffix=".tmp", dir=carpeta)
	try:
		with os.fdopen(descriptor, "w", encoding="utf-8", newline="\n") as fichero:
			fichero.write(a_texto(entradas))
		os.replace(temporal, ruta)
	finally:
		if os.path.exists(temporal):
			os.remove(temporal)


def fusionar(actuales: list[Entrada], nuevas: list[Entrada]) -> list[Entrada]:
	"""Añade ``nuevas`` a ``actuales``; si una palabra ya existe, se sustituye."""
	resultado = dict(actuales)
	for palabra, texto in nuevas:
		resultado[palabra] = texto
	return list(resultado.items())
