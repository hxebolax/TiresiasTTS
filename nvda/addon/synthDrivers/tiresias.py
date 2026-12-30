# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Controlador de sintetizador de NVDA para Tiresias, una voz por formantes.

Diseño (lo que no debe romperse al tocar este fichero):

- ``speak`` solo traduce la secuencia a texto con órdenes ``ESC{clave=valor}``
  y la encola: nunca bloquea el hilo principal de NVDA.
- Un único hilo de síntesis saca frases de la cola y llama a ``trs_sintetizar``,
  que es síncrona. La función de retorno de la DLL se ejecuta en ese mismo hilo
  (dentro de la llamada ctypes). El motor entrega bloques de unos 10 ms; se
  juntan en lotes de ``LOTE_MS`` antes de pasarlos al reproductor, para que
  este nunca empiece a sonar con el búfer casi vacío (véase ``LOTE_MS``).
- Cada ``cancel`` sube un contador de generación. Todo lo que pertenece a una
  generación anterior (bloques, marcas, avisos de fin) se descarta.
- Los índices se avisan cuando el reproductor llega a ese punto del sonido
  (``onDone`` de ``WavePlayer.feed``), nunca antes.
- ``synthDoneSpeaking`` se avisa exactamente una vez por ``speak`` y nunca
  después de un ``cancel``.

Reparto de los ajustes de NVDA:

- «Voz» es el personaje del motor (Tiresias, Manto, Ícaro…).
- «Variante» es el idioma o dialecto. Se enumeran con la interfaz del motor,
  así que los idiomas que se añadan aparecen sin tocar este fichero.

Los ajustes a la vista usan las escalas habituales de los controladores de
Eloquence (velocidad de 40 a 156 con potenciador ×1,6, tono e inflexión
absolutos, modos de pausa), para que los mismos números den el mismo resultado.
Los que cambian menos se eligen en el panel «Tiresias TTS»; NVDA los guarda con
los demás. Lo que NVDA ya hace por su cuenta (decir los símbolos y avisar de las
mayúsculas) no se ofrece: activado en los dos sitios se oiría dos veces.

Valores iniciales: los de fábrica del motor, con la puntuación del motor
desactivada y 11 025 Hz (``_VALORES_PROPIOS``) y las pausas sin acortar
(``PAUSAS_POR_DEFECTO``). No se importa nada de otros sintetizadores.
"""

from __future__ import annotations

import ctypes
import functools
import math
import queue
import re
import threading
from collections import OrderedDict

import addonHandler
import config
import globalVars
import languageHandler
import nvwave
from autoSettingsUtils.driverSetting import BooleanDriverSetting, DriverSetting, NumericDriverSetting
from autoSettingsUtils.utils import StringParameterInfo
from logHandler import log
from speech.commands import (
	BreakCommand,
	CharacterModeCommand,
	IndexCommand,
	LangChangeCommand,
	PhonemeCommand,
	PitchCommand,
	RateCommand,
	VolumeCommand,
)
from synthDriverHandler import SynthDriver as _SynthDriverBase
from synthDriverHandler import VoiceInfo, changeVoice, synthDoneSpeaking, synthIndexReached

from . import _tiresias_anillo as _anillo
from . import _tiresias_diccionario as _diccionarios
from . import _tiresias_motor as _motor

addonHandler.initTranslation()


#: Caracteres que nunca deben llegar al motor dentro del texto del usuario:
#: ESC (introduce órdenes), el resto de los caracteres de control C0 y C1 y los
#: sustitutos sueltos. Se cambian por un espacio para no pegar las palabras que
#: separaban. El salto de línea se conserva: el motor hace en él una pausa.
_CONTROL = (range(0x00, 0x20), range(0x7F, 0xA0), range(0xD800, 0xE000))
_TABLA_LIMPIEZA = {codigo: " " for intervalo in _CONTROL for codigo in intervalo}
_TABLA_LIMPIEZA[0x0A] = "\n"
_TABLA_LIMPIEZA[0x0D] = "\n"

#: Límites que aplica el motor a las órdenes relativas, en tanto por ciento
#: (``Analizador::orden`` en ``nucleo/src/texto.rs``).
_LIMITES_TONO = (25, 400)
_LIMITES_VELOCIDAD = (20, 600)
_LIMITES_VOLUMEN = (0, 150)
_PAUSA_MAXIMA_MS = 10_000

#: Escala de velocidad idéntica a la del complemento IBMTTS: el 0 a 100 de NVDA
#: recorre de 40 a 156 en la escala del motor (la misma que la del parámetro de
#: velocidad de ECI: 50 = ritmo normal), y el potenciador multiplica por 1,6.
VELOCIDAD_MINIMA = 40
VELOCIDAD_MAXIMA = 156
MULTIPLICADOR_POTENCIADOR = 1.6
VELOCIDAD_TOPE = 250
#: Exponente de ``Ajustes::tempo`` (``nucleo/src/voces.rs``): ritmo = e^((v − 50) · 0,0202).
_EXPONENTE_TEMPO = 0.0202

#: Modos de pausa.
PAUSAS_NO_ACORTAR = "0"
PAUSAS_ACORTAR_FINAL = "1"
PAUSAS_ACORTAR_TODAS = "2"
PAUSAS_PERSONALIZADAS = "3"
#: Modo de pausas de quien empieza: las pausas naturales de la puntuación, como
#: en cualquier otro sintetizador. Quien quiera la lectura apretada de siempre
#: elige «Acortar todas las pausas» en la categoría Voz.
PAUSAS_POR_DEFECTO = PAUSAS_NO_ACORTAR
#: Valores de ``pausa_frase`` y ``pausa_coma`` del motor en «Acortar todas».
#: Medido con la DLL: unos 30 ms tras punto y unos 10 ms tras coma a ritmo
#: normal (el motor los divide además por el ritmo).
PAUSA_CORTA_FRASE = 4
PAUSA_CORTA_COMA = 4
#: Pausas naturales del motor, en ms, a velocidad normal (``Analizador::pausa``).
#: En el motor son el valor 50 de ``pausa_frase`` y ``pausa_coma``.
PAUSA_FRASE_MS = 400
PAUSA_COMA_MS = 150
PAUSA_FRASE_MAXIMA_MS = 2000
PAUSA_COMA_MAXIMA_MS = 800

#: Números: valor de «numberMode» que lee cifra a cifra solo los largos.
NUMEROS_LARGOS_POR_CIFRAS = "3"
CIFRAS_DE_UN_NUMERO_LARGO = 5

#: Lectura del texto (parámetro ``abreviaturas`` del motor).
LECTURA_LITERAL = "0"
LECTURA_CLASICA = "1"
LECTURA_COMPLETA = "2"

#: Ajustes de timbre con valor absoluto: identificador de NVDA →
#: (parámetro del motor, rasgo de la voz, si se suma sobre 50 o desde 0, valor si el rasgo falta).
_ABSOLUTOS = {
	"pitch": (_motor.P_TONO, _motor.RASGO_TONO, True, 65),
	"inflection": (_motor.P_ENTONACION, _motor.RASGO_INFLEXION, True, 30),
	"headSize": (_motor.P_CABEZA, _motor.RASGO_CABEZA, True, 50),
	"roughness": (_motor.P_ASPEREZA, _motor.RASGO_RUGOSIDAD, False, 0),
	"breathiness": (_motor.P_SOPLO, _motor.RASGO_SOPLO, False, 0),
}

#: Ajustes que solo se ven en el panel «Tiresias TTS». Su identificador empieza
#: por «_»: NVDA los guarda en su configuración, pero no los muestra en el
#: diálogo de Voz ni en el anillo.
_AVANZADOS_NUMERICOS = {
	"_brightness": _motor.P_BRILLO,
	"_bass": _motor.P_GRAVES,
	"_clarity": _motor.P_CLARIDAD,
	"_tension": _motor.P_TENSION,
	"_emphasis": _motor.P_ENFASIS,
	"_spellingRate": _motor.P_VELOCIDAD_DELETREO,
}
_AVANZADOS_BOOLEANOS = {
	"_foreignWords": _motor.P_EXTRANJERISMOS,
	"_repetitions": _motor.P_REPETICIONES,
	"_phoneticSpelling": _motor.P_DELETREO_FONETICO,
}
#: Pausas de «Personalizadas», en ms: identificador → (pausa natural, máximo).
_PAUSAS_PROPIAS = {
	"_sentencePauseMs": (PAUSA_FRASE_MS, PAUSA_FRASE_MAXIMA_MS),
	"_commaPauseMs": (PAUSA_COMA_MS, PAUSA_COMA_MAXIMA_MS),
}

#: Carácter del sonido: opción → valores de los tres parámetros del motor. Son
#: maneras de sonar que no tiene sentido mezclar, así que se elige una.
_CARACTER = {
	0: {},
	1: {_motor.P_AGUDOS_CLASICOS: 1},
	2: {_motor.P_TRANSICIONES: 1},
	3: {_motor.P_AGUDOS_EXTENDIDOS: 100},
}
_PARAMETROS_DE_CARACTER = (_motor.P_AGUDOS_CLASICOS, _motor.P_TRANSICIONES, _motor.P_AGUDOS_EXTENDIDOS)
#: Emojis: opción → (leerlos, decir el tono de piel).
_EMOJIS = {0: (0, 0), 1: (1, 0), 2: (1, 1)}
EMOJIS_POR_DEFECTO = 2

#: Entonación de las preguntas (parámetro ``preguntas`` del motor).
PREGUNTAS_COMO_AL_HABLAR = 0
PREGUNTAS_SUBEN_TODAS = 1
PREGUNTAS_COMO_LA_VOZ_CLASICA = 2
#: Valor inicial, el mismo del motor: en inglés de Estados Unidos y en alemán suben todas, como
#: en los sintetizadores clásicos, y los demás idiomas preguntan como al hablar.
PREGUNTAS_POR_DEFECTO = PREGUNTAS_COMO_LA_VOZ_CLASICA
#: Valores iniciales que difieren de los del motor: NVDA ya procesa los
#: símbolos, así que la puntuación del motor empieza desactivada, y el sonido
#: empieza a 11 025 Hz, como en Reloq-C.
_VALORES_PROPIOS = {
	_motor.P_PUNTUACION: 0,
	_motor.P_FRECUENCIA_MUESTREO: 11025,
}

#: Versión de la escala de los ajustes. Al cambiar el significado de los
#: valores guardados se sube, y los ajustes antiguos se descartan al cargar.
VERSION_AJUSTES = 3
#: Desde esta versión las escalas son las mismas; solo cambiaron algunos ajustes de nombre.
_VERSION_CON_ESTA_ESCALA = 2

#: Cuánto sonido se junta antes de entregarlo al reproductor de NVDA, en ms.
#:
#: El motor entrega bloques de unos 10 ms. Pasarlos uno a uno al reproductor
#: hace que empiece a sonar con solo 10 ms en el búfer y obliga a este hilo a
#: recuperar el candado global de Python varias veces por bloque (al entrar en
#: la función de retorno y tras cada llamada nativa de ``WavePlayer.feed``).
#: Con el hilo principal de NVDA ocupado —lo normal justo al empezar a hablar—
#: cada recuperación puede tardar hasta 5 ms (hasta 16 con el reloj por defecto
#: de Windows, que redondea esa espera), el búfer se vacía a mitad de una
#: onda y se oye un chasquido. Los demás controladores entregan trozos grandes:
#: eSpeak e IBMTTS, de 300 ms; Reloq-C, de 40 ms al empezar y 80 después.
#: El motor sintetiza cientos de veces más deprisa que el tiempo real, así que
#: reunir 50 ms le lleva menos de un milisegundo: la respuesta no se resiente.
LOTE_MS = 50
#: Si hay una marca en los primeros milisegundos de una frase, el primer trozo
#: no se corta antes de esta duración (empezaría a sonar sin margen). Esa marca
#: se avisa entonces, como mucho, este tiempo tarde; nunca antes de tiempo.
PRIMER_TROZO_MS = 30


def poner_al_dia(antiguos: dict) -> dict:
	"""Traduce los ajustes que hasta la versión 1.1.0 se llamaban o se elegían de otra manera.

	Recibe lo guardado (de ``nvda.ini`` llega como texto) y devuelve solo los
	ajustes de ahora que salen de los antiguos que ya no existen.
	"""

	def valor(ident: str, defecto: int) -> int:
		dato = antiguos.get(ident, defecto)
		texto = str(dato).strip().lower()
		if texto in ("true", "false"):
			return int(texto == "true")
		try:
			return int(texto)
		except ValueError:
			return defecto

	nuevos: dict = {}
	if not valor("abbreviations", 1):
		nuevos["readingMode"] = LECTURA_LITERAL
	if valor("_digitsFrom", 0) >= 2 and str(antiguos.get("numberMode", "0")) == "0":
		nuevos["numberMode"] = NUMEROS_LARGOS_POR_CIFRAS
		nuevos["_longNumberDigits"] = min(20, valor("_digitsFrom", 0))
	if valor("_classicTreble", 0):
		nuevos["_soundStyle"] = 1
	elif valor("_smoothTransitions", 0):
		nuevos["_soundStyle"] = 2
	elif valor("_extendedTreble", 0) >= 50:
		nuevos["_soundStyle"] = 3
	if not valor("_engineEmojis", 1):
		nuevos["_emojiMode"] = 0
	elif not valor("_skinTones", 1):
		nuevos["_emojiMode"] = 1
	escala = valor("_pauses", 50) / 50.0
	frase, coma = valor("_sentencePause", 50) * escala, valor("_commaPause", 50) * escala
	if (frase, coma) != (50, 50):
		nuevos["_sentencePauseMs"] = min(PAUSA_FRASE_MAXIMA_MS, round(PAUSA_FRASE_MS * frase / 50))
		nuevos["_commaPauseMs"] = min(PAUSA_COMA_MAXIMA_MS, round(PAUSA_COMA_MS * coma / 50))
		if str(antiguos.get("pauseMode", PAUSAS_NO_ACORTAR)) == PAUSAS_NO_ACORTAR:
			nuevos["pauseMode"] = PAUSAS_PERSONALIZADAS
	return nuevos


#: Ajustes que ya no existen: en un perfil guardado se traducen o se dejan pasar sin avisar.
_RETIRADOS = frozenset(
	"abbreviations _digitsFrom _classicTreble _smoothTransitions _extendedTreble _engineEmojis _skinTones _pauses"
	" _sentencePause _commaPause _tremor _acronyms _punctuation _sayCapital _capitalPitchRise".split()
)


def nombre_de_opciones(ident: str) -> str:
	"""Nombre de la propiedad con las opciones de un ajuste de lista.

	NVDA la busca como «available» + id.capitalize() + «s»; capitalize pone en
	minúsculas todo menos la primera letra, de ahí «availableSamplerates» para
	«sampleRate». Los ajustes avanzados (con «_» delante) siguen la misma regla
	sin el guion bajo.
	"""
	return f"available{ident.lstrip('_').capitalize()}s"


def idioma_para_nvda(codigo: str) -> str | None:
	"""Convierte un código del motor («es-ES», «es-ES-andaluz», «es-419») al formato de NVDA.

	NVDA trabaja con «idioma» o «idioma_PAÍS» (dos letras). Los subcódigos de
	dialecto que el motor añade detrás, o las regiones numéricas, no los conoce:
	se quitan para que NVDA encuentre sus símbolos y sus nombres de idioma.
	"""
	partes = [parte for parte in re.split(r"[-_]", codigo.strip()) if parte]
	if not partes:
		return None
	base = partes[0].lower()
	if len(partes) >= 2 and len(partes[1]) == 2 and partes[1].isalpha():
		return f"{base}_{partes[1].upper()}"
	return base


def limpiar_texto(texto: str) -> str:
	"""Quita del texto del usuario ESC y los demás caracteres de control."""
	return texto.translate(_TABLA_LIMPIEZA)


def _orden(clave: str, valor: object) -> str:
	"""Orden para el motor dentro del texto: ESC{clave=valor}."""
	return f"{_motor.ESC}{{{clave}={valor}}}"


def _recortar(valor: float, limites: tuple[int, int]) -> int:
	if valor != valor:  # NaN: no debería ocurrir, pero nunca debe llegar al motor
		return 100
	return int(round(max(limites[0], min(limites[1], valor))))


def velocidad_del_motor(porcentaje: float, potenciador: bool = False) -> float:
	"""Velocidad del motor (escala de ECI) para un valor del deslizador de NVDA.

	Como IBMTTS: 0 a 100 recorre de 40 a 156 y el potenciador multiplica por 1,6.
	El resultado no se redondea (lo usan también las órdenes relativas).
	"""
	velocidad = VELOCIDAD_MINIMA + porcentaje * (VELOCIDAD_MAXIMA - VELOCIDAD_MINIMA) / 100.0
	if potenciador:
		velocidad *= MULTIPLICADOR_POTENCIADOR
	return max(0.0, min(float(VELOCIDAD_TOPE), velocidad))


def ritmo(velocidad_motor: float) -> float:
	"""Multiplicador de ritmo del motor para una velocidad suya (1 = normal)."""
	t = math.exp((velocidad_motor - 50.0) * _EXPONENTE_TEMPO)
	# Como «tempo» en nucleo/src/voces.rs: por encima de 110 acelera algo menos.
	if velocidad_motor > 110.0:
		t /= 1.0 + 0.0013 * (velocidad_motor - 110.0)
	return t


def _hz_de_tono(tono: float) -> float:
	"""Tono de base, en Hz, de un valor absoluto de tono (``tono_hz`` en ``nucleo/src/voces.rs``)."""
	x = max(0.0, min(100.0, tono)) / 100.0
	p = 0.0
	for c in (1.21735, -3.30517, 2.01719, 0.85324, 1.03848, 0.53545):
		p = (p + c) * x
	return 40.0 * math.exp(p)


def porcentaje_tono(pedido: float, configurado: float) -> int:
	"""Tono relativo para ESC{t=N}: cociente entre el tono pedido y el configurado.

	El deslizador de tono es el valor absoluto del motor (rasgo de la voz más
	ajuste), así que el cociente es exacto para cualquier voz.
	"""
	return _recortar(100.0 * _hz_de_tono(pedido) / _hz_de_tono(configurado), _LIMITES_TONO)


def porcentaje_velocidad(pedido: float, configurado: float, potenciador: bool = False) -> int:
	"""Velocidad relativa para ESC{v=N}, con ambos valores en la escala 0 a 100 de NVDA."""
	razon = ritmo(velocidad_del_motor(pedido, potenciador)) / ritmo(velocidad_del_motor(configurado, potenciador))
	return _recortar(100.0 * razon, _LIMITES_VELOCIDAD)


def _ganancia(volumen: float) -> float:
	"""Ganancia lineal del motor para un volumen: la misma cuenta que `voces::ganancia`."""
	if volumen > 92.0:
		return 10.0 ** (0.3 * (min(volumen, 100.0) - 92.0) / 8.0)
	if volumen > 80.0:
		return 0.4926 + 0.5074 * (volumen - 80.0) / 12.0
	return 0.4926 * 10.0 ** (0.01525 * (volumen - 80.0)) * min(volumen / 5.0, 1.0)


def porcentaje_volumen(pedido: float, configurado: float) -> int:
	"""Volumen relativo para ESC{g=N}, en tanto por ciento de la ganancia configurada."""
	if configurado <= 0:
		return 100
	return _recortar(100.0 * _ganancia(max(0.0, pedido)) / _ganancia(configurado), _LIMITES_VOLUMEN)


def _valores_de_orden(orden, actual: int) -> tuple[float, float]:
	"""Devuelve (valor pedido, valor configurado) de una orden de prosodia.

	Ambos están en la escala 0 a 100 del ajuste; el pedido puede salirse de ella
	(por ejemplo, tono 90 más 30 para las mayúsculas).
	"""
	if orden.isDefault:
		return actual, actual
	try:
		# NVDA calcula newValue a partir del valor guardado en su configuración
		# (defaultValue) y del desplazamiento o el multiplicador de la orden.
		return float(orden.newValue), float(orden.defaultValue)
	except Exception:
		# Ocurre si NVDA aún no nos tiene como sintetizador activo: se calcula
		# con el desplazamiento o el multiplicador sobre el valor actual.
		log.debugWarning("Tiresias: no se pudo leer newValue de la orden de prosodia", exc_info=True)
		desplazamiento = getattr(orden, "_offset", 0)
		multiplicador = getattr(orden, "_multiplier", 1)
		if desplazamiento:
			return actual + desplazamiento, actual
		return actual * multiplicador, actual


class _Frase:
	"""Una llamada a ``speak`` ya traducida, con su sonido pendiente y el estado de sus avisos."""

	__slots__ = (
		"generacion",
		"texto",
		"indices",
		"avisados",
		"con_audio",
		"entregado",
		"pendiente",
		"cortes",
		"terminada",
		"pausa_final_ms",
	)

	def __init__(self, generacion: int, texto: str, indices: list[int], pausa_final_ms: float = 0.0):
		self.generacion = generacion
		self.texto = texto
		#: Índices de la secuencia, en orden. Los que el reproductor no llegue a
		#: avisar se avisan al terminar, para que NVDA nunca se quede esperando.
		self.indices = indices
		self.avisados: set[int] = set()
		#: Si el motor ya ha producido sonido de esta frase (entregado o pendiente).
		self.con_audio = False
		#: Si ya se ha pasado algo de esta frase al reproductor.
		self.entregado = False
		#: Sonido del motor que aún no se ha pasado al reproductor (16 bits, mono).
		self.pendiente = bytearray()
		#: Marcas dentro de ``pendiente``: (posición en bytes, índice). El aviso de
		#: cada una sale cuando el reproductor ha hecho sonar todo lo anterior.
		self.cortes: list[tuple[int, int]] = []
		#: Si ya se avisó de su fin: un ``onDone`` tardío no avisa nada más.
		self.terminada = False
		#: Silencio que se añade tras el texto (véase ``_pausa_final_ms``).
		self.pausa_final_ms = pausa_final_ms


_COINIT_MULTITHREADED = 0x0


def _iniciar_com() -> bool:
	"""Inicia COM en el hilo de síntesis.

	El reproductor de NVDA (WASAPI) puede tener que abrir o reabrir el
	dispositivo de sonido desde el hilo que le entrega el sonido, y para eso
	necesita COM.
	"""
	try:
		ole32 = ctypes.WinDLL("ole32")
		ole32.CoInitializeEx.argtypes = (ctypes.c_void_p, ctypes.c_uint32)
		ole32.CoInitializeEx.restype = ctypes.c_long
		return ole32.CoInitializeEx(None, _COINIT_MULTITHREADED) >= 0
	except Exception:
		log.debugWarning("Tiresias: no se pudo iniciar COM en el hilo de síntesis", exc_info=True)
		return False


def _terminar_com() -> None:
	try:
		ole32 = ctypes.WinDLL("ole32")
		ole32.CoUninitialize.argtypes = ()
		ole32.CoUninitialize.restype = None
		ole32.CoUninitialize()
	except Exception:
		log.debugWarning("Tiresias: no se pudo cerrar COM en el hilo de síntesis", exc_info=True)


def _lector_numerico(parametro: int):
	def leer(self) -> int:
		return self._motor.leer(parametro)

	return leer


def _escritor_numerico(parametro: int):
	def escribir(self, valor: int) -> None:
		self._motor.fijar(parametro, int(valor))

	return escribir


def _lector_booleano(parametro: int):
	def leer(self) -> bool:
		return self._motor.leer(parametro) > 0

	return leer


def _escritor_booleano(parametro: int):
	def escribir(self, valor: bool) -> None:
		self._motor.fijar(parametro, 1 if valor else 0)

	return escribir


def _lector_absoluto(ident: str):
	def leer(self) -> int:
		return self._absolutos[ident]

	return leer


def _escritor_absoluto(ident: str):
	def escribir(self, valor: int) -> None:
		self._absolutos[ident] = max(0, min(100, int(valor)))
		self._aplicar_timbre()

	return escribir


def _lector_de_pausa(ident: str):
	def leer(self) -> int:
		return self._pausas_propias[ident]

	return leer


def _escritor_de_pausa(ident: str):
	def escribir(self, valor: int) -> None:
		self._pausas_propias[ident] = max(0, min(_PAUSAS_PROPIAS[ident][1], int(valor)))
		self._aplicar_pausas()

	return escribir


class SynthDriver(_SynthDriverBase):
	"""Controlador de NVDA para el sintetizador Tiresias."""

	name = "tiresias"
	# El nombre del producto no se traduce.
	description = "Tiresias TTS"

	# PhonemeCommand no se admite (el motor no acepta fonemas): al no declararlo,
	# NVDA envía en su lugar el texto alternativo de la orden.
	supportedCommands = frozenset(
		{
			IndexCommand,
			CharacterModeCommand,
			LangChangeCommand,
			BreakCommand,
			PitchCommand,
			RateCommand,
			VolumeCommand,
		},
	)
	supportedNotifications = frozenset({synthIndexReached, synthDoneSpeaking})

	# A la vista (diálogo de Voz y anillo) quedan los ajustes clásicos de los
	# controladores de Eloquence y los imprescindibles. Los propios no llevan tecla de acceso (&): el
	# panel de voz de NVDA ya usa muchas letras, distintas en cada idioma.
	# Los que empiezan por «_» son los avanzados: NVDA los guarda, pero solo se
	# ven en el panel «Tiresias TTS».
	supportedSettings = (
		_SynthDriverBase.VoiceSetting(),
		_SynthDriverBase.VariantSetting(),
		_SynthDriverBase.RateSetting(),
		_SynthDriverBase.RateBoostSetting(),
		_SynthDriverBase.PitchSetting(),
		_SynthDriverBase.InflectionSetting(),
		_SynthDriverBase.VolumeSetting(),
		NumericDriverSetting(
			"headSize",
			# Translators: Label of a slider in the voice settings of the Tiresias synthesizer.
			# A bigger head makes the voice sound deeper and larger; a smaller one, thinner.
			_("Head size"),
			availableInSettingsRing=True,
			defaultVal=50,
		),
		NumericDriverSetting(
			"roughness",
			# Translators: Label of a slider in the voice settings of the Tiresias synthesizer.
			# Roughness makes the voice sound hoarse or creaky.
			_("Roughness"),
			availableInSettingsRing=True,
			defaultVal=0,
		),
		NumericDriverSetting(
			"breathiness",
			# Translators: Label of a slider in the voice settings of the Tiresias synthesizer.
			# Breathiness adds air to the voice; at the maximum the voice whispers.
			_("Breathiness"),
			availableInSettingsRing=True,
			defaultVal=0,
		),
		DriverSetting(
			"pauseMode",
			# Translators: Label of a list in the voice settings of the Tiresias synthesizer.
			# It chooses whether the pauses of punctuation are shortened.
			_("Pauses"),
			availableInSettingsRing=True,
			defaultVal=PAUSAS_POR_DEFECTO,
		),
		DriverSetting(
			"readingMode",
			# Translators: Label of a list in the voice settings of the Tiresias synthesizer.
			# It chooses how much of what is written in short form is expanded.
			_("Text reading"),
			availableInSettingsRing=True,
			defaultVal=LECTURA_CLASICA,
		),
		DriverSetting(
			"numberMode",
			# Translators: Label of a list in the voice settings of the Tiresias synthesizer.
			# It chooses how numbers are read: as quantities, digit by digit or in pairs.
			_("Number reading"),
			availableInSettingsRing=True,
			defaultVal="0",
		),
		DriverSetting(
			"sampleRate",
			# Translators: Label of a list in the voice settings of the Tiresias synthesizer.
			# The sample rate of the audio, in hertz.
			_("Sample rate"),
			availableInSettingsRing=True,
			defaultVal="11025",
		),
		# Los que siguen se eligen en el panel «Tiresias TTS». Los que allí son una
		# lista se declaran como números a propósito: al cancelar el diálogo de
		# opciones, NVDA busca un control de lista por cada ajuste que no sea
		# numérico ni casilla, también de los ocultos («_»), y falla si no lo encuentra.
		NumericDriverSetting(
			"_soundStyle",
			# Translators: Label of a list in the Sound tab of the Tiresias settings panel.
			_("Sound character"),
			minVal=min(_CARACTER),
			maxVal=max(_CARACTER),
			defaultVal=0,
		),
		NumericDriverSetting(
			"_brightness",
			# Translators: Label of a number field in the Sound tab of the Tiresias settings panel.
			# It boosts or softens the high frequencies of the voice.
			_("Treble (50: neutral)"),
			defaultVal=50,
		),
		NumericDriverSetting(
			"_bass",
			# Translators: Label of a number field in the Sound tab of the Tiresias settings panel.
			# It strengthens or weakens the low frequencies of the voice.
			_("Bass (50: neutral)"),
			defaultVal=50,
		),
		NumericDriverSetting(
			"_clarity",
			# Translators: Label of a number field in the Sound tab of the Tiresias settings panel.
			# It reinforces the consonants so that speech stays clear at high rates.
			_("Consonant clarity (50: neutral)"),
			defaultVal=50,
		),
		NumericDriverSetting(
			"_tension",
			# Translators: Label of a number field in the Sound tab of the Tiresias settings panel.
			# Tension goes from a relaxed voice to a pressed, tense one.
			_("Voice tension (50: neutral)"),
			defaultVal=50,
		),
		NumericDriverSetting(
			"_questionMode",
			# Translators: Label of a list in the Intonation tab of the Tiresias settings panel.
			# It chooses whether the voice goes up or down at the end of questions.
			_("Question intonation"),
			minVal=PREGUNTAS_COMO_AL_HABLAR,
			maxVal=PREGUNTAS_COMO_LA_VOZ_CLASICA,
			defaultVal=PREGUNTAS_POR_DEFECTO,
		),
		NumericDriverSetting(
			"_emphasis",
			# Translators: Label of a number field in the Intonation tab of the Tiresias settings panel.
			# It controls how much the stressed syllables stand out.
			_("Emphasis (50: neutral)"),
			defaultVal=50,
		),
		NumericDriverSetting(
			"_sentencePauseMs",
			# Translators: Label of a number field in the Intonation tab of the Tiresias settings panel.
			# Length, in milliseconds, of the pause at the end of a sentence.
			_("Pause at the end of a sentence, in milliseconds"),
			minVal=0,
			maxVal=PAUSA_FRASE_MAXIMA_MS,
			defaultVal=PAUSA_FRASE_MS,
		),
		NumericDriverSetting(
			"_commaPauseMs",
			# Translators: Label of a number field in the Intonation tab of the Tiresias settings panel.
			# Length, in milliseconds, of the pause after a comma.
			_("Pause after a comma, in milliseconds"),
			minVal=0,
			maxVal=PAUSA_COMA_MAXIMA_MS,
			defaultVal=PAUSA_COMA_MS,
		),
		NumericDriverSetting(
			"_longNumberDigits",
			# Translators: Label of a number field in the Reading tab of the Tiresias settings panel.
			# Numbers with this many digits or more are long and can be read digit by digit.
			_("A number is long from this many digits"),
			minVal=2,
			maxVal=20,
			defaultVal=CIFRAS_DE_UN_NUMERO_LARGO,
		),
		NumericDriverSetting(
			"_emojiMode",
			# Translators: Label of a list in the Reading tab of the Tiresias settings panel.
			_("Emojis"),
			minVal=min(_EMOJIS),
			maxVal=max(_EMOJIS),
			defaultVal=EMOJIS_POR_DEFECTO,
		),
		BooleanDriverSetting(
			"_repetitions",
			# Translators: Label of a checkbox in the Reading tab of the Tiresias settings panel.
			# When checked, a row of the same emoji is read once and followed by how many there are.
			_("Count repeated emojis"),
			defaultVal=True,
		),
		BooleanDriverSetting(
			"_foreignWords",
			# Translators: Label of a checkbox in the Reading tab of the Tiresias settings panel.
			# When checked, English words and brands such as "YouTube" or "software" are read as
			# people say them in the language of the voice.
			_("Read English words and brands as people say them"),
			defaultVal=True,
		),
		NumericDriverSetting(
			"_spellingRate",
			# Translators: Label of a number field in the Reading tab of the Tiresias settings panel.
			# The rate of single letters and of spelling, compared with the reading rate.
			_("Spelling rate, as a percentage of the reading rate"),
			minVal=25,
			maxVal=200,
			defaultVal=100,
		),
		BooleanDriverSetting(
			"_phoneticSpelling",
			# Translators: Label of a checkbox in the Reading tab of the Tiresias settings panel.
			# When checked, letters are spelled with words such as "alfa, bravo".
			_("Phonetic spelling (alfa, bravo, charlie)"),
			defaultVal=False,
		),
		# Versión de los ajustes guardados. No se muestra.
		NumericDriverSetting(
			"_settingsVersion",
			"Settings version",
			minVal=0,
			maxVal=1000,
			defaultVal=0,
		),
	)

	@classmethod
	def check(cls) -> bool:
		"""El sintetizador está disponible si la DLL existe y se puede cargar."""
		return _motor.disponible()

	def __init__(self):
		# Primero el motor: si la DLL falla, no queda nada registrado en NVDA.
		self._motor = _motor.Motor()
		try:
			super().__init__()
			self._iniciar()
		except Exception:
			# Sin esto, un fallo a medio construir dejaría el motor sin liberar y
			# el controlador apuntado para guardar su configuración.
			try:
				desapuntar = getattr(self, "_unregisterConfigSaveAction", None)
				if desapuntar is not None:
					desapuntar()
			except Exception:
				log.debugWarning("Tiresias: no se pudo deshacer el registro del controlador", exc_info=True)
			self._motor.destruir()
			raise

	def _iniciar(self) -> None:
		log.info(f"Tiresias: motor versión {_motor.version()}")
		self._idiomas = _motor.idiomas()
		self._voces = _motor.voces()
		if not self._idiomas or not self._voces:
			raise RuntimeError("El motor de Tiresias no ofrece voces o idiomas.")
		self._rasgos = _motor.rasgos()
		self._idioma_valido: dict[str, bool] = {}
		#: Estado de los ajustes que no son una copia directa de un parámetro del motor.
		self._velocidad = 50
		self._potenciador = False
		self._version_ajustes = 0
		self._aplicar_anillo(_anillo.leer())
		#: Tras ``terminate`` el motor ya no existe: nada de lo que se lea de él vale.
		self._terminado = False
		self._absolutos: dict[str, int] = {}
		self._modo_numeros = "0"
		self._cifras_largo = CIFRAS_DE_UN_NUMERO_LARGO
		self._modo_pausas = PAUSAS_POR_DEFECTO
		self._pausas_propias = {ident: natural for ident, (natural, _maximo) in _PAUSAS_PROPIAS.items()}
		#: Tamaños, en bytes, del lote y del primer trozo para la frecuencia del reproductor.
		self._bytes_lote = 2
		self._bytes_primer_trozo = 2
		self._valores_iniciales()
		# Como eSpeak: la primera vez, se habla el idioma de NVDA si el motor lo tiene.
		try:
			self._motor.fijar_idioma(languageHandler.getLanguage() or "")
		except Exception:
			log.debugWarning("Tiresias: no se pudo elegir el idioma inicial", exc_info=True)
		self.recargarDiccionario()

		#: Protege el contador de generación y los avisos a NVDA: tras volver
		#: ``cancel`` no puede salir ningún aviso de una frase anterior.
		self._candado = threading.RLock()
		self._generacion = 0
		#: Protege la referencia al reproductor y sus paradas.
		self._candado_reproductor = threading.Lock()
		self._reproductor = None
		self._reproductor_frecuencia = 0
		self._reproductor_dispositivo = None
		#: Frase que el hilo de síntesis está procesando ahora mismo.
		self._frase: _Frase | None = None
		# La referencia a la función de retorno debe vivir tanto como el motor:
		# si el recolector la liberase, la DLL llamaría a memoria ya liberada.
		self._retorno_c = _motor.TipoRetorno(self._retorno)
		self._cola: queue.Queue[_Frase | None] = queue.Queue()
		#: Se activa cuando el hilo de síntesis ha terminado su arranque.
		self._hilo_listo = threading.Event()
		self._hilo: threading.Thread | None = threading.Thread(
			target=self._bucle_sintesis,
			name=f"{self.__class__.__module__}.sintesis",
			daemon=True,
		)
		self._hilo.start()

	def _valores_iniciales(self) -> None:
		"""Pone todo en sus valores de fábrica salvo la voz y el idioma."""
		for parametro in _motor.parametros():
			self._motor.fijar(parametro.id, _VALORES_PROPIOS.get(parametro.id, parametro.defecto))
		# El potenciador se hace multiplicando la velocidad, como IBMTTS: el
		# acelerador del motor no se usa.
		self._motor.fijar(_motor.P_ACELERAR, 0)
		self._velocidad = 50
		self._potenciador = False
		self._aplicar_velocidad()
		self._modo_pausas = PAUSAS_POR_DEFECTO
		self._pausas_propias = {ident: natural for ident, (natural, _maximo) in _PAUSAS_PROPIAS.items()}
		self._aplicar_pausas()
		self._modo_numeros = "0"
		self._cifras_largo = CIFRAS_DE_UN_NUMERO_LARGO
		self._aplicar_numeros()
		self._timbre_al_de_la_voz()

	# ── Voz (personaje) y variante (idioma) ────────────────────────────────

	@staticmethod
	def _en_espanol() -> bool:
		try:
			return (languageHandler.getLanguage() or "").lower().startswith("es")
		except Exception:
			log.debugWarning("Tiresias: no se pudo leer el idioma de NVDA", exc_info=True)
			return False

	def _getAvailableVoices(self) -> OrderedDict[str, VoiceInfo]:
		# El nombre visible es solo el nombre propio, igual en todos los idiomas:
		# NVDA lo usa para el fichero del diccionario de voz, que no debe cambiar
		# al cambiar el idioma de NVDA. La descripción está en el manual.
		return OrderedDict((voz.id, VoiceInfo(voz.id, voz.nombre or voz.id, language=None)) for voz in self._voces)

	def _get_voice(self) -> str:
		return self._motor.voz_actual()

	def _set_voice(self, valor: str) -> None:
		if valor not in self.availableVoices:
			# NVDA captura el error, avisa en el registro y conserva la voz actual.
			raise LookupError(f"Voz de Tiresias desconocida: {valor!r}")
		if valor == self._motor.voz_actual():
			# La misma voz (por ejemplo, al cargar la configuración): los
			# deslizadores no se tocan.
			return
		self._motor.fijar_voz(valor)
		# Como IBMTTS al cambiar de variante: tono, inflexión, cabeza, rugosidad
		# y soplo pasan a ser los propios de la voz nueva.
		self._timbre_al_de_la_voz()

	def _getAvailableVariants(self) -> OrderedDict[str, StringParameterInfo]:
		espanol = self._en_espanol()
		return OrderedDict(
			(
				idioma.codigo,
				StringParameterInfo(
					idioma.codigo,
					(idioma.nombre_es if espanol else idioma.nombre_en) or idioma.codigo,
				),
			)
			for idioma in self._idiomas
		)

	def _get_variant(self) -> str:
		return self._motor.idioma_actual()

	def _set_variant(self, valor: str) -> None:
		if valor not in self.availableVariants:
			# Por ejemplo, una configuración guardada con un idioma que este motor
			# ya no trae: se conserva el idioma actual.
			log.debugWarning(f"Tiresias: idioma desconocido: {valor!r}; se conserva {self.variant!r}")
			return
		self._motor.fijar_idioma(valor)

	def _get_language(self) -> str | None:
		"""Idioma actual con el formato de NVDA («es_ES»)."""
		return idioma_para_nvda(self._motor.idioma_actual())

	def _get_availableLanguages(self) -> set[str | None]:
		return {idioma_para_nvda(idioma.codigo) for idioma in self._idiomas} - {None}

	# ── Velocidad: la misma escala que IBMTTS ──────────────────────────────

	def _aplicar_velocidad(self) -> None:
		self._motor.fijar(_motor.P_VELOCIDAD, int(round(velocidad_del_motor(self._velocidad, self._potenciador))))

	def _get_rate(self) -> int:
		return self._velocidad

	def _set_rate(self, valor: int) -> None:
		self._velocidad = max(0, min(100, int(valor)))
		self._aplicar_velocidad()

	def _get_rateBoost(self) -> bool:
		return self._potenciador

	def _set_rateBoost(self, valor: bool) -> None:
		self._potenciador = bool(valor)
		self._aplicar_velocidad()

	def _get_volume(self) -> int:
		return self._motor.leer(_motor.P_VOLUMEN)

	def _set_volume(self, valor: int) -> None:
		self._motor.fijar(_motor.P_VOLUMEN, int(valor))

	# ── Timbre: valores absolutos, como IBMTTS ─────────────────────────────

	# Tono, inflexión, tamaño de cabeza, rugosidad y soplo se muestran con su
	# valor absoluto (65 de tono es una voz masculina normal, igual que en
	# IBMTTS). El motor los quiere como diferencia respecto al rasgo propio de
	# la voz: efectivo = rasgo + (ajuste − 50), o rasgo + ajuste en rugosidad y soplo.

	def _rasgo(self, ident: str) -> int:
		_parametro, rasgo, _sobre_50, si_falta = _ABSOLUTOS[ident]
		rasgos = self._rasgos.get(self._motor.voz_actual())
		if not rasgos or rasgo >= len(rasgos) or rasgos[rasgo] < 0:
			return si_falta
		return rasgos[rasgo]

	def _timbre_al_de_la_voz(self) -> None:
		"""Pone los cinco deslizadores de timbre en los rasgos propios de la voz actual."""
		self._absolutos = {ident: self._rasgo(ident) for ident in _ABSOLUTOS}
		self._aplicar_timbre()

	def _aplicar_timbre(self) -> None:
		for ident, (parametro, _rasgo, sobre_50, _si_falta) in _ABSOLUTOS.items():
			diferencia = self._absolutos[ident] - self._rasgo(ident)
			valor = 50 + diferencia if sobre_50 else diferencia
			self._motor.fijar(parametro, max(0, min(100, valor)))

	for _id in _ABSOLUTOS:
		locals()[f"_get_{_id}"] = _lector_absoluto(_id)
		locals()[f"_set_{_id}"] = _escritor_absoluto(_id)

	# ── Pausas ─────────────────────────────────────────────────────────────

	def _get_availablePausemodes(self) -> OrderedDict[str, StringParameterInfo]:
		return OrderedDict(
			(ident, StringParameterInfo(ident, nombre))
			for ident, nombre in (
				# Translators: An option of the "Pauses" list in the voice settings of the Tiresias
				# synthesizer: every pause keeps its natural length.
				(PAUSAS_NO_ACORTAR, _("Do not shorten")),
				# Translators: An option of the "Pauses" list in the voice settings of the Tiresias
				# synthesizer: only the pause at the end of each text is removed.
				(PAUSAS_ACORTAR_FINAL, _("Shorten at end of text only")),
				# Translators: An option of the "Pauses" list in the voice settings of the Tiresias
				# synthesizer: the pauses of punctuation are very short and there is none at the end.
				(PAUSAS_ACORTAR_TODAS, _("Shorten all pauses")),
				# Translators: An option of the "Pauses" list in the voice settings of the Tiresias
				# synthesizer: the pauses last what is chosen in the Tiresias TTS category.
				(PAUSAS_PERSONALIZADAS, _("Custom (in the Tiresias TTS category)")),
			)
		)

	def _get_pauseMode(self) -> str:
		return self._modo_pausas

	def _set_pauseMode(self, valor: str) -> None:
		valor = str(valor)
		if valor not in self.availablePausemodes:
			log.debugWarning(f"Tiresias: modo de pausas {valor!r} no válido; se ignora")
			return
		self._modo_pausas = valor
		self._aplicar_pausas()

	def _pausas_ms(self) -> tuple[int, int]:
		"""Pausas de fin de frase y de coma que valen ahora, a velocidad normal."""
		if self._modo_pausas == PAUSAS_PERSONALIZADAS:
			return self._pausas_propias["_sentencePauseMs"], self._pausas_propias["_commaPauseMs"]
		return PAUSA_FRASE_MS, PAUSA_COMA_MS

	def _aplicar_pausas(self) -> None:
		if self._modo_pausas == PAUSAS_ACORTAR_TODAS:
			frase, coma = PAUSA_CORTA_FRASE, PAUSA_CORTA_COMA
		else:
			frase_ms, coma_ms = self._pausas_ms()
			frase, coma = round(50 * frase_ms / PAUSA_FRASE_MS), round(50 * coma_ms / PAUSA_COMA_MS)
		self._motor.fijar(_motor.P_PAUSA_FRASE, frase)
		self._motor.fijar(_motor.P_PAUSA_COMA, coma)

	def _pausa_final_ms(self, secuencia) -> float:
		"""Silencio tras el texto en «No acortar» y en «Personalizadas»; 0 en los demás.

		El motor nunca añade silencio tras la última cláusula, así que en este
		modo lo pone el controlador, con la duración que tendría esa pausa
		dentro del texto.
		"""
		if self._modo_pausas not in (PAUSAS_NO_ACORTAR, PAUSAS_PERSONALIZADAS):
			return 0.0
		ultimo = ""
		for elemento in secuencia:
			if isinstance(elemento, str) and elemento.strip():
				ultimo = elemento.strip()[-1]
		frase_ms, coma_ms = self._pausas_ms()
		if ultimo in ".!?…":
			base = frase_ms
		elif ultimo in ",;:":
			base = coma_ms
		else:
			return 0.0
		velocidad = velocidad_del_motor(self._velocidad, self._potenciador)
		return min(float(_PAUSA_MAXIMA_MS), base / max(0.2, ritmo(velocidad)))

	for _id in _PAUSAS_PROPIAS:
		locals()[f"_get_{_id}"] = _lector_de_pausa(_id)
		locals()[f"_set_{_id}"] = _escritor_de_pausa(_id)

	# ── Ajustes que son copia directa de un parámetro del motor ────────────

	# Cada ajuste necesita un par _get_x / _set_x (NVDA crea con ellos la
	# propiedad «x»). Son todos iguales salvo el parámetro del motor, así que
	# se generan aquí en lugar de escribir métodos idénticos.
	for _id, _parametro in _AVANZADOS_NUMERICOS.items():
		locals()[f"_get_{_id}"] = _lector_numerico(_parametro)
		locals()[f"_set_{_id}"] = _escritor_numerico(_parametro)
	for _id, _parametro in _AVANZADOS_BOOLEANOS.items():
		locals()[f"_get_{_id}"] = _lector_booleano(_parametro)
		locals()[f"_set_{_id}"] = _escritor_booleano(_parametro)
	del _id, _parametro

	# ── Ajustes de lista ───────────────────────────────────────────────────

	def _get_availableSamplerates(self) -> OrderedDict[str, StringParameterInfo]:
		return OrderedDict(
			(
				str(frecuencia),
				StringParameterInfo(
					str(frecuencia),
					# Translators: A sample rate in the voice settings of the Tiresias synthesizer.
					# {rate} is a number such as 22050; Hz means hertz.
					_("{rate} Hz").format(rate=frecuencia),
				),
			)
			for frecuencia in _motor.FRECUENCIAS
		)

	def _get_sampleRate(self) -> str:
		return str(self._motor.frecuencia())

	def _set_sampleRate(self, valor: str) -> None:
		self._fijar_de_lista(_motor.P_FRECUENCIA_MUESTREO, valor, self.availableSamplerates)

	def _get_availableNumbermodes(self) -> OrderedDict[str, StringParameterInfo]:
		return OrderedDict(
			(ident, StringParameterInfo(ident, nombre))
			for ident, nombre in (
				# Translators: An option of the "Number reading" list in the voice settings of the
				# Tiresias synthesizer: 1234 is read "one thousand two hundred thirty-four".
				("0", _("As quantities")),
				# Translators: An option of the "Number reading" list in the voice settings of the
				# Tiresias synthesizer: 1234 is read "one two three four".
				("1", _("Digit by digit")),
				# Translators: An option of the "Number reading" list in the voice settings of the
				# Tiresias synthesizer: 1234 is read "twelve thirty-four".
				("2", _("In pairs")),
				# Translators: An option of the "Number reading" list in the voice settings of the
				# Tiresias synthesizer: 2026 is a quantity, but the digits of 5551234 are read one by one.
				(NUMEROS_LARGOS_POR_CIFRAS, _("Long numbers digit by digit")),
			)
		)

	def _get_numberMode(self) -> str:
		return self._modo_numeros

	def _set_numberMode(self, valor: str) -> None:
		valor = str(valor)
		if valor not in self.availableNumbermodes:
			log.debugWarning(f"Tiresias: lectura de números {valor!r} no válida; se ignora")
			return
		self._modo_numeros = valor
		self._aplicar_numeros()

	def _get__longNumberDigits(self) -> int:
		return self._cifras_largo

	def _set__longNumberDigits(self, valor: int) -> None:
		self._cifras_largo = max(2, min(20, int(valor)))
		self._aplicar_numeros()

	def _aplicar_numeros(self) -> None:
		largos = self._modo_numeros == NUMEROS_LARGOS_POR_CIFRAS
		self._motor.fijar(_motor.P_NUMEROS, 0 if largos else int(self._modo_numeros))
		self._motor.fijar(_motor.P_CIFRAS_DESDE, self._cifras_largo if largos else 0)

	def _get_availableReadingmodes(self) -> OrderedDict[str, StringParameterInfo]:
		return OrderedDict(
			(ident, StringParameterInfo(ident, nombre))
			for ident, nombre in (
				# Translators: An option of the "Text reading" list in the voice settings of the Tiresias
				# synthesizer: nothing is expanded; "5 km" is read "five k m".
				(LECTURA_LITERAL, _("Exactly as written")),
				# Translators: An option of the "Text reading" list in the voice settings of the Tiresias
				# synthesizer: everyday abbreviations are expanded ("5 km" is "five kilometers"), but
				# technical ones are spelled ("1 GB" is "one g b").
				(LECTURA_CLASICA, _("Like Eloquence")),
				# Translators: An option of the "Text reading" list in the voice settings of the Tiresias
				# synthesizer: technical abbreviations are expanded too; "1 GB" is "one gigabyte".
				(LECTURA_COMPLETA, _("Everything in full")),
			)
		)

	def _get_readingMode(self) -> str:
		return str(self._motor.leer(_motor.P_ABREVIATURAS))

	def _set_readingMode(self, valor: str) -> None:
		self._fijar_de_lista(_motor.P_ABREVIATURAS, valor, self.availableReadingmodes)

	def _get_availableSoundstyles(self) -> OrderedDict[str, StringParameterInfo]:
		return OrderedDict(
			(ident, StringParameterInfo(ident, nombre))
			for ident, nombre in (
				# Translators: An option of the "Sound character" list in the Tiresias settings panel.
				("0", _("Like Eloquence")),
				# Translators: An option of the "Sound character" list in the Tiresias settings panel:
				# brighter and grainier treble, as in the synthesizers of the 1990s.
				("1", _("Grainy, as in the 1990s")),
				# Translators: An option of the "Sound character" list in the Tiresias settings panel:
				# each sound glides into the next one.
				("2", _("Soft")),
				# Translators: An option of the "Sound character" list in the Tiresias settings panel:
				# more high frequencies than the classic synthesizers had.
				("3", _("Crisp, with extra treble")),
			)
		)

	def _get__soundStyle(self) -> int:
		for ident, valores in _CARACTER.items():
			if valores and all(self._motor.leer(parametro) == valor for parametro, valor in valores.items()):
				return ident
		return 0

	def _set__soundStyle(self, valor: int | str) -> None:
		valores = _CARACTER.get(int(valor))
		if valores is None:
			log.debugWarning(f"Tiresias: carácter del sonido {valor!r} no válido; se ignora")
			return
		for parametro in _PARAMETROS_DE_CARACTER:
			self._motor.fijar(parametro, valores.get(parametro, 0))

	def _get_availableEmojimodes(self) -> OrderedDict[str, StringParameterInfo]:
		return OrderedDict(
			(ident, StringParameterInfo(ident, nombre))
			for ident, nombre in (
				# Translators: An option of the "Emojis" list in the Tiresias settings panel.
				("0", _("Do not read")),
				# Translators: An option of the "Emojis" list in the Tiresias settings panel.
				("1", _("Read without the skin tone")),
				# Translators: An option of the "Emojis" list in the Tiresias settings panel.
				("2", _("Read in full")),
			)
		)

	def _get__emojiMode(self) -> int:
		if self._motor.leer(_motor.P_EMOJIS) <= 0:
			return 0
		return 2 if self._motor.leer(_motor.P_TONOS_PIEL) > 0 else 1

	def _set__emojiMode(self, valor: int | str) -> None:
		if int(valor) not in _EMOJIS:
			log.debugWarning(f"Tiresias: lectura de emojis {valor!r} no válida; se ignora")
			return
		leerlos, tono = _EMOJIS[int(valor)]
		self._motor.fijar(_motor.P_EMOJIS, leerlos)
		self._motor.fijar(_motor.P_TONOS_PIEL, tono)

	def _get_availableQuestionmodes(self) -> OrderedDict[str, StringParameterInfo]:
		return OrderedDict(
			(str(ident), StringParameterInfo(str(ident), nombre))
			for ident, nombre in (
				# Translators: An option of the "Question intonation" list in the advanced settings of the
				# Tiresias synthesizer: questions answered with yes or no go up and the others go down.
				(PREGUNTAS_COMO_AL_HABLAR, _("As in everyday speech")),
				# Translators: An option of the "Question intonation" list in the advanced settings of the
				# Tiresias synthesizer: the voice goes up at the end of every question, in every language.
				(PREGUNTAS_SUBEN_TODAS, _("Every question goes up")),
				# Translators: An option of the "Question intonation" list in the advanced settings of the
				# Tiresias synthesizer: as classic synthesizers do, every question goes up in American English and
				# German, and the other languages ask as in everyday speech.
				(PREGUNTAS_COMO_LA_VOZ_CLASICA, _("As the classic voice")),
			)
		)

	def _get__questionMode(self) -> int:
		return int(self._motor.leer(_motor.P_PREGUNTAS))

	def _set__questionMode(self, valor: int | str) -> None:
		self._fijar_de_lista(_motor.P_PREGUNTAS, str(valor), self.availableQuestionmodes)

	def _get__settingsVersion(self) -> int:
		return self._version_ajustes

	def _set__settingsVersion(self, valor: int) -> None:
		self._version_ajustes = int(valor)

	def saveSettings(self):  # noqa: N802 - firma de NVDA
		if getattr(self, "_terminado", False):
			# Sin motor, cada ajuste se leería como −1 o 0 y machacaría lo guardado.
			log.debugWarning("Tiresias: controlador ya terminado; no se guardan sus ajustes")
			return
		# Lo que se guarda desde esta versión está siempre en la escala actual.
		self._version_ajustes = VERSION_AJUSTES
		super().saveSettings()

	def loadSettings(self, onlyChanged: bool = False):  # noqa: N802 - firma de NVDA
		"""Carga los ajustes guardados; si son de otra escala, empieza de cero.

		Las versiones anteriores guardaban velocidad, tono e inflexión con otra
		escala: cargadas tal cual, la voz sale irreconocible. En ese caso se
		parte de los valores de fábrica, conservando la voz y el idioma.
		"""
		self._version_ajustes = 0
		super().loadSettings(onlyChanged)
		if self._version_ajustes >= VERSION_AJUSTES:
			return
		if self._version_ajustes >= _VERSION_CON_ESTA_ESCALA:
			self._poner_al_dia_lo_guardado()
			return
		try:
			voz, idioma = self._motor.voz_actual(), self._motor.idioma_actual()
			self._valores_iniciales()
			self._motor.fijar_voz(voz)
			self._motor.fijar_idioma(idioma)
			self._timbre_al_de_la_voz()
			log.info("Tiresias: los ajustes guardados son de otra versión; se empieza con los de fábrica")
		except Exception:
			log.error("Tiresias: no se pudieron renovar los ajustes guardados", exc_info=True)
		try:
			self.saveSettings()
		except Exception:
			log.debugWarning("Tiresias: no se pudieron guardar los ajustes renovados", exc_info=True)

	def _poner_al_dia_lo_guardado(self) -> None:
		"""Conserva lo elegido en la versión 1.1.0 en los ajustes que han cambiado de nombre."""
		try:
			seccion = config.conf["speech"][self.name]
			antiguos = {ident: seccion.get(ident) for ident in _RETIRADOS}
			antiguos = {ident: valor for ident, valor in antiguos.items() if valor is not None}
			for ident in ("numberMode", "pauseMode"):
				if seccion.isSet(ident):
					antiguos[ident] = seccion.get(ident)
			for ident, valor in poner_al_dia(antiguos).items():
				setattr(self, ident, valor)
			self.saveSettings()
			log.info("Tiresias: ajustes de la versión 1.1.0 puestos al día")
		except Exception:
			log.error("Tiresias: no se pudieron poner al día los ajustes guardados", exc_info=True)

	def _fijar_de_lista(self, parametro: int, valor: str, opciones) -> None:
		valor = str(valor)
		if valor not in opciones:
			log.debugWarning(f"Tiresias: valor {valor!r} no válido para el parámetro {parametro}; se ignora")
			return
		self._motor.fijar(parametro, int(valor))

	# ── Diccionario, perfiles y valores de fábrica (los usa el panel) ──────

	def cargarDiccionarioTexto(self, contenido: str) -> int:  # noqa: N802 - estilo de NVDA
		"""Sustituye el diccionario del motor. Devuelve las entradas cargadas."""
		return self._motor.diccionario(contenido)

	def recargarDiccionario(self) -> int:  # noqa: N802 - estilo de NVDA
		"""Carga en el motor el diccionario guardado en la configuración de NVDA."""
		try:
			entradas = _diccionarios.leer()
		except Exception:
			log.error("Tiresias: no se pudo leer el diccionario de pronunciación", exc_info=True)
			entradas = []
		return self._motor.diccionario(_diccionarios.a_texto(entradas))

	def textoDeMuestra(self) -> str:  # noqa: N802 - estilo de NVDA
		"""Frase de muestra del motor en el idioma actual."""
		return self._motor.muestra()

	def ajustesAvanzados(self) -> list:  # noqa: N802 - estilo de NVDA
		"""Ajustes que solo se editan en el panel «Tiresias TTS» (los de identificador con «_»)."""
		return [
			ajuste
			for ajuste in self.supportedSettings
			if ajuste.id.startswith("_") and ajuste.id != "_settingsVersion"
		]

	# ── Anillo de opciones de voz ──────────────────────────────────────────

	#: Lo que trae Tiresias en el anillo si no se elige otra cosa.
	_ANILLO_DE_FABRICA = {ajuste.id: ajuste.availableInSettingsRing for ajuste in supportedSettings}

	def _get_initialSettingsRingSetting(self) -> int | None:  # noqa: N802 - estilo de NVDA
		"""Por dónde empieza el anillo: la velocidad o, si no está, el primero.

		NVDA da la posición en la lista de todos los ajustes, que solo coincide
		con la del anillo si no se ha quitado ninguno de los anteriores.
		"""
		idents = [ajuste.id for ajuste in self.supportedSettings if ajuste.availableInSettingsRing]
		return idents.index("rate") if "rate" in idents else 0 if idents else None

	def ajustesDelAnillo(self) -> list:  # noqa: N802 - estilo de NVDA
		"""Ajustes que pueden ir en el anillo.

		Los del panel que son una lista se quedan fuera: NVDA los tiene por números
		y diría «2» en lugar del nombre de la opción.
		"""
		return [
			ajuste
			for ajuste in self.supportedSettings
			if ajuste.id != "_settingsVersion" and not (isinstance(ajuste, NumericDriverSetting) and self.tieneOpciones(ajuste.id))
		]

	def _aplicar_anillo(self, elegidos: dict[str, bool]) -> None:
		posibles = {ajuste.id for ajuste in self.ajustesDelAnillo()}
		for ajuste in self.supportedSettings:
			de_fabrica = self._ANILLO_DE_FABRICA[ajuste.id]
			ajuste.availableInSettingsRing = elegidos.get(ajuste.id, de_fabrica) if ajuste.id in posibles else de_fabrica
		if not any(ajuste.availableInSettingsRing for ajuste in self.supportedSettings):
			# NVDA falla con el anillo vacío.
			next(ajuste for ajuste in self.supportedSettings if ajuste.id == "rate").availableInSettingsRing = True

	def elegirAnillo(self, elegidos: dict[str, bool]) -> None:  # noqa: N802 - estilo de NVDA
		"""Cambia qué ajustes salen en el anillo, lo guarda y se lo dice a NVDA."""
		distintos = {ident: sale for ident, sale in elegidos.items() if sale != self._ANILLO_DE_FABRICA.get(ident, sale)}
		_anillo.guardar(distintos)
		self._aplicar_anillo(distintos)
		anillo = globalVars.settingsRing
		if anillo is not None:
			anillo.updateSupportedSettings(self)

	def tieneOpciones(self, ident: str) -> bool:  # noqa: N802 - estilo de NVDA
		"""Indica si un ajuste se elige de una lista de opciones."""
		return hasattr(self, nombre_de_opciones(ident))

	def opcionesDe(self, ident: str) -> OrderedDict[str, StringParameterInfo]:  # noqa: N802 - estilo de NVDA
		"""Opciones de un ajuste de lista."""
		return getattr(self, nombre_de_opciones(ident))

	def obtenerPerfil(self) -> dict[str, int | bool | str]:  # noqa: N802 - estilo de NVDA
		"""Fotografía de todos los ajustes actuales: identificador → valor."""
		return {
			ajuste.id: getattr(self, ajuste.id)
			for ajuste in self.supportedSettings
			if ajuste.id != "_settingsVersion"
		}

	def aplicarPerfil(self, perfil: dict) -> list[str]:  # noqa: N802 - estilo de NVDA
		"""Aplica un perfil y guarda los ajustes. Devuelve los ajustes que no se pudieron aplicar.

		Los ajustes que el perfil no menciona se quedan como están; los que
		menciona y este controlador no conoce, o traen un valor de otro tipo, se
		devuelven en la lista (un perfil de otra versión no debe romper nada).
		"""
		rechazados: list[str] = []
		conocidos = {ajuste.id: ajuste for ajuste in self.supportedSettings}
		perfil = dict(perfil)
		# Perfiles guardados con la versión 1.1.0: lo que ha cambiado de nombre.
		perfil = {**{ident: valor for ident, valor in perfil.items() if ident not in _RETIRADOS}, **poner_al_dia(perfil)}
		# La voz, lo primero: cambiarla pone el timbre en el de la voz nueva, y
		# los valores de timbre del perfil deben aplicarse después.
		for ident, valor in sorted(perfil.items(), key=lambda par: par[0] != "voice"):
			ajuste = conocidos.get(ident)
			if ajuste is None:
				rechazados.append(ident)
				continue
			try:
				if isinstance(ajuste, BooleanDriverSetting):
					if not isinstance(valor, bool):
						raise TypeError(f"se esperaba un booleano y llegó {valor!r}")
				elif isinstance(ajuste, NumericDriverSetting):
					if isinstance(valor, bool) or not isinstance(valor, int):
						raise TypeError(f"se esperaba un entero y llegó {valor!r}")
				else:
					valor = str(valor)
					if valor not in self.opcionesDe(ident):
						raise LookupError(f"opción desconocida: {valor!r}")
				if ident == "voice":
					self._cambiar_voz(valor)
				else:
					setattr(self, ident, valor)
			except Exception:
				log.debugWarning(f"Tiresias: no se pudo aplicar el ajuste {ident!r} del perfil", exc_info=True)
				rechazados.append(ident)
		self.saveSettings()
		return rechazados

	def restablecerFabrica(self) -> None:  # noqa: N802 - estilo de NVDA
		"""Devuelve todos los ajustes de la voz a sus valores iniciales y los guarda.

		No cambia el idioma: es una elección de la persona, no un rasgo de la voz.
		"""
		self._cambiar_voz(self._voces[0].id)
		self._valores_iniciales()
		self.saveSettings()

	def _cambiar_voz(self, voz: str) -> None:
		"""Cambia de voz como lo hace NVDA: recarga su diccionario de voz y el anillo."""
		if voz not in self.availableVoices:
			raise LookupError(f"Voz de Tiresias desconocida: {voz!r}")
		try:
			changeVoice(self, voz)
		except Exception:
			# changeVoice hace más cosas que fijar la voz (diccionario de voz de
			# NVDA, anillo de ajustes); si alguna falla, al menos la voz cambia.
			log.debugWarning("Tiresias: changeVoice falló; se fija la voz directamente", exc_info=True)
			self.voice = voz

	# ── Traducción de la secuencia de NVDA ─────────────────────────────────

	def _codigo_idioma(self, idioma: str | None) -> str:
		"""Código para ESC{l=...}; vacío significa «el idioma configurado»."""
		if not idioma:
			return ""
		codigo = re.sub(r"[^A-Za-z0-9-]", "", idioma.replace("_", "-"))
		if not codigo:
			return ""
		# El mismo idioma que el configurado sin región distinta: se conserva la
		# variante elegida (que «es» no cambie una voz de América por la de España).
		# La región es solo el segundo subcódigo: «es-ES-andaluz» es de la región «es».
		base, region = (codigo.lower().split("-") + [""])[:2]
		base_voz, region_voz = (self._motor.idioma_actual().lower().split("-") + [""])[:2]
		if base == base_voz and (not region or region == region_voz):
			return ""
		valido = self._idioma_valido.get(codigo)
		if valido is None:
			if len(self._idioma_valido) > 500:
				self._idioma_valido.clear()
			valido = self._idioma_valido[codigo] = _motor.idioma_disponible(codigo)
		return codigo if valido else ""

	def _es_palabra_de_una_letra(self, secuencia) -> bool:
		"""¿Es una letra sola que NVDA lee como palabra, como la «y» al escribir por palabras?

		Al moverse por caracteres, NVDA avisa con CharacterModeCommand. Si se le ha
		quitado esa función, no se puede distinguir y la letra se dice por su nombre.
		"""
		if any(isinstance(elemento, CharacterModeCommand) for elemento in secuencia):
			return False
		texto = "".join(elemento for elemento in secuencia if isinstance(elemento, str)).strip()
		if len(texto) != 1 or not texto.isalpha():
			return False
		try:
			return bool(config.conf["speech"][self.name]["useSpellingFunctionality"])
		except Exception:
			log.debugWarning("Tiresias: no se pudo leer la función de deletreo", exc_info=True)
			return True

	def _traducir(self, secuencia) -> tuple[str, list[int]]:
		"""Convierte una secuencia de NVDA en texto con órdenes y sus índices."""
		partes: list[str] = []
		indices: list[int] = []
		if self._es_palabra_de_una_letra(secuencia):
			partes.append(_orden("c", 0))
		for elemento in secuencia:
			if isinstance(elemento, str):
				partes.append(limpiar_texto(elemento))
			elif isinstance(elemento, IndexCommand):
				partes.append(_orden("i", int(elemento.index)))
				indices.append(int(elemento.index))
			elif isinstance(elemento, CharacterModeCommand):
				partes.append(_orden("c", 1 if elemento.state else 0))
			elif isinstance(elemento, LangChangeCommand):
				partes.append(_orden("l", self._codigo_idioma(elemento.lang)))
			elif isinstance(elemento, BreakCommand):
				partes.append(_orden("p", max(0, min(_PAUSA_MAXIMA_MS, int(elemento.time)))))
			elif isinstance(elemento, PitchCommand):
				partes.append(_orden("t", porcentaje_tono(*_valores_de_orden(elemento, self.pitch))))
			elif isinstance(elemento, RateCommand):
				pedido, configurado = _valores_de_orden(elemento, self.rate)
				partes.append(_orden("v", porcentaje_velocidad(pedido, configurado, self._potenciador)))
			elif isinstance(elemento, VolumeCommand):
				partes.append(_orden("g", porcentaje_volumen(*_valores_de_orden(elemento, self.volume))))
			elif isinstance(elemento, PhonemeCommand):
				# NVDA no debería enviarla (no está en supportedCommands); si llega,
				# se dice su texto alternativo en lugar de callar.
				if elemento.text:
					partes.append(limpiar_texto(str(elemento.text)))
			else:
				log.debugWarning(f"Tiresias: orden de voz no admitida: {elemento!r}")
		return "".join(partes), indices

	# ── Interfaz de NVDA: hablar, callar, pausar, terminar ─────────────────

	def speak(self, speechSequence):  # noqa: N803 - firma de NVDA
		if self._hilo is None:
			return
		try:
			texto, indices = self._traducir(speechSequence)
		except Exception:
			# Aun así se encola una frase vacía: NVDA debe recibir su aviso de fin.
			log.error("Tiresias: no se pudo traducir la secuencia de voz", exc_info=True)
			texto, indices = "", []
		try:
			pausa_final = self._pausa_final_ms(speechSequence)
		except Exception:
			log.debugWarning("Tiresias: no se pudo calcular la pausa final", exc_info=True)
			pausa_final = 0.0
		self._cola.put(_Frase(self._generacion, texto, indices, pausa_final))

	def cancel(self):
		# 1. Lo ya encolado y lo que esté sonando queda obsoleto desde ahora.
		with self._candado:
			self._generacion += 1
		# 2. El motor deja de sintetizar en el siguiente bloque (indicador atómico).
		self._motor.detener()
		# 3. Las frases pendientes no llegan a empezar.
		self._vaciar_cola()
		# 4. El reproductor tira lo que tenía en el búfer.
		self._parar_reproductor()

	def pause(self, switch):
		with self._candado_reproductor:
			reproductor = self._reproductor
			if reproductor is not None:
				try:
					reproductor.pause(switch)
				except Exception:
					log.debugWarning("Tiresias: error al pausar el reproductor", exc_info=True)

	def terminate(self):
		if self._terminado:
			return
		self.cancel()
		hilo, self._hilo = self._hilo, None
		hilo_parado = True
		if hilo is not None:
			self._cola.put(None)
			hilo.join(timeout=5)
			hilo_parado = not hilo.is_alive()
		with self._candado_reproductor:
			reproductor, self._reproductor = self._reproductor, None
		if reproductor is not None:
			try:
				reproductor.close()
			except Exception:
				log.debugWarning("Tiresias: error al cerrar el reproductor", exc_info=True)
		# Guarda los ajustes mientras el motor aún puede leerlos.
		try:
			super().terminate()
		finally:
			self._terminado = True
			if hilo_parado:
				self._motor.destruir()
				self._retorno_c = None
			else:
				# Destruir el motor con una síntesis en curso corrompería la memoria:
				# es preferible dejarlo sin liberar.
				log.error("Tiresias: el hilo de síntesis no terminó; el motor no se libera")

	# ── Reproductor ────────────────────────────────────────────────────────

	def _asegurar_reproductor(self):
		"""Devuelve un reproductor para la frecuencia y el dispositivo actuales.

		Solo lo llama el hilo de síntesis. Lo vuelve a crear si ha cambiado la
		frecuencia de muestreo del motor o el dispositivo de salida de NVDA.
		"""
		frecuencia = self._motor.frecuencia()
		dispositivo = config.conf["audio"]["outputDevice"]
		reproductor = self._reproductor
		if (
			reproductor is not None
			and frecuencia == self._reproductor_frecuencia
			and dispositivo == self._reproductor_dispositivo
		):
			return reproductor
		# Se crea fuera del candado: abrir el dispositivo puede tardar y cancel
		# no debe esperar por ello.
		nuevo = nvwave.WavePlayer(
			channels=1,
			samplesPerSec=frecuencia,
			bitsPerSample=16,
			outputDevice=dispositivo,
		)
		with self._candado_reproductor:
			viejo, self._reproductor = self._reproductor, nuevo
			self._reproductor_frecuencia = frecuencia
			self._reproductor_dispositivo = dispositivo
		if viejo is not None:
			try:
				viejo.close()
			except Exception:
				log.debugWarning("Tiresias: error al cerrar el reproductor anterior", exc_info=True)
		return nuevo

	def _parar_reproductor(self) -> None:
		# El candado evita dos paradas simultáneas (hilo principal e hilo de
		# síntesis) sobre el mismo reproductor.
		with self._candado_reproductor:
			reproductor = self._reproductor
			if reproductor is not None:
				try:
					reproductor.stop()
				except Exception:
					log.debugWarning("Tiresias: error al parar el reproductor", exc_info=True)

	def _vaciar_cola(self) -> None:
		try:
			while True:
				elemento = self._cola.get_nowait()
				if elemento is None:
					# Es la orden de terminar el hilo: no debe perderse.
					self._cola.put(None)
					return
		except queue.Empty:
			pass

	# ── Hilo de síntesis ───────────────────────────────────────────────────

	def _bucle_sintesis(self) -> None:
		com = _iniciar_com()
		try:
			# El dispositivo se abre ya, en este hilo, para que la primera frase
			# no tenga que esperarlo.
			try:
				self._asegurar_reproductor()
			except Exception:
				# Sin dispositivo de sonido ahora mismo: se reintenta en cada frase.
				log.debugWarning("Tiresias: no se pudo abrir el dispositivo de sonido", exc_info=True)
			self._hilo_listo.set()
			while True:
				frase = self._cola.get()
				if frase is None:
					return
				try:
					self._procesar(frase)
				except Exception:
					# Un fallo en una frase no puede dejar a NVDA sin voz para siempre.
					log.error("Tiresias: error en el hilo de síntesis", exc_info=True)
					try:
						self._al_terminar(frase)
					except Exception:
						log.error("Tiresias: error al avisar del fin de la frase", exc_info=True)
				finally:
					self._frase = None
		finally:
			if com:
				_terminar_com()

	def _procesar(self, frase: _Frase) -> None:
		if frase.generacion != self._generacion:
			return
		reproductor = None
		try:
			reproductor = self._asegurar_reproductor()
		except Exception:
			# No se registra como error: NVDA intentaría reproducir el sonido de error.
			log.debugWarning("Tiresias: no hay dispositivo de sonido; la frase no sonará", exc_info=True)
		if reproductor is not None and frase.texto:
			frecuencia = self._reproductor_frecuencia or self._motor.frecuencia()
			self._bytes_lote = 2 * max(1, frecuencia * LOTE_MS // 1000)
			self._bytes_primer_trozo = 2 * max(1, frecuencia * PRIMER_TROZO_MS // 1000)
			self._frase = frase
			resultado = self._motor.sintetizar(frase.texto, self._retorno_c)
			if resultado < 0:
				log.error(f"Tiresias: trs_sintetizar devolvió el error {resultado}")
			if frase.generacion != self._generacion:
				return
			# Lo que quedaba por debajo de un lote, con las marcas que falten.
			if frase.pendiente or frase.cortes:
				try:
					self._entregar(frase)
				except OSError:
					log.debugWarning("Tiresias: el reproductor no aceptó el final de la frase", exc_info=True)
				if frase.generacion != self._generacion:
					return
			if resultado == 0 and frase.pausa_final_ms > 0:
				self._entregar_silencio(reproductor, frase)
				if frase.generacion != self._generacion:
					return
			# Espera a que suene todo lo entregado; aquí se disparan los onDone
			# de las marcas que faltan. Un cancel la interrumpe al parar el reproductor.
			try:
				reproductor.idle()
			except OSError:
				# El dispositivo ha desaparecido a mitad de la frase.
				log.debugWarning("Tiresias: el reproductor falló al terminar la frase", exc_info=True)
		self._al_terminar(frase)

	def _entregar(self, frase: _Frase) -> int:
		"""Pasa al reproductor el sonido pendiente de la frase, cortado en sus marcas.

		Solo lo llama el hilo de síntesis. Devuelve 0 para seguir sintetizando y
		1 para parar. Cada marca viaja como aviso de fin (``onDone``) del trozo
		que la precede: NVDA la recibe cuando ese sonido ha terminado de sonar.
		"""
		pendiente, cortes = frase.pendiente, frase.cortes
		frase.pendiente, frase.cortes = bytearray(), []
		reproductor = self._reproductor
		if reproductor is None:
			return 1
		total = len(pendiente)
		# Al empezar a sonar, el primer trozo no puede ser diminuto (PRIMER_TROZO_MS).
		minimo = 0 if frase.entregado else min(self._bytes_primer_trozo, total)
		grupos: list[tuple[int, list[int]]] = []
		for corte, marca in cortes:
			corte = max(corte, minimo)
			if grupos and grupos[-1][0] == corte:
				grupos[-1][1].append(marca)
			else:
				grupos.append((corte, [marca]))
		inicio = 0
		for corte, marcas in grupos:
			frase.entregado = True
			reproductor.feed(
				bytes(pendiente[inicio:corte]),
				onDone=functools.partial(self._avisar_indices, frase, marcas),
			)
			inicio = corte
			if frase.generacion != self._generacion:
				break
		else:
			if inicio < total:
				frase.entregado = True
				reproductor.feed(bytes(pendiente[inicio:]))
		if frase.generacion != self._generacion:
			# cancel llegó entre la comprobación y la entrega: ese trozo pudo
			# colarse tras la parada del reproductor. Se tira.
			self._parar_reproductor()
			return 1
		return 0

	def _entregar_silencio(self, reproductor, frase: _Frase) -> None:
		"""Entrega la pausa final, en trozos de un lote, cancelables."""
		frecuencia = self._reproductor_frecuencia or self._motor.frecuencia()
		resto = int(frase.pausa_final_ms * frecuencia / 1000.0)
		trozo = max(1, self._bytes_lote // 2)
		try:
			while resto > 0 and frase.generacion == self._generacion:
				cantidad = min(trozo, resto)
				reproductor.feed(bytes(2 * cantidad))
				resto -= cantidad
			if frase.generacion != self._generacion:
				self._parar_reproductor()
		except OSError:
			log.debugWarning("Tiresias: el reproductor no aceptó la pausa final", exc_info=True)

	def _retorno(self, _usuario, tipo, muestras, cantidad, marca) -> int:
		"""Función de retorno de la DLL. Se ejecuta en el hilo de síntesis.

		Devuelve 0 para continuar y 1 para interrumpir la síntesis.
		"""
		try:
			frase = self._frase
			if frase is None or frase.generacion != self._generacion:
				return 1
			if tipo == _motor.TRS_AUDIO:
				if cantidad > 0:
					frase.con_audio = True
					frase.pendiente += ctypes.string_at(muestras, cantidad * 2)
					if len(frase.pendiente) >= self._bytes_lote:
						return self._entregar(frase)
			elif tipo == _motor.TRS_MARCA:
				if frase.con_audio:
					# El aviso saldrá cuando el reproductor haya hecho sonar todo
					# lo producido hasta esta marca.
					frase.cortes.append((len(frase.pendiente), marca))
				else:
					# Todavía no hay sonido de esta frase: la marca ya se ha alcanzado.
					self._avisar_indice(frase, marca)
			return 0 if frase.generacion == self._generacion else 1
		except OSError:
			# El dispositivo de sonido ha fallado (desconectado, sesión remota
			# cerrada…). No es un error del complemento: la frase termina aquí y
			# la siguiente volverá a intentarlo.
			log.debugWarning("Tiresias: el reproductor no aceptó el sonido", exc_info=True)
			return 1
		except Exception:
			log.error("Tiresias: error en la función de retorno del motor", exc_info=True)
			return 1

	def _avisar_indices(self, frase: _Frase, indices: list[int]) -> None:
		for indice in indices:
			self._avisar_indice(frase, indice)

	def _avisar_indice(self, frase: _Frase, indice: int) -> None:
		with self._candado:
			if frase.terminada or frase.generacion != self._generacion or indice in frase.avisados:
				return
			if indice not in frase.indices:
				return
			frase.avisados.add(indice)
			synthIndexReached.notify(synth=self, index=indice)

	def _al_terminar(self, frase: _Frase) -> None:
		"""Avisa de los índices que falten y del fin de la frase (una sola vez)."""
		with self._candado:
			if frase.terminada or frase.generacion != self._generacion:
				return
			# Se marca antes de avisar: pase lo que pase en los manejadores de
			# NVDA, esta frase no vuelve a avisar de su fin.
			frase.terminada = True
			for indice in frase.indices:
				if indice not in frase.avisados:
					frase.avisados.add(indice)
					synthIndexReached.notify(synth=self, index=indice)
			synthDoneSpeaking.notify(synth=self)
