# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Tareas de instalación del complemento Tiresias TTS.

Al desinstalar, si la persona marcó «Borrar todo rastro de Tiresias TTS al
desinstalar el complemento» (pestaña «Actualizaciones» del panel), se borra todo
lo que el complemento ha dejado en la configuración de NVDA:

1. Los ajustes del sintetizador: la sección ``[speech] [[tiresias]]`` de
   ``nvda.ini`` y de cada perfil de configuración, y la línea
   ``synth = tiresias`` si Tiresias era el sintetizador elegido (NVDA vuelve
   entonces a su sintetizador por defecto).
2. Los diccionarios de voz que NVDA guardó para las voces de Tiresias
   (``speechDicts/voiceDicts.v1/tiresias``).
3. La carpeta ``tiresias`` de la configuración: el diccionario de pronunciación,
   los perfiles de voz, las opciones y el estado de los actualizadores.
4. Los gestos asignados a las órdenes del complemento (``gestures.ini``).

Si la casilla no está marcada no se borra nada: los ajustes, el diccionario y
los perfiles quedan para una instalación posterior. Tampoco se borra nada
cuando NVDA quita la versión anterior para instalar una actualización, ni en las
pantallas seguras.

NVDA ejecuta esta tarea al arrancar, antes de cargar el sintetizador y los
gestos, con el fichero de configuración ya leído: por eso los ajustes se quitan
a la vez del fichero y de la configuración que NVDA tiene en memoria (si no,
NVDA los volvería a escribir al salir).

Este módulo no puede importar el resto del complemento: NVDA lo carga suelto.
Los nombres que comparte con él se comprueban en las pruebas.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import stat
import tempfile

import globalVars
from logHandler import log

NOMBRE_COMPLEMENTO = "tiresiasTTS"
NOMBRE_CONTROLADOR = "tiresias"
#: Carpeta de datos del complemento dentro de la configuración del usuario de NVDA.
CARPETA_DATOS = "tiresias"
FICHERO_OPCIONES = "opciones.json"
CLAVE_BORRAR = "borrarAlDesinstalar"
#: Sección de gestures.ini con los gestos de las órdenes del complemento.
SECCION_GESTOS = "globalPlugins.tiresias.GlobalPlugin"

_CABECERA = re.compile(r"^[ \t]*(\[+)[ \t]*(.*?)[ \t]*(\]+)[ \t]*(?:#.*)?$")


# ── Decidir si hay que borrar ─────────────────────────────────────────────────

def borrado_pedido(carpeta_config: str) -> bool:
	"""Indica si la persona marcó la casilla de borrar todo rastro al desinstalar."""
	try:
		with open(os.path.join(carpeta_config, CARPETA_DATOS, FICHERO_OPCIONES), encoding="utf-8-sig") as fichero:
			datos = json.load(fichero)
	except (OSError, ValueError):
		return False
	return isinstance(datos, dict) and datos.get(CLAVE_BORRAR) is True


def es_actualizacion(carpeta_config: str) -> bool:
	"""Indica si NVDA está quitando la versión anterior para poner otra. Ante la duda, sí."""
	try:
		import addonHandler
		from addonStore.models.status import AddonStateCategory

		if NOMBRE_COMPLEMENTO in addonHandler.state[AddonStateCategory.PENDING_INSTALL]:
			return True
		sufijo = addonHandler.ADDON_PENDINGINSTALL_SUFFIX
		return os.path.isdir(os.path.join(carpeta_config, "addons", NOMBRE_COMPLEMENTO + sufijo))
	except Exception:
		log.warning("Tiresias: no se pudo saber si es una actualización; no se borra nada", exc_info=True)
		return True


# ── Ficheros .ini de NVDA, sin reescribir nada más que lo que se quita ────────

def _cabecera(linea: str) -> tuple[int, str] | None:
	"""(profundidad, nombre) si la línea abre una sección, o None."""
	coincidencia = _CABECERA.match(linea.rstrip("\r\n"))
	if coincidencia is None or len(coincidencia.group(1)) != len(coincidencia.group(3)):
		return None
	return len(coincidencia.group(1)), coincidencia.group(2).strip("'\"")


def quitar_de_ini(texto: str, seccion: list[str], claves: dict[tuple[str, ...], dict[str, str]] | None = None) -> str:
	"""Quita una sección entera (con sus subsecciones) y, de otras secciones, claves con un valor dado.

	``seccion`` es la ruta de la sección que se borra, por ejemplo
	``["speech", "tiresias"]``. ``claves`` es {ruta de sección: {clave: valor}}:
	la clave solo se quita si tiene exactamente ese valor. El resto del texto
	queda byte a byte como estaba.
	"""
	claves = claves or {}
	camino: list[str] = []
	saltando: int | None = None
	resultado = []
	for linea in texto.splitlines(keepends=True):
		cabecera = _cabecera(linea)
		if cabecera is not None:
			profundidad, nombre = cabecera
			if saltando is not None:
				if profundidad > saltando:
					continue
				saltando = None
			camino = camino[: profundidad - 1] + [nombre]
			if camino == seccion:
				saltando = profundidad
				continue
		elif saltando is not None:
			continue
		else:
			buscadas = claves.get(tuple(camino))
			if buscadas and "=" in linea:
				clave, _igual, valor = linea.partition("=")
				valor = valor.split("#", 1)[0].strip().strip("'\"")
				if buscadas.get(clave.strip().strip("'\"")) == valor:
					continue
		resultado.append(linea)
	return "".join(resultado)


def _reescribir(ruta: str, transformar) -> bool:
	"""Aplica ``transformar(texto)`` a un fichero de texto UTF-8. Devuelve True si cambió."""
	try:
		with open(ruta, "rb") as fichero:
			octetos = fichero.read()
	except FileNotFoundError:
		return False
	marca = b"\xef\xbb\xbf" if octetos.startswith(b"\xef\xbb\xbf") else b""
	try:
		texto = octetos[len(marca) :].decode("utf-8")
	except UnicodeDecodeError:
		log.warning(f"Tiresias: {ruta} no es UTF-8; no se toca")
		return False
	nuevo = transformar(texto)
	if nuevo == texto:
		return False
	descriptor, temporal = tempfile.mkstemp(prefix=".tiresias-", suffix=".tmp", dir=os.path.dirname(ruta))
	try:
		with os.fdopen(descriptor, "wb") as fichero:
			fichero.write(marca + nuevo.encode("utf-8"))
		os.replace(temporal, ruta)
	finally:
		if os.path.exists(temporal):
			os.remove(temporal)
	return True


def _quitar_ajustes_del_sintetizador(texto: str) -> str:
	return quitar_de_ini(texto, ["speech", NOMBRE_CONTROLADOR], {("speech",): {"synth": NOMBRE_CONTROLADOR}})


def limpiar_ficheros_de_configuracion(carpeta_config: str) -> list[str]:
	"""Quita los ajustes de Tiresias de nvda.ini y de los perfiles. Devuelve los ficheros cambiados."""
	rutas = [os.path.join(carpeta_config, "nvda.ini")]
	perfiles = os.path.join(carpeta_config, "profiles")
	try:
		rutas += [os.path.join(perfiles, n) for n in sorted(os.listdir(perfiles)) if n.lower().endswith(".ini")]
	except OSError:
		# Sin carpeta de perfiles no hay nada más que mirar.
		log.debug("Tiresias: no hay perfiles de configuración que revisar")
	cambiados = []
	for ruta in rutas:
		try:
			if _reescribir(ruta, _quitar_ajustes_del_sintetizador):
				cambiados.append(ruta)
		except OSError:
			log.error(f"Tiresias: no se pudo limpiar {ruta}", exc_info=True)
	return cambiados


def limpiar_gestos(carpeta_config: str) -> bool:
	"""Quita de gestures.ini los gestos asignados a las órdenes del complemento."""
	try:
		return _reescribir(
			os.path.join(carpeta_config, "gestures.ini"),
			lambda texto: quitar_de_ini(texto, [SECCION_GESTOS]),
		)
	except OSError:
		log.error("Tiresias: no se pudieron quitar los gestos del complemento", exc_info=True)
		return False


# ── La configuración que NVDA ya tiene en memoria ─────────────────────────────

def limpiar_configuracion_en_memoria() -> int:
	"""Quita los ajustes de Tiresias de los perfiles que NVDA tiene cargados. Devuelve cuántos cambió."""
	import config

	conf = getattr(config, "conf", None)
	if conf is None:
		return 0
	perfiles = list(getattr(conf, "_profileCache", {}).values()) or list(getattr(conf, "profiles", []))
	cambiados = 0
	for perfil in perfiles:
		habla = perfil.get("speech") if hasattr(perfil, "get") else None
		if habla is None or not hasattr(habla, "get"):
			continue
		cambiado = False
		if NOMBRE_CONTROLADOR in habla:
			del habla[NOMBRE_CONTROLADOR]
			cambiado = True
		if habla.get("synth") == NOMBRE_CONTROLADOR:
			del habla["synth"]
			cambiado = True
		cambiados += cambiado
	# NVDA recuerda los valores ya leídos: se olvidan para que vuelva a mirarlos.
	vista = getattr(getattr(conf, "rootSection", None), "_cache", {}).get("speech")
	recordado = getattr(vista, "_cache", None)
	if isinstance(recordado, dict):
		recordado.pop(NOMBRE_CONTROLADOR, None)
		recordado.pop("synth", None)
	return cambiados


# ── Carpetas y ficheros ───────────────────────────────────────────────────────

def _forzar(funcion, ruta, _error) -> None:
	"""Un fichero de solo lectura no impide el borrado: se le quita la marca y se repite."""
	os.chmod(ruta, stat.S_IWRITE)
	funcion(ruta)


def _borrar_arbol(ruta: str) -> bool:
	if not os.path.isdir(ruta):
		return False
	shutil.rmtree(ruta, onexc=_forzar)
	return True


def borrar_ficheros(carpeta_config: str) -> list[str]:
	"""Borra los diccionarios de voz de Tiresias y su carpeta de datos. Devuelve lo borrado."""
	borrados = []
	diccionarios = os.path.join(carpeta_config, "speechDicts")
	candidatos = [
		os.path.join(diccionarios, "voiceDicts.v1", NOMBRE_CONTROLADOR),
		os.path.join(carpeta_config, CARPETA_DATOS),
	]
	for ruta in candidatos:
		try:
			if _borrar_arbol(ruta):
				borrados.append(ruta)
		except OSError:
			log.error(f"Tiresias: no se pudo borrar {ruta}", exc_info=True)
	# Lo que la tienda de complementos de NVDA recuerda de este complemento.
	sueltos = [os.path.join(carpeta_config, "addons", f"{NOMBRE_COMPLEMENTO}.json")]
	try:
		# Formato antiguo de NVDA: un fichero por voz directamente en speechDicts.
		sueltos += [
			os.path.join(diccionarios, nombre)
			for nombre in os.listdir(diccionarios)
			if nombre.lower().startswith(f"{NOMBRE_CONTROLADOR}-") and nombre.lower().endswith(".dic")
		]
	except OSError:
		log.debug("Tiresias: no hay carpeta de diccionarios de voz que revisar")
	for ruta in sueltos:
		try:
			if os.path.isfile(ruta):
				os.remove(ruta)
				borrados.append(ruta)
		except OSError:
			log.error(f"Tiresias: no se pudo borrar {ruta}", exc_info=True)
	return borrados


def borrar_todo(carpeta_config: str) -> dict:
	"""Borra todo rastro de Tiresias TTS. Cada paso es independiente: si uno falla, los demás siguen."""
	hecho: dict = {"memoria": 0, "configuracion": [], "gestos": False, "ficheros": []}
	try:
		hecho["memoria"] = limpiar_configuracion_en_memoria()
	except Exception:
		log.error("Tiresias: no se pudo limpiar la configuración en memoria de NVDA", exc_info=True)
	hecho["configuracion"] = limpiar_ficheros_de_configuracion(carpeta_config)
	hecho["gestos"] = limpiar_gestos(carpeta_config)
	hecho["ficheros"] = borrar_ficheros(carpeta_config)
	log.info(
		"Tiresias: borrado completo al desinstalar. "
		f"Perfiles en memoria: {hecho['memoria']}; ficheros de configuración: {len(hecho['configuracion'])}; "
		f"gestos: {hecho['gestos']}; carpetas y ficheros: {len(hecho['ficheros'])}.",
	)
	return hecho


# ── Lo que llama NVDA ─────────────────────────────────────────────────────────

def onUninstall() -> None:  # noqa: N802 - nombre que busca NVDA
	try:
		if globalVars.appArgs.secure:
			return
		carpeta_config = globalVars.appArgs.configPath
		if not borrado_pedido(carpeta_config) or es_actualizacion(carpeta_config):
			return
		borrar_todo(carpeta_config)
	except Exception:
		log.error("Tiresias: no se pudo completar el borrado al desinstalar", exc_info=True)
