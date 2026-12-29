# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Capa ctypes sobre ``tiresias.dll``, el motor de síntesis por formantes.

Este módulo no importa nada de NVDA: así se puede probar con un Python normal
contra la DLL real. La DLL es de 64 bits y no depende de Visual C++.

Normas de la interfaz en C (``tiresias.h``) que conviene recordar:

- Todas las cadenas son UTF-8 terminadas en cero y las que devuelve la
  biblioteca le pertenecen: no se liberan.
- ``trs_detener`` y las funciones de configuración pueden llamarse desde
  cualquier hilo, también mientras otro está dentro de ``trs_sintetizar``.
- Solo puede haber una llamada a ``trs_sintetizar`` en curso por motor.
"""

from __future__ import annotations

import os
import threading
from ctypes import CDLL, CFUNCTYPE, POINTER, byref, c_char_p, c_int, c_int16, c_void_p
from typing import NamedTuple

#: Tipos de aviso que recibe la función de retorno.
TRS_AUDIO = 0
TRS_MARCA = 1
TRS_FIN = 2

#: Identificadores de los parámetros numéricos (estables: forman parte de la API).
P_VELOCIDAD = 1
P_TONO = 2
P_ENTONACION = 3
P_VOLUMEN = 4
P_CABEZA = 5
P_ASPEREZA = 6
P_SOPLO = 7
P_BRILLO = 8
P_PAUSAS = 9
P_CLARIDAD = 10
P_TEMBLOR = 11
P_ACELERAR = 12
P_PUNTUACION = 13
P_EMOJIS = 14
P_NUMEROS = 15
P_MAYUSCULAS_TONO = 16
P_FRECUENCIA_MUESTREO = 17
P_ABREVIATURAS = 18
P_DELETREO_FONETICO = 19
P_TONOS_PIEL = 20
P_PAUSA_FRASE = 21
P_PAUSA_COMA = 22
P_REPETICIONES = 23
P_ENFASIS = 24
P_DECIR_MAYUSCULA = 26
P_SIGLAS = 27
P_TENSION = 28
P_AGUDOS_CLASICOS = 29
P_EXTRANJERISMOS = 30
P_AGUDOS_EXTENDIDOS = 31
P_GRAVES = 32
P_PREGUNTAS = 33
P_CIFRAS_DESDE = 34
P_TRANSICIONES = 35
P_VELOCIDAD_DELETREO = 36

#: Frecuencias de muestreo que admite el motor, en Hz (``FRECUENCIAS`` en
#: ``nucleo/src/motor.rs``; la interfaz en C no las enumera).
FRECUENCIAS = (8000, 11025, 16000, 22050, 24000, 32000, 44100, 48000)

#: Carácter que introduce una orden dentro del texto: ESC { clave = valor }.
ESC = "\x1b"

#: Firma de la función de retorno:
#: int retorno(void *usuario, int tipo, const int16_t *muestras, int cantidad, int marca)
TipoRetorno = CFUNCTYPE(c_int, c_void_p, c_int, POINTER(c_int16), c_int, c_int)

#: Ruta de la DLL dentro del complemento instalado: synthDrivers/tiresias/tiresias.dll.
RUTA_DLL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "tiresias", "tiresias.dll")


class Voz(NamedTuple):
	"""Un personaje del motor."""

	id: str
	nombre: str
	descripcion_es: str
	descripcion_en: str


class Idioma(NamedTuple):
	"""Un idioma o variante regional del motor."""

	codigo: str
	nombre_es: str
	nombre_en: str


class Parametro(NamedTuple):
	"""Datos de un parámetro numérico del motor."""

	id: int
	clave: str
	minimo: int
	maximo: int
	defecto: int


class ErrorMotor(RuntimeError):
	"""La DLL no se pudo cargar o el motor no se pudo crear."""


_dll: CDLL | None = None
_ruta_cargada: str | None = None
_candado_carga = threading.Lock()


def _declarar(dll: CDLL) -> None:
	"""Declara argtypes y restype de TODAS las funciones de la DLL.

	Sin esto, ctypes trataría los punteros de 64 bits como enteros de 32 y los
	truncaría.
	"""
	dll.trs_crear.argtypes = ()
	dll.trs_crear.restype = c_void_p
	dll.trs_destruir.argtypes = (c_void_p,)
	dll.trs_destruir.restype = None
	dll.trs_version.argtypes = ()
	dll.trs_version.restype = c_char_p

	dll.trs_fijar_parametro.argtypes = (c_void_p, c_int, c_int)
	dll.trs_fijar_parametro.restype = c_int
	dll.trs_leer_parametro.argtypes = (c_void_p, c_int)
	dll.trs_leer_parametro.restype = c_int
	dll.trs_num_parametros.argtypes = ()
	dll.trs_num_parametros.restype = c_int
	dll.trs_info_parametro.argtypes = (
		c_int,
		POINTER(c_int),
		POINTER(c_int),
		POINTER(c_int),
		POINTER(c_int),
		POINTER(c_char_p),
	)
	dll.trs_info_parametro.restype = c_int

	dll.trs_num_voces.argtypes = ()
	dll.trs_num_voces.restype = c_int
	dll.trs_voz_id.argtypes = (c_int,)
	dll.trs_voz_id.restype = c_char_p
	dll.trs_voz_nombre.argtypes = (c_int,)
	dll.trs_voz_nombre.restype = c_char_p
	dll.trs_voz_descripcion.argtypes = (c_int, c_int)
	dll.trs_voz_descripcion.restype = c_char_p
	dll.trs_voz_rasgo.argtypes = (c_int, c_int)
	dll.trs_voz_rasgo.restype = c_int
	dll.trs_fijar_voz.argtypes = (c_void_p, c_char_p)
	dll.trs_fijar_voz.restype = c_int
	dll.trs_voz_actual.argtypes = (c_void_p,)
	dll.trs_voz_actual.restype = c_char_p

	dll.trs_num_idiomas.argtypes = ()
	dll.trs_num_idiomas.restype = c_int
	dll.trs_idioma_codigo.argtypes = (c_int,)
	dll.trs_idioma_codigo.restype = c_char_p
	dll.trs_idioma_nombre.argtypes = (c_int, c_int)
	dll.trs_idioma_nombre.restype = c_char_p
	dll.trs_fijar_idioma.argtypes = (c_void_p, c_char_p)
	dll.trs_fijar_idioma.restype = c_int
	dll.trs_idioma_actual.argtypes = (c_void_p,)
	dll.trs_idioma_actual.restype = c_char_p
	dll.trs_idioma_disponible.argtypes = (c_char_p,)
	dll.trs_idioma_disponible.restype = c_int
	dll.trs_muestra.argtypes = (c_void_p,)
	dll.trs_muestra.restype = c_char_p

	dll.trs_frecuencia.argtypes = (c_void_p,)
	dll.trs_frecuencia.restype = c_int
	dll.trs_modo_caracter.argtypes = (c_void_p, c_int)
	dll.trs_modo_caracter.restype = c_int
	dll.trs_diccionario.argtypes = (c_void_p, c_char_p)
	dll.trs_diccionario.restype = c_int
	dll.trs_detener.argtypes = (c_void_p,)
	dll.trs_detener.restype = None
	dll.trs_sintetizar.argtypes = (c_void_p, c_char_p, TipoRetorno, c_void_p)
	dll.trs_sintetizar.restype = c_int


def cargar(ruta: str | None = None) -> CDLL:
	"""Carga la DLL (una sola vez por proceso) y devuelve el objeto ctypes.

	Lanza ErrorMotor si el fichero no existe o Windows no puede cargarlo.
	"""
	global _dll, _ruta_cargada
	ruta = os.path.abspath(ruta or RUTA_DLL)
	with _candado_carga:
		if _dll is not None and _ruta_cargada == ruta:
			return _dll
		if not os.path.isfile(ruta):
			raise ErrorMotor(f"No se encuentra la biblioteca del motor: {ruta}")
		try:
			dll = CDLL(ruta)
			_declarar(dll)
		except (OSError, AttributeError) as error:
			raise ErrorMotor(f"No se pudo cargar la biblioteca del motor {ruta}: {error}") from error
		_dll, _ruta_cargada = dll, ruta
		return dll


def disponible(ruta: str | None = None) -> bool:
	"""Indica si la DLL existe y se puede cargar. No lanza excepciones."""
	try:
		cargar(ruta)
	except ErrorMotor:
		return False
	return True


def _texto(valor: bytes | None) -> str:
	return valor.decode("utf-8", "replace") if valor else ""


def _bytes(texto: str) -> bytes:
	"""Codifica para la DLL: UTF-8 sin ceros intermedios ni sustitutos sueltos."""
	return texto.replace("\x00", " ").encode("utf-8", "replace")


def version(ruta: str | None = None) -> str:
	"""Versión del motor, por ejemplo «1.0.0»."""
	return _texto(cargar(ruta).trs_version())


def voces(ruta: str | None = None) -> list[Voz]:
	"""Personajes incluidos en el motor. El primero es el predeterminado."""
	dll = cargar(ruta)
	return [
		Voz(
			_texto(dll.trs_voz_id(i)),
			_texto(dll.trs_voz_nombre(i)),
			_texto(dll.trs_voz_descripcion(i, 0)),
			_texto(dll.trs_voz_descripcion(i, 1)),
		)
		for i in range(dll.trs_num_voces())
	]


#: Rasgos de una voz que da ``trs_voz_rasgo`` (escala 0 a 100, salvo el género).
RASGO_GENERO = 0
RASGO_CABEZA = 1
RASGO_TONO = 2
RASGO_INFLEXION = 3
RASGO_RUGOSIDAD = 4
RASGO_SOPLO = 5


def rasgos(ruta: str | None = None) -> dict[str, tuple[int, ...]]:
	"""Rasgos propios de cada voz: identificador → (género, cabeza, tono, inflexión, rugosidad, soplo).

	Los ajustes de tono, entonación y cabeza del motor se suman a estos valores
	(efectivo = rasgo + ajuste − 50); aspereza y soplo se suman desde 0.
	"""
	dll = cargar(ruta)
	return {
		_texto(dll.trs_voz_id(i)): tuple(dll.trs_voz_rasgo(i, rasgo) for rasgo in range(6))
		for i in range(dll.trs_num_voces())
	}


def idiomas(ruta: str | None = None) -> list[Idioma]:
	"""Idiomas incluidos en el motor, con su código BCP 47 («es-ES»)."""
	dll = cargar(ruta)
	return [
		Idioma(
			_texto(dll.trs_idioma_codigo(i)),
			_texto(dll.trs_idioma_nombre(i, 0)),
			_texto(dll.trs_idioma_nombre(i, 1)),
		)
		for i in range(dll.trs_num_idiomas())
	]


def parametros(ruta: str | None = None) -> list[Parametro]:
	"""Parámetros numéricos del motor con su rango y su valor de fábrica."""
	dll = cargar(ruta)
	resultado = []
	for i in range(dll.trs_num_parametros()):
		ident, minimo, maximo, defecto = c_int(), c_int(), c_int(), c_int()
		clave = c_char_p()
		if dll.trs_info_parametro(i, byref(ident), byref(minimo), byref(maximo), byref(defecto), byref(clave)):
			resultado.append(Parametro(ident.value, _texto(clave.value), minimo.value, maximo.value, defecto.value))
	return resultado


def idioma_disponible(codigo: str, ruta: str | None = None) -> bool:
	"""Indica si el motor reconoce un código de idioma («en», «es_MX», «pt-BR»)."""
	return bool(cargar(ruta).trs_idioma_disponible(_bytes(codigo)))


class Motor:
	"""Un motor de síntesis. Envuelve el manejador opaco ``TrsMotor``.

	``sintetizar`` es síncrona y solo puede haber una en curso; el resto de los
	métodos se pueden llamar desde cualquier hilo.
	"""

	def __init__(self, ruta: str | None = None):
		self._dll = cargar(ruta)
		self._manejador = self._dll.trs_crear()
		if not self._manejador:
			raise ErrorMotor("trs_crear no pudo crear el motor.")

	@property
	def vivo(self) -> bool:
		return bool(self._manejador)

	def destruir(self) -> None:
		"""Libera el motor. No debe haber ninguna síntesis en curso."""
		manejador, self._manejador = self._manejador, None
		if manejador:
			self._dll.trs_destruir(manejador)

	# Parámetros.

	def fijar(self, ident: int, valor: int) -> bool:
		"""Fija un parámetro (el motor lo recorta a su rango). False si no existe."""
		return bool(self._dll.trs_fijar_parametro(self._manejador, int(ident), int(valor)))

	def leer(self, ident: int) -> int:
		"""Lee un parámetro. Devuelve −1 si no existe."""
		return self._dll.trs_leer_parametro(self._manejador, int(ident))

	# Voces e idiomas.

	def fijar_voz(self, ident: str) -> bool:
		return bool(self._dll.trs_fijar_voz(self._manejador, _bytes(ident)))

	def voz_actual(self) -> str:
		return _texto(self._dll.trs_voz_actual(self._manejador))

	def fijar_idioma(self, codigo: str) -> bool:
		return bool(self._dll.trs_fijar_idioma(self._manejador, _bytes(codigo)))

	def idioma_actual(self) -> str:
		return _texto(self._dll.trs_idioma_actual(self._manejador))

	def muestra(self) -> str:
		"""Texto de muestra en el idioma actual."""
		return _texto(self._dll.trs_muestra(self._manejador))

	# Síntesis.

	def frecuencia(self) -> int:
		"""Frecuencia de muestreo, en Hz, del sonido que se entregará."""
		return self._dll.trs_frecuencia(self._manejador)

	def modo_caracter(self, activo: bool) -> bool:
		return bool(self._dll.trs_modo_caracter(self._manejador, 1 if activo else 0))

	def diccionario(self, contenido: str) -> int:
		"""Sustituye el diccionario del usuario. Devuelve las entradas cargadas."""
		return self._dll.trs_diccionario(self._manejador, _bytes(contenido))

	def detener(self) -> None:
		"""Pide que la síntesis en curso se detenga cuanto antes (cualquier hilo)."""
		manejador = self._manejador
		if manejador:
			self._dll.trs_detener(manejador)

	def sintetizar(self, texto: str, retorno) -> int:
		"""Sintetiza ``texto`` y entrega el sonido por ``retorno`` (un TipoRetorno).

		No vuelve hasta terminar o ser cancelada. Devuelve 0 si terminó, 1 si se
		canceló y un número negativo si hubo error. Quien llama debe mantener viva
		la referencia a ``retorno`` mientras dure la llamada.
		"""
		return self._dll.trs_sintetizar(self._manejador, _bytes(texto), retorno, None)
