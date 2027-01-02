# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Traducciones y documentación nuevas del complemento, sin esperar a una versión nueva.

Sigue la idea del actualizador de recursos de Limpia NVDA: en GitHub hay una
versión aparte, etiquetada ``recursos_<mayor>.<menor>`` (por ejemplo
``recursos_1.1`` para todas las 1.1.x), con un ZIP que solo trae las carpetas
``locale`` y ``doc`` del complemento. Aquí, además, ese ZIP va acompañado de un
manifiesto firmado por el autor, igual que el paquete del complemento, y solo se
instala si la firma, el tamaño y el SHA-256 cuadran.

Qué actualiza: los textos de la interfaz del complemento (``locale``) y su
manual (``doc``). NO actualiza los idiomas en que habla el sintetizador: esas
tablas van dentro del motor (``tiresias.dll``) y solo cambian con una versión
nueva del complemento.

Del ZIP solo se aceptan estos ficheros, y cualquier otro lo invalida entero:

- ``locale/<idioma>/LC_MESSAGES/nvda.mo`` y ``locale/<idioma>/manifest.ini``;
- ``doc/<idioma>/<nombre>.html`` y ``doc/style.css``;
- ``recursos_info.json``, con la revisión del paquete.

La revisión es un número que crece con el tiempo (año, mes, día, hora y minuto).
El complemento lleva la suya, la de cuando se construyó, y solo se instala un
paquete de recursos más nuevo que lo que ya hay: así unas traducciones antiguas
nunca pisan las de un complemento más reciente.
"""

from __future__ import annotations

import hashlib
import hmac
import io
import json
import os
import re
import tempfile
import urllib.error
import zipfile

import addonHandler
import gui
import ui
import wx
from logHandler import log

from . import actualizador
from .actualizador import BusquedaDiaria, ErrorActualizacion
from .comun import NOMBRE_COMPLEMENTO
from .firma import firma_valida

addonHandler.initTranslation()

ASSET_MANIFIESTO = f"{NOMBRE_COMPLEMENTO}-recursos.json"
ASSET_PAQUETE = f"{NOMBRE_COMPLEMENTO}_recursos.zip"
FICHERO_INFO = "recursos_info.json"
MAX_PAQUETE = 16 * 1024 * 1024
#: Límites al descomprimir, por si el ZIP fuese una «bomba».
MAX_DESCOMPRIMIDO = 64 * 1024 * 1024
MAX_FICHEROS = 2000

_IDIOMA = r"[A-Za-z]{2,3}(?:_[A-Za-z0-9]{2,8})?"
_PERMITIDOS = (
	re.compile(rf"locale/({_IDIOMA})/LC_MESSAGES/nvda\.mo"),
	re.compile(rf"locale/({_IDIOMA})/manifest\.ini"),
	re.compile(rf"doc/({_IDIOMA})/[A-Za-z0-9_-]+\.html"),
	re.compile(r"doc/style\.css"),
)
_MAGIA_MO = (b"\xde\x12\x04\x95", b"\x95\x04\x12\xde")


def serie(version: str) -> str:
	"""«1.1.3» → «1.1»: los recursos valen para todas las revisiones de una misma serie."""
	mayor, menor = actualizador.version_tupla(version)[:2]
	return f"{mayor}.{menor}"


def etiqueta(version: str) -> str:
	return f"recursos_{serie(version)}"


def direccion_del_paquete(version: str) -> str:
	return f"{actualizador.URL_PROYECTO}/releases/download/{etiqueta(version)}/{ASSET_PAQUETE}"


def carpeta_del_complemento() -> str:
	return addonHandler.getCodeAddon().path


def revision_instalada(carpeta: str | None = None) -> int:
	"""Revisión de los recursos que hay en la carpeta del complemento (0 si no se sabe)."""
	try:
		with open(os.path.join(carpeta or carpeta_del_complemento(), FICHERO_INFO), encoding="utf-8") as fichero:
			revision = json.load(fichero).get("revision")
	except (OSError, ValueError, AttributeError):
		return 0
	return revision if type(revision) is int and revision > 0 else 0


def validar_manifiesto(info, version: str) -> dict:
	"""Comprueba la firma y el contenido del manifiesto de recursos. Lo devuelve o lanza ErrorActualizacion."""
	if not isinstance(info, dict) or not firma_valida(info):
		# Translators: Error of the language updater of Tiresias.
		raise ErrorActualizacion(_("The signature of the language package is not valid."))
	if info.get("addon") != NOMBRE_COMPLEMENTO or info.get("tipo") != "recursos" or info.get("serie") != serie(version):
		# Translators: Error of the language updater of Tiresias.
		raise ErrorActualizacion(_("The signed language package is not for this version of Tiresias TTS."))
	if info.get("url") != direccion_del_paquete(version):
		# Translators: Error of the language updater of Tiresias.
		raise ErrorActualizacion(_("The address of the language package is not the expected one."))
	if type(info.get("revision")) is not int or info["revision"] <= 0:
		# Translators: Error of the language updater of Tiresias.
		raise ErrorActualizacion(_("The signed revision of the language package is not valid."))
	if type(info.get("tamano")) is not int or not 0 < info["tamano"] <= MAX_PAQUETE:
		# Translators: Error of the language updater of Tiresias.
		raise ErrorActualizacion(_("The signed size of the language package is not valid."))
	if not isinstance(info.get("sha256"), str) or not re.fullmatch(r"[0-9a-f]{64}", info["sha256"]):
		# Translators: Error of the language updater of Tiresias.
		raise ErrorActualizacion(_("The signed SHA-256 of the language package is not valid."))
	return info


def buscar(version: str) -> dict | None:
	"""Consulta la versión de recursos de esta serie. Devuelve su manifiesto validado, o None si no hay."""
	marca = etiqueta(version)
	try:
		datos = json.loads(
			actualizador.leer(
				f"https://api.github.com/repos/{actualizador.REPOSITORIO}/releases/tags/{marca}",
				actualizador.MAX_METADATOS,
			).decode("utf-8"),
		)
	except urllib.error.HTTPError as error:
		if error.code == 404:
			# No se han publicado recursos para esta serie.
			return None
		raise
	adjuntos = datos.get("assets") if isinstance(datos, dict) else None
	adjunto = next(
		(a for a in adjuntos if isinstance(a, dict) and a.get("name") == ASSET_MANIFIESTO),
		None,
	) if isinstance(adjuntos, list) else None
	if adjunto is None:
		return None
	esperado = f"{actualizador.URL_PROYECTO}/releases/download/{marca}/{ASSET_MANIFIESTO}"
	if adjunto.get("browser_download_url") != esperado:
		# Translators: Error of the language updater of Tiresias.
		raise ErrorActualizacion(_("The manifest of the language package does not come from the expected place."))
	return validar_manifiesto(json.loads(actualizador.leer(esperado, actualizador.MAX_METADATOS).decode("utf-8")), version)


def descargar(info: dict) -> bytes:
	"""Descarga el ZIP de recursos y lo comprueba contra lo firmado."""
	datos = actualizador.leer(info["url"], info["tamano"], actualizador.ESPERA_DESCARGA_S)
	if len(datos) != info["tamano"] or not hmac.compare_digest(hashlib.sha256(datos).hexdigest(), info["sha256"]):
		# Translators: Error of the language updater of Tiresias.
		raise ErrorActualizacion(_("The downloaded language package does not match the signed one (size or SHA-256)."))
	return datos


def idioma_de(nombre: str) -> str | None:
	"""Idioma al que pertenece un fichero permitido, «» si es común, o None si no está permitido."""
	for patron in _PERMITIDOS:
		coincidencia = patron.fullmatch(nombre)
		if coincidencia:
			return coincidencia.group(1) if coincidencia.groups() else ""
	return None


def leer_paquete(datos: bytes, revision: int) -> dict[str, bytes]:
	"""Abre el ZIP y devuelve {ruta: contenido} tras revisarlo entero. Lanza ErrorActualizacion si algo no cuadra."""
	# Translators: Error of the language updater of Tiresias.
	mensaje = _("The language package is damaged or has files that are not translations or documentation.")
	contenido: dict[str, bytes] = {}
	try:
		with zipfile.ZipFile(io.BytesIO(datos)) as paquete:
			entradas = [e for e in paquete.infolist() if not e.is_dir()]
			if len(entradas) > MAX_FICHEROS or sum(e.file_size for e in entradas) > MAX_DESCOMPRIMIDO:
				raise ErrorActualizacion(mensaje)
			for entrada in entradas:
				nombre = entrada.filename
				if nombre != FICHERO_INFO and idioma_de(nombre) is None:
					log.warning(f"Tiresias: fichero no permitido en el paquete de idiomas: {nombre!r}")
					raise ErrorActualizacion(mensaje)
				contenido[nombre] = paquete.read(entrada)
	except (zipfile.BadZipFile, OSError, RuntimeError, ValueError):
		log.warning("Tiresias: el paquete de idiomas no se puede abrir", exc_info=True)
		raise ErrorActualizacion(mensaje) from None
	try:
		interna = json.loads(contenido.pop(FICHERO_INFO).decode("utf-8")).get("revision")
	except (KeyError, ValueError, AttributeError):
		raise ErrorActualizacion(mensaje) from None
	if interna != revision or not contenido:
		raise ErrorActualizacion(mensaje)
	for nombre, octetos in contenido.items():
		if nombre.endswith(".mo"):
			correcto = octetos[:4] in _MAGIA_MO
		else:
			try:
				octetos.decode("utf-8")
				correcto = True
			except UnicodeDecodeError:
				correcto = False
		if not correcto:
			log.warning(f"Tiresias: fichero con formato inesperado en el paquete de idiomas: {nombre!r}")
			raise ErrorActualizacion(mensaje)
	return contenido


def _escribir(ruta: str, octetos: bytes) -> None:
	"""Escritura atómica: el fichero anterior sigue entero hasta que el nuevo está completo."""
	os.makedirs(os.path.dirname(ruta), exist_ok=True)
	descriptor, temporal = tempfile.mkstemp(prefix=".recurso-", suffix=".tmp", dir=os.path.dirname(ruta))
	try:
		with os.fdopen(descriptor, "wb") as fichero:
			fichero.write(octetos)
		os.replace(temporal, ruta)
	finally:
		if os.path.exists(temporal):
			os.remove(temporal)


def instalar(contenido: dict[str, bytes], revision: int, carpeta: str | None = None) -> dict:
	"""Copia los recursos a la carpeta del complemento. Devuelve qué idiomas han cambiado."""
	carpeta = carpeta or carpeta_del_complemento()
	idiomas: set[str] = set()
	cambiados = 0
	for nombre in sorted(contenido):
		destino = os.path.join(carpeta, *nombre.split("/"))
		try:
			with open(destino, "rb") as fichero:
				if fichero.read() == contenido[nombre]:
					continue
		except OSError:
			# Fichero nuevo (un idioma que el complemento no traía): se crea.
			log.debug(f"Tiresias: recurso nuevo: {nombre}")
		_escribir(destino, contenido[nombre])
		cambiados += 1
		idioma = idioma_de(nombre)
		if idioma:
			idiomas.add(idioma)
	# La revisión se apunta dentro del complemento: si se reinstala, vuelve a valer la suya.
	_escribir(os.path.join(carpeta, FICHERO_INFO), (json.dumps({"revision": revision}) + "\n").encode("utf-8"))
	return {"cambiados": cambiados, "idiomas": sorted(idiomas), "revision": revision}


class ActualizadorRecursos(BusquedaDiaria):
	"""Busca e instala traducciones y documentación nuevas, sola cada día o cuando se le pide."""

	opcion = "actualizarRecursos"
	clave_estado = "ultimaComprobacionRecursos"
	clave_proxima = "proximaComprobacionRecursos"
	clave_fallos = "fallosSeguidosRecursos"
	#: Un poco después de la búsqueda de versiones, para no coincidir con ella.
	retraso_inicio_ms = actualizador.RETRASO_INICIO_MS + 15000
	nombre_hilo = "tiresias.recursos"

	def _texto_ocupado(self) -> str:
		# Translators: Spoken when the user asks to check for new languages of Tiresias while a check is running.
		return _("Already checking for new languages and documentation.")

	def _texto_buscando(self) -> str:
		# Translators: Spoken when the user asks to check for new languages of Tiresias.
		return _("Checking for new languages and documentation...")

	def _buscar(self) -> dict | None:
		"""Todo el trabajo, en el hilo aparte: consultar, descargar, comprobar y copiar."""
		version = actualizador.version_instalada()
		info = buscar(version)
		if info is None or info["revision"] <= revision_instalada():
			return None
		contenido = leer_paquete(descargar(info), info["revision"])
		return instalar(contenido, info["revision"])

	def _resultado(self, manual: bool, hecho, error) -> None:
		# Translators: Title of the messages of the language updater of Tiresias.
		titulo = _("Tiresias TTS languages")
		if error is not None:
			log.info(f"Tiresias: no se pudieron buscar idiomas nuevos: {error}")
			if manual:
				gui.messageBox(self._texto_de_error(error), titulo, wx.OK | wx.ICON_ERROR)
			return
		if hecho is not None and hecho["cambiados"]:
			log.info(f"Tiresias: recursos actualizados a la revisión {hecho['revision']}: {hecho['idiomas']}")
			# Translators: Said after the translations or the user guide of Tiresias have been updated.
			texto = _("The translations or the user guide of Tiresias TTS have been updated. Restart NVDA to see them.")
			if manual:
				gui.messageBox(texto, titulo, wx.OK | wx.ICON_INFORMATION)
			else:
				# La búsqueda automática no interrumpe con una ventana.
				ui.message(texto)
		elif manual:
			gui.messageBox(
				# Translators: Shown after checking for new languages of Tiresias when there is nothing newer.
				_("There are no new translations or documentation for this version of Tiresias TTS."),
				titulo,
				wx.OK | wx.ICON_INFORMATION,
			)


_actualizador: ActualizadorRecursos | None = None


def obtener() -> ActualizadorRecursos:
	"""El único actualizador de recursos del complemento (se crea la primera vez que hace falta)."""
	global _actualizador
	if _actualizador is None:
		_actualizador = ActualizadorRecursos()
	return _actualizador
