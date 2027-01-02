# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Versiones nuevas del complemento, publicadas en GitHub y firmadas por el autor.

Sigue el método del complemento Limpia NVDA del mismo autor:

1. Pregunta a GitHub por la última versión estable del repositorio
   (``REPOSITORIO``, la única constante con su nombre).
2. De esa versión solo acepta el manifiesto ``tiresiasTTS-actualizacion.json``:
   un JSON firmado con la clave del autor (``firma.py``) que dice la versión, la
   dirección exacta del paquete, su tamaño y su SHA-256.
3. Si la versión es más nueva que la instalada, lo dice y, si la persona quiere,
   descarga el paquete, comprueba tamaño y SHA-256 contra lo firmado y lo
   instala con el mecanismo de complementos de NVDA.

Nada de red ocurre en el hilo principal: las peticiones van en un hilo aparte,
con tiempo máximo, y el resultado vuelve con ``wx.CallAfter``. Si no hay
conexión, la búsqueda automática solo deja una línea en el registro. En las
pantallas seguras y en la versión de la Tienda de Windows no se busca nada.

Salga bien o mal, se guarda cuándo toca la búsqueda automática siguiente, así
que reiniciar NVDA no la adelanta: un día si salió bien o si lo publicado no es
válido, lo que pida GitHub si limita las consultas y, con cualquier otro error,
una hora que se dobla con cada fallo seguido. Lo pedido a mano no espera nunca.
"""

from __future__ import annotations

import email.utils
import hashlib
import hmac
import json
import os
import re
import tempfile
import threading
import time
import urllib.error
import urllib.request

import addonHandler
import globalVars
import gui
import languageHandler
import ui
import wx
from gui import guiHelper
from logHandler import log
from synthDrivers import _tiresias_ayuda as _ayuda

from . import opciones
from .comun import NOMBRE_COMPLEMENTO
from .firma import firma_valida

addonHandler.initTranslation()

#: Repositorio de GitHub del proyecto, «usuario/nombre». ES LA ÚNICA CONSTANTE
#: con su nombre: de aquí salen la dirección de la API, las de las descargas y
#: el campo «url» del manifiesto (``construir.py`` y ``firmar.py`` la leen de aquí).
REPOSITORIO = "hxebolax/TiresiasTTS"
URL_PROYECTO = f"https://github.com/{REPOSITORIO}"
URL_API = f"https://api.github.com/repos/{REPOSITORIO}/releases/latest"
#: Nombre del manifiesto firmado que acompaña al paquete en cada versión.
ASSET_MANIFIESTO = f"{NOMBRE_COMPLEMENTO}-actualizacion.json"
MAX_METADATOS = 512 * 1024
MAX_PAQUETE = 64 * 1024 * 1024
BLOQUE = 64 * 1024
#: Una búsqueda automática al día como mucho, y la primera un rato después de arrancar.
INTERVALO_S = 24 * 3600
RETRASO_INICIO_MS = 20000
#: Espera tras una búsqueda fallida. Se dobla con cada fallo seguido, hasta INTERVALO_S.
REINTENTO_S = 3600
ESPERA_METADATOS_S = 20
ESPERA_DESCARGA_S = 60
#: Cabeceras genéricas: no llevan ningún dato de la persona ni de su equipo.
CABECERAS = {"User-Agent": "NVDA-addon-updater", "Accept": "application/vnd.github+json"}


class ErrorActualizacion(Exception):
	"""Fallo que se puede explicar a la persona tal cual."""


class _SoloHttps(urllib.request.HTTPRedirectHandler):
	"""GitHub redirige las descargas a otro servidor: se acepta, pero solo por HTTPS."""

	def redirect_request(self, req, fp, code, msg, headers, newurl):  # noqa: N802 - firma de urllib
		if not newurl.lower().startswith("https://"):
			raise urllib.error.HTTPError(newurl, code, "redirección a una dirección que no es HTTPS", headers, fp)
		return super().redirect_request(req, fp, code, msg, headers, newurl)


def abrir(url: str, espera: float):
	"""Abre una dirección HTTPS con tiempo máximo. Es el único punto del módulo que toca la red."""
	if not url.lower().startswith("https://"):
		raise ErrorActualizacion(f"Dirección no permitida: {url}")
	peticion = urllib.request.Request(url, headers=CABECERAS)
	return urllib.request.build_opener(_SoloHttps).open(peticion, timeout=espera)


def version_tupla(version: str) -> tuple[int, ...]:
	"""«1.2» → (1, 2, 0, 0), para comparar versiones."""
	partes = [int(numero) for numero in re.findall(r"\d+", str(version))[:4]]
	return tuple(partes + [0] * (4 - len(partes)))


def version_instalada() -> str:
	try:
		return str(addonHandler.getCodeAddon().manifest["version"])
	except Exception:
		log.debugWarning("Tiresias: no se pudo leer la versión instalada del complemento", exc_info=True)
		return "0"


def leer(url: str, maximo: int, espera: float = ESPERA_METADATOS_S) -> bytes:
	"""Descarga un fichero pequeño entero, con límite de tamaño."""
	with abrir(url, espera) as respuesta:
		datos = respuesta.read(maximo + 1)
	if len(datos) > maximo:
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The answer of the server is too large."))
	return datos


def limite_de_github(error) -> float | None:
	"""Segundos que pide esperar GitHub si ha limitado las consultas (0 si no dice cuántos), o None si el error es otro."""
	if not isinstance(error, urllib.error.HTTPError) or error.code not in (403, 429):
		return None
	cabeceras = error.headers or {}
	pedida = str(cabeceras.get("Retry-After") or "").strip()
	agotadas = str(cabeceras.get("X-RateLimit-Remaining") or "").strip() == "0"
	if error.code == 403 and not pedida and not agotadas:
		# Un 403 corriente: acceso denegado, no exceso de consultas.
		return None
	try:
		if re.fullmatch(r"[0-9]+", pedida):
			return float(pedida)
		if pedida:
			return max(0.0, email.utils.parsedate_to_datetime(pedida).timestamp() - time.time())
	except (ValueError, OverflowError, OSError):
		log.debugWarning(f"Tiresias: Retry-After no se entiende: {pedida!r}")
	if agotadas:
		reinicio = str(cabeceras.get("X-RateLimit-Reset") or "").strip()
		if re.fullmatch(r"[0-9]+", reinicio):
			return max(0.0, float(reinicio) - time.time())
	return 0.0


def espera_tras_error(error, fallos: int) -> float:
	"""Segundos hasta la búsqueda automática siguiente, entre REINTENTO_S e INTERVALO_S.

	``fallos``: los que van seguidos, contando este.
	"""
	if isinstance(error, (ErrorActualizacion, ValueError)):
		# Firma o datos no válidos: seguirán igual hasta que se publique otra cosa.
		return INTERVALO_S
	espera = REINTENTO_S * 2 ** min(max(fallos, 1) - 1, 10)
	# Un minuto de más, por si el reloj del equipo no va igual que el de GitHub.
	return min(INTERVALO_S, max(espera, (limite_de_github(error) or 0) + 60))


def direccion_del_paquete(version: str) -> str:
	return f"{URL_PROYECTO}/releases/download/v{version}/{NOMBRE_COMPLEMENTO}-{version}.nvda-addon"


def validar_manifiesto(info, etiqueta: str) -> dict:
	"""Comprueba la firma y el contenido del manifiesto. Lo devuelve o lanza ErrorActualizacion."""
	if not isinstance(info, dict) or not firma_valida(info):
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The signature of the update is not valid."))
	version = info.get("version")
	if info.get("addon") != NOMBRE_COMPLEMENTO or not isinstance(version, str) or not re.fullmatch(r"\d+(\.\d+){1,3}", version):
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The signed update is not for Tiresias TTS."))
	if etiqueta.lstrip("vV") != version:
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The signed version does not match the published one."))
	if info.get("url") != direccion_del_paquete(version):
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The address of the package is not the expected one."))
	if type(info.get("tamano")) is not int or not 0 < info["tamano"] <= MAX_PAQUETE:
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The signed size of the package is not valid."))
	if not isinstance(info.get("sha256"), str) or not re.fullmatch(r"[0-9a-f]{64}", info["sha256"]):
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The signed SHA-256 of the package is not valid."))
	return info


def buscar() -> dict | None:
	"""Consulta la última versión estable. Devuelve su manifiesto validado, o None si no hay ninguna."""
	try:
		datos = json.loads(leer(URL_API, MAX_METADATOS).decode("utf-8"))
	except urllib.error.HTTPError as error:
		if error.code == 404:
			# El repositorio aún no tiene versiones publicadas.
			return None
		raise
	if not isinstance(datos, dict) or datos.get("draft") or datos.get("prerelease"):
		return None
	etiqueta = str(datos.get("tag_name", ""))
	adjuntos = datos.get("assets")
	adjunto = next(
		(a for a in adjuntos if isinstance(a, dict) and a.get("name") == ASSET_MANIFIESTO),
		None,
	) if isinstance(adjuntos, list) else None
	if adjunto is None:
		# Versión publicada sin manifiesto firmado: no se ofrece.
		return None
	esperado = f"{URL_PROYECTO}/releases/download/{etiqueta}/{ASSET_MANIFIESTO}"
	if adjunto.get("browser_download_url") != esperado:
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The update manifest does not come from the expected version."))
	return validar_manifiesto(json.loads(leer(esperado, MAX_METADATOS).decode("utf-8")), etiqueta)


def descargar(info: dict, destino: str, al_progreso, cancelado: threading.Event) -> bool:
	"""Descarga el paquete y lo comprueba contra lo firmado. Devuelve False si se canceló.

	``al_progreso(porcentaje)`` se llama desde este mismo hilo.
	"""
	resumen = hashlib.sha256()
	leidos = 0
	with abrir(info["url"], ESPERA_DESCARGA_S) as respuesta, open(destino, "wb") as fichero:
		while True:
			if cancelado.is_set():
				return False
			bloque = respuesta.read(BLOQUE)
			if not bloque:
				break
			leidos += len(bloque)
			if leidos > info["tamano"]:
				# Translators: Error of the Tiresias updater.
				raise ErrorActualizacion(_("The downloaded package is larger than the signed size."))
			resumen.update(bloque)
			fichero.write(bloque)
			al_progreso(int(leidos * 100 / info["tamano"]))
	if leidos != info["tamano"] or not hmac.compare_digest(resumen.hexdigest(), info["sha256"]):
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The downloaded package does not match the signed one (size or SHA-256)."))
	return True


def novedades_en_idioma(info: dict) -> str:
	"""Las novedades de la versión en el idioma de NVDA; si no están, en inglés o en español."""
	notas = info.get("novedades") or {}
	if isinstance(notas, str):
		return notas
	if not isinstance(notas, dict):
		notas = {}
	idioma = languageHandler.getLanguage() or ""
	for clave in (idioma, idioma.split("_")[0], "en", "es"):
		if isinstance(notas.get(clave), str) and notas[clave].strip():
			return notas[clave].strip()
	# Translators: Shown in the update dialog of Tiresias when the new version has no release notes.
	return _("This version has no release notes.")


def nvda_demasiado_antigua(info: dict) -> bool:
	"""Indica si la versión nueva pide una NVDA más moderna que la que está en marcha."""
	minimo = version_tupla(info.get("nvdaMinimo", "0"))[:3]
	try:
		import addonAPIVersion

		return tuple(addonAPIVersion.CURRENT) < minimo
	except (ImportError, AttributeError, TypeError):
		log.debugWarning("Tiresias: no se pudo saber la versión de NVDA", exc_info=True)
		return False


def instalar(ruta_paquete: str, info: dict) -> None:
	"""Instala el paquete ya verificado con el mecanismo de complementos de NVDA.

	Como hace NVDA al instalar un complemento a mano: la versión nueva queda
	pendiente y la anterior se retira al reiniciar.
	"""
	try:
		from systemUtils import ExecAndPump
	except ImportError:
		from gui import ExecAndPump
	paquete = addonHandler.AddonBundle(ruta_paquete)
	if paquete.manifest.get("name") != NOMBRE_COMPLEMENTO or str(paquete.manifest.get("version")) != info["version"]:
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The downloaded package is not the expected version of Tiresias TTS."))
	if not getattr(paquete, "_hasGotRequiredSupport", True):
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("This version needs a newer version of NVDA."))
	if getattr(paquete, "canOverrideCompatibility", False):
		# NVDA la dejaría desactivada por incompatible: esa decisión es de la persona.
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("The new version is not marked as compatible with your version of NVDA, so NVDA would disable it. Install it by hand if you want to decide yourself."))
	instalados = [c for c in addonHandler.getAvailableAddons() if c.name == NOMBRE_COMPLEMENTO]
	if any(c.isPendingInstall or c.isPendingRemove for c in instalados):
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("Restart NVDA to finish a pending installation of Tiresias TTS first."))
	anterior = instalados[0] if instalados else None
	instalado = ExecAndPump(addonHandler.installAddonBundle, paquete).funcRes
	errores = getattr(paquete, "_installExceptions", None) or []
	if errores or instalado is None:
		for error in errores:
			log.error("Tiresias: error al instalar la actualización", exc_info=error)
		# Translators: Error of the Tiresias updater.
		raise ErrorActualizacion(_("NVDA could not install the package."))
	if anterior is not None:
		try:
			from addonStore.dataManager import addonDataManager

			addonDataManager._deleteCacheInstalledAddon(anterior.name)
		except Exception:
			log.debugWarning("Tiresias: no se pudo limpiar la caché de la tienda de complementos", exc_info=True)
		anterior.requestRemove()
	try:
		instalado._cleanupAddonImports()
	except Exception:
		log.debugWarning("Tiresias: no se pudieron descargar los módulos del instalador", exc_info=True)


# ════════════════════════════════════════════════════════════════════════════
# Gestor: cuándo se busca y qué se hace con el resultado
# ════════════════════════════════════════════════════════════════════════════

class BusquedaDiaria:
	"""Lo común a los dos actualizadores: una búsqueda al día, siempre fuera del hilo principal."""

	#: Clave de ``opciones.json`` que activa la búsqueda automática.
	opcion = ""
	#: Claves de ``actualizacion.json``: la hora de la última búsqueda que salió
	#: bien, la hora en que toca la siguiente y los fallos seguidos.
	clave_estado = ""
	clave_proxima = ""
	clave_fallos = ""
	retraso_inicio_ms = RETRASO_INICIO_MS
	nombre_hilo = "tiresias.busqueda"

	def __init__(self):
		self._ocupado = False
		self._parado = True
		self._temporizador = None
		#: Lo mismo que se guarda en el disco, por si no se puede escribir en él.
		self._proxima: float | None = None
		self._fallos: int | None = None

	# ── Programación ──────────────────────────────────────────────────────

	@staticmethod
	def permitido() -> bool:
		"""Ni en las pantallas seguras, ni en la versión de la Tienda de Windows, ni cuando NVDA no debe escribir en disco."""
		import config

		return not globalVars.appArgs.secure and not getattr(config, "isAppX", False) and opciones.puede_escribir()

	def iniciar(self) -> None:
		if not self.permitido():
			return
		self._parado = False
		self._programar(self.retraso_inicio_ms)

	def detener(self) -> None:
		self._parado = True
		self._parar_temporizador()

	def _parar_temporizador(self) -> None:
		temporizador, self._temporizador = self._temporizador, None
		if temporizador is not None:
			try:
				temporizador.Stop()
			except Exception:
				log.debugWarning("Tiresias: no se pudo parar el temporizador de un actualizador", exc_info=True)

	def _numero(self, clave: str) -> float:
		"""Un número del estado guardado; 0 si falta o no es un número (fichero retocado)."""
		valor = opciones.estado().get(clave)
		try:
			return float(valor) if type(valor) in (int, float) else 0.0
		except OverflowError:
			return 0.0

	def _faltan(self) -> float:
		"""Segundos hasta la búsqueda automática siguiente; 0 si ya toca."""
		proxima = self._proxima
		if proxima is None:
			# Las versiones anteriores solo guardaban la hora de la última búsqueda.
			proxima = self._numero(self.clave_proxima) or self._numero(self.clave_estado) + INTERVALO_S
		faltan = proxima - time.time()
		# Nunca se espera más de un día (con un minuto de margen): si falta más, se ha
		# cambiado el reloj o el fichero. Un NaN tampoco pasa esta comparación.
		return faltan if 0 < faltan <= INTERVALO_S + 60 else 0.0

	def _aplazar(self, segundos: float, fallos: int, **cambios) -> None:
		"""Apunta cuándo toca la búsqueda automática siguiente, en memoria y en el disco."""
		self._proxima = time.time() + segundos
		self._fallos = fallos
		opciones.guardar_estado(**{self.clave_proxima: self._proxima, self.clave_fallos: fallos}, **cambios)

	def _fallos_seguidos(self) -> int:
		if self._fallos is None:
			guardados = self._numero(self.clave_fallos)
			self._fallos = int(guardados) if 0 < guardados < 1000 else 0
		return self._fallos

	def _programar(self, retraso_ms: int | None = None) -> None:
		if self._parado or not opciones.opciones()[self.opcion]:
			return
		if retraso_ms is None:
			retraso_ms = int(max(60, self._faltan()) * 1000)
		from core import callLater

		self._parar_temporizador()
		self._temporizador = callLater(retraso_ms, self._automatica)

	def al_cambiar_opciones(self) -> None:
		"""Activa o desactiva la búsqueda automática al cambiar la opción, sin reiniciar NVDA."""
		if not self.permitido():
			return
		if opciones.opciones()[self.opcion]:
			if self._temporizador is None:
				self._parado = False
				self._programar()
		else:
			self._parar_temporizador()

	def _automatica(self) -> None:
		self._temporizador = None
		if self._faltan() > 60:
			self._programar()
			return
		self.comprobar(manual=False)

	# ── Comprobación ──────────────────────────────────────────────────────

	def comprobar(self, manual: bool) -> None:
		"""Busca en un hilo aparte. ``manual``: lo ha pedido la persona y espera respuesta."""
		if not self.permitido():
			return
		if self._ocupado:
			if manual:
				ui.message(self._texto_ocupado())
			return
		self._ocupado = True
		if manual:
			ui.message(self._texto_buscando())
		threading.Thread(target=self._hilo, args=(manual,), name=self.nombre_hilo, daemon=True).start()

	def _hilo(self, manual: bool) -> None:
		try:
			hallado, error = self._buscar(), None
		except Exception as fallo:  # sin conexión, GitHub caído, firma mala…
			log.debug("Tiresias: una búsqueda de actualizaciones no terminó", exc_info=True)
			hallado, error = None, fallo
		wx.CallAfter(self._al_terminar, manual, hallado, error)

	def _al_terminar(self, manual: bool, hallado, error) -> None:
		self._ocupado = False
		if self._parado and not manual:
			return
		if error is None:
			self._aplazar(INTERVALO_S, 0, **{self.clave_estado: time.time()})
		else:
			fallos = self._fallos_seguidos() + 1
			espera = espera_tras_error(error, fallos)
			self._aplazar(espera, fallos)
			log.info(f"Tiresias: búsqueda fallida ({fallos} seguidas); la automática siguiente, dentro de {round(espera / 60)} minutos")
		try:
			self._resultado(manual, hallado, error)
		except Exception:
			log.error("Tiresias: fallo al mostrar el resultado de una búsqueda de actualizaciones", exc_info=True)
		self._programar()

	@staticmethod
	def _texto_de_error(error) -> str:
		if isinstance(error, ErrorActualizacion):
			return str(error)
		if limite_de_github(error) is not None:
			# Translators: Error shown when GitHub refuses a check of the Tiresias updater because too many requests came from the connection of the user.
			return _("GitHub has temporarily limited the requests that come from your connection. Try again later.")
		# Translators: Error shown when the Tiresias updater cannot reach GitHub.
		return _("Could not connect to GitHub. Check your connection and try again later.")

	# Lo que cada actualizador define:

	def _buscar(self):
		raise NotImplementedError

	def _resultado(self, manual: bool, hallado, error) -> None:
		raise NotImplementedError

	def _texto_ocupado(self) -> str:
		raise NotImplementedError

	def _texto_buscando(self) -> str:
		raise NotImplementedError


class Actualizador(BusquedaDiaria):
	"""Busca versiones nuevas del complemento, sola cada día o cuando se le pide."""

	opcion = "buscarActualizaciones"
	clave_estado = "ultimaComprobacion"
	clave_proxima = "proximaComprobacion"
	clave_fallos = "fallosSeguidos"
	nombre_hilo = "tiresias.actualizador"

	def _texto_ocupado(self) -> str:
		# Translators: Spoken when the user asks to check for updates of Tiresias while a check is running.
		return _("Already checking for updates.")

	def _texto_buscando(self) -> str:
		# Translators: Spoken when the user asks to check for updates of Tiresias.
		return _("Checking for updates...")

	def _buscar(self):
		return buscar()

	def _resultado(self, manual: bool, info, error) -> None:
		# Translators: Title of the messages of the Tiresias updater.
		titulo = _("Tiresias TTS updates")
		if error is not None:
			log.info(f"Tiresias: no se pudo buscar actualizaciones: {error}")
			if manual:
				gui.messageBox(self._texto_de_error(error), titulo, wx.OK | wx.ICON_ERROR)
			return
		instalada = version_instalada()
		hay_nueva = info is not None and version_tupla(info["version"]) > version_tupla(instalada)
		if hay_nueva and nvda_demasiado_antigua(info):
			log.info(f"Tiresias: la versión {info['version']} pide NVDA {info.get('nvdaMinimo')} o posterior")
			if manual:
				gui.messageBox(
					# Translators: Shown when the new version of Tiresias needs a newer NVDA.
					# {version} is the new version of the add-on and {nvda} the NVDA version it needs.
					_("Tiresias TTS {version} is available, but it needs NVDA {nvda} or later.").format(
						version=info["version"],
						nvda=info.get("nvdaMinimo", ""),
					),
					titulo,
					wx.OK | wx.ICON_INFORMATION,
				)
		elif hay_nueva and (manual or opciones.estado().get("omitida") != info["version"]):
			DialogoNuevaVersion.mostrar(self, info, instalada)
		elif manual:
			gui.messageBox(
				# Translators: Shown after checking for updates of Tiresias when there is nothing newer.
				# {version} is the installed version.
				_("You have the latest version of Tiresias TTS ({version}).").format(version=instalada),
				titulo,
				wx.OK | wx.ICON_INFORMATION,
			)

	def omitir(self, version: str) -> None:
		opciones.guardar_estado(omitida=version)


_actualizador: Actualizador | None = None


def obtener() -> Actualizador:
	"""El único actualizador del complemento (se crea la primera vez que hace falta)."""
	global _actualizador
	if _actualizador is None:
		_actualizador = Actualizador()
	return _actualizador


# ════════════════════════════════════════════════════════════════════════════
# Diálogo de versión nueva
# ════════════════════════════════════════════════════════════════════════════

def _megas(tamano: int) -> str:
	return f"{tamano / (1024 * 1024):.1f}"


class DialogoNuevaVersion(wx.Dialog):
	"""Dice qué versión hay, sus novedades, y la descarga e instala si se pide."""

	_abierto: "DialogoNuevaVersion | None" = None

	@classmethod
	def mostrar(cls, actualizador: Actualizador, info: dict, instalada: str) -> None:
		if cls._abierto is not None:
			cls._abierto.Raise()
			return
		gui.mainFrame.prePopup()
		try:
			dialogo = cls(gui.mainFrame, actualizador, info, instalada)
			dialogo.Show()
			dialogo.Raise()
		finally:
			gui.mainFrame.postPopup()

	def __init__(self, padre, actualizador: Actualizador, info: dict, instalada: str):
		# Translators: Title of the dialog that offers a new version of Tiresias TTS.
		super().__init__(padre, title=_("New version of Tiresias TTS"))
		type(self)._abierto = self
		self._actualizador = actualizador
		self._info = info
		self._cancelado = threading.Event()
		self._descargando = False
		self._cerrar_al_terminar = False
		principal = wx.BoxSizer(wx.VERTICAL)
		ayudante = guiHelper.BoxSizerHelper(self, orientation=wx.VERTICAL)
		self.campoVersion = ayudante.addLabeledControl(
			# Translators: Label of a read-only field in the update dialog of Tiresias.
			_("&Version:"),
			wx.TextCtrl,
			# Translators: Content of the Version field in the update dialog of Tiresias. {new} is the new
			# version, {installed} the installed one and {size} the size of the download in megabytes.
			value=_("Tiresias TTS {new} is available. You have {installed}. Download size: {size} MB.").format(
				new=info["version"],
				installed=instalada,
				size=_megas(info["tamano"]),
			),
			style=wx.TE_READONLY,
			size=(520, -1),
		)
		self.campoNovedades = ayudante.addLabeledControl(
			# Translators: Label of a read-only field in the update dialog of Tiresias with the release notes.
			_("What's &new:"),
			wx.TextCtrl,
			value=novedades_en_idioma(info),
			style=wx.TE_MULTILINE | wx.TE_READONLY,
			size=(520, 140),
		)
		self.campoEstado = ayudante.addLabeledControl(
			# Translators: Label of a read-only field in the update dialog of Tiresias that says what the
			# updater is doing.
			_("&Status:"),
			wx.TextCtrl,
			# Translators: Initial content of the Status field in the update dialog of Tiresias.
			value=_("Ready to download."),
			style=wx.TE_READONLY,
			size=(520, -1),
		)
		# La barra no recibe el foco (el avance se lee en el campo Estado), pero su
		# etiqueta, creada justo antes, le da nombre para el lector de pantalla.
		# Translators: Label of the progress bar in the update dialog of Tiresias.
		self.etiquetaBarra = ayudante.addItem(wx.StaticText(self, label=_("Download progress:")))
		self.barra = ayudante.addItem(wx.Gauge(self, range=100))
		botones = guiHelper.ButtonHelper(wx.HORIZONTAL)
		# Translators: Label of a button in the update dialog of Tiresias.
		self.botonInstalar = botones.addButton(self, label=_("&Download and install"))
		self.botonInstalar.Bind(wx.EVT_BUTTON, self._alInstalar)
		# Translators: Label of a button in the update dialog of Tiresias: closes it and asks again later.
		self.botonMasTarde = botones.addButton(self, id=wx.ID_CANCEL, label=_("Remind me &later"))
		self.botonMasTarde.Bind(wx.EVT_BUTTON, self._alCerrar)
		# Translators: Label of a button in the update dialog of Tiresias: never offers this version again.
		self.botonOmitir = botones.addButton(self, label=_("S&kip this version"))
		self.botonOmitir.Bind(wx.EVT_BUTTON, self._alOmitir)
		ayudante.addItem(botones)
		principal.Add(ayudante.sizer, border=guiHelper.BORDER_FOR_DIALOGS, flag=wx.ALL)
		principal.Fit(self)
		self.SetSizer(principal)
		for control, texto in (
			# Translators: Help (Control+H) of a control in the update dialog of Tiresias.
			(self.campoVersion, _("The version that has been published, the one you have and the size of the download.")),
			# Translators: Help (Control+H) of a control in the update dialog of Tiresias.
			(self.campoNovedades, _("What changes in the new version. Read it with the arrow keys.")),
			# Translators: Help (Control+H) of a control in the update dialog of Tiresias.
			(self.campoEstado, _("What the updater is doing right now: downloading, checking or installing, or the error if something failed.")),
			# Translators: Help (Control+H) of a control in the update dialog of Tiresias.
			(self.botonInstalar, _("Downloads the new version, checks that it is the one signed by the author and installs it. NVDA will ask to restart.")),
			# Translators: Help (Control+H) of a control in the update dialog of Tiresias.
			(self.botonMasTarde, _("Closes this dialog without installing anything. Tiresias will offer the version again another day. While downloading, it cancels the download.")),
			# Translators: Help (Control+H) of a control in the update dialog of Tiresias.
			(self.botonOmitir, _("Closes this dialog and does not offer this version again. Newer versions will still be offered.")),
		):
			_ayuda.poner(control, texto)
		_ayuda.instalar(self)
		self.Bind(wx.EVT_CLOSE, self._alCerrar)
		self.botonInstalar.SetDefault()
		self.campoVersion.SetFocus()
		self.CentreOnScreen()

	# ── Estado ────────────────────────────────────────────────────────────

	def _decir_estado(self, texto: str, hablar: bool = True) -> None:
		self.campoEstado.SetValue(texto)
		if hablar:
			ui.message(texto)

	def _alProgreso(self, porcentaje: int) -> None:  # noqa: N802 - estilo de NVDA
		"""En el hilo principal. La barra la anuncia NVDA según sus opciones de progreso."""
		if not self:
			return
		porcentaje = max(0, min(100, porcentaje))
		if porcentaje != self.barra.GetValue():
			self.barra.SetValue(porcentaje)
			# Translators: Content of the Status field in the update dialog of Tiresias while downloading.
			# {percent} is a number from 0 to 100.
			self._decir_estado(_("Downloading: {percent} %").format(percent=porcentaje), hablar=False)

	# ── Botones ───────────────────────────────────────────────────────────

	def _alOmitir(self, evento):  # noqa: N802 - estilo de NVDA
		self._actualizador.omitir(self._info["version"])
		self._cerrar()

	def _alCerrar(self, evento):  # noqa: N802 - estilo de NVDA
		if self._descargando:
			# La descarga se corta en el siguiente bloque y el diálogo se cierra al terminar el hilo.
			self._cancelado.set()
			self._cerrar_al_terminar = True
			# Translators: Content of the Status field in the update dialog of Tiresias.
			self._decir_estado(_("Cancelling the download..."))
			return
		self._cerrar()

	def _cerrar(self) -> None:
		type(self)._abierto = None
		self.Destroy()

	def _alInstalar(self, evento):  # noqa: N802 - estilo de NVDA
		if self._descargando:
			return
		self._descargando = True
		self._cancelado.clear()
		self.botonInstalar.Disable()
		self.botonOmitir.Disable()
		self.campoEstado.SetFocus()
		# Translators: Content of the Status field in the update dialog of Tiresias.
		self._decir_estado(_("Downloading the new version..."))
		threading.Thread(target=self._hilo, name="tiresias.descarga", daemon=True).start()

	# ── Descarga (hilo aparte) e instalación (hilo principal) ─────────────

	def _hilo(self) -> None:
		ruta = None
		error = None
		completa = False
		try:
			carpeta = opciones.carpeta()
			os.makedirs(carpeta, exist_ok=True)
			descriptor, ruta = tempfile.mkstemp(prefix=f"{NOMBRE_COMPLEMENTO}-", suffix=".nvda-addon", dir=carpeta)
			os.close(descriptor)
			completa = descargar(self._info, ruta, lambda p: wx.CallAfter(self._alProgreso, p), self._cancelado)
		except Exception as fallo:
			log.info(f"Tiresias: la descarga de la actualización falló: {fallo}")
			error = fallo
		wx.CallAfter(self._trasDescargar, ruta, completa, error)

	def _trasDescargar(self, ruta: str | None, completa: bool, error) -> None:  # noqa: N802 - estilo de NVDA
		instalada = False
		try:
			if self and completa and error is None and not self._cerrar_al_terminar:
				# Translators: Content of the Status field in the update dialog of Tiresias.
				self._decir_estado(_("Checked. Installing..."))
				try:
					instalar(ruta, self._info)
					instalada = True
				except Exception as fallo:
					log.error("Tiresias: no se pudo instalar la actualización", exc_info=True)
					error = fallo
		finally:
			# El paquete descargado no se guarda nunca: NVDA ya tiene su copia.
			if ruta is not None:
				try:
					os.remove(ruta)
				except OSError:
					log.debugWarning("Tiresias: no se pudo borrar el paquete descargado", exc_info=True)
		if not self:
			return
		self._descargando = False
		if self._cerrar_al_terminar:
			self._cerrar()
			return
		if instalada:
			self._cerrar()
			# NVDA pregunta si se reinicia ahora, como al instalar cualquier complemento.
			from gui.addonGui import promptUserForRestart

			wx.CallAfter(promptUserForRestart)
			return
		if isinstance(error, ErrorActualizacion):
			texto = str(error)
		else:
			# Translators: Content of the Status field in the update dialog of Tiresias after a failure.
			texto = _("The download failed. Check your connection and try again.")
		self.barra.SetValue(0)
		self._decir_estado(texto)
		self.botonInstalar.Enable()
		self.botonOmitir.Enable()
		self.botonInstalar.SetFocus()
