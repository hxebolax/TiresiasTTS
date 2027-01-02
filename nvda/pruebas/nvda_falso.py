"""Módulos de NVDA simulados para probar el complemento fuera de NVDA.

NVDA no se puede importar desde un Python normal, así que estas pruebas
sustituyen sus módulos por otros con LA MISMA LÓGICA en todo lo que el
complemento toca. Están escritos leyendo el código de NVDA 2026.3.2 (la
etiqueta ``release-2026.3.2`` de su repositorio) y, donde se indica, el de su
rama principal. Un simulacro más permisivo que NVDA esconde fallos: cada
diferencia conocida con la NVDA real está apuntada aquí.

Qué reproduce con fidelidad:

- ``baseObject.AutoPropertyType``: solo crea propiedades para los ``_get_x`` /
  ``_set_x`` / ``_del_x`` del cuerpo de la propia clase; busca el lector en las
  bases; con solo lector crea un descriptor que un atributo de instancia puede
  tapar; y falla si el nombre ya es un atributo de la clase.
- ``config.conf``: secciones que validan con la especificación al leer y al
  escribir (``integer``, ``boolean``, ``string`` con sus límites), recuerdan lo
  leído y distinguen «guardado» (``isSet``) de «tiene valor por defecto». Tras
  ``como_tras_reiniciar`` todo son cadenas, como al leer ``nvda.ini``.
- ``extensionPoints.Action``: guarda los manejadores con referencias débiles,
  les pasa solo los argumentos que admiten y apunta en el registro (no propaga)
  la excepción de un manejador.
- ``autoSettingsUtils``, ``driverHandler`` y ``synthDriverHandler``:
  ``initSettings``, ``saveSettings``, ``loadSettings(onlyChanged)``,
  ``changeVoice``, ``setSynth`` con su aviso ``synthChanged`` y el anillo de
  ajustes (``synthSettingsRing``).
- ``nvwave.WavePlayer``: firma de 2026.3.2 y orden de los avisos ``onDone``.
- La interfaz (``instalar_gui``): ``guiHelper`` (etiqueta antes del control y
  con el mismo padre; solo los tipos de control que NVDA admite), el panel de
  Voz con ``AutoSettingsMixin`` (sus controles llaman a ``setattr`` sobre el
  controlador igual que en NVDA) y un diálogo de opciones con categorías.
  ``estado.nvda_corregida`` elige entre la regla de 2026.3.2 para rehacer el
  panel de Voz (solo si el controlador anterior ya ha muerto: el fallo 6469 de
  NVDA) y la de la rama principal (si ya no es el actual).

Qué NO reproduce: nada se muestra en pantalla ni suena; no hay bucle de
mensajes de wx (los ``wx.CallAfter`` se despachan con ``procesar_eventos``); no
hay perfiles de configuración además del normal; el diálogo de elegir
sintetizador se sustituye por ``elegir_sintetizador``, que da los mismos pasos.
Estas pruebas NO demuestran que NVDA real cargue el complemento ni que suene:
eso es una prueba manual.
"""

from __future__ import annotations

import abc
import builtins
import collections
import copy
import importlib
import inspect
import itertools
import re
import sys
import threading
import time
import traceback
import types
import weakref
from pathlib import Path

RAIZ_PROYECTO = Path(__file__).resolve().parent.parent.parent
CARPETA_NVDA = RAIZ_PROYECTO / "nvda"
CARPETA_COMPLEMENTO = CARPETA_NVDA / "addon"
DLL = RAIZ_PROYECTO / "target" / "release" / "tiresias.dll"

#: Versión de la API de complementos que dice tener la NVDA simulada.
API_ACTUAL = (2026, 3, 2)


# ════════════════════════════════════════════════════════════════════════════
# baseObject: propiedades automáticas
# ════════════════════════════════════════════════════════════════════════════

class Getter:
	"""Como ``baseObject.Getter``: de solo lectura, y un atributo de instancia lo tapa."""

	def __init__(self, fget, abstract: bool = False):
		self.fget = fget
		self._abstract = abstract
		if abstract:
			self.__isabstractmethod__ = True

	def __get__(self, instance, owner):
		if isinstance(self.fget, classmethod):
			return self.fget.__get__(instance, owner)()
		if instance is None:
			return self
		return self.fget(instance)

	def setter(self, func):
		return (abc.abstractproperty if self._abstract else property)(fget=self.fget, fset=func)

	def deleter(self, func):
		return (abc.abstractproperty if self._abstract else property)(fget=self.fget, fdel=func)


class AutoPropertyType(abc.ABCMeta):
	"""Como en NVDA: los ``_get_x`` / ``_set_x`` / ``_del_x`` DE ESTA CLASE crean ``x``."""

	def __init__(cls, name, bases, namespace, /, **kwargs):
		super().__init__(name, bases, namespace, **kwargs)
		nuevas_abstractas = set()
		antiguas_abstractas = set()
		propiedades = {x[5:] for x in namespace if x[0:5] in ("_get_", "_set_", "_del_")}
		for x in propiedades:
			g = namespace.get(f"_get_{x}")
			s = namespace.get(f"_set_{x}")
			d = namespace.get(f"_del_{x}")
			if x in namespace:
				metodos = ",".join(str(i) for i in (g, s, d) if i)
				raise TypeError(f"{x} is already a class attribute, cannot create descriptor with methods {metodos}")
			if not g:
				# El lector puede venir de una clase base.
				for base in bases:
					g = getattr(base, f"_get_{x}", None)
					if g:
						break
			abstracta = namespace.get(f"_abstract_{x}", False)
			if g and not (s or d):
				atributo = Getter(g, abstracta)
			else:
				atributo = (abc.abstractproperty if abstracta else property)(fget=g, fset=s, fdel=d)
			if abstracta:
				nuevas_abstractas.add(x)
			elif x in cls.__abstractmethods__:
				antiguas_abstractas.add(x)
			setattr(cls, x, atributo)
		if nuevas_abstractas or antiguas_abstractas:
			cls.__abstractmethods__ = (cls.__abstractmethods__ | nuevas_abstractas) - antiguas_abstractas


# ════════════════════════════════════════════════════════════════════════════
# logHandler
# ════════════════════════════════════════════════════════════════════════════

class Registro:
	"""Sustituto de ``logHandler.log`` que guarda los mensajes (y las trazas aparte)."""

	DEBUG = 10

	def __init__(self):
		self.mensajes: list[tuple[str, str]] = []
		#: Trazas de las excepciones apuntadas con ``exc_info``, para depurar una prueba.
		self.trazas: list[str] = []
		self._candado = threading.Lock()

	def _anotar(self, nivel, mensaje="", *argumentos, exc_info=None, **_opciones):
		texto = str(mensaje)
		if argumentos:
			try:
				texto = texto % argumentos
			except (TypeError, ValueError):
				texto = f"{texto} {argumentos!r}"
		traza = None
		if exc_info:
			if isinstance(exc_info, BaseException):
				traza = "".join(traceback.format_exception(type(exc_info), exc_info, exc_info.__traceback__))
			else:
				traza = traceback.format_exc()
		with self._candado:
			self.mensajes.append((nivel, texto))
			if traza:
				self.trazas.append(f"[{nivel}] {texto}\n{traza}")

	def de_nivel(self, nivel: str) -> list[str]:
		return [mensaje for n, mensaje in self.mensajes if n == nivel]

	def isEnabledFor(self, _nivel) -> bool:  # noqa: N802 - nombre de la API de NVDA
		return False

	def debug(self, *a, **k):
		self._anotar("debug", *a, **k)

	def debugWarning(self, *a, **k):  # noqa: N802 - nombre de la API de NVDA
		self._anotar("debugWarning", *a, **k)

	def info(self, *a, **k):
		self._anotar("info", *a, **k)

	def warning(self, *a, **k):
		self._anotar("warning", *a, **k)

	def error(self, *a, **k):
		self._anotar("error", *a, **k)

	def exception(self, *a, **k):
		# Como logging.exception: nivel de error con la traza de la excepción en curso.
		k.setdefault("exc_info", True)
		self._anotar("error", *a, **k)


# ════════════════════════════════════════════════════════════════════════════
# extensionPoints
# ════════════════════════════════════════════════════════════════════════════

class _RefDebilAnotable(weakref.ref):
	"""Como ``extensionPoints.util.AnnotatableWeakref``: una referencia débil que admite atributos."""


class _RefDebilDeMetodo:
	"""Como ``BoundMethodWeakref``: no mantiene viva la instancia del método registrado."""

	def __init__(self, destino, al_morir=None):
		aviso = (lambda _debil: al_morir(self)) if al_morir else None
		self.weakInst = weakref.ref(destino.__self__, aviso)
		self.weakFunc = weakref.ref(destino.__func__, aviso)

	def __call__(self):
		instancia = self.weakInst()
		if not instancia:
			return None
		funcion = self.weakFunc()
		assert funcion, "la instancia vive pero la función ha muerto"
		return funcion.__get__(instancia)


def _clave_de_manejador(manejador):
	instancia = getattr(manejador, "__self__", None)
	if instancia:
		return (id(instancia), id(manejador.__func__))
	return id(manejador)


def llamar_con_los_argumentos_admitidos(funcion, *args, **kwargs):
	"""Como ``extensionPoints.util.callWithSupportedKwargs``."""
	firma = inspect.signature(funcion)
	if inspect.isfunction(funcion) and firma.parameters and next(iter(firma.parameters)) == "self":
		raise TypeError("Unbound instance methods are not handled.")
	if not any(p.kind == p.VAR_KEYWORD for p in firma.parameters.values()):
		for nombre in list(kwargs):
			if nombre not in firma.parameters:
				del kwargs[nombre]
	enlazados = firma.bind(*args, **kwargs)
	return funcion(*enlazados.args, **enlazados.kwargs)


class Accion:
	"""Como ``extensionPoints.Action``: manejadores con referencia débil y fallos al registro."""

	#: Registro donde se apuntan los fallos de los manejadores (lo pone ``instalar``).
	registro: Registro | None = None

	def __init__(self):
		self._handlers: collections.OrderedDict = collections.OrderedDict()

	def register(self, handler):
		if inspect.isfunction(handler):
			firma = inspect.signature(handler)
			if firma.parameters and next(iter(firma.parameters)) == "self":
				raise TypeError("Registering unbound instance methods not supported.")
		if inspect.ismethod(handler):
			debil = _RefDebilDeMetodo(handler, self.unregister)
		else:
			debil = _RefDebilAnotable(handler, self.unregister)
		clave = _clave_de_manejador(handler)
		debil.handlerKey = clave
		self._handlers[clave] = debil

	def unregister(self, handler):
		if isinstance(handler, (_RefDebilAnotable, _RefDebilDeMetodo)):
			clave = handler.handlerKey
		else:
			clave = _clave_de_manejador(handler)
		try:
			del self._handlers[clave]
		except KeyError:
			return False
		return True

	@property
	def handlers(self):
		for debil in list(self._handlers.values()):
			manejador = debil()
			if not manejador:
				continue
			yield manejador

	def notify(self, **kwargs):
		for manejador in self.handlers:
			try:
				llamar_con_los_argumentos_admitidos(manejador, **kwargs)
			except Exception:
				if self.registro is not None:
					self.registro.exception(f"Error running handler {manejador!r} for {self!r}")


# ════════════════════════════════════════════════════════════════════════════
# config: validador y secciones
# ════════════════════════════════════════════════════════════════════════════

class ErrorDeValidacion(Exception):
	"""Como ``validate.ValidateError``: el valor no cumple la especificación."""


_BOOLEANOS = {"true": True, "on": True, "1": True, "yes": True, "false": False, "off": False, "0": False, "no": False}


def _partir_especificacion(spec: str):
	encontrado = re.fullmatch(r"\s*(\w+)\((.*)\)\s*", spec, re.S)
	if not encontrado:
		return spec.strip(), {}
	argumentos = {}
	for trozo in encontrado.group(2).split(","):
		if "=" in trozo:
			clave, valor = trozo.split("=", 1)
			argumentos[clave.strip()] = valor.strip()
	return encontrado.group(1), argumentos


class Validador:
	"""Las mismas comprobaciones que ``validate.Validator`` para integer, boolean y string."""

	def _comprobar(self, tipo, argumentos, valor):
		if tipo == "integer":
			if isinstance(valor, bool) or not isinstance(valor, (int, str)):
				if not isinstance(valor, int):
					raise ErrorDeValidacion(f"the value {valor!r} is of the wrong type")
			if isinstance(valor, str):
				try:
					valor = int(valor)
				except ValueError:
					raise ErrorDeValidacion(f"the value {valor!r} is of the wrong type") from None
			if "min" in argumentos and valor < int(argumentos["min"]):
				raise ErrorDeValidacion(f"the value {valor!r} is too small")
			if "max" in argumentos and valor > int(argumentos["max"]):
				raise ErrorDeValidacion(f"the value {valor!r} is too big")
			return valor
		if tipo == "boolean":
			if isinstance(valor, str):
				try:
					return _BOOLEANOS[valor.lower()]
				except KeyError:
					raise ErrorDeValidacion(f"the value {valor!r} is of the wrong type") from None
			if valor == False:  # noqa: E712 - como validate.is_boolean
				return False
			if valor == True:  # noqa: E712 - como validate.is_boolean
				return True
			raise ErrorDeValidacion(f"the value {valor!r} is of the wrong type")
		if tipo == "string":
			if not isinstance(valor, str):
				raise ErrorDeValidacion(f"the value {valor!r} is of the wrong type")
			return valor
		return valor

	def check(self, spec, valor):
		tipo, argumentos = _partir_especificacion(spec)
		if valor is None:
			return None
		return self._comprobar(tipo, argumentos, valor)

	def get_default_value(self, spec):
		tipo, argumentos = _partir_especificacion(spec)
		if "default" not in argumentos:
			raise KeyError(f'Check "{spec}" has no default value.')
		defecto = argumentos["default"]
		if defecto == "None":
			return None
		return self._comprobar(tipo, argumentos, defecto)


def _es_seccion(valor) -> bool:
	return isinstance(valor, dict)


class Seccion:
	"""Como ``config.AggregatedSection``: la vista de una sección sobre los perfiles activos."""

	def __init__(self, gestor, camino: tuple, spec: dict, perfiles: list):
		self.manager = gestor
		self.path = camino
		self._spec = spec
		self.profiles = perfiles
		self._cache: dict = {}

	def __getitem__(self, clave, checkValidity: bool = True):  # noqa: N803 - firma de NVDA
		try:
			valor = self._cache[clave]
		except KeyError:
			pass
		else:
			if valor is KeyError:
				raise KeyError(clave)
			return valor
		spec = self._spec.get(clave)
		hay_seccion = _es_seccion(spec)
		subperfiles = []
		for perfil in reversed(self.profiles):
			try:
				valor = perfil[clave]
			except (KeyError, TypeError):
				subperfiles.append(None)
				continue
			if _es_seccion(valor):
				hay_seccion = True
				subperfiles.append(valor)
			else:
				if not checkValidity:
					return valor
				return self._cacheLeaf(clave, spec, valor)
		subperfiles.reverse()
		if not hay_seccion and spec:
			try:
				valor = self.manager.validator.get_default_value(spec)
			except KeyError:
				pass
			else:
				self._cache[clave] = valor
				return valor
		if not hay_seccion:
			self._cache[clave] = KeyError
			raise KeyError(clave)
		if spec is None:
			self._spec[clave] = {}
			spec = self._spec[clave]
		seccion = self._cache[clave] = Seccion(self.manager, self.path + (clave,), spec, subperfiles)
		return seccion

	def __contains__(self, clave):
		try:
			self[clave]
			return True
		except KeyError:
			return False

	def get(self, clave, defecto=None):
		try:
			return self[clave]
		except KeyError:
			return defecto

	def isSet(self, clave):  # noqa: N802 - nombre de la API de NVDA
		"""True solo si la clave está guardada de verdad (no basta con que tenga valor por defecto)."""
		return any(perfil and clave in perfil for perfil in self.profiles)

	def _cacheLeaf(self, clave, spec, valor):  # noqa: N802 - nombre de la API de NVDA
		if spec:
			valor = self.manager.validator.check(spec, valor)
		self._cache[clave] = valor
		return valor

	def __iter__(self):
		vistas = set()
		for clave, valor in list(self._cache.items()):
			vistas.add(clave)
			if valor is not KeyError:
				yield clave
		for perfil in itertools.chain(reversed(self.profiles), (self._spec,)):
			if not perfil:
				continue
			for clave in list(perfil):
				if clave in vistas:
					continue
				vistas.add(clave)
				yield clave

	def items(self):
		for clave in self:
			try:
				yield (clave, self[clave])
			except KeyError:
				continue

	def copy(self):
		return dict(self.items())

	def dict(self):
		copia = {}
		for clave, valor in self.items():
			copia[clave] = valor.dict() if isinstance(valor, Seccion) else valor
		return copia

	def __setitem__(self, clave, valor):
		spec = self._spec.get(clave) if self.spec else None
		if _es_seccion(spec) and not _es_seccion(valor):
			raise ValueError("Value must be a section")
		if _es_seccion(spec) or _es_seccion(valor):
			destino = self._getUpdateSection()
			destino[clave] = copy.deepcopy(valor)
			self.manager._markWriteProfileDirty()
			guardado = destino[clave]
			recordada = self._cache.get(clave)
			if recordada and recordada is not KeyError:
				recordada.profiles[-1] = guardado
				recordada._cache.clear()
			elif recordada is KeyError:
				del self._cache[clave]
			return
		if spec:
			valor = self.manager.validator.check(spec, valor)
		try:
			actual = self.__getitem__(clave, checkValidity=False)
		except KeyError:
			pass
		else:
			if not _es_seccion(actual) and not isinstance(actual, Seccion) and str(valor) == str(actual):
				return
		self._getUpdateSection()[clave] = valor
		self.manager._markWriteProfileDirty()
		self._cache[clave] = valor

	def _getUpdateSection(self):  # noqa: N802 - nombre de la API de NVDA
		perfil = self.profiles[-1]
		if perfil is not None:
			return perfil
		seccion = self.manager.rootSection
		perfil = seccion.profiles[-1]
		for parte in self.path:
			padre = perfil
			seccion = seccion[parte]
			perfil = seccion.profiles[-1]
			if perfil is None:
				padre[parte] = {}
				perfil = seccion.profiles[-1] = padre[parte]
		return perfil

	@property
	def spec(self):
		return self._spec

	@spec.setter
	def spec(self, valor):
		self._spec.clear()
		self._spec.update(valor)


#: Lo que NVDA guarda para cada sintetizador además de sus propios ajustes
#: (``[speech] [[__many__]]`` de ``config/configSpec.py``).
ESPEC_DE_CADA_SINTETIZADOR = {
	"capPitchChange": "integer(default=30,min=-100,max=100)",
	"sayCapForCapitals": "boolean(default=false)",
	"beepForCapitals": "boolean(default=false)",
	"useSpellingFunctionality": "boolean(default=true)",
}


def especificacion_inicial() -> dict:
	return {
		"audio": {"outputDevice": "string(default=default)", "audioAwakeTime": "integer(default=30, min=0, max=3600)"},
		"speech": {
			"synth": "string(default=auto)",
			"autoLanguageSwitching": "boolean(default=true)",
			"autoDialectSwitching": "boolean(default=false)",
			"trimLeadingSilence": "boolean(default=true)",
			"__many__": dict(ESPEC_DE_CADA_SINTETIZADOR),
		},
		"debugLog": {"garbageHandler": "boolean(default=false)", "synthDriver": "boolean(default=false)"},
	}


class Configuracion:
	"""Como ``config.ConfigManager`` con un solo perfil: el normal."""

	def __init__(self, datos: dict | None = None, antes_de_guardar: Accion | None = None):
		self.validator = Validador()
		self.spec = especificacion_inicial()
		base = datos if datos is not None else {}
		#: Perfiles activos, de menor a mayor prioridad. Aquí, solo el normal.
		self.profiles = [base]
		self._profileCache = {None: base}
		self.rootSection = Seccion(self, (), self.spec, self.profiles)
		self._antes_de_guardar = antes_de_guardar
		self.sucio = False
		self.guardados = 0

	def __getitem__(self, clave):
		return self.rootSection[clave]

	def __contains__(self, clave):
		return clave in self.rootSection

	def get(self, clave, defecto=None):
		return self.rootSection.get(clave, defecto)

	def __setitem__(self, clave, valor):
		self.rootSection[clave] = valor

	def _markWriteProfileDirty(self):  # noqa: N802 - nombre de la API de NVDA
		self.sucio = True

	def save(self):
		"""Como NVDA al guardar la configuración: antes avisa a quien tenga ajustes que volcar."""
		if self._antes_de_guardar is not None:
			self._antes_de_guardar.notify()
		self.guardados += 1
		self.sucio = False


def como_tras_reiniciar(datos: dict) -> dict:
	"""Los mismos datos como los entrega ``nvda.ini`` al arrancar: todo son cadenas."""

	def convertir(valor):
		if isinstance(valor, dict):
			return {clave: convertir(v) for clave, v in valor.items()}
		return str(valor)

	return convertir(copy.deepcopy(datos))


# ════════════════════════════════════════════════════════════════════════════
# nvwave
# ════════════════════════════════════════════════════════════════════════════

class ReproductorFalso:
	"""Sustituto de ``nvwave.WavePlayer`` con la firma de NVDA 2026.3.2.

	Imita lo que importa del reproductor real (``nvwave.py`` y
	``nvdaHelper/local/wasapi.cpp``):

	- ``feed`` bloquea al hilo que entrega cuando hay demasiado sonido pendiente
	  (aquí, si ``tiempo_real`` es True, hasta que ese trozo ha terminado de
	  sonar). El reproductor real es menos estricto: guarda hasta 400 ms y solo
	  hace esperar mientras tenga más de la mitad, así que el hilo que entrega
	  va unos 200 ms por delante del altavoz.
	- El reloj es el del dispositivo: mientras las entregas lleguen seguidas, un
	  trozo empieza donde acabó el anterior. Por eso un retraso corto del hilo
	  que entrega (``MARGEN_S``; el reloj de Windows redondea cada espera a
	  saltos de hasta 16 ms) no se acumula de trozo en trozo, igual que en el
	  reproductor real lo absorbe el sonido que ya tiene guardado.
	- Cada ``onDone`` se llama desde el hilo que entrega, dentro de un ``feed``
	  posterior o de ``idle``, nunca dentro del ``feed`` que lo registró ni antes
	  de que «suene» su sonido. Un ``feed`` vacío con ``onDone`` es válido.
	- ``stop`` despierta a quien espera y olvida los ``onDone`` pendientes.
	- ``idle`` espera a que suene todo (``sync``); no para el dispositivo.

	Con ``capturar`` a True guarda además el sonido recibido (``sonido``) y, por
	cada ``onDone``, cuántos bytes se habían entregado al registrarlo (``marcas``).
	"""

	instancias: list["ReproductorFalso"] = []
	#: Retraso máximo, en segundos, con el que una entrega sigue sonando pegada a la anterior.
	MARGEN_S = 0.1
	tiempo_real = False
	fallar_al_crear = False
	capturar = False

	def __init__(self, channels, samplesPerSec, bitsPerSample, outputDevice="default", wantDucking=True, purpose=None):  # noqa: N803
		if ReproductorFalso.fallar_al_crear:
			raise OSError("No hay dispositivo de sonido (simulado)")
		self.channels = channels
		self.samplesPerSec = samplesPerSec
		self.bitsPerSample = bitsPerSample
		self.outputDevice = outputDevice
		self.eventos: list[tuple] = []
		self.bytes_entregados = 0
		self.bytes_tras_parada = 0
		self.cerrado = False
		self.sonido = bytearray()
		#: Posición, en bytes desde la última parada o reposo, de cada ``onDone`` registrado.
		self.marcas: list[int] = []
		self._pendientes: list = []
		self._parada = threading.Event()
		self._candado = threading.Lock()
		#: Instante (``time.perf_counter``) en que termina de sonar lo entregado hasta ahora.
		self._suena_hasta = 0.0
		ReproductorFalso.instancias.append(self)

	def _anotar(self, *evento):
		with self._candado:
			self.eventos.append(evento)

	def _disparar(self):
		with self._candado:
			pendientes, self._pendientes = self._pendientes, []
		for funcion in pendientes:
			funcion()

	def feed(self, data, size=None, onDone=None):  # noqa: N803 - firma de NVDA
		assert isinstance(data, bytes), "El controlador debe entregar bytes (vale en 2026.1 y en 2027.x)"
		assert size is None or size == len(data)
		assert len(data) % 2 == 0, "muestras de 16 bits partidas por la mitad"
		self._disparar()
		self._parada.clear()
		self._anotar("feed", len(data), onDone is not None, threading.current_thread().name)
		self.bytes_entregados += len(data)
		self.bytes_tras_parada += len(data)
		if ReproductorFalso.capturar:
			self.sonido += data
		if ReproductorFalso.tiempo_real and data:
			# Espera a que el trozo termine de sonar, salvo que stop la interrumpa.
			ahora = time.perf_counter()
			seguido = ahora - self._suena_hasta <= ReproductorFalso.MARGEN_S
			self._suena_hasta = (self._suena_hasta if seguido else ahora) + len(data) / 2 / self.samplesPerSec
			self._parada.wait(max(0.0, self._suena_hasta - ahora))
		if onDone is not None:
			with self._candado:
				self._pendientes.append(onDone)
				self.marcas.append(self.bytes_tras_parada)

	def idle(self):
		self._anotar("idle", threading.current_thread().name)
		# Ha sonado todo: lo siguiente que llegue empieza a contar de nuevo.
		self._suena_hasta = 0.0
		if not self._parada.is_set():
			self._disparar()

	def sync(self):
		self.idle()

	def stop(self):
		self._anotar("stop", threading.current_thread().name)
		self._parada.set()
		self._suena_hasta = 0.0
		self.bytes_tras_parada = 0
		with self._candado:
			self._pendientes = []

	def pause(self, switch):
		self._anotar("pause", bool(switch))

	def close(self):
		self.stop()
		self.cerrado = True

	def nombres(self) -> list[str]:
		return [evento[0] for evento in self.eventos]

	def entregas(self) -> list[tuple]:
		"""Los ``feed`` recibidos: (bytes, con aviso, hilo)."""
		with self._candado:
			return [evento[1:] for evento in self.eventos if evento[0] == "feed"]


# ════════════════════════════════════════════════════════════════════════════
# Estado observable de la NVDA simulada
# ════════════════════════════════════════════════════════════════════════════

class TemporizadorFalso:
	"""Lo que devuelve la ``core.callLater`` simulada: no espera, lo dispara la prueba."""

	def __init__(self, retraso, funcion, args, kwargs):
		self.retraso = retraso
		self.funcion = funcion
		self.args = args
		self.kwargs = kwargs
		self.parado = False
		self.disparado = False

	def Stop(self):  # noqa: N802 - nombre de wx.CallLater
		self.parado = True

	def IsRunning(self):  # noqa: N802 - nombre de wx.CallLater
		return not self.parado and not self.disparado

	def disparar(self):
		assert not self.parado, "un temporizador parado no debe dispararse"
		self.disparado = True
		return self.funcion(*self.args, **self.kwargs)


class Estado:
	"""Lo que las pruebas observan o controlan de la NVDA simulada."""

	def __init__(self):
		self.registro = Registro()
		#: Avisos de NVDA (``synthDriverHandler`` y ``config``).
		self.indices = Accion()
		self.fin = Accion()
		self.cambio = Accion()
		self.antes_de_hablar = Accion()
		self.antes_de_guardar = Accion()
		#: Lo guardado en el perfil normal, tal cual (como el contenido de ``nvda.ini``).
		self.datos: dict = {}
		self.conf = Configuracion(self.datos, self.antes_de_guardar)
		self.idioma = "es_ES"
		self.sintetizador = None
		self.seguro = False
		self.carpeta_config = ""
		self.dichos: list[str] = []
		self.cancelaciones = 0
		self.mensajes: list[tuple] = []
		self.respuesta_mensaje = None
		self.categorias: list = []
		self.dialogos_abiertos: list[tuple] = []
		#: Voces que NVDA ha fijado con synthDriverHandler.changeVoice.
		self.cambios_de_voz: list[str] = []
		#: Ruta que devuelve Addon.getDocFilePath (None: no hay manual).
		self.ruta_doc: str | None = None
		#: False: regla de NVDA 2026.3.2 para rehacer el panel de Voz. True: la de la rama principal.
		self.nvda_corregida = False
		#: Lo que devuelve NVDAState.shouldWriteToDisk.
		self.puede_escribir = True
		#: Temporizadores creados con core.callLater.
		self.temporizadores: list[TemporizadorFalso] = []
		#: Carpeta que devuelve addonHandler.getCodeAddon().path.
		self.carpeta_complemento = str(CARPETA_COMPLEMENTO)
		self.version_complemento = "1.3.9"
		#: Complementos instalados (addonHandler.getAvailableAddons) y paquetes instalados en la prueba.
		self.complementos: list = []
		self.instalaciones: list = []
		self.fallo_al_instalar: Exception | None = None
		self.cache_de_tienda_borrada: list[str] = []
		self.reinicios_pedidos = 0
		self.version_api = API_ACTUAL
		#: Ventanas de wx creadas por la interfaz simulada, para destruirlas al acabar.
		self.ventanas: list = []
		#: Direcciones que el complemento ha intentado abrir en la red (las pruebas nunca salen a ella).
		self.peticiones: list[str] = []
		self.abrir_de_verdad = None
		self.diccionarios_de_voz_cargados = 0

	def nueva_configuracion(self, datos: dict | None = None) -> Configuracion:
		"""Sustituye la configuración (por ejemplo, por la misma «tras reiniciar NVDA»)."""
		self.datos = datos if datos is not None else {}
		self.conf = Configuracion(self.datos, self.antes_de_guardar)
		modulo = sys.modules.get("config")
		if modulo is not None:
			modulo.conf = self.conf
			modulo.confspec = self.conf.spec
		return self.conf

	def reiniciar_configuracion(self) -> Configuracion:
		"""Deja la configuración como la encuentra NVDA al arrancar de nuevo: leída del fichero."""
		return self.nueva_configuracion(como_tras_reiniciar(self.datos))

	def errores(self) -> list[str]:
		return self.registro.de_nivel("error")


def _modulo_en(monkeypatch):
	def modulo(nombre, **atributos):
		nuevo = types.ModuleType(nombre)
		nuevo.__dict__.update(atributos)
		monkeypatch.setitem(sys.modules, nombre, nuevo)
		return nuevo

	return modulo


def instalar(monkeypatch, carpeta_config, idioma: str = "es_ES", traducir=None, seguro: bool = False) -> Estado:
	"""Registra en sys.modules los módulos de NVDA simulados y devuelve su estado."""
	estado = Estado()
	estado.idioma = idioma
	estado.seguro = seguro
	estado.carpeta_config = str(carpeta_config)
	ReproductorFalso.instancias = []
	ReproductorFalso.tiempo_real = False
	ReproductorFalso.fallar_al_crear = False
	ReproductorFalso.capturar = False
	Accion.registro = estado.registro
	traducir = traducir or (lambda texto: texto)
	monkeypatch.setattr(builtins, "_", lambda texto: texto, raising=False)
	monkeypatch.setattr(builtins, "pgettext", lambda contexto, texto: texto, raising=False)
	modulo = _modulo_en(monkeypatch)
	registro = estado.registro

	# ── logHandler, globalVars, NVDAState, languageHandler ──────────────────
	modulo("logHandler", log=registro)
	variables = modulo(
		"globalVars",
		appArgs=types.SimpleNamespace(secure=seguro, configPath=estado.carpeta_config, launcher=False),
		settingsRing=None,
		appPid=0,
	)
	modulo(
		"NVDAState",
		WritePaths=types.SimpleNamespace(
			configDir=estado.carpeta_config,
			addonsDir=str(Path(estado.carpeta_config) / "addons"),
			speechDictsDir=str(Path(estado.carpeta_config) / "speechDicts"),
			voiceDictsDir=str(Path(estado.carpeta_config) / "speechDicts" / "voiceDicts.v1"),
		),
		shouldWriteToDisk=lambda: estado.puede_escribir and not estado.seguro,
	)
	modulo(
		"languageHandler",
		getLanguage=lambda: estado.idioma,
		normalizeLanguage=lambda lang: lang.replace("-", "_") if lang else None,
		getLanguageDescription=lambda lang: lang,
	)

	# ── extensionPoints ─────────────────────────────────────────────────────
	modulo("extensionPoints", Action=Accion)

	# ── config ──────────────────────────────────────────────────────────────
	modulo(
		"config",
		conf=estado.conf,
		confspec=estado.conf.spec,
		isAppX=False,
		pre_configSave=estado.antes_de_guardar,
		post_configProfileSwitch=Accion(),
	)

	# ── addonHandler y lo que usa el actualizador ───────────────────────────
	class AddonError(Exception):
		pass

	def initTranslation():  # noqa: N802 - API de NVDA
		espacio = sys._getframe(1).f_globals
		espacio["_"] = traducir
		espacio["pgettext"] = lambda contexto, texto: traducir(texto)

	class Addon:
		"""Lo que el complemento consulta de sí mismo (``addonHandler.getCodeAddon()``)."""

		name = "tiresiasTTS"

		@property
		def manifest(self):
			return {"version": estado.version_complemento, "name": self.name}

		@property
		def path(self):
			return estado.carpeta_complemento

		def getDocFilePath(self, fileName=None):  # noqa: N802, N803 - firma de NVDA
			return estado.ruta_doc

	complemento = Addon()

	class AddonBundle:
		"""Como ``addonHandler.AddonBundle`` en lo que mira el actualizador: lee el manifiesto del ZIP."""

		def __init__(self, bundlePath):  # noqa: N803 - firma de NVDA
			import zipfile

			self._path = bundlePath
			self._installExceptions: list[Exception] = []
			self.manifest = {}
			with zipfile.ZipFile(bundlePath) as paquete:
				for linea in paquete.read("manifest.ini").decode("utf-8").splitlines():
					if "=" in linea and not linea.lstrip().startswith("#"):
						clave, valor = linea.split("=", 1)
						self.manifest[clave.strip()] = valor.strip().strip('"')
			minimo = tuple(int(n) for n in re.findall(r"\d+", self.manifest.get("minimumNVDAVersion", "0"))[:3])
			probado = tuple(int(n) for n in re.findall(r"\d+", self.manifest.get("lastTestedNVDAVersion", "9999"))[:3])
			self._hasGotRequiredSupport = minimo <= tuple(estado.version_api)
			#: Como en NVDA: «se podría forzar» = cumple el mínimo pero no está probada con esta API.
			self.canOverrideCompatibility = self._hasGotRequiredSupport and probado < (2026, 1, 0)

		@property
		def name(self):
			return self.manifest.get("name")

	def installAddonBundle(bundle):  # noqa: N802 - API de NVDA
		if estado.fallo_al_instalar is not None:
			bundle._installExceptions.append(estado.fallo_al_instalar)
			return None
		instalado = types.SimpleNamespace(
			name=bundle.name,
			manifest=bundle.manifest,
			importaciones_limpiadas=0,
			isPendingInstall=True,
			isPendingRemove=False,
		)
		instalado._cleanupAddonImports = lambda: setattr(instalado, "importaciones_limpiadas", instalado.importaciones_limpiadas + 1)
		estado.instalaciones.append(instalado)
		return instalado

	class AddonStateCategory:
		PENDING_INSTALL = "pendingInstallsSet"
		PENDING_REMOVE = "pendingRemovesSet"
		DISABLED = "disabledAddons"
		BLOCKED = "blocked"

	estado.estado_complementos = collections.defaultdict(set)
	modulo(
		"addonHandler",
		initTranslation=initTranslation,
		AddonError=AddonError,
		AddonBundle=AddonBundle,
		AddonStateCategory=AddonStateCategory,
		installAddonBundle=installAddonBundle,
		getCodeAddon=lambda *a, **k: complemento,
		getAvailableAddons=lambda *a, **k: iter(list(estado.complementos)),
		state=estado.estado_complementos,
		ADDON_PENDINGINSTALL_SUFFIX=".pendingInstall",
	)
	tienda = modulo("addonStore")
	tienda.__path__ = []
	tienda.models = modulo("addonStore.models")
	tienda.models.__path__ = []
	tienda.models.status = modulo("addonStore.models.status", AddonStateCategory=AddonStateCategory)
	tienda.dataManager = modulo(
		"addonStore.dataManager",
		addonDataManager=types.SimpleNamespace(_deleteCacheInstalledAddon=estado.cache_de_tienda_borrada.append),
	)
	modulo("addonAPIVersion", CURRENT=estado.version_api, BACK_COMPAT_TO=(2026, 1, 0))

	class ExecAndPump:
		"""Como ``systemUtils.ExecAndPump``, pero sin hilo: ejecuta y guarda el resultado."""

		def __init__(self, func, *args, **kwargs):
			self.funcRes = func(*args, **kwargs)

	modulo("systemUtils", ExecAndPump=ExecAndPump)

	def callLater(delay, callable, *args, **kwargs):  # noqa: A002, N802 - firma de NVDA
		temporizador = TemporizadorFalso(delay, callable, args, kwargs)
		estado.temporizadores.append(temporizador)
		return temporizador

	modulo("core", callLater=callLater, restart=lambda *a, **k: setattr(estado, "reinicios_pedidos", estado.reinicios_pedidos + 1))
	modulo("queueHandler", queueFunction=lambda cola, funcion, *a, **k: funcion(*a, **k), eventQueue=object())
	modulo("ui", message=lambda texto, *a, **k: estado.dichos.append(texto))

	def cargar_diccionario_de_voz(_synth):
		estado.diccionarios_de_voz_cargados += 1

	modulo("speechDictHandler", loadVoiceDict=cargar_diccionario_de_voz)
	modulo("nvwave", WavePlayer=ReproductorFalso)

	# ── baseObject ──────────────────────────────────────────────────────────
	class AutoPropertyObject(metaclass=AutoPropertyType):
		cachePropertiesByDefault = False

	modulo("baseObject", AutoPropertyObject=AutoPropertyObject, AutoPropertyType=AutoPropertyType, Getter=Getter)

	# ── autoSettingsUtils ───────────────────────────────────────────────────
	class UnsupportedConfigParameterError(NotImplementedError):
		pass

	class StringParameterInfo:
		def __init__(self, id, displayName):  # noqa: A002, N803
			self.id = id
			self.displayName = displayName

	class DriverSetting(AutoPropertyObject):
		def _get_configSpec(self):  # noqa: N802
			return f"string(default={self.defaultVal})"

		def __init__(self, id, displayNameWithAccelerator, availableInSettingsRing=False, defaultVal=None, displayName=None, useConfig=True):  # noqa: A002, N803
			self.id = id
			self.displayNameWithAccelerator = displayNameWithAccelerator
			if not displayName:
				displayName = displayNameWithAccelerator.replace("&", "")  # noqa: N806
			self.displayName = displayName
			self.availableInSettingsRing = availableInSettingsRing
			self.defaultVal = defaultVal
			self.useConfig = useConfig

	class NumericDriverSetting(DriverSetting):
		def _get_configSpec(self):  # noqa: N802
			return f"integer(default={self.defaultVal},min={self.minVal},max={self.maxVal})"

		def __init__(self, id, displayNameWithAccelerator, availableInSettingsRing=False, defaultVal=50, minVal=0, maxVal=100, minStep=1, normalStep=5, largeStep=10, displayName=None, useConfig=True):  # noqa: A002, N803
			super().__init__(id, displayNameWithAccelerator, availableInSettingsRing=availableInSettingsRing, defaultVal=defaultVal, displayName=displayName, useConfig=useConfig)
			self.minVal = minVal
			self.maxVal = max(maxVal, self.defaultVal)
			self.minStep = minStep
			self.normalStep = max(normalStep, minStep)
			self.largeStep = max(largeStep, self.normalStep)

	class BooleanDriverSetting(DriverSetting):
		def __init__(self, id, displayNameWithAccelerator, availableInSettingsRing=False, displayName=None, defaultVal=False, useConfig=True):  # noqa: A002, N803
			super().__init__(id, displayNameWithAccelerator, availableInSettingsRing=availableInSettingsRing, defaultVal=defaultVal, displayName=displayName, useConfig=useConfig)

		def _get_configSpec(self):  # noqa: N802
			defecto = repr(self.defaultVal) if self.defaultVal is not None else self.defaultVal
			return f"boolean(default={defecto})"

	class AutoSettings(AutoPropertyObject):
		"""Como ``autoSettingsUtils.autoSettings.AutoSettings``."""

		def __init__(self):
			super().__init__()
			#: Solo para las pruebas: cuántas veces se han volcado los ajustes a la configuración.
			self.guardados = 0
			self._registerConfigSaveAction()

		def __del__(self):
			self._unregisterConfigSaveAction()

		def _registerConfigSaveAction(self):  # noqa: N802
			estado.antes_de_guardar.register(self.saveSettings)

		def _unregisterConfigSaveAction(self):  # noqa: N802
			estado.antes_de_guardar.unregister(self.saveSettings)

		@classmethod
		def _initSpecificSettings(cls, clsOrInst, settings):  # noqa: N802, N803
			conf = sys.modules["config"].conf
			seccion = cls._getConfigSection()
			ident = cls.getId()
			primera_vez = not conf[seccion].isSet(ident)
			if primera_vez:
				conf[seccion][ident] = {}
			conf[seccion][ident].spec.update(cls._getConfigSpecForSettings(settings))
			for ajuste in settings:
				if not hasattr(clsOrInst, ajuste.id):
					setattr(clsOrInst, ajuste.id, ajuste.defaultVal)
			if primera_vez:
				cls._saveSpecificSettings(clsOrInst, settings)
			else:
				cls._loadSpecificSettings(clsOrInst, settings)

		def initSettings(self):  # noqa: N802
			self._initSpecificSettings(self, self.supportedSettings)

		_abstract_supportedSettings = True

		def _get_supportedSettings(self):  # noqa: N802
			return []

		def isSupported(self, settingID) -> bool:  # noqa: N802, N803
			return any(s.id == settingID for s in self.supportedSettings)

		@classmethod
		def _getConfigSpecForSettings(cls, settings) -> dict:  # noqa: N802
			spec = copy.deepcopy(sys.modules["config"].confspec[cls._getConfigSection()]["__many__"])
			for ajuste in settings:
				if not ajuste.useConfig:
					continue
				spec[ajuste.id] = ajuste.configSpec
			return spec

		def getConfigSpec(self):  # noqa: N802
			return self._getConfigSpecForSettings(self.supportedSettings)

		@classmethod
		def _saveSpecificSettings(cls, clsOrInst, settings) -> None:  # noqa: N802, N803
			conf = sys.modules["config"].conf[cls._getConfigSection()][cls.getId()]
			for ajuste in settings:
				if not ajuste.useConfig:
					continue
				try:
					conf[ajuste.id] = getattr(clsOrInst, ajuste.id)
				except UnsupportedConfigParameterError:
					registro.debugWarning(f"Unsupported setting {ajuste.id!r}; ignoring", exc_info=True)
					continue

		def saveSettings(self):  # noqa: N802
			self._saveSpecificSettings(self, self.supportedSettings)
			self.guardados += 1

		@classmethod
		def _loadSpecificSettings(cls, clsOrInst, settings, onlyChanged=False) -> None:  # noqa: N802, N803
			conf = sys.modules["config"].conf[cls._getConfigSection()][cls.getId()]
			for ajuste in settings:
				if not ajuste.useConfig or conf.get(ajuste.id) is None:
					continue
				valor = conf[ajuste.id]
				if onlyChanged and getattr(clsOrInst, ajuste.id) == valor:
					continue
				try:
					setattr(clsOrInst, ajuste.id, valor)
				except UnsupportedConfigParameterError:
					registro.debugWarning(f"Unsupported setting {ajuste.id!r}; ignoring", exc_info=True)
					continue

		def loadSettings(self, onlyChanged=False):  # noqa: N802, N803
			self._loadSpecificSettings(self, self.supportedSettings, onlyChanged)

	paquete = modulo("autoSettingsUtils")
	paquete.__path__ = []
	paquete.driverSetting = modulo(
		"autoSettingsUtils.driverSetting",
		DriverSetting=DriverSetting,
		NumericDriverSetting=NumericDriverSetting,
		BooleanDriverSetting=BooleanDriverSetting,
	)
	paquete.utils = modulo(
		"autoSettingsUtils.utils",
		StringParameterInfo=StringParameterInfo,
		UnsupportedConfigParameterError=UnsupportedConfigParameterError,
	)
	paquete.autoSettings = modulo("autoSettingsUtils.autoSettings", AutoSettings=AutoSettings)

	# ── driverHandler ───────────────────────────────────────────────────────
	class Driver(AutoSettings):
		name = ""
		description = ""
		_configSection = ""

		def terminate(self):
			self.saveSettings()
			self._unregisterConfigSaveAction()

		def __repr__(self):
			return f"{self.__class__.__name__}({self.name!r})"

		@classmethod
		def check(cls):
			return False

		@classmethod
		def getId(cls) -> str:  # noqa: N802
			return cls.name

		@classmethod
		def getDisplayName(cls) -> str:  # noqa: N802
			return cls.description

		@classmethod
		def _getConfigSection(cls) -> str:  # noqa: N802
			return cls._configSection

	modulo("driverHandler", Driver=Driver)

	# ── speech y speech.commands ────────────────────────────────────────────
	class SynthCommand:
		pass

	class IndexCommand(SynthCommand):
		def __init__(self, index):
			self.index = index

	class CharacterModeCommand(SynthCommand):
		def __init__(self, state):
			self.state = state

	class LangChangeCommand(SynthCommand):
		def __init__(self, lang):
			self.lang = lang
			self.isDefault = not lang

	class BreakCommand(SynthCommand):
		def __init__(self, time=0):  # noqa: A002
			self.time = time

	class PhonemeCommand(SynthCommand):
		def __init__(self, ipa, text=None):
			self.ipa = ipa
			self.text = text

	class BaseProsodyCommand(SynthCommand):
		settingName = None

		def __init__(self, offset=0, multiplier=1):
			if offset != 0 and multiplier != 1:
				raise ValueError("offset and multiplier both specified")
			self._offset = offset
			self._multiplier = multiplier
			self.isDefault = offset == 0 and multiplier == 1

		@property
		def defaultValue(self):  # noqa: N802
			# Como NVDA: el valor guardado en la configuración del sintetizador activo.
			return sys.modules["config"].conf["speech"][estado.sintetizador.name][self.settingName]

		@property
		def newValue(self):  # noqa: N802
			if self._offset != 0:
				return self.defaultValue + self._offset
			if self._multiplier != 1:
				return int(self.defaultValue * self._multiplier)
			return self.defaultValue

	class PitchCommand(BaseProsodyCommand):
		settingName = "pitch"

	class VolumeCommand(BaseProsodyCommand):
		settingName = "volume"

	class RateCommand(BaseProsodyCommand):
		settingName = "rate"

	def cancelSpeech():  # noqa: N802
		estado.cancelaciones += 1

	habla = modulo("speech", cancelSpeech=cancelSpeech, speakMessage=lambda texto, *a, **k: estado.dichos.append(texto))
	habla.__path__ = []
	habla.commands = modulo(
		"speech.commands",
		SynthCommand=SynthCommand,
		IndexCommand=IndexCommand,
		CharacterModeCommand=CharacterModeCommand,
		LangChangeCommand=LangChangeCommand,
		BreakCommand=BreakCommand,
		PhonemeCommand=PhonemeCommand,
		BaseProsodyCommand=BaseProsodyCommand,
		PitchCommand=PitchCommand,
		VolumeCommand=VolumeCommand,
		RateCommand=RateCommand,
	)
	modulo("scriptHandler", _isScriptRunning=False)

	# ── synthSettingsRing ───────────────────────────────────────────────────
	class SynthSetting(AutoPropertyObject):
		def __init__(self, synth, setting, min=0, max=100):  # noqa: A002
			self.synth = synth
			self.setting = setting
			numerico = isinstance(setting, NumericDriverSetting)
			self.min = setting.minVal if numerico else min
			self.max = setting.maxVal if numerico else max
			self.step = setting.normalStep if numerico else 1
			self.largeStep = setting.largeStep if numerico else 10

		def increase(self):
			valor = min(self.max, self.value + self.step)
			self.value = valor
			return self._getReportValue(valor)

		def decrease(self):
			valor = max(self.min, self.value - self.step)
			self.value = valor
			return self._getReportValue(valor)

		def _get_value(self):
			return getattr(self.synth, self.setting.id)

		def _set_value(self, value):
			setattr(self.synth, self.setting.id, value)
			sys.modules["config"].conf["speech"][self.synth.name][self.setting.id] = value

		def _getReportValue(self, val):  # noqa: N802
			return str(val)

		def _get_reportValue(self):  # noqa: N802
			return self._getReportValue(self.value)

	class StringSynthSetting(SynthSetting):
		def _get__values(self):
			self._values = list(getattr(self.synth, f"available{self.setting.id.capitalize()}s").values())
			return self._values

		def _get_max(self):
			return len(self._values) - 1

		def _set_max(self, value):
			pass

		def _get_value(self):
			actual = getattr(self.synth, self.setting.id)
			for indice, opcion in enumerate(self._values):
				if actual == opcion.id:
					return indice
			return None

		def _set_value(self, value):
			ident = self._values[value].id
			if self.setting.id == "voice":
				changeVoice(self.synth, ident)
				self.synth.saveSettings()
			else:
				super()._set_value(ident)

		def _getReportValue(self, val):  # noqa: N802
			return self._values[val].displayName

	class BooleanSynthSetting(SynthSetting):
		def __init__(self, synth, setting):
			super().__init__(synth, setting, 0, 1)

		def _get_value(self):
			return int(super().value)

		def _set_value(self, val):
			super()._set_value(bool(val))

		def _getReportValue(self, val):  # noqa: N802
			return "on" if val else "off"

	class SynthSettingsRing(AutoPropertyObject):
		def __init__(self, synth):
			try:
				self._current = synth.initialSettingsRingSetting
			except ValueError:
				self._current = None
			self.updateSupportedSettings(synth)

		def _get_currentSettingName(self):  # noqa: N802
			if self._current is not None and hasattr(self, "settings"):
				return self.settings[self._current].setting.displayName
			return None

		def _get_currentSettingValue(self):  # noqa: N802
			return self.settings[self._current].reportValue

		def next(self):
			if self._current is not None:
				self._current = (self._current + 1) % len(self.settings)
				return self.currentSettingName
			return None

		def previous(self):
			if self._current is not None:
				self._current = (self._current - 1) % len(self.settings)
				return self.currentSettingName
			return None

		def increase(self):
			return self.settings[self._current].increase() if self._current is not None else None

		def decrease(self):
			return self.settings[self._current].decrease() if self._current is not None else None

		def updateSupportedSettings(self, synth):  # noqa: N802
			anterior = self.settings[self._current].setting.id if self._current is not None and hasattr(self, "settings") else None
			ajustes = []
			for s in synth.supportedSettings:
				if not s.availableInSettingsRing:
					continue
				if anterior == s.id:
					self._current = len(ajustes)
				if isinstance(s, NumericDriverSetting):
					clase = SynthSetting
				elif isinstance(s, BooleanDriverSetting):
					clase = BooleanSynthSetting
				else:
					clase = StringSynthSetting
				ajustes.append(clase(synth, s))
			if len(ajustes) == 0:
				self._current = None
				self.settings = None
			else:
				self.settings = ajustes
			if not anterior or not self.settings or len(self.settings) <= self._current or anterior != self.settings[self._current].setting.id:
				self._current = synth.initialSettingsRingSetting

	modulo("synthSettingsRing", SynthSettingsRing=SynthSettingsRing, SynthSetting=SynthSetting)

	# ── synthDriverHandler ──────────────────────────────────────────────────
	class VoiceInfo(StringParameterInfo):
		def __init__(self, id, displayName, language=None):  # noqa: A002, N803
			self.language = language
			super().__init__(id, displayName)

	def changeVoice(synth, voice):  # noqa: N802 - API de NVDA
		if voice:
			synth.voice = voice
			estado.cambios_de_voz.append(voice)
		if variables.settingsRing:
			variables.settingsRing.updateSupportedSettings(synth)
		else:
			variables.settingsRing = SynthSettingsRing(synth)
		sys.modules["speechDictHandler"].loadVoiceDict(synth)

	class SynthDriver(Driver):
		name = ""
		description = ""
		supportedCommands = frozenset()
		supportedNotifications = frozenset()
		_configSection = "speech"

		@classmethod
		def LanguageSetting(cls):  # noqa: N802
			return DriverSetting("language", "&Language", availableInSettingsRing=True, displayName="Language")

		@classmethod
		def VoiceSetting(cls):  # noqa: N802
			return DriverSetting("voice", "&Voice", availableInSettingsRing=True, displayName="Voice")

		@classmethod
		def VariantSetting(cls):  # noqa: N802
			return DriverSetting("variant", "V&ariant", availableInSettingsRing=True, displayName="Variant")

		@classmethod
		def RateSetting(cls, minStep=1):  # noqa: N802, N803
			return NumericDriverSetting("rate", "&Rate", minStep=minStep, availableInSettingsRing=True, displayName="Rate")

		@classmethod
		def RateBoostSetting(cls):  # noqa: N802
			return BooleanDriverSetting("rateBoost", "Rate boos&t", displayName="Rate boost", availableInSettingsRing=True)

		@classmethod
		def VolumeSetting(cls, minStep=1):  # noqa: N802, N803
			return NumericDriverSetting("volume", "V&olume", minStep=minStep, normalStep=5, availableInSettingsRing=True, displayName="Volume")

		@classmethod
		def PitchSetting(cls, minStep=1):  # noqa: N802, N803
			return NumericDriverSetting("pitch", "&Pitch", minStep=minStep, availableInSettingsRing=True, displayName="Pitch")

		@classmethod
		def InflectionSetting(cls, minStep=1):  # noqa: N802, N803
			return NumericDriverSetting("inflection", "&Inflection", minStep=minStep, availableInSettingsRing=True, displayName="Inflection")

		@abc.abstractmethod
		def speak(self, speechSequence):  # noqa: N803
			raise NotImplementedError

		def cancel(self):
			pass

		def pause(self, switch):
			pass

		def _get_language(self):
			return self.availableVoices[self.voice].language

		def _set_language(self, language):
			raise NotImplementedError

		def _get_availableLanguages(self):  # noqa: N802
			return {self.availableVoices[v].language for v in self.availableVoices}

		def _get_voice(self):
			raise NotImplementedError

		def _set_voice(self, value):
			pass

		def _getAvailableVoices(self):  # noqa: N802
			raise NotImplementedError

		def _get_availableVoices(self):  # noqa: N802
			if not hasattr(self, "_availableVoices"):
				self._availableVoices = self._getAvailableVoices()
			return self._availableVoices

		def _get_rate(self):
			return 0

		def _set_rate(self, value):
			pass

		def _get_pitch(self):
			return 0

		def _set_pitch(self, value):
			pass

		def _get_volume(self):
			return 0

		def _set_volume(self, value):
			pass

		def _get_variant(self):
			raise NotImplementedError

		def _set_variant(self, value):
			pass

		def _getAvailableVariants(self):  # noqa: N802
			raise NotImplementedError

		def _get_availableVariants(self):  # noqa: N802
			if not hasattr(self, "_availableVariants"):
				self._availableVariants = self._getAvailableVariants()
			return self._availableVariants

		def _get_inflection(self):
			return 0

		def _set_inflection(self, value):
			pass

		def initSettings(self):  # noqa: N802
			conf = sys.modules["config"].conf
			primera_vez = not conf[self._configSection].isSet(self.name)
			if primera_vez:
				conf[self._configSection][self.name] = {}
			conf[self._configSection][self.name].spec.update(self.getConfigSpec())
			for ajuste in self.supportedSettings:
				if not hasattr(self, ajuste.id):
					setattr(self, ajuste.id, ajuste.defaultVal)
			if primera_vez:
				voz = self.voice if self.isSupported("voice") else None
				changeVoice(self, voz)
				self.saveSettings()
			else:
				self.loadSettings()

		def loadSettings(self, onlyChanged=False):  # noqa: N802, N803
			c = sys.modules["config"].conf[self._configSection][self.name]
			if self.isSupported("voice"):
				voz = c.get("voice", None)
				if not onlyChanged or self.voice != voz:
					try:
						changeVoice(self, voz)
					except Exception:
						registro.warning(f"Invalid voice: {voz}")
						c["voice"] = self.voice
						changeVoice(self, self.voice)
			elif not onlyChanged:
				changeVoice(self, None)
			for s in self.supportedSettings:
				if not s.useConfig or s.id == "voice" or c[s.id] is None:
					continue
				valor = c[s.id]
				if onlyChanged and getattr(self, s.id) == valor:
					continue
				setattr(self, s.id, valor)

		def _get_initialSettingsRingSetting(self):  # noqa: N802
			ajustes = list(self.supportedSettings)
			if not self.isSupported("rate") and len(ajustes) > 0:
				for indice, s in enumerate(ajustes):
					if s.availableInSettingsRing:
						return indice
				return None
			for indice, s in enumerate(ajustes):
				if s.id == "rate":
					return indice
			return None

	def getSynth():  # noqa: N802 - API de NVDA
		return estado.sintetizador

	def _clase_del_controlador(nombre: str):
		return importlib.import_module(f"synthDrivers.{nombre}").SynthDriver

	def setSynth(name, isFallback=False):  # noqa: N802, N803 - API de NVDA
		"""Como ``synthDriverHandler.setSynth``: descarga el actual, carga el nuevo y avisa."""
		if name is None:
			if estado.sintetizador is not None:
				estado.sintetizador.cancel()
				estado.sintetizador.terminate()
				estado.sintetizador = None
			return True
		if estado.sintetizador is not None:
			estado.sintetizador.cancel()
			estado.sintetizador.terminate()
			anterior = estado.sintetizador.name
			estado.sintetizador = None
		else:
			anterior = None
		try:
			nuevo = _clase_del_controlador(name)()
			# Hasta que termina initSettings, getSynth sigue devolviendo None, como en NVDA.
			nuevo.initSettings()
			estado.sintetizador = nuevo
		except Exception:
			registro.error(f"setSynth failed for {name}", exc_info=True)
		if estado.sintetizador is not None:
			if not isFallback:
				sys.modules["config"].conf["speech"]["synth"] = name
			registro.info(f"Loaded synthDriver {estado.sintetizador.name}")
			estado.cambio.notify(synth=estado.sintetizador, audioOutputDevice=sys.modules["config"].conf["audio"]["outputDevice"], isFallback=isFallback)
			return True
		if anterior and anterior != name:
			registro.info(f"Falling back to previous synthDriver {anterior}")
			setSynth(anterior, isFallback=True)
		return False

	modulo(
		"synthDriverHandler",
		SynthDriver=SynthDriver,
		changeVoice=changeVoice,
		VoiceInfo=VoiceInfo,
		synthIndexReached=estado.indices,
		synthDoneSpeaking=estado.fin,
		synthChanged=estado.cambio,
		pre_synthSpeak=estado.antes_de_hablar,
		getSynth=getSynth,
		setSynth=setSynth,
	)

	# Los paquetes synthDrivers y globalPlugins apuntan a las carpetas del
	# complemento, como hace NVDA al añadirlas a sus ``__path__``.
	for nombre in [n for n in sys.modules if n.startswith(("synthDrivers.", "globalPlugins.")) or n == "installTasks"]:
		monkeypatch.delitem(sys.modules, nombre, raising=False)
	controladores = modulo("synthDrivers")
	controladores.__path__ = [str(CARPETA_COMPLEMENTO / "synthDrivers")]
	complementos = modulo("globalPlugins")
	complementos.__path__ = [str(CARPETA_COMPLEMENTO / "globalPlugins")]
	importlib.invalidate_caches()
	return estado


def registrar_controlador(monkeypatch, nombre: str, clase) -> None:
	"""Deja disponible un controlador de pruebas como ``synthDrivers.<nombre>``."""
	modulo = types.ModuleType(f"synthDrivers.{nombre}")
	modulo.SynthDriver = clase
	monkeypatch.setitem(sys.modules, f"synthDrivers.{nombre}", modulo)


def cargar_controlador(monkeypatch, estado: Estado):
	"""Importa synthDrivers.tiresias apuntando a la DLL de target/release."""
	motor = importlib.import_module("synthDrivers._tiresias_motor")
	monkeypatch.setattr(motor, "RUTA_DLL", str(DLL))
	return importlib.import_module("synthDrivers.tiresias")


def crear_sintetizador(monkeypatch, estado: Estado):
	"""Carga Tiresias como lo hace NVDA: ``setSynth`` (instancia, ``initSettings`` y aviso)."""
	modulo = cargar_controlador(monkeypatch, estado)
	correcto = sys.modules["synthDriverHandler"].setSynth("tiresias")
	assert correcto and estado.sintetizador is not None, "NVDA no pudo cargar Tiresias:\n" + "\n".join(estado.registro.trazas)
	sintetizador = estado.sintetizador
	# El hilo de síntesis abre el reproductor al arrancar: las pruebas que lo
	# inspeccionan necesitan que ya exista.
	assert sintetizador._hilo_listo.wait(5), "el hilo de síntesis no arrancó"
	return modulo, sintetizador


class Testigo:
	__test__ = False  # no es una clase de pruebas de pytest

	"""Apunta los avisos del controlador, con hora e hilo."""

	def __init__(self, estado: Estado):
		self.eventos: list[tuple] = []
		self.fines = threading.Semaphore(0)
		self._candado = threading.Lock()
		estado.indices.register(self._indice)
		estado.fin.register(self._fin)

	def _indice(self, synth=None, index=None):
		with self._candado:
			self.eventos.append(("indice", index, time.perf_counter(), threading.current_thread().name))

	def _fin(self, synth=None):
		with self._candado:
			self.eventos.append(("fin", None, time.perf_counter(), threading.current_thread().name))
		self.fines.release()

	def esperar_fin(self, segundos: float = 10.0) -> bool:
		return self.fines.acquire(timeout=segundos)

	def resumen(self) -> list:
		with self._candado:
			return [evento[1] if evento[0] == "indice" else "fin" for evento in self.eventos]

	def cuenta_fines(self) -> int:
		return self.resumen().count("fin")


# ════════════════════════════════════════════════════════════════════════════
# Interfaz
# ════════════════════════════════════════════════════════════════════════════

def procesar_eventos(veces: int = 3) -> None:
	"""Despacha los ``wx.CallAfter`` pendientes (no hay bucle de mensajes en las pruebas)."""
	import wx

	aplicacion = wx.GetApp()
	for _ in range(veces):
		aplicacion.ProcessPendingEvents()


def reposo() -> None:
	"""Lo que hace wx cuando la aplicación queda en reposo: destruye de verdad las ventanas ya cerradas.

	Una ventana de primer nivel no desaparece al llamar a ``Destroy``: queda
	apuntada y wx la destruye en el siguiente reposo. En las pruebas no hay bucle
	de mensajes, así que ese reposo se da aquí a mano. No muestra nada.
	"""
	import wx

	wx.GetApp().ProcessPendingEvents()
	bucle = wx.GUIEventLoop()
	activador = wx.EventLoopActivator(bucle)
	try:
		bucle.ProcessIdle()
	finally:
		del activador


def instalar_gui(monkeypatch, estado: Estado):
	"""Añade los módulos de interfaz de NVDA simulados (necesita wxPython real).

	Devuelve el paquete ``globalPlugins.tiresias`` ya importado.
	"""
	import wx
	import wx.lib.newevent
	from wx.lib import scrolledpanel

	modulo = _modulo_en(monkeypatch)
	registro = estado.registro
	manejador = sys.modules["synthDriverHandler"]
	ajustes = sys.modules["autoSettingsUtils.driverSetting"]
	utilidades = sys.modules["autoSettingsUtils.utils"]

	# ── gui.guiHelper ───────────────────────────────────────────────────────
	_HORIZONTALES = (wx.Button, wx.Choice, wx.ComboBox, wx.Slider, wx.SpinCtrl, wx.TextCtrl)
	_VERTICALES = (wx.ListCtrl, wx.ListBox, wx.TreeCtrl)

	class ButtonHelper:
		def __init__(self, orientation):
			self._firstButton = True
			self._sizer = wx.BoxSizer(orientation)
			self._space = 7 if orientation is wx.HORIZONTAL else 5

		@property
		def sizer(self):
			return self._sizer

		def addButton(self, *args, **kwargs):  # noqa: N802
			boton = wx.Button(*args, **kwargs)
			if not self._firstButton:
				self._sizer.AddSpacer(self._space)
			self._sizer.Add(boton)
			self._firstButton = False
			return boton

	def associateElements(firstElement, secondElement):  # noqa: N802, N803
		"""Como en NVDA: solo admite las parejas que NVDA sabe colocar; las demás fallan."""
		if isinstance(firstElement, wx.StaticText):
			if isinstance(secondElement, _HORIZONTALES):
				sizer = wx.BoxSizer(wx.HORIZONTAL)
				sizer.Add(firstElement, flag=wx.ALIGN_CENTER_VERTICAL)
				sizer.AddSpacer(10)
				sizer.Add(secondElement)
				return sizer
			if isinstance(secondElement, wx.CheckBox):
				sizer = wx.BoxSizer(wx.HORIZONTAL)
				sizer.Add(secondElement)
				sizer.AddSpacer(10)
				sizer.Add(firstElement, flag=wx.ALIGN_CENTER_VERTICAL)
				return sizer
			if isinstance(secondElement, _VERTICALES):
				sizer = wx.BoxSizer(wx.VERTICAL)
				sizer.Add(firstElement)
				sizer.AddSpacer(3)
				sizer.Add(secondElement, flag=wx.EXPAND, proportion=1)
				return sizer
		elif isinstance(firstElement, wx.Button) and isinstance(secondElement, wx.CheckBox):
			sizer = wx.BoxSizer(wx.HORIZONTAL)
			sizer.Add(firstElement)
			sizer.AddSpacer(10)
			sizer.Add(secondElement, flag=wx.ALIGN_CENTER_VERTICAL)
			return sizer
		elif isinstance(firstElement, wx.TextCtrl) and isinstance(secondElement, wx.Button):
			sizer = wx.BoxSizer(wx.HORIZONTAL)
			sizer.Add(firstElement, flag=wx.ALIGN_CENTER_VERTICAL, proportion=1)
			sizer.AddSpacer(7)
			sizer.Add(secondElement, flag=wx.ALIGN_CENTER_VERTICAL)
			return sizer
		raise NotImplementedError("The firstElement and secondElement argument combination has no implementation")

	class LabeledControlHelper:
		"""Como en NVDA: crea la etiqueta, DESPUÉS el control, los dos con el mismo padre."""

		def __init__(self, parent, labelText, wxCtrlClass, **kwargs):  # noqa: N803
			# NVDA deriva una clase del control para seguir sus Enable y Show: el
			# control que se recibe no es exactamente de la clase pedida.
			class WxCtrlWithEnableEvnt(wxCtrlClass):  # noqa: N801
				pass

			self._label = wx.StaticText(parent, label=labelText)
			self._ctrl = WxCtrlWithEnableEvnt(parent, **kwargs)
			self._sizer = associateElements(self._label, self._ctrl)

		@property
		def control(self):
			return self._ctrl

		@property
		def sizer(self):
			return self._sizer

	class BoxSizerHelper:
		def __init__(self, parent, orientation=None, sizer=None):
			self._parentRef = weakref.ref(parent)
			self.hasFirstItemBeenAdded = False
			if orientation and sizer:
				raise ValueError("Supply either orientation OR sizer. Not both.")
			if orientation and orientation in (wx.VERTICAL, wx.HORIZONTAL):
				self.sizer = wx.BoxSizer(orientation)
			elif sizer and isinstance(sizer, wx.BoxSizer):
				self.sizer = sizer
			else:
				raise ValueError("Orientation OR Sizer must be supplied.")
			self.dialogDismissButtonsAdded = False

		def addItem(self, item, **argumentos):  # noqa: N802
			assert not self.dialogDismissButtonsAdded, "Buttons to dismiss the dialog already added, they should be the last item added."
			elemento = item
			con_espacio = self.hasFirstItemBeenAdded
			if isinstance(item, ButtonHelper):
				elemento = item.sizer
				argumentos["border"] = 5
				argumentos["flag"] = argumentos.get("flag", 0) | wx.ALL
				con_espacio = False
			elif isinstance(item, BoxSizerHelper):
				elemento = item.sizer
			elif isinstance(item, wx.CheckBox):
				if self.sizer.GetOrientation() == wx.HORIZONTAL:
					argumentos["flag"] = argumentos.get("flag", 0) | wx.EXPAND
			elif isinstance(item, LabeledControlHelper):
				raise NotImplementedError("Use addLabeledControl instead")
			if isinstance(elemento, (wx.StaticBoxSizer, scrolledpanel.ScrolledPanel)):
				argumentos["flag"] = argumentos.get("flag", 0) | wx.EXPAND
			if con_espacio:
				self.sizer.AddSpacer(10)
			self.sizer.Add(elemento, **argumentos)
			self.hasFirstItemBeenAdded = True
			return item

		def addLabeledControl(self, labelText, wxCtrlClass, **argumentos):  # noqa: N802, N803
			padre = self._parentRef()
			if isinstance(self.sizer, wx.StaticBoxSizer):
				padre = self.sizer.GetStaticBox()
			etiquetado = LabeledControlHelper(padre, labelText, wxCtrlClass, **argumentos)
			if isinstance(etiquetado.control, _VERTICALES):
				self.addItem(etiquetado.sizer, flag=wx.EXPAND, proportion=1)
			else:
				self.addItem(etiquetado.sizer)
			return etiquetado.control

		def addDialogDismissButtons(self, buttons, separated=False):  # noqa: N802
			if self.sizer.GetOrientation() != wx.VERTICAL:
				raise NotImplementedError("Adding dialog dismiss buttons to a horizontal BoxSizerHelper is not implemented.")
			if isinstance(buttons, ButtonHelper):
				elemento = buttons.sizer
			elif isinstance(buttons, (wx.Sizer, wx.Button)):
				elemento = buttons
			elif isinstance(buttons, int):
				elemento = self._parentRef().CreateButtonSizer(buttons)
			else:
				raise NotImplementedError(f"Unknown type: {buttons}")
			if separated:
				self.addItem(wx.StaticLine(self._parentRef()), flag=wx.EXPAND)
			self.addItem(elemento, flag=wx.ALIGN_RIGHT)
			self.dialogDismissButtonsAdded = True
			return buttons

	class SIPABCMeta(wx.siplib.wrappertype, abc.ABCMeta):
		"""Metaclase de NVDA para clases de wx con métodos abstractos."""

	# ── gui.nvdaControls ────────────────────────────────────────────────────
	class EnhancedInputSlider(wx.Slider):
		def __init__(self, *args, **kwargs):
			super().__init__(*args, **kwargs)

	# ── gui.settingsDialogs ─────────────────────────────────────────────────
	_RWLayoutNeededEvent, EVT_RW_LAYOUT_NEEDED = wx.lib.newevent.NewCommandEvent()  # noqa: N806

	class SettingsPanel(wx.Panel, metaclass=SIPABCMeta):
		title = ""
		panelDescription = ""
		helpId = ""

		def __init__(self, parent):
			super().__init__(parent)
			self._buildGui()

		def _buildGui(self):  # noqa: N802
			self.mainSizer = wx.BoxSizer(wx.VERTICAL)
			self.settingsSizer = wx.BoxSizer(wx.VERTICAL)
			self.makeSettings(self.settingsSizer)
			self.mainSizer.Add(self.settingsSizer, flag=wx.ALL | wx.EXPAND)
			self.mainSizer.Fit(self)
			self.SetSizer(self.mainSizer)

		@abc.abstractmethod
		def makeSettings(self, sizer):  # noqa: N802
			raise NotImplementedError

		def scaleSize(self, size):  # noqa: N802
			if isinstance(size, tuple):
				return (round(size[0]), round(size[1]))
			return round(size)

		def bindHelpEvent(self, helpId, window):  # noqa: N802, N803
			pass

		def onPanelActivated(self):  # noqa: N802
			self.Show()

		def onPanelDeactivated(self):  # noqa: N802
			self.Hide()

		@abc.abstractmethod
		def onSave(self):  # noqa: N802
			raise NotImplementedError

		def isValid(self) -> bool:  # noqa: N802
			return True

		def postSave(self):  # noqa: N802
			pass

		def onDiscard(self):  # noqa: N802
			pass

		def _sendLayoutUpdatedEvent(self):  # noqa: N802
			evento = _RWLayoutNeededEvent(self.GetId())
			evento.SetEventObject(self)
			self.GetEventHandler().ProcessEvent(evento)

	class DriverSettingChanger:
		"""Como en NVDA: guarda el controlador con referencia débil y le hace ``setattr``."""

		def __init__(self, driver, setting):
			self._driverRef = weakref.ref(driver)
			self.setting = setting

		@property
		def driver(self):
			return self._driverRef()

		def __call__(self, evt):
			evt.Skip()
			setattr(self.driver, self.setting.id, evt.GetSelection())

	class StringDriverSettingChanger(DriverSettingChanger):
		def __init__(self, driver, setting, container):
			self.container = container
			super().__init__(driver, setting)

		def __call__(self, evt):
			evt.Skip()
			opciones = getattr(self.container, f"_{self.setting.id}s")
			if self.setting.id == "voice":
				sys.modules["speech"].cancelSpeech()
				manejador.changeVoice(self.driver, opciones[evt.GetSelection()].id)
				self.container.updateDriverSettings(changedSetting=self.setting.id)
			else:
				setattr(self.driver, self.setting.id, opciones[evt.GetSelection()].id)

	class AutoSettingsMixin(metaclass=abc.ABCMeta):
		"""Como ``gui.settingsDialogs.AutoSettingsMixin``: un control por ajuste del controlador."""

		def __init__(self, *args, **kwargs):
			self.sizerDict = {}
			self.lastControl = None
			super().__init__(*args, **kwargs)
			self._currentSettingsRef = weakref.ref(self.getSettings(), lambda ref: wx.CallAfter(self.refreshGui))

		@abc.abstractmethod
		def getSettings(self):  # noqa: N802
			...

		def _getSettingsStorage(self):  # noqa: N802
			return self.getSettings()

		def _makeSliderSettingControl(self, setting, settingsStorage):  # noqa: N802, N803
			etiquetado = LabeledControlHelper(
				self,
				f"{setting.displayNameWithAccelerator}:",
				EnhancedInputSlider,
				minValue=setting.minVal,
				maxValue=setting.maxVal,
			)
			deslizador = etiquetado.control
			setattr(self, f"{setting.id}Slider", deslizador)
			deslizador.Bind(wx.EVT_SLIDER, DriverSettingChanger(settingsStorage, setting))
			deslizador.SetLineSize(setting.minStep)
			deslizador.SetPageSize(setting.largeStep)
			deslizador.SetValue(getattr(settingsStorage, setting.id))
			if self.lastControl:
				deslizador.MoveAfterInTabOrder(self.lastControl)
			self.lastControl = deslizador
			return etiquetado.sizer

		def _makeStringSettingControl(self, setting, settingsStorage):  # noqa: N802, N803
			atributo = f"_{setting.id}s"
			setattr(self, atributo, list(getattr(self.getSettings(), f"available{setting.id.capitalize()}s").values()))
			opciones = getattr(self, atributo)
			etiquetado = LabeledControlHelper(
				self,
				f"{setting.displayNameWithAccelerator}:",
				wx.Choice,
				choices=[x.displayName for x in opciones],
			)
			lista = etiquetado.control
			setattr(self, f"{setting.id}List", lista)
			try:
				actual = getattr(settingsStorage, setting.id)
				lista.SetSelection([x.id for x in opciones].index(actual))
			except ValueError:
				# Como en NVDA: un valor que no está entre las opciones deja la lista sin selección.
				registro.debug(f"valor de {setting.id} fuera de sus opciones")
			lista.Bind(wx.EVT_CHOICE, StringDriverSettingChanger(settingsStorage, setting, self))
			if self.lastControl:
				lista.MoveAfterInTabOrder(self.lastControl)
			self.lastControl = lista
			return etiquetado.sizer

		def _makeBooleanSettingControl(self, setting, settingsStorage):  # noqa: N802, N803
			casilla = wx.CheckBox(self, label=setting.displayNameWithAccelerator)
			setattr(self, f"{setting.id}Checkbox", casilla)
			apoderado = weakref.proxy(settingsStorage)

			def _onCheckChanged(evt):  # noqa: N802
				evt.Skip()
				setattr(apoderado, setting.id, evt.IsChecked())

			casilla.Bind(wx.EVT_CHECKBOX, _onCheckChanged)
			casilla.SetValue(getattr(settingsStorage, setting.id))
			if self.lastControl:
				casilla.MoveAfterInTabOrder(self.lastControl)
			self.lastControl = casilla
			return casilla

		def updateDriverSettings(self, changedSetting=None):  # noqa: N802, N803
			instancia = self.getSettings()
			almacen = self._getSettingsStorage()
			for nombre, sizer in self.sizerDict.items():
				if nombre == changedSetting:
					continue
				if not instancia.isSupported(nombre):
					self.settingsSizer.Hide(sizer)
			for ajuste in instancia.supportedSettings:
				if ajuste.id == changedSetting:
					continue
				if ajuste.id in self.sizerDict:
					self._updateValueForControl(ajuste, almacen)
				elif ajuste.id.startswith("_"):
					continue
				else:
					self._createNewControl(ajuste, almacen)
			self.settingsSizer.Layout()

		def _createNewControl(self, setting, settingsStorage):  # noqa: N802, N803
			if isinstance(setting, ajustes.NumericDriverSetting):
				crear = self._makeSliderSettingControl
			elif isinstance(setting, ajustes.BooleanDriverSetting):
				crear = self._makeBooleanSettingControl
			else:
				crear = self._makeStringSettingControl
			try:
				creado = crear(setting, settingsStorage)
			except utilidades.UnsupportedConfigParameterError:
				registro.debugWarning(f"Unsupported setting {setting.id}; ignoring", exc_info=True)
			else:
				self.sizerDict[setting.id] = creado
				self.settingsSizer.Insert(len(self.sizerDict) - 1, creado, border=10, flag=wx.BOTTOM)

		def _updateValueForControl(self, setting, settingsStorage):  # noqa: N802, N803
			self.settingsSizer.Show(self.sizerDict[setting.id])
			if isinstance(setting, ajustes.NumericDriverSetting):
				getattr(self, f"{setting.id}Slider").SetValue(getattr(settingsStorage, setting.id))
			elif isinstance(setting, ajustes.BooleanDriverSetting):
				getattr(self, f"{setting.id}Checkbox").SetValue(getattr(settingsStorage, setting.id))
			else:
				opciones = getattr(self, f"_{setting.id}s")
				lista = getattr(self, f"{setting.id}List")
				try:
					actual = getattr(settingsStorage, setting.id)
					lista.SetSelection([x.id for x in opciones].index(actual))
				except ValueError:
					registro.debug(f"valor de {setting.id} fuera de sus opciones")

		def onDiscard(self):  # noqa: N802
			if estado.nvda_corregida:
				# Rama principal de NVDA: se usan los controles que existen.
				for ident in self.sizerDict:
					lista = getattr(self, f"{ident}List", None)
					if lista:
						lista.Unbind(wx.EVT_CHOICE)
			else:
				# NVDA 2026.3.2: da por hecho que hay una lista por cada ajuste de
				# cadena del sintetizador ACTUAL (falla si el panel muestra otro).
				for ajuste in self.getSettings().supportedSettings:
					if isinstance(ajuste, (ajustes.NumericDriverSetting, ajustes.BooleanDriverSetting)):
						continue
					getattr(self, f"{ajuste.id}List").Unbind(wx.EVT_CHOICE)
			self.getSettings().loadSettings()

		def onSave(self):  # noqa: N802
			self.getSettings().saveSettings()

		def refreshGui(self):  # noqa: N802
			if estado.nvda_corregida:
				# Rama principal: se rehace si lo mostrado ya no es el controlador actual.
				rehacer = self._currentSettingsRef() is not self.getSettings()
			else:
				# NVDA 2026.3.2: solo si el controlador mostrado ya ha sido destruido.
				rehacer = not self._currentSettingsRef()
			if rehacer:
				self.sizerDict.clear()
				self.settingsSizer.Clear(delete_windows=True)
				self._currentSettingsRef = weakref.ref(self.getSettings(), lambda ref: wx.CallAfter(self.refreshGui))
				self.makeSettings(self.settingsSizer)
				if estado.nvda_corregida:
					self.settingsSizer.Layout()

		def onPanelActivated(self):  # noqa: N802
			self.refreshGui()
			super().onPanelActivated()

	class VoiceSettingsPanel(AutoSettingsMixin, SettingsPanel):
		"""El panel de Voz: los controles del controlador y, de los de NVDA, uno de muestra."""

		title = "Voice"
		helpId = "SpeechSettings"

		@property
		def driver(self):
			return manejador.getSynth()

		def getSettings(self):  # noqa: N802
			return self.driver

		def makeSettings(self, settingsSizer):  # noqa: N802, N803
			self.updateDriverSettings()
			ayudante = BoxSizerHelper(self, sizer=settingsSizer)
			self.autoLanguageSwitchingCheckbox = ayudante.addItem(
				wx.CheckBox(self, label="Automatic language switching (when supported)"),
			)
			self.autoLanguageSwitchingCheckbox.SetValue(sys.modules["config"].conf["speech"]["autoLanguageSwitching"])

		def onSave(self):  # noqa: N802
			AutoSettingsMixin.onSave(self)
			sys.modules["config"].conf["speech"]["autoLanguageSwitching"] = self.autoLanguageSwitchingCheckbox.IsChecked()

	class SpeechSettingsPanel(SettingsPanel):
		"""La categoría Habla: el nombre del sintetizador, «Cambiar…» y dentro el panel de Voz."""

		title = "Speech"
		helpId = "SpeechSettings"

		def makeSettings(self, settingsSizer):  # noqa: N802, N803
			ayudante = BoxSizerHelper(self, sizer=settingsSizer)
			caja = wx.StaticBoxSizer(wx.HORIZONTAL, self, label="Synthesizer")
			grupo = BoxSizerHelper(self, sizer=caja)
			ayudante.addItem(grupo)
			self.synthNameCtrl = wx.TextCtrl(caja.GetStaticBox(), value=manejador.getSynth().description, style=wx.TE_READONLY)
			self.botonCambiar = wx.Button(caja.GetStaticBox(), label="C&hange...")
			grupo.addItem(associateElements(self.synthNameCtrl, self.botonCambiar))
			self.voicePanel = VoiceSettingsPanel(self)
			ayudante.addItem(self.voicePanel)

		def updateCurrentSynth(self):  # noqa: N802
			self.synthNameCtrl.SetValue(manejador.getSynth().description)

		def onPanelActivated(self):  # noqa: N802
			self.voicePanel.onPanelActivated()
			super().onPanelActivated()

		def onPanelDeactivated(self):  # noqa: N802
			self.voicePanel.onPanelDeactivated()
			super().onPanelDeactivated()

		def onDiscard(self):  # noqa: N802
			self.voicePanel.onDiscard()

		def onSave(self):  # noqa: N802
			self.voicePanel.onSave()

		def isValid(self) -> bool:  # noqa: N802
			return self.voicePanel.isValid()

	class MultiCategorySettingsDialog(wx.Dialog):
		"""Como el diálogo de opciones de NVDA: lista de categorías y un panel por categoría."""

		title = ""
		categoryClasses: list = []

		class CategoryUnavailableError(RuntimeError):
			pass

		def __init__(self, parent, initialCategory=None):  # noqa: N803
			if initialCategory and not issubclass(initialCategory, SettingsPanel):
				raise TypeError("initialCategory should be an instance of SettingsPanel")
			if initialCategory and initialCategory not in self.categoryClasses:
				raise MultiCategorySettingsDialog.CategoryUnavailableError("The provided initial category is not a part of this dialog")
			self.initialCategory = initialCategory
			self.currentCategory = None
			self.catIdToInstanceMap: dict = {}
			super().__init__(parent, title=self.title)
			estado.ventanas.append(self)
			principal = wx.BoxSizer(wx.VERTICAL)
			# La etiqueta y el botón Aplicar de NVDA: de aquí salen las dos letras de
			# acceso del diálogo que ningún panel puede repetir.
			self.etiquetaCategorias = wx.StaticText(self, label=builtins._("&Categories:"))
			self.catListCtrl = wx.ListCtrl(self, style=wx.LC_REPORT | wx.LC_SINGLE_SEL | wx.LC_NO_HEADER)
			self.catListCtrl.InsertColumn(0, "categorias")
			self.container = scrolledpanel.ScrolledPanel(parent=self, style=wx.TAB_TRAVERSAL | wx.BORDER_THEME)
			self.containerSizer = wx.BoxSizer(wx.VERTICAL)
			self.container.SetSizer(self.containerSizer)
			for clase in self.categoryClasses:
				if not issubclass(clase, SettingsPanel):
					raise RuntimeError(f"Invalid category class {clase.__name__} provided in {self.__class__.__name__}.categoryClasses")
				self.catListCtrl.Append((clase.title,))
			inicial = 0 if not self.initialCategory else self.categoryClasses.index(self.initialCategory)
			self._doCategoryChange(inicial)
			self.catListCtrl.Select(inicial)
			self.catListCtrl.Focus(inicial)
			principal.Add(self.etiquetaCategorias)
			principal.Add(self.catListCtrl)
			principal.Add(self.container, proportion=1, flag=wx.EXPAND)
			principal.Add(self.CreateButtonSizer(wx.OK | wx.CANCEL | wx.APPLY))
			self.SetSizer(principal)
			self.Bind(wx.EVT_CHAR_HOOK, self.onCharHook)
			self.Bind(EVT_RW_LAYOUT_NEEDED, self._onPanelLayoutChanged)
			self.avisos_de_recolocar = 0

		def _getCategoryPanel(self, catId):  # noqa: N802, N803
			panel = self.catIdToInstanceMap.get(catId, None)
			if not panel:
				try:
					clase = self.categoryClasses[catId]
				except IndexError:
					raise ValueError(f"Unable to create panel for unknown category ID: {catId}") from None
				# NVDA pasa el padre por nombre.
				panel = clase(parent=self.container)
				panel.Hide()
				self.containerSizer.Add(panel, flag=wx.ALL | wx.EXPAND, border=10)
				self.catIdToInstanceMap[catId] = panel
				panel.SetLabel(panel.title.replace("&", "&&"))
			return panel

		def onCharHook(self, evt):  # noqa: N802
			tecla = evt.GetKeyCode()
			if evt.ControlDown() and tecla == wx.WXK_TAB:
				# Control+Tab es de NVDA: cambia de categoría. No llega a los paneles.
				indice = self.catListCtrl.GetFirstSelected()
				nuevo = (indice - 1 if evt.ShiftDown() else indice + 1) % self.catListCtrl.GetItemCount()
				self.catListCtrl.Select(nuevo)
				self.catListCtrl.Focus(nuevo)
				self._doCategoryChange(nuevo)
			else:
				evt.Skip()

		def _onPanelLayoutChanged(self, evt):  # noqa: N802
			self.avisos_de_recolocar += 1
			self.container.Layout()

		def _doCategoryChange(self, newCatId):  # noqa: N802, N803
			anterior = self.currentCategory
			nueva = self._getCategoryPanel(newCatId)
			if anterior:
				anterior.onPanelDeactivated()
			self.currentCategory = nueva
			nueva.onPanelActivated()
			self.container.Layout()

		def cambiar_a(self, clase):
			"""Solo para las pruebas: elige una categoría por su clase y devuelve su panel."""
			indice = self.categoryClasses.index(clase)
			self.catListCtrl.Select(indice)
			self._doCategoryChange(indice)
			return self.catIdToInstanceMap[indice]

		def _doSave(self):  # noqa: N802
			for panel in self.catIdToInstanceMap.values():
				if panel.isValid() is False:
					raise ValueError(f"Validation for {panel.__class__.__name__} blocked saving settings")
			for panel in self.catIdToInstanceMap.values():
				panel.onSave()
			for panel in self.catIdToInstanceMap.values():
				panel.postSave()

		def onOk(self, evt=None):  # noqa: N802
			self._doSave()

		def onApply(self, evt=None):  # noqa: N802
			self._doSave()

		def onCancel(self, evt=None):  # noqa: N802
			for panel in self.catIdToInstanceMap.values():
				panel.onDiscard()

	estado.categorias = [SpeechSettingsPanel]

	class NVDASettingsDialog(MultiCategorySettingsDialog):
		title = "NVDA Settings"
		categoryClasses = estado.categorias

	def messageBox(message, caption="", style=0, parent=None):  # noqa: N802
		estado.mensajes.append((message, caption, style))
		if estado.respuesta_mensaje is not None:
			return estado.respuesta_mensaje
		return wx.OK

	def popupSettingsDialog(dialogo, *args, **kwargs):  # noqa: N802
		"""Como en NVDA, pero sin mostrarlo: lo crea (para que salten sus errores) y lo apunta."""
		creado = dialogo(None, *args, **kwargs)
		estado.dialogos_abiertos.append((dialogo, args, creado))

	marco = types.SimpleNamespace(
		popupSettingsDialog=popupSettingsDialog,
		prePopup=lambda: None,
		postPopup=lambda: None,
	)
	interfaz = modulo("gui", messageBox=messageBox, mainFrame=marco, _isDebug=lambda: False)
	interfaz.__path__ = []
	interfaz.guiHelper = modulo(
		"gui.guiHelper",
		ButtonHelper=ButtonHelper,
		BoxSizerHelper=BoxSizerHelper,
		LabeledControlHelper=LabeledControlHelper,
		associateElements=associateElements,
		SIPABCMeta=SIPABCMeta,
		BORDER_FOR_DIALOGS=10,
		SPACE_BETWEEN_VERTICAL_DIALOG_ITEMS=10,
	)
	interfaz.nvdaControls = modulo("gui.nvdaControls", EnhancedInputSlider=EnhancedInputSlider, CustomCheckListBox=wx.CheckListBox)
	interfaz.settingsDialogs = modulo(
		"gui.settingsDialogs",
		SettingsPanel=SettingsPanel,
		MultiCategorySettingsDialog=MultiCategorySettingsDialog,
		NVDASettingsDialog=NVDASettingsDialog,
		SpeechSettingsPanel=SpeechSettingsPanel,
		VoiceSettingsPanel=VoiceSettingsPanel,
		AutoSettingsMixin=AutoSettingsMixin,
		DriverSettingChanger=DriverSettingChanger,
		StringDriverSettingChanger=StringDriverSettingChanger,
		EVT_RW_LAYOUT_NEEDED=EVT_RW_LAYOUT_NEEDED,
	)

	def promptUserForRestart():  # noqa: N802
		estado.reinicios_pedidos += 1

	interfaz.addonGui = modulo("gui.addonGui", promptUserForRestart=promptUserForRestart)

	class GlobalPlugin:
		def __init__(self):
			self.terminado = False

		def terminate(self):
			self.terminado = True

	modulo("globalPluginHandler", GlobalPlugin=GlobalPlugin)

	def script(description="", category=None, gesture=None, gestures=None, **_opciones):
		def decorar(funcion):
			funcion.__doc__ = description
			funcion.category = category
			funcion.gestures = ([gesture] if gesture else []) + list(gestures or [])
			return funcion

		return decorar

	sys.modules["scriptHandler"].script = script
	for nombre in [n for n in sys.modules if n.startswith("globalPlugins.") or n == "synthDrivers._tiresias_ayuda"]:
		monkeypatch.delitem(sys.modules, nombre, raising=False)

	motor = importlib.import_module("synthDrivers._tiresias_motor")
	monkeypatch.setattr(motor, "RUTA_DLL", str(DLL))
	complemento = importlib.import_module("globalPlugins.tiresias")

	# Ninguna prueba sale a la red: el único punto de entrada del complemento
	# queda cortado. La prueba que simula el servidor pone aquí el suyo.
	def sin_red(url, espera=None):
		estado.peticiones.append(url)
		raise OSError("las pruebas no salen a la red")

	modulo_actualizador = sys.modules["globalPlugins.tiresias.actualizador"]
	#: La función auténtica, para probar sus comprobaciones previas (las que no llegan a la red).
	estado.abrir_de_verdad = modulo_actualizador.abrir
	monkeypatch.setattr(modulo_actualizador, "abrir", sin_red)
	return complemento


def abrir_opciones(categoria=None):
	"""Crea (sin mostrarlo) el diálogo de opciones de la NVDA simulada."""
	return sys.modules["gui.settingsDialogs"].NVDASettingsDialog(None, initialCategory=categoria)


def elegir_sintetizador(dialogo, nombre: str) -> bool:
	"""Los pasos de NVDA al elegir otro sintetizador desde la categoría Habla con las opciones abiertas.

	Son, en el mismo orden, los de ``SynthesizerSelectionDialog.onOk`` y los
	que da ``SpeechSettingsPanel.onChangeSynth`` cuando ese diálogo se acepta.
	"""
	ajustes = sys.modules["gui.settingsDialogs"]
	habla = next(panel for panel in dialogo.catIdToInstanceMap.values() if isinstance(panel, ajustes.SpeechSettingsPanel))
	if not sys.modules["synthDriverHandler"].setSynth(nombre):
		return False
	habla.updateCurrentSynth()
	habla.Freeze()
	habla.onPanelActivated()
	habla._sendLayoutUpdatedEvent()
	habla.Thaw()
	return True


def cerrar_ventanas(estado: Estado) -> None:
	"""Destruye las ventanas que la interfaz simulada haya creado, para que no lleguen a la prueba siguiente."""
	for ventana in estado.ventanas:
		try:
			if ventana:
				ventana.Destroy()
		except RuntimeError:
			continue
	estado.ventanas.clear()
	reposo()
