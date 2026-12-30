"""Pruebas del controlador completo con una NVDA simulada y la DLL real."""

from __future__ import annotations

import array
import ctypes
import math
import statistics
import sys
import threading
import time

import pytest

import nvda_falso
from nvda_falso import ReproductorFalso
from nvda_falso import Testigo

ESC = "\x1b"


@pytest.fixture
def sint(nvda, monkeypatch):
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	return sintetizador


@pytest.fixture
def ordenes():
	return sys.modules["speech.commands"]


def esperar_reposo(sintetizador, segundos: float = 5.0) -> None:
	"""Espera a que el hilo de síntesis no tenga nada entre manos."""
	limite = time.perf_counter() + segundos
	while time.perf_counter() < limite:
		if sintetizador._cola.empty() and sintetizador._frase is None:
			time.sleep(0.02)
			if sintetizador._cola.empty() and sintetizador._frase is None:
				return
		time.sleep(0.002)
	raise AssertionError("El hilo de síntesis no quedó en reposo")


def sin_errores(nvda) -> None:
	assert nvda.registro.de_nivel("error") == []


# ── Identidad, ajustes y valores iniciales ─────────────────────────────────

def test_identidad_y_capacidades(sint, ordenes, nvda):
	clase = type(sint)
	assert clase.name == "tiresias" and clase.description == "Tiresias TTS"
	assert clase.check() is True
	esperadas = {"IndexCommand", "CharacterModeCommand", "LangChangeCommand", "BreakCommand", "PitchCommand", "RateCommand", "VolumeCommand"}
	assert {c.__name__ for c in clase.supportedCommands} == esperadas
	assert ordenes.PhonemeCommand not in clase.supportedCommands
	assert clase.supportedNotifications == {nvda.indices, nvda.fin}


def test_check_es_falso_sin_dll(nvda, monkeypatch, tmp_path):
	modulo = nvda_falso.cargar_controlador(monkeypatch, nvda)
	monkeypatch.setattr(sys.modules["synthDrivers._tiresias_motor"], "RUTA_DLL", str(tmp_path / "falta.dll"))
	assert modulo.SynthDriver.check() is False


def test_valores_iniciales_de_fabrica(sint):
	"""Velocidad 50, timbre = rasgos de la voz, volumen 92, pausas «no acortar», 11 025 Hz."""
	motor = sys.modules["synthDrivers._tiresias_motor"]
	modulo = sys.modules["synthDrivers.tiresias"]
	defecto = {p.id: p.defecto for p in motor.parametros()}
	rasgos = motor.rasgos()["tiresias"]
	assert sint.voice == "tiresias"
	assert sint.variant == "es-ES", "la NVDA simulada está en español"
	assert sint.rate == 50 and sint.rateBoost is False
	assert sint._motor.leer(motor.P_VELOCIDAD) == 98, "50 % de 40 a 156, la escala de Eloquence"
	assert sint._motor.leer(motor.P_ACELERAR) == 0, "el acelerador del motor no se usa"
	assert (sint.pitch, sint.inflection, sint.headSize, sint.roughness, sint.breathiness) == (
		rasgos[motor.RASGO_TONO], rasgos[motor.RASGO_INFLEXION], rasgos[motor.RASGO_CABEZA],
		rasgos[motor.RASGO_RUGOSIDAD], rasgos[motor.RASGO_SOPLO],
	) == (65, 30, 50, 0, 0)
	assert [sint._motor.leer(p) for p in (motor.P_TONO, motor.P_ENTONACION, motor.P_CABEZA, motor.P_ASPEREZA, motor.P_SOPLO)] == [50, 50, 50, 0, 0]
	assert sint.volume == defecto[motor.P_VOLUMEN] == 92
	assert sint.pauseMode == modulo.PAUSAS_POR_DEFECTO == modulo.PAUSAS_NO_ACORTAR == "0"
	assert sint.sampleRate == "11025" and sint.numberMode == "0" and sint.readingMode == modulo.LECTURA_CLASICA == "1"
	assert sint._motor.leer(motor.P_PUNTUACION) == 0, "NVDA ya procesa los símbolos"
	assert defecto[motor.P_PUNTUACION] == 1, "si el motor cambia su valor de fábrica, revisar el controlador"
	assert sint._motor.leer(motor.P_SIGLAS) == 1
	assert sint._motor.leer(motor.P_DECIR_MAYUSCULA) == sint._motor.leer(motor.P_MAYUSCULAS_TONO) == 0, "de las mayúsculas avisa NVDA"
	assert sint._emojiMode == 2 and sint._soundStyle == 0
	assert sint._questionMode == defecto[motor.P_PREGUNTAS] == modulo.PREGUNTAS_POR_DEFECTO == 2, "preguntas: como la voz clásica"
	assert (sint._brightness, sint._bass, sint._tension, sint._clarity, sint._emphasis) == (50, 50, 50, 50, 50)
	assert (sint._sentencePauseMs, sint._commaPauseMs, sint._longNumberDigits, sint._spellingRate) == (400, 150, 5, 100)


def test_los_valores_por_defecto_declarados_coinciden_con_el_motor(sint):
	modulo = sys.modules["synthDrivers.tiresias"]
	motor = sys.modules["synthDrivers._tiresias_motor"]
	parametros = {p.id: p for p in motor.parametros()}
	defecto = {ident: p.defecto for ident, p in parametros.items()}
	defecto.update(modulo._VALORES_PROPIOS)
	ajustes = {a.id: a for a in sint.supportedSettings}
	for ident, parametro in modulo._AVANZADOS_NUMERICOS.items():
		rango = (25, 200) if ident == "_spellingRate" else (0, 100)
		assert ajustes[ident].defaultVal == defecto[parametro], ident
		assert (ajustes[ident].minVal, ajustes[ident].maxVal) == rango, ident
		assert (parametros[parametro].minimo, parametros[parametro].maximo) == rango, ident
	for ident, parametro in modulo._AVANZADOS_BOOLEANOS.items():
		assert ajustes[ident].defaultVal is bool(defecto[parametro]), ident
		assert (parametros[parametro].minimo, parametros[parametro].maximo) == (0, 1), ident
	assert ajustes["_questionMode"].defaultVal == defecto[motor.P_PREGUNTAS]
	assert ajustes["readingMode"].defaultVal == str(defecto[motor.P_ABREVIATURAS])
	assert ajustes["sampleRate"].defaultVal == str(defecto[motor.P_FRECUENCIA_MUESTREO])
	# Las pausas propias caben en el rango del motor: 50 es la natural.
	for ident, parametro in (("_sentencePauseMs", motor.P_PAUSA_FRASE), ("_commaPauseMs", motor.P_PAUSA_COMA)):
		natural, maximo = modulo._PAUSAS_PROPIAS[ident]
		assert ajustes[ident].defaultVal == natural and ajustes[ident].maxVal == maximo, ident
		assert defecto[parametro] == 50 and 50 * maximo / natural <= parametros[parametro].maximo, ident
	# Cada lista oculta declara como números justo las opciones que ofrece.
	for ident in ("_soundStyle", "_questionMode", "_emojiMode"):
		assert list(sint.opcionesDe(ident)) == [str(v) for v in range(ajustes[ident].minVal, ajustes[ident].maxVal + 1)], ident
	assert ajustes["pauseMode"].defaultVal == modulo.PAUSAS_POR_DEFECTO == "0"
	for ident, (parametro, _rasgo, _sobre_50, _si_falta) in modulo._ABSOLUTOS.items():
		assert (parametros[parametro].minimo, parametros[parametro].maximo) == (0, 100), ident
	assert parametros[motor.P_VELOCIDAD].maximo >= modulo.VELOCIDAD_TOPE == 250


def test_cada_parametro_del_motor_tiene_su_ajuste_o_su_motivo(sint):
	"""Los parámetros que no se ofrecen son los que NVDA ya hace por su cuenta o los que sobran."""
	modulo = sys.modules["synthDrivers.tiresias"]
	motor = sys.modules["synthDrivers._tiresias_motor"]
	ofrecidos = [
		motor.P_VELOCIDAD, motor.P_VOLUMEN, motor.P_FRECUENCIA_MUESTREO, motor.P_ABREVIATURAS, motor.P_PREGUNTAS,
		motor.P_NUMEROS, motor.P_CIFRAS_DESDE, motor.P_PAUSA_FRASE, motor.P_PAUSA_COMA, motor.P_EMOJIS, motor.P_TONOS_PIEL,
		*modulo._PARAMETROS_DE_CARACTER, *(datos[0] for datos in modulo._ABSOLUTOS.values()),
		*modulo._AVANZADOS_NUMERICOS.values(), *modulo._AVANZADOS_BOOLEANOS.values(),
	]
	assert len(set(ofrecidos)) == len(ofrecidos), "ningún parámetro se ajusta desde dos sitios"
	sin_ofrecer = {p.clave for p in motor.parametros() if p.id not in ofrecidos}
	assert sin_ofrecer == {"acelerar", "puntuacion", "siglas", "decir_mayuscula", "mayusculas_tono", "temblor", "pausas"}


def test_a_la_vista_solo_lo_habitual_y_lo_imprescindible(sint):
	ids = [a.id for a in sint.supportedSettings]
	a_la_vista = [
		"voice", "variant", "rate", "rateBoost", "pitch", "inflection", "volume", "headSize", "roughness",
		"breathiness", "pauseMode", "readingMode", "numberMode", "sampleRate",
	]
	avanzados = [
		"_soundStyle", "_brightness", "_bass", "_clarity", "_tension", "_questionMode", "_emphasis", "_sentencePauseMs",
		"_commaPauseMs", "_longNumberDigits", "_emojiMode", "_repetitions", "_foreignWords", "_spellingRate", "_phoneticSpelling",
	]
	assert ids == [*a_la_vista, *avanzados, "_settingsVersion"]
	# NVDA no muestra en el diálogo de Voz los ajustes cuyo identificador empieza por «_»
	# (gui/settingsDialogs.py) y el anillo solo lleva los marcados para él.
	en_anillo = [a.id for a in sint.supportedSettings if a.availableInSettingsRing]
	assert en_anillo == a_la_vista
	assert [a.id for a in sint.ajustesAvanzados()] == avanzados
	propias = [a for a in sint.supportedSettings if a.id not in a_la_vista[:7]]
	assert all("&" not in a.displayNameWithAccelerator for a in propias), "sin teclas de acceso que choquen con las de NVDA"
	assert len({a.displayNameWithAccelerator for a in propias}) == len(propias)
	# Los avanzados se leen y se escriben como cualquier otro ajuste.
	modulo = sys.modules["synthDrivers.tiresias"]
	for ident, parametro in modulo._AVANZADOS_NUMERICOS.items():
		setattr(sint, ident, 73)
		assert getattr(sint, ident) == 73 == sint._motor.leer(parametro)
	for ident, parametro in modulo._AVANZADOS_BOOLEANOS.items():
		for valor in (False, True):
			setattr(sint, ident, valor)
			assert getattr(sint, ident) is valor and sint._motor.leer(parametro) == int(valor)
	sint.volume = 60
	motor = sys.modules["synthDrivers._tiresias_motor"]
	assert sint.volume == 60 and sint._motor.leer(motor.P_VOLUMEN) == 60


def test_velocidad_con_la_escala_de_eloquence(sint):
	"""0 a 100 → 40 a 156 en la escala del motor (la de ECI); el potenciador multiplica por 1,6."""
	motor = sys.modules["synthDrivers._tiresias_motor"]
	modulo = sys.modules["synthDrivers.tiresias"]
	assert (modulo.VELOCIDAD_MINIMA, modulo.VELOCIDAD_MAXIMA, modulo.MULTIPLICADOR_POTENCIADOR) == (40, 156, 1.6)

	def del_motor(porcentaje, potenciador=False):
		sint.rateBoost = potenciador
		sint.rate = porcentaje
		assert sint.rate == porcentaje and sint.rateBoost is potenciador, "el deslizador conserva su valor"
		assert sint._motor.leer(motor.P_ACELERAR) == 0
		return sint._motor.leer(motor.P_VELOCIDAD)

	assert [del_motor(v) for v in (0, 50, 55, 100)] == [40, 98, 104, 156]
	assert [del_motor(v, True) for v in (0, 50, 55, 100)] == [64, 157, 166, 250], "×1,6 con tope en 250"
	# Igual que las fórmulas de IBMTTS (ibmeci.py: _percentToParam y RATE_BOOST_MULTIPLIER).
	for porcentaje in range(0, 101, 7):
		eci = int(round(40 + porcentaje * (156 - 40) / 100.0))
		assert abs(del_motor(porcentaje) - eci) <= 1, porcentaje
		assert abs(del_motor(porcentaje, True) - min(250, int(round(eci * 1.6)))) <= 1, porcentaje
	sint.rateBoost = False
	sint.rate = 250
	assert sint.rate == 100, "fuera de rango se recorta"


def test_timbre_con_valores_absolutos(sint, nvda):
	"""Tono, inflexión, cabeza, rugosidad y soplo son valores absolutos; el motor recibe la diferencia con la voz."""
	motor = sys.modules["synthDrivers._tiresias_motor"]
	rasgos = motor.rasgos()

	def del_motor():
		return [sint._motor.leer(p) for p in (motor.P_TONO, motor.P_ENTONACION, motor.P_CABEZA, motor.P_ASPEREZA, motor.P_SOPLO)]

	sint.pitch = 75
	sint.inflection = 35
	sint.headSize = 40
	sint.roughness = 20
	sint.breathiness = 10
	assert (sint.pitch, sint.inflection, sint.headSize, sint.roughness, sint.breathiness) == (75, 35, 40, 20, 10)
	assert del_motor() == [60, 55, 40, 20, 10], "tiresias: tono 65, inflexión 30, cabeza 50, sin rugosidad ni soplo"
	# Al cambiar de voz, los cinco pasan a ser los rasgos de la voz nueva (como IBMTTS al cambiar de variante).
	for voz in ("manto", "atlas", "nestor", "eco", "talos"):
		sint.voice = voz
		r = rasgos[voz]
		assert (sint.pitch, sint.inflection, sint.headSize, sint.roughness, sint.breathiness) == (r[2], r[3], r[1], r[4], r[5]), voz
		assert del_motor() == [50, 50, 50, 0, 0], voz
	# Sobre una voz con rasgos propios: manto tiene tono 81 y soplo 50.
	sint.voice = "manto"
	sint.pitch = 65
	sint.breathiness = 70
	assert del_motor()[0] == 34 and del_motor()[4] == 20
	sint.breathiness = 30
	assert sint.breathiness == 30 and del_motor()[4] == 0, "por debajo del soplo propio de la voz no se puede bajar"
	sint.pitch = 0
	assert del_motor()[0] == 0 and sint.pitch == 0, "se recorta al rango del motor y el deslizador conserva su valor"
	# Volver a fijar la misma voz (lo hace NVDA al cargar la configuración) no toca los deslizadores.
	sint.pitch = 70
	sint.voice = "manto"
	assert sint.pitch == 70
	sin_errores(nvda)


def test_ajustes_de_lista_tienen_su_propiedad_available(sint):
	"""NVDA busca «available» + id.capitalize() + «s» (gui/settingsDialogs.py y synthSettingsRing.py)."""
	tipos = sys.modules["autoSettingsUtils.driverSetting"]
	modulo = sys.modules["synthDrivers.tiresias"]
	for ajuste in sint.supportedSettings:
		if isinstance(ajuste, (tipos.NumericDriverSetting, tipos.BooleanDriverSetting)):
			continue
		nombre = modulo.nombre_de_opciones(ajuste.id)
		if not ajuste.id.startswith("_"):
			assert nombre == f"available{ajuste.id.capitalize()}s", "los que NVDA muestra siguen su regla exacta"
		opciones = getattr(sint, nombre)
		assert len(opciones) >= 2, ajuste.id
		assert getattr(sint, ajuste.id) in opciones, ajuste.id
		for ident, info in opciones.items():
			assert info.id == ident and info.displayName
	sint.sampleRate = "44100"
	assert sint.sampleRate == "44100" and sint._motor.frecuencia() == 44100
	sint.numberMode = "2"
	assert sint.numberMode == "2"
	sint.readingMode = "2"
	sint.readingMode = "disparate"
	assert sint.readingMode == "2", "un valor desconocido se ignora"
	sint.numberMode = "9"
	assert sint.numberMode == "2"
	for ident in ("_soundStyle", "_emojiMode"):
		setattr(sint, ident, 1)
		setattr(sint, ident, 9)
		assert getattr(sint, ident) == 1, ident
	sint.pauseMode = "7"
	assert sint.pauseMode == "0", "un modo desconocido se ignora"
	sint.pauseMode = "2"
	assert sint.pauseMode == "2"


def test_voces_variantes_e_idiomas(sint):
	"""Voz = personaje; variante = idioma, enumerado con la interfaz del motor."""
	motor = sys.modules["synthDrivers._tiresias_motor"]
	voces = sint.availableVoices
	assert list(voces) == ["tiresias", "manto", "icaro", "atlas", "orfeo", "dafne", "hecuba", "nestor", "eco", "talos"]
	assert list(voces) == [v.id for v in motor.voces()]
	assert voces["icaro"].displayName == "Ícaro" and voces["tiresias"].displayName == "Tiresias"
	sint.voice = "manto"
	assert sint.voice == "manto" and sint._motor.voz_actual() == "manto"
	with pytest.raises(LookupError):
		sint.voice = "nadie"
	assert sint.voice == "manto"
	variantes = sint.availableVariants
	codigos = [i.codigo for i in motor.idiomas()]
	assert list(variantes) == codigos, "la lista de idiomas sale del motor, no de una lista fija"
	assert {"es-ES", "es-MX", "en-US"} <= set(codigos)
	assert variantes["es-ES"].displayName == "Español (España)"
	assert sint.language == "es_ES"
	modulo = sys.modules["synthDrivers.tiresias"]
	assert sint.availableLanguages == {modulo.idioma_para_nvda(c) for c in codigos}
	assert {"es_ES", "es_MX", "en_US", "en_GB", "pt_BR"} <= sint.availableLanguages
	for codigo, esperado in {
		"es-ES": "es_ES", "es_mx": "es_MX", "es-ES-andaluz": "es_ES", "es-419": "es", "ca-ES-valencia": "ca_ES",
		"eu": "eu", "EN-gb": "en_GB", "": None,
	}.items():
		assert modulo.idioma_para_nvda(codigo) == esperado, codigo
	sint.variant = "en-GB"
	assert sint.variant == "en-GB" and sint.language == "en_GB"
	sint.variant = "xx-XX"
	assert sint.variant == "en-GB", "un idioma desconocido conserva el actual"


def test_un_idioma_nuevo_del_motor_aparece_sin_tocar_el_controlador(nvda, monkeypatch):
	"""Cuando el motor añada euskera, valenciano…, deben salir solos en la lista."""
	modulo = nvda_falso.cargar_controlador(monkeypatch, nvda)
	motor = sys.modules["synthDrivers._tiresias_motor"]
	reales = motor.idiomas()
	nuevos = [motor.Idioma("oc-FR", "Occitano", "Occitan"), motor.Idioma("an-ES-benasques", "Aragonés benasqués", "Benasquese Aragonese")]
	monkeypatch.setattr(motor, "idiomas", lambda ruta=None: [*reales, *nuevos])
	sintetizador = modulo.SynthDriver()
	nvda.sintetizador = sintetizador
	sintetizador.initSettings()
	assert list(sintetizador.availableVariants)[-2:] == ["oc-FR", "an-ES-benasques"]
	assert sintetizador.availableVariants["oc-FR"].displayName == "Occitano"
	assert {"oc_FR", "an_ES", "eu_ES", "ca_ES"} <= sintetizador.availableLanguages
	assert all("-" not in idioma and idioma.count("_") <= 1 for idioma in sintetizador.availableLanguages), "formato de NVDA"


def test_un_dialecto_con_subcodigo_se_conserva_ante_el_mismo_idioma(nvda, monkeypatch, ordenes):
	"""Con «es-ES-andaluz» elegido, un texto marcado «es» o «es_ES» no cambia de dialecto."""
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	monkeypatch.setattr(sintetizador._motor, "idioma_actual", lambda: "es-ES-andaluz")

	def codigo(idioma):
		return sintetizador._traducir([ordenes.LangChangeCommand(idioma)])[0]

	assert sintetizador.language == "es_ES"
	assert codigo("es") == codigo("es_ES") == f"{ESC}{{l=}}"
	assert codigo("es_MX") == f"{ESC}{{l=es-MX}}"
	assert codigo("en") == f"{ESC}{{l=en}}"


def test_nombres_en_ingles_si_nvda_no_esta_en_espanol(monkeypatch, tmp_path):
	estado = nvda_falso.instalar(monkeypatch, tmp_path / "config", idioma="en_US")
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, estado)
	try:
		assert sintetizador.variant == "en-US", "la primera vez, el idioma de NVDA"
		assert sintetizador.availableVariants["es-ES"].displayName == "Spanish (Spain)"
		assert sintetizador.availableVoices["icaro"].displayName == "Ícaro", "el nombre de la voz no depende del idioma"
	finally:
		sintetizador.terminate()


def test_idioma_de_nvda_que_el_motor_no_tiene(monkeypatch, tmp_path):
	estado = nvda_falso.instalar(monkeypatch, tmp_path / "config", idioma="ja_JP")
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, estado)
	try:
		assert sintetizador.variant == "es-ES", "se queda con el idioma predeterminado del motor"
		assert sintetizador.availableVariants["es-ES"].displayName == "Spanish (Spain)"
	finally:
		sintetizador.terminate()


def test_los_ajustes_persisten_entre_sesiones(nvda, monkeypatch):
	_modulo, primero = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	primero.voice = "dafne"
	primero.rate = 77
	primero.rateBoost = True
	primero.variant = "pt-BR"
	primero.pitch = 72
	primero.headSize = 31
	primero.breathiness = 55
	primero.pauseMode = "3"
	primero.sampleRate = "16000"
	primero._phoneticSpelling = True
	primero._soundStyle = 1
	primero._emojiMode = 0
	primero.readingMode = "0"
	primero.numberMode = "3"
	primero._longNumberDigits = 8
	primero._sentencePauseMs = 640
	primero._brightness = 61
	primero.terminate()
	assert nvda.conf["speech"]["tiresias"]["rate"] == 77 and nvda.datos["speech"]["tiresias"]["rate"] == 77
	# La sección ofrece los ajustes del controlador y los que NVDA guarda para cada sintetizador.
	assert set(nvda.conf["speech"]["tiresias"]) == {a.id for a in primero.supportedSettings} | set(nvda_falso.ESPEC_DE_CADA_SINTETIZADOR)
	# NVDA se cierra y vuelve a arrancar: lo guardado se lee de nvda.ini como texto.
	nvda.sintetizador = None
	nvda.reiniciar_configuracion()
	assert nvda.datos["speech"]["tiresias"]["rate"] == "77"
	_modulo, segundo = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	assert (segundo.rate, segundo.rateBoost, segundo.voice, segundo.variant) == (77, True, "dafne", "pt-BR")
	assert (segundo.pitch, segundo.headSize, segundo.breathiness) == (72, 31, 55), "el timbre guardado gana al de la voz"
	assert segundo.inflection == 35, "lo que no se tocó sigue siendo el rasgo de la voz"
	assert segundo.pauseMode == "3" and segundo.sampleRate == "16000"
	assert segundo._phoneticSpelling is True and segundo._soundStyle == 1 and segundo._emojiMode == 0
	assert (segundo.readingMode, segundo.numberMode, segundo._longNumberDigits) == ("0", "3", 8)
	assert segundo._sentencePauseMs == 640 and segundo._brightness == 61
	motor = sys.modules["synthDrivers._tiresias_motor"]
	assert segundo._motor.leer(motor.P_PAUSA_FRASE) == 80 and segundo._motor.leer(motor.P_TONO) == 50 + 72 - 89


def test_una_voz_guardada_que_ya_no_existe_no_impide_arrancar(nvda, monkeypatch):
	_modulo, primero = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	primero.terminate()
	nvda.conf["speech"]["tiresias"]["voice"] = "mateo"
	nvda.conf["speech"]["tiresias"]["variant"] = "zz-ZZ"
	segundo = type(primero)()
	nvda.sintetizador = segundo
	segundo.initSettings()
	assert segundo.voice == "tiresias" and segundo.variant == "es-ES"
	assert nvda.conf["speech"]["tiresias"]["voice"] == "tiresias", "NVDA corrige la configuración"


# ── Entonación de las preguntas: una lista de tres modos ───────────────────


def test_la_entonacion_de_las_preguntas_es_una_lista_de_tres_modos(sint, nvda):
	modulo = sys.modules["synthDrivers.tiresias"]
	motor = sys.modules["synthDrivers._tiresias_motor"]
	assert sint.tieneOpciones("_questionMode")
	opciones = sint.opcionesDe("_questionMode")
	assert [(ident, opcion.displayName) for ident, opcion in opciones.items()] == [
		("0", "As in everyday speech"), ("1", "Every question goes up"), ("2", "As the classic voice"),
	]
	assert (modulo.PREGUNTAS_COMO_AL_HABLAR, modulo.PREGUNTAS_SUBEN_TODAS, modulo.PREGUNTAS_COMO_LA_VOZ_CLASICA) == (0, 1, 2)
	for valor in (0, 1, 2, "1", "0"):
		sint._questionMode = valor
		assert sint._questionMode == int(valor) == sint._motor.leer(motor.P_PREGUNTAS)
	sint._questionMode = 7
	assert sint._questionMode == 0, "un valor desconocido se ignora"
	sint._questionMode = 1
	sint.restablecerFabrica()
	assert sint._questionMode == modulo.PREGUNTAS_POR_DEFECTO
	sin_errores(nvda)


def test_los_tres_modos_de_preguntas_cambian_la_melodia_como_dice_la_ayuda(sint, nvda):
	"""Lo que prometen la ayuda y el manual: la voz clásica solo se aparta del habla corriente en inglés y en alemán."""

	def sonido(modo, texto):
		sint._questionMode = modo
		return _directo(sint, sint._traducir([texto])[0])[0]

	pregunta = "¿Quién ha venido hoy?"
	assert sonido(0, pregunta) == sonido(0, pregunta), "el motor da siempre el mismo sonido para el mismo texto"
	assert sonido(1, pregunta) != sonido(0, pregunta), "«Suben todas» cambia el final de una pregunta con palabra interrogativa"
	assert sonido(2, pregunta) == sonido(0, pregunta), "en español, la voz clásica pregunta como al hablar"
	sint.variant = next(variante for variante in sint.availableVariants if variante.lower().startswith("en"))
	question = "Who came today?"
	assert sonido(2, question) != sonido(0, question), "en inglés, la voz clásica sube todas las preguntas"
	assert sonido(2, question) == sonido(1, question), "y entonces suena igual que «Suben todas»"
	sin_errores(nvda)


def _reiniciar_nvda(nvda, monkeypatch, anterior):
	"""Cierra el sintetizador, relee la configuración como texto (nvda.ini) y lo vuelve a cargar."""
	anterior.terminate()
	nvda.sintetizador = None
	nvda.reiniciar_configuracion()
	return nvda_falso.crear_sintetizador(monkeypatch, nvda)[1]


def test_los_ajustes_de_la_version_1_1_0_se_conservan(nvda, monkeypatch):
	"""Lo elegido en ajustes que han cambiado de nombre o se han fundido en una lista no se pierde."""
	nvda.nueva_configuracion({"speech": {"tiresias": {
		"_settingsVersion": "2", "voice": "dafne", "variant": "en-GB", "rate": "71", "sampleRate": "22050", "abbreviations": "False",
		"_digitsFrom": "7", "_classicTreble": "True", "_skinTones": "False", "_sentencePause": "80", "_punctuation": "3", "_sayCapital": "True",
	}}})
	modulo, primero = nvda_falso.crear_sintetizador(monkeypatch, nvda)

	def comprobar(s):
		assert (s.voice, s.variant, s.rate, s.sampleRate) == ("dafne", "en-GB", 71, "22050"), "lo demás sigue igual"
		assert (s.readingMode, s.numberMode, s._longNumberDigits) == (modulo.LECTURA_LITERAL, "3", 7)
		assert (s._soundStyle, s._emojiMode, s.pauseMode) == (1, 1, modulo.PAUSAS_PERSONALIZADAS)
		assert (s._sentencePauseMs, s._commaPauseMs) == (640, 150)
		motor = sys.modules["synthDrivers._tiresias_motor"]
		assert s._motor.leer(motor.P_PUNTUACION) == s._motor.leer(motor.P_DECIR_MAYUSCULA) == 0, "de eso se encarga NVDA"

	comprobar(primero)
	assert nvda.conf["speech"]["tiresias"]["_settingsVersion"] == modulo.VERSION_AJUSTES == 3
	segundo = _reiniciar_nvda(nvda, monkeypatch, primero)
	comprobar(segundo)
	# Lo que se elija después vale, aunque nvda.ini siga teniendo los nombres antiguos.
	segundo.readingMode = "1"
	segundo._soundStyle = 0
	tercero = _reiniciar_nvda(nvda, monkeypatch, segundo)
	assert tercero.readingMode == "1" and tercero._soundStyle == 0
	sin_errores(nvda)


def test_un_perfil_de_la_version_1_1_0_se_aplica(sint, nvda):
	perfil = {
		"rate": 66, "numberMode": "0", "pauseMode": "0", "abbreviations": True, "_digitsFrom": 0, "_engineEmojis": False, "_skinTones": True,
		"_smoothTransitions": True, "_classicTreble": False, "_extendedTreble": 0, "_pauses": 100, "_sentencePause": 50, "_commaPause": 50,
		"_tremor": 70, "_acronyms": True, "_punctuation": 0, "_sayCapital": False, "_capitalPitchRise": 0,
	}
	assert sint.aplicarPerfil(perfil) == [], "lo retirado no se cuenta como error"
	assert (sint.rate, sint.readingMode, sint.numberMode, sint._emojiMode, sint._soundStyle) == (66, "1", "0", 0, 2)
	assert (sint.pauseMode, sint._sentencePauseMs, sint._commaPauseMs) == ("3", 800, 300)
	assert sint.aplicarPerfil({**perfil, "_pauses": "raro", "_digitsFrom": 6, "pauseMode": "2"}) == []
	assert (sint.numberMode, sint._longNumberDigits, sint.pauseMode) == ("3", 6, "2")
	assert not {"abbreviations", "_pauses", "_tremor"} & set(sint.obtenerPerfil())
	sin_errores(nvda)


# ── Listas que reúnen varios parámetros del motor ──────────────────────────


def test_lectura_del_texto_como_esta_escrito(sint, nvda):
	"""«1 GB» no se desarrolla si no se pide; «5 km» solo se deja como está en el modo literal."""

	def sonido(texto, lectura="1"):
		sint.readingMode = lectura
		return _directo(sint, sint._traducir([texto])[0])[0]

	assert sonido("1 GB", "0") == sonido("1 GB", "1") == sonido("uno ge be")
	assert sonido("1 GB", "2") == sonido("un gigabyte")
	assert sonido("5 km", "0") == sonido("cinco ka eme") != sonido("5 km", "1") == sonido("cinco kilómetros")
	sin_errores(nvda)


def test_numeros_largos_cifra_a_cifra(sint, nvda):
	def sonido(texto):
		return _directo(sint, sint._traducir([texto])[0])[0]

	cantidad, cifras = "dos mil veintiséis", "uno dos tres cuatro cinco seis"
	sint.numberMode = "3"
	assert sonido("2026") == sonido(cantidad) and sonido("123456") == sonido(cifras)
	sint._longNumberDigits = 7
	assert sonido("123456") != sonido(cifras)
	sint.numberMode = "0"
	sint._longNumberDigits = 5
	assert sonido("123456") != sonido(cifras), "el número de cifras solo cuenta con «Números largos»"
	assert list(sint.availableNumbermodes) == ["0", "1", "2", "3"]
	sin_errores(nvda)


def test_el_caracter_y_los_emojis_reunen_parametros_que_no_se_mezclan(sint):
	motor = sys.modules["synthDrivers._tiresias_motor"]

	def leer(*parametros):
		return tuple(sint._motor.leer(p) for p in parametros)

	for valor, esperado in ((1, (1, 0, 0)), (2, (0, 1, 0)), (3, (0, 0, 100)), (0, (0, 0, 0))):
		sint._soundStyle = valor
		assert leer(motor.P_AGUDOS_CLASICOS, motor.P_TRANSICIONES, motor.P_AGUDOS_EXTENDIDOS) == esperado and sint._soundStyle == valor
	for valor, esperado in ((0, (0, 0)), (1, (1, 0)), (2, (1, 1))):
		sint._emojiMode = str(valor)
		assert leer(motor.P_EMOJIS, motor.P_TONOS_PIEL) == esperado and sint._emojiMode == valor


def test_restablecer_fabrica(sint, nvda):
	sint.rate = 99
	sint.rateBoost = True
	sint.voice = "talos"
	sint.roughness = 80
	sint.pitch = 20
	sint.pauseMode = "2"
	sint.readingMode = "2"
	sint.numberMode = "3"
	sint._soundStyle = 1
	sint._commaPauseMs = 270
	sint.variant = "fr-FR"
	nvda.cambios_de_voz.clear()
	sint.restablecerFabrica()
	assert (sint.rate, sint.rateBoost, sint.voice, sint.roughness, sint.pitch) == (50, False, "tiresias", 0, 65)
	assert (sint.pauseMode, sint.readingMode, sint.numberMode, sint._soundStyle, sint._commaPauseMs) == ("0", "1", "0", 0, 150)
	assert sint.variant == "fr-FR", "el idioma no se toca"
	assert nvda.conf["speech"]["tiresias"]["rate"] == 50, "se guarda en la configuración"
	assert nvda.cambios_de_voz == ["tiresias"], "la voz se cambia con changeVoice, como hace NVDA"


def test_perfiles_obtener_y_aplicar(sint, nvda):
	sint.voice = "atlas"
	sint.rate = 81
	sint.variant = "en-GB"
	sint.pitch = 40
	sint.breathiness = 40
	sint.pauseMode = "1"
	sint._emojiMode = 1
	sint.numberMode = "1"
	perfil = sint.obtenerPerfil()
	assert set(perfil) == {a.id for a in sint.supportedSettings} - {"_settingsVersion"}
	assert all(isinstance(v, (bool, int, str)) for v in perfil.values())
	sint.restablecerFabrica()
	sint.variant = "es-ES"
	nvda.cambios_de_voz.clear()
	guardados = sint.guardados
	assert sint.aplicarPerfil(perfil) == []
	assert (sint.rate, sint.voice, sint.variant, sint.breathiness) == (81, "atlas", "en-GB", 40)
	assert sint.pitch == 40, "el tono del perfil se aplica después de la voz y no lo pisa el rasgo de la voz"
	assert sint._emojiMode == 1 and sint.numberMode == "1" and sint.pauseMode == "1"
	assert sint.obtenerPerfil() == perfil
	assert nvda.cambios_de_voz == ["atlas"] and sint.guardados == guardados + 1
	assert nvda.conf["speech"]["tiresias"]["rate"] == 81
	# Un perfil de otra versión o estropeado no rompe nada: lo que no vale se devuelve.
	rechazados = sint.aplicarPerfil(
		{"rate": 30, "ajusteDelFuturo": 1, "pitch": "alto", "voice": "nadie", "variant": "zz", "rateBoost": 1, "sampleRate": "123", "volume": True, "pauseMode": "9"},
	)
	assert sorted(rechazados) == ["ajusteDelFuturo", "pauseMode", "pitch", "rateBoost", "sampleRate", "variant", "voice", "volume"]
	assert sint.rate == 30 and sint.voice == "atlas" and sint.variant == "en-GB" and sint.pitch == 40
	assert sint.textoDeMuestra()
	sin_errores(nvda)


# ── Nada se importa de otros sintetizadores ────────────────────────────────

def test_no_se_importa_nada_de_otros_sintetizadores(nvda, monkeypatch):
	"""Aunque haya ajustes guardados de IBMTTS, Tiresias empieza con sus valores de fábrica."""
	otro = {
		"voice": "131072", "variant": "1", "pitch": "80", "inflection": "35", "volume": "95", "rgh": "20", "bth": "30",
		"rate": "71", "numberMode": "0", "ABRDICT": "False", "backquoteVoiceTags": "False",
	}
	nvda.nueva_configuracion({"speech": {"synth": "ibmeci", "ibmeci": dict(otro)}})
	modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	assert (sintetizador.rate, sintetizador.rateBoost, sintetizador.pitch, sintetizador.inflection) == (50, False, 65, 30)
	assert (sintetizador.volume, sintetizador.headSize, sintetizador.roughness, sintetizador.breathiness) == (92, 50, 0, 0)
	assert sintetizador.pauseMode == "0" and sintetizador.numberMode == "0" and sintetizador.readingMode == "1"
	assert nvda.datos["speech"]["ibmeci"] == otro, "la configuración del otro sintetizador ni se toca"
	for nombre in ("leer_ajustes_de_ibmtts", "SECCION_IBMTTS", "_DE_IBMTTS"):
		assert not hasattr(modulo, nombre), nombre
	for nombre in ("copiarDeIbmtts", "_aplicar_ajustes_de_ibmtts"):
		assert not hasattr(sintetizador, nombre), nombre
	assert not any("ibm" in mensaje.lower() for _nivel, mensaje in nvda.registro.mensajes)
	sintetizador.terminate()
	sin_errores(nvda)


def test_nvda_solo_guarda_lo_que_difiere_del_valor_por_defecto(nvda, monkeypatch):
	"""Como en NVDA real: lo que coincide con el valor por defecto declarado no se escribe en nvda.ini.

	Por eso el valor por defecto de cada ajuste tiene que ser el que deja el
	controlador recién creado: al volver a arrancar, lo no guardado se lee de ahí.
	"""
	_modulo, primero = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	guardado = nvda.datos["speech"]["tiresias"]
	assert "rate" not in guardado and "pauseMode" not in guardado and "sampleRate" not in guardado
	assert guardado["_settingsVersion"] == 3 and guardado["voice"] == "tiresias"
	iniciales = primero.obtenerPerfil()
	sys.modules["synthDriverHandler"].setSynth(None)
	nvda.reiniciar_configuracion()
	_modulo, segundo = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	assert segundo.obtenerPerfil() == iniciales, "tras reiniciar NVDA, los mismos valores iniciales"
	segundo.terminate()
	sin_errores(nvda)


# ── Pausas, medidas con la DLL real ────────────────────────────────────────

def _muestras_de(sintetizador, texto):
	motor = sys.modules["synthDrivers._tiresias_motor"]
	datos = bytearray()

	def retorno(_u, tipo, muestras, cantidad, _marca):
		if tipo == motor.TRS_AUDIO:
			datos.extend(ctypes.string_at(muestras, cantidad * 2))
		return 0

	assert sintetizador._motor.sintetizar(texto, motor.TipoRetorno(retorno)) == 0
	return array.array("h", bytes(datos))


def _silencio_final_ms(muestras, frecuencia=11025):
	fin = len(muestras)
	while fin > 0 and abs(muestras[fin - 1]) < 40:
		fin -= 1
	return (len(muestras) - fin) * 1000 / frecuencia


def test_pausas_medidas_con_la_dll_real(sint, nvda, medidas):
	"""Con «Acortar todas», entre dos frases queda una separación muy breve y nada al final."""
	modulo = sys.modules["synthDrivers.tiresias"]
	motor = sys.modules["synthDrivers._tiresias_motor"]
	frases = "La casa es grande. El perro come pan."
	comas = "La casa es grande, el perro come pan."
	lineas = []
	for velocidad in (9, 55):
		sint.rate = velocidad
		del_motor = sint._motor.leer(motor.P_VELOCIDAD)
		# Referencia sin ninguna pausa de puntuación: lo que dura de más cada modo es su pausa.
		sint.pauseMode = "3"
		sint._sentencePauseMs = sint._commaPauseMs = 0
		sin_pausa = {texto: len(_muestras_de(sint, texto)) for texto in (frases, comas)}
		sint._sentencePauseMs, sint._commaPauseMs = 800, 300
		pausa = {}
		final = {}
		for modo in ("0", "1", "2", "3"):
			sint.pauseMode = modo
			for nombre, texto in (("frase", frases), ("coma", comas)):
				muestras = _muestras_de(sint, texto)
				pausa[modo, nombre] = (len(muestras) - sin_pausa[texto]) * 1000 / 11025
				final[modo, nombre] = _silencio_final_ms(muestras)
		lineas.append(
			f"Pausas a velocidad {velocidad} de NVDA ({del_motor} del motor): "
			+ "; ".join(f"modo {m}: tras punto {pausa[m, 'frase']:.0f} ms, tras coma {pausa[m, 'coma']:.0f} ms, al final {final[m, 'frase']:.0f} ms" for m in ("0", "1", "2")),
		)
		# El motor acaba cada frase con una cola de pocos milisegundos; no una pausa.
		assert all(valor < 20 for valor in final.values()), f"el motor no deja silencio al final: {final}"
		assert pausa["0", "frase"] == pausa["1", "frase"] and pausa["0", "coma"] == pausa["1", "coma"]
		assert pausa["2", "frase"] < pausa["1", "frase"] / 5, "acortar todas: mucho menos que la pausa natural"
		assert 0 < pausa["2", "coma"] < pausa["2", "frase"], "tras coma, menos que tras punto"
		if velocidad == 9:
			# Ritmo normal del motor (velocidad 50): las cifras de referencia.
			assert del_motor == 50
			assert 20 <= pausa["2", "frase"] <= 40, pausa
			assert pausa["2", "coma"] < 20, pausa
			assert 330 < pausa["1", "frase"] < 430 and 140 < pausa["1", "coma"] < 200, pausa
			assert 740 < pausa["3", "frase"] < 830 and 280 < pausa["3", "coma"] < 350, f"personalizadas, en ms: {pausa}"
		else:
			assert pausa["2", "frase"] < 15, "a la velocidad de uso real la separación es mínima"
	medidas.extend(lineas)
	# Las pausas propias solo cuentan con «Personalizadas».
	sint._sentencePauseMs = 1000
	for modo, esperado in (("0", 50), ("1", 50), ("2", modulo.PAUSA_CORTA_FRASE), ("3", 125)):
		sint.pauseMode = modo
		assert sint._sentencePauseMs == 1000 and sint._motor.leer(motor.P_PAUSA_FRASE) == esperado, modo
	sin_errores(nvda)


def test_pausa_final_solo_si_no_se_acorta(sint, nvda, ordenes, medidas):
	"""Lo que llega al reproductor: silencio tras el texto solo con «No acortar» y con «Personalizadas»."""
	testigo = Testigo(nvda)
	sint.rate = 9
	reproductor = ReproductorFalso.instancias[-1]
	entregas: list[bytes] = []
	original = ReproductorFalso.feed

	def feed(self, data, size=None, onDone=None):  # noqa: N803
		if data:
			entregas.append(data)
		return original(self, data, size, onDone)

	ReproductorFalso.feed = feed
	try:
		final = {}
		for modo in ("0", "1", "2"):
			sint.pauseMode = modo
			entregas.clear()
			sint.speak(["Hola mundo.", ordenes.IndexCommand(int(modo) + 1)])
			assert testigo.esperar_fin(10)
			final[modo] = _silencio_final_ms(array.array("h", b"".join(entregas)))
		sint.pauseMode = "3"
		sint._sentencePauseMs = 800
		entregas.clear()
		sint.speak(["Hola mundo.", ordenes.IndexCommand(8)])
		assert testigo.esperar_fin(10)
		final["3"] = _silencio_final_ms(array.array("h", b"".join(entregas)))
		sint.pauseMode = "0"
		entregas.clear()
		sint.speak(["Hola mundo", ordenes.IndexCommand(9)])
		assert testigo.esperar_fin(10)
		sin_puntuacion = _silencio_final_ms(array.array("h", b"".join(entregas)))
	finally:
		ReproductorFalso.feed = original
	assert 330 < final["0"] < 430 and 730 < final["3"] < 830, final
	assert final["1"] < 10 and final["2"] < 10, final
	assert sin_puntuacion < 10, "sin signo de puntuación al final no hay pausa que añadir"
	assert testigo.resumen() == [1, "fin", 2, "fin", 3, "fin", 8, "fin", 9, "fin"]
	assert reproductor is ReproductorFalso.instancias[-1]
	medidas.append(f"Silencio al final del texto entregado al reproductor: no acortar {final['0']:.0f} ms; acortar al final {final['1']:.0f} ms; acortar todas {final['2']:.0f} ms.")
	# La pausa final se puede cancelar.
	ReproductorFalso.tiempo_real = True
	sint.rate = 0
	sint.pauseMode = "3"
	sint._sentencePauseMs = 1600
	sint.speak(["Fin.", ordenes.IndexCommand(20)])
	limite = time.perf_counter() + 5
	while testigo.resumen()[-1] != 20 and time.perf_counter() < limite:
		time.sleep(0.01)
	time.sleep(0.2)
	assert sint._frase is not None, "sigue en la pausa final"
	t0 = time.perf_counter()
	sint.cancel()
	esperar_reposo(sint)
	assert time.perf_counter() - t0 < 0.3, "cancelar corta también la pausa final"
	assert testigo.resumen()[-1] == 20, "el índice sonó; el fin no se avisa tras cancelar"
	sin_errores(nvda)


# ── Traducción de la secuencia ─────────────────────────────────────────────

def test_limpieza_del_texto(sint):
	modulo = sys.modules["synthDrivers.tiresias"]
	sucio = "a\x1b{i=9}b\tc\nd\x00e\x7ff\x85g\ud800h ñ€😀"
	limpio = modulo.limpiar_texto(sucio)
	assert "\x1b" not in limpio and "\x00" not in limpio and "\ud800" not in limpio
	assert limpio == "a {i=9}b c\nd e f g h ñ€😀", "el salto de línea se conserva: el motor hace una pausa"
	assert modulo.limpiar_texto("a\r\nb") == "a\n\nb"


def test_traduccion_de_ordenes(sint, ordenes):
	texto, indices = sint._traducir(
		[
			"Hola\x1b ",
			ordenes.IndexCommand(1),
			ordenes.CharacterModeCommand(True),
			"abc",
			ordenes.CharacterModeCommand(False),
			ordenes.BreakCommand(250),
			ordenes.BreakCommand(99999),
			ordenes.LangChangeCommand("en"),
			"hello",
			ordenes.LangChangeCommand(None),
			ordenes.IndexCommand(2),
			ordenes.PhonemeCommand("a"),
			ordenes.PhonemeCommand("b", text="be\x1b"),
		],
	)
	assert indices == [1, 2]
	assert texto == (
		f"Hola  {ESC}{{i=1}}{ESC}{{c=1}}abc{ESC}{{c=0}}{ESC}{{p=250}}{ESC}{{p=10000}}"
		f"{ESC}{{l=en}}hello{ESC}{{l=}}{ESC}{{i=2}}be "
	)


def test_letra_sola_como_palabra(sint, ordenes):
	"""Al escribir por palabras, la «y» es la conjunción; por caracteres, «i griega»."""
	marca = ordenes.IndexCommand(1)

	def texto(*secuencia):
		return sint._traducir([*secuencia, marca])[0]

	assert texto("y  ") == f"{ESC}{{c=0}}y  {ESC}{{i=1}}"
	caracter = texto(ordenes.CharacterModeCommand(True), "y", ordenes.CharacterModeCommand(False))
	assert caracter == f"{ESC}{{c=1}}y{ESC}{{c=0}}{ESC}{{i=1}}"
	assert texto("pan y vino  ") == f"pan y vino  {ESC}{{i=1}}"
	assert texto("5  ") == f"5  {ESC}{{i=1}}"
	seccion = sys.modules["config"].conf["speech"][sint.name]
	antes = seccion["useSpellingFunctionality"]
	seccion["useSpellingFunctionality"] = False
	try:
		assert texto("y  ") == f"y  {ESC}{{i=1}}", "sin aviso de NVDA, se dice el nombre"
	finally:
		seccion["useSpellingFunctionality"] = antes


def test_cambio_de_idioma(sint, ordenes):
	def codigo(idioma):
		return sint._traducir([ordenes.LangChangeCommand(idioma)])[0]

	assert codigo("en_GB") == f"{ESC}{{l=en-GB}}"
	assert codigo("pt") == f"{ESC}{{l=pt}}"
	assert codigo("zz") == f"{ESC}{{l=}}", "idioma no disponible: se queda en el de la voz"
	assert codigo("ja_JP") == f"{ESC}{{l=}}"
	assert codigo("es") == f"{ESC}{{l=}}", "mismo idioma que la voz: no cambia de variante"
	assert codigo("es_ES") == f"{ESC}{{l=}}"
	assert codigo("es_MX") == f"{ESC}{{l=es-MX}}", "otra región pedida de forma expresa"
	assert codigo("en}\x1b{i=5") == f"{ESC}{{l=}}", "un código con caracteres raros no inyecta órdenes"
	sint.variant = "es-MX"
	assert codigo("es") == f"{ESC}{{l=}}"
	assert codigo("es_ES") == f"{ESC}{{l=es-ES}}"


def test_prosodia_relativa_con_la_curva_del_motor(sint, ordenes):
	modulo = sys.modules["synthDrivers.tiresias"]

	def uno(orden):
		return sint._traducir([orden])[0]

	def hz(tono):
		x = max(0.0, min(100.0, tono)) / 100.0
		p = 0.0
		for c in (1.21735, -3.30517, 2.01719, 0.85324, 1.03848, 0.53545):
			p = (p + c) * x
		return 40 * math.exp(p)

	# Tono: el deslizador es el tono absoluto del motor; cociente de tono_hz (voces.rs). Mayúsculas: +30.
	assert sint.pitch == 65
	assert uno(ordenes.PitchCommand(offset=30)) == f"{ESC}{{t={round(100 * hz(95) / hz(65))}}}"
	assert uno(ordenes.PitchCommand()) == f"{ESC}{{t=100}}"
	assert uno(ordenes.PitchCommand(multiplier=0.5)) == f"{ESC}{{t={round(100 * hz(32) / hz(65))}}}"
	assert 250 < modulo.porcentaje_tono(95, 65) < 350 and 30 < modulo.porcentaje_tono(35, 65) < 70
	# Velocidad: cada punto de NVDA son 1,16 del motor y el ritmo es e^((v − 50) · 0,0202).
	assert uno(ordenes.RateCommand(offset=40)) == f"{ESC}{{v={round(100 * modulo.ritmo(40 + 0.9 * 116) / modulo.ritmo(40 + 0.5 * 116))}}}" == f"{ESC}{{v=244}}"
	assert uno(ordenes.RateCommand(offset=-20)) == f"{ESC}{{v=63}}"
	assert uno(ordenes.RateCommand(multiplier=0.5)) == f"{ESC}{{v={round(100 * math.exp(-25 * 1.16 * 0.0202))}}}"
	assert uno(ordenes.RateCommand()) == f"{ESC}{{v=100}}"
	sint.rateBoost = True
	assert uno(ordenes.RateCommand(offset=10)) == f"{ESC}{{v={round(100 * modulo.ritmo(1.6 * (40 + 0.6 * 116)) / modulo.ritmo(1.6 * (40 + 0.5 * 116)))}}}", "con potenciador, cada punto vale 1,6 veces más"
	sint.rateBoost = False
	# Volumen: con la misma escala que el motor (`voces::ganancia`).
	assert uno(ordenes.VolumeCommand(multiplier=0.5)) == f"{ESC}{{g=15}}"
	assert uno(ordenes.VolumeCommand(offset=-46)) == f"{ESC}{{g=15}}"
	assert [round(100 * modulo._ganancia(v)) for v in (0, 80, 92, 100)] == [0, 49, 100, 200]
	assert uno(ordenes.VolumeCommand()) == f"{ESC}{{g=100}}"
	# Límites del motor.
	assert modulo.porcentaje_tono(1000, 50) == 400 and modulo.porcentaje_tono(-1000, 50) == round(100 * 40 / hz(50))
	assert modulo.porcentaje_tono(100, 0) == 400 and modulo.porcentaje_tono(0, 100) == 25
	assert modulo.porcentaje_velocidad(1000, 50) == 600 and modulo.porcentaje_velocidad(-1000, 50) == 20
	assert modulo.porcentaje_volumen(500, 50) == 150 and modulo.porcentaje_volumen(50, 0) == 100
	assert modulo.porcentaje_volumen(-5, 50) == 0


def test_la_curva_coincide_con_la_del_motor_medida(sint, ordenes):
	"""Comprobación REAL: la orden relativa debe durar lo mismo que subir la velocidad 40 puntos."""
	motor = sys.modules["synthDrivers._tiresias_motor"]

	def duracion(texto):
		total = 0

		def retorno(_u, tipo, _m, cantidad, _marca):
			nonlocal total
			if tipo == motor.TRS_AUDIO:
				total += cantidad
			return 0

		assert sint._motor.sintetizar(texto, motor.TipoRetorno(retorno)) == 0
		return total

	frase = "la casa de la pradera tiene ventanas grandes"
	relativa = duracion(sint._traducir([ordenes.RateCommand(offset=40), frase])[0])
	sint.rate = 90
	absoluta = duracion(frase)
	sint.rate = 50
	normal = duracion(frase)
	assert abs(relativa - absoluta) / absoluta < 0.03, (relativa, absoluta)
	assert normal / absoluta > 1.4, "subir la velocidad acorta la frase"


# ── Hablar: sonido, índices y fin ──────────────────────────────────────────

def test_speak_no_bloquea_y_entrega_sonido_indices_y_fin(sint, nvda, ordenes, medidas):
	testigo = Testigo(nvda)
	ReproductorFalso.tiempo_real = True
	secuencia = ["Hola mundo, ", ordenes.IndexCommand(1), "esto es una prueba. ", ordenes.IndexCommand(2), "Fin.", ordenes.IndexCommand(3)]
	_sonido, marcas = _directo(sint, sint._traducir(secuencia)[0])
	suena_en = {marca: posicion / 2 / 11025 for marca, posicion in marcas}
	t0 = time.perf_counter()
	sint.speak(secuencia)
	tardo = (time.perf_counter() - t0) * 1000
	assert tardo < 20, f"speak tardó {tardo:.1f} ms: no debe sintetizar en el hilo de NVDA"
	assert testigo.esperar_fin(15)
	assert testigo.resumen() == [1, 2, 3, "fin"]
	reproductor = ReproductorFalso.instancias[-1]
	assert (reproductor.channels, reproductor.samplesPerSec, reproductor.bitsPerSample) == (1, 11025, 16)
	assert reproductor.outputDevice == "default"
	modulo = sys.modules["synthDrivers.tiresias"]
	entregas = [e for e in reproductor.eventos if e[0] == "feed"]
	assert len(entregas) > 10 and reproductor.nombres()[-1] == "idle"
	hilos = {e[3] for e in entregas} | {e[3] for e in testigo.eventos}
	assert hilos == {"synthDrivers.tiresias.sintesis"}, "todo ocurre en el hilo de síntesis propio"
	mayor = max(e[1] for e in entregas) / 2 / 11025 * 1000
	# Un lote es LOTE_MS más, como mucho, un bloque del motor (hoy de unos 10 ms; se admiten hasta 120).
	assert mayor <= modulo.LOTE_MS + 120, "un lote es LOTE_MS más, como mucho, un bloque del motor"
	# Los índices salen cuando el reproductor llega a ese punto, no antes:
	# el 1 tras «Hola mundo,» y el fin tras todo el sonido.
	duracion = reproductor.bytes_entregados / 2 / 11025
	instante = {e[1] if e[0] == "indice" else "fin": e[2] - t0 for e in testigo.eventos}
	assert 0.1 < suena_en[1] < suena_en[2] < suena_en[3] <= duracion
	assert instante[1] < instante[2] < instante[3] <= instante["fin"]
	# Si falla, el mensaje dice qué más estaba pasando en el proceso.
	t1 = time.perf_counter()
	threading.Event().wait(0.045)
	contexto = f"hilos vivos: {sorted(h.name for h in threading.enumerate())}; una espera de 45 ms dura {(time.perf_counter() - t1) * 1000:.1f} ms"
	for indice in (1, 2, 3):
		assert instante[indice] >= suena_en[indice] * 0.95, f"el índice {indice} se avisó antes de sonar lo que lo precede"
		assert instante[indice] <= suena_en[indice] + 0.25, f"el índice {indice} se avisó tarde ({contexto})"
	assert instante["fin"] > duracion * 0.9, "el fin se avisa cuando ha sonado todo"
	primera = next(i for i, e in enumerate(reproductor.eventos) if e[0] == "feed")
	medidas.append(f"Controlador: speak() vuelve en {tardo:.3f} ms; frase de {duracion:.2f} s en {len(entregas)} entregas (mayor: {mayor:.1f} ms).")
	assert primera == 0
	sin_errores(nvda)


def test_primer_bloque_llega_enseguida(sint, nvda, medidas):
	testigo = Testigo(nvda)
	llegada = []
	original = ReproductorFalso.feed

	def feed(self, data, size=None, onDone=None):  # noqa: N803
		if not llegada and data:
			llegada.append(time.perf_counter())
		return original(self, data, size, onDone)

	ReproductorFalso.feed = feed
	try:
		tiempos = []
		for _ in range(20):
			llegada.clear()
			t0 = time.perf_counter()
			sint.speak(["a"])
			assert testigo.esperar_fin(5)
			tiempos.append((llegada[0] - t0) * 1000)
	finally:
		ReproductorFalso.feed = original
	medidas.append(f"Controlador: speak() → primer bloque en el reproductor: mediana {statistics.median(tiempos):.2f} ms, máximo {max(tiempos):.2f} ms (20 repeticiones).")
	assert statistics.median(tiempos) < 20


def _directo(sintetizador, texto):
	"""Lo que entrega el motor para un texto ya traducido: el sonido y la posición, en bytes, de cada marca."""
	motor = sys.modules["synthDrivers._tiresias_motor"]
	datos = bytearray()
	marcas = []

	def retorno(_u, tipo, muestras, cantidad, marca):
		if tipo == motor.TRS_AUDIO:
			datos.extend(ctypes.string_at(muestras, cantidad * 2))
		elif tipo == motor.TRS_MARCA:
			marcas.append((marca, len(datos)))
		return 0

	assert sintetizador._motor.sintetizar(texto, motor.TipoRetorno(retorno)) == 0
	return bytes(datos), marcas


def test_el_sonido_se_entrega_en_lotes_sin_perder_ni_desordenar_nada(sint, nvda, ordenes, medidas):
	"""El reproductor recibe trozos de LOTE_MS (no bloques de 10 ms) y exactamente el sonido del motor.

	Con trozos diminutos el reproductor de NVDA empieza a sonar con el búfer casi
	vacío y puede quedarse sin sonido a mitad de una onda: un chasquido.
	"""
	modulo = sys.modules["synthDrivers.tiresias"]
	sint.pauseMode = "2"  # sin silencio añadido al final: lo entregado es justo lo del motor
	secuencia = [
		"Hola mundo, ", ordenes.IndexCommand(1), "esto es una prueba larga para llenar varios lotes de sonido. ",
		ordenes.IndexCommand(2), "Fin", ordenes.IndexCommand(3),
	]
	texto, _indices = sint._traducir(secuencia)
	esperado, marcas = _directo(sint, texto)
	ReproductorFalso.capturar = True
	testigo = Testigo(nvda)
	sint.speak(secuencia)
	assert testigo.esperar_fin(10)
	reproductor = ReproductorFalso.instancias[-1]
	assert bytes(reproductor.sonido) == esperado, "ni una muestra de más, de menos o fuera de sitio"
	lote, primero = sint._bytes_lote, sint._bytes_primer_trozo
	assert lote == 2 * (11025 * modulo.LOTE_MS // 1000) and primero == 2 * (11025 * modulo.PRIMER_TROZO_MS // 1000)
	assert 30 < modulo.LOTE_MS <= 100 and 0 < modulo.PRIMER_TROZO_MS <= modulo.LOTE_MS
	entregas = reproductor.entregas()
	tamanos = [tamano for tamano, _con_aviso, _hilo in entregas]
	assert tamanos[0] >= primero, "el primer trozo da margen al reproductor para empezar a sonar"
	assert max(tamanos) <= lote + 2 * (11025 * 70 // 1000), "un lote es LOTE_MS más, como mucho, un bloque del motor"
	assert len(entregas) <= len(esperado) // lote + 2 * len(marcas) + 1, "pocas entregas: no una por bloque"
	# Cada índice va pegado al sonido que lo precede, en el byte exacto donde el motor puso la marca.
	assert [marca for marca, _posicion in marcas] == [1, 2, 3]
	assert reproductor.marcas == [posicion for _marca, posicion in marcas]
	assert testigo.resumen() == [1, 2, 3, "fin"] and reproductor.nombres()[-1] == "idle"
	medidas.append(
		f"Controlador: {len(esperado) / 2 / 11025:.2f} s de voz en {len(entregas)} entregas al reproductor "
		f"(lotes de {modulo.LOTE_MS} ms; antes, una por cada bloque de 10 ms).",
	)
	sin_errores(nvda)


def test_una_marca_en_los_primeros_milisegundos_no_parte_el_primer_trozo(sint, nvda):
	"""El índice se avisa con el sonido que lo precede, nunca antes; al empezar, como mucho PRIMER_TROZO_MS tarde."""
	modulo = sys.modules["synthDrivers.tiresias"]
	testigo = Testigo(nvda)
	reproductor = ReproductorFalso.instancias[-1]
	ReproductorFalso.capturar = True
	sint._bytes_lote, sint._bytes_primer_trozo = 2204, 1322
	sonido = bytes(range(256)) * 16  # 4096 bytes reconocibles
	frase = modulo._Frase(sint._generacion, "", [1, 2, 3, 4])
	frase.con_audio = True
	frase.pendiente = bytearray(sonido)
	# Dos marcas a los 100 bytes (2 ms) del principio, otra en medio y otra justo al final.
	frase.cortes = [(100, 1), (100, 2), (3000, 3), (4096, 4)]
	assert sint._entregar(frase) == 0
	assert [(tamano, con_aviso) for tamano, con_aviso, _hilo in reproductor.entregas()] == [(1322, True), (1678, True), (1096, True)]
	assert reproductor.marcas == [1322, 3000, 4096] and bytes(reproductor.sonido) == sonido
	assert testigo.resumen() == [1, 2, 3], "cada índice se avisa cuando ha sonado su trozo; el 4 aún espera"
	# El siguiente lote de la misma frase ya no es el primero: se corta donde cae la marca.
	frase.indices.append(5)
	frase.pendiente = bytearray(sonido[:2204])
	frase.cortes = [(10, 5)]
	assert sint._entregar(frase) == 0
	assert [(tamano, con_aviso) for tamano, con_aviso, _hilo in reproductor.entregas()][3:] == [(10, True), (2194, False)]
	reproductor.idle()
	assert testigo.resumen() == [1, 2, 3, 4, 5]
	assert not frase.pendiente and not frase.cortes
	sin_errores(nvda)


def test_cancelar_a_mitad_de_un_lote_no_entrega_nada_despues(sint, nvda, ordenes):
	testigo = Testigo(nvda)
	ReproductorFalso.tiempo_real = True
	sint.speak(["Esta es una frase larga, que tarda varios segundos en sonar entera, de principio a fin. ", ordenes.IndexCommand(1)])
	reproductor = ReproductorFalso.instancias[-1]
	limite = time.perf_counter() + 5
	while len(reproductor.entregas()) < 2 and time.perf_counter() < limite:
		time.sleep(0.002)
	sint.cancel()
	esperar_reposo(sint)
	nombres = reproductor.nombres()
	assert "stop" in nombres
	ultima_parada = len(nombres) - 1 - nombres[::-1].index("stop")
	assert "feed" not in nombres[ultima_parada:], "tras la última parada no llega más sonido"
	assert testigo.resumen() == [], "ni índices ni fin de una frase cancelada"
	# Y la siguiente frase suena entera y avisa de su fin.
	ReproductorFalso.tiempo_real = False
	sint.speak(["Otra.", ordenes.IndexCommand(7)])
	assert testigo.esperar_fin(10)
	assert testigo.resumen() == [7, "fin"]
	sin_errores(nvda)


def test_indice_antes_de_cualquier_sonido_y_secuencia_vacia(sint, nvda, ordenes):
	testigo = Testigo(nvda)
	sint.speak([])
	assert testigo.esperar_fin(5)
	sint.speak([""])
	assert testigo.esperar_fin(5)
	sint.speak([ordenes.IndexCommand(5)])
	assert testigo.esperar_fin(5)
	sint.speak([ordenes.IndexCommand(6), "   ", ordenes.IndexCommand(7)])
	assert testigo.esperar_fin(5)
	sint.speak([ordenes.IndexCommand(8), "hola", ordenes.IndexCommand(9)])
	assert testigo.esperar_fin(5)
	assert testigo.resumen() == ["fin", "fin", 5, "fin", 6, 7, "fin", 8, 9, "fin"]
	sin_errores(nvda)


def test_varias_frases_encoladas_un_fin_por_speak(sint, nvda, ordenes):
	testigo = Testigo(nvda)
	for numero in range(1, 6):
		sint.speak([f"frase {numero}", ordenes.IndexCommand(numero)])
	for _ in range(5):
		assert testigo.esperar_fin(10)
	esperar_reposo(sint)
	assert testigo.resumen() == [1, "fin", 2, "fin", 3, "fin", 4, "fin", 5, "fin"]


def test_modo_caracter_idioma_tono_y_pausa_suenan(sint, nvda, ordenes):
	"""Secuencias con todas las órdenes admitidas: llegan al motor y este responde."""
	testigo = Testigo(nvda)

	def bytes_de(secuencia):
		reproductor = ReproductorFalso.instancias[-1]
		antes = reproductor.bytes_entregados
		sint.speak(secuencia)
		assert testigo.esperar_fin(10)
		return reproductor.bytes_entregados - antes

	base = bytes_de(["abc"])
	deletreado = bytes_de([ordenes.CharacterModeCommand(True), "abc", ordenes.CharacterModeCommand(False)])
	assert deletreado > base * 1.3, "en modo carácter se dice letra a letra"
	con_pausa = bytes_de(["abc", ordenes.BreakCommand(500), "abc"])
	sin_pausa = bytes_de(["abc", "abc"])
	assert (con_pausa - sin_pausa) / 2 / 11025 > 0.2, "BreakCommand añade silencio"
	rapido = bytes_de([ordenes.RateCommand(offset=40), "una frase de prueba algo larga"])
	normal = bytes_de(["una frase de prueba algo larga"])
	assert rapido < normal * 0.65
	assert bytes_de([ordenes.PitchCommand(offset=30), "A", ordenes.PitchCommand()]) > 0
	assert bytes_de([ordenes.VolumeCommand(multiplier=0.5), "hola"]) > 0
	assert bytes_de([ordenes.LangChangeCommand("en"), "hello world", ordenes.LangChangeCommand(None), "hola", ordenes.IndexCommand(3)]) > 0
	assert bytes_de([ordenes.LangChangeCommand("zz"), "hola"]) > 0
	assert testigo.resumen().count("fin") == 10 and 3 in testigo.resumen()
	sin_errores(nvda)


def test_cambio_de_frecuencia_y_de_dispositivo_recrea_el_reproductor(sint, nvda):
	testigo = Testigo(nvda)
	sint.speak(["uno"])
	assert testigo.esperar_fin(5)
	primero = ReproductorFalso.instancias[-1]
	sint.sampleRate = "44100"
	sint.speak(["dos"])
	assert testigo.esperar_fin(5)
	segundo = ReproductorFalso.instancias[-1]
	assert segundo is not primero and segundo.samplesPerSec == 44100 and primero.cerrado
	nvda.conf["audio"]["outputDevice"] = "{otro-dispositivo}"
	sint.speak(["tres"])
	assert testigo.esperar_fin(5)
	tercero = ReproductorFalso.instancias[-1]
	assert tercero is not segundo and tercero.outputDevice == "{otro-dispositivo}" and segundo.cerrado
	sint.speak(["cuatro"])
	assert testigo.esperar_fin(5)
	assert ReproductorFalso.instancias[-1] is tercero, "sin cambios no se recrea"


def test_sin_dispositivo_de_sonido_no_se_cuelga(nvda, monkeypatch, ordenes):
	ReproductorFalso.fallar_al_crear = True
	modulo = nvda_falso.cargar_controlador(monkeypatch, nvda)
	sintetizador = modulo.SynthDriver()
	nvda.sintetizador = sintetizador
	sintetizador.initSettings()
	testigo = Testigo(nvda)
	sintetizador.speak(["hola", ordenes.IndexCommand(1)])
	assert testigo.esperar_fin(5), "sin sonido, NVDA recibe igualmente índices y fin"
	assert testigo.resumen() == [1, "fin"]
	ReproductorFalso.fallar_al_crear = False
	sintetizador.speak(["hola", ordenes.IndexCommand(2)])
	assert testigo.esperar_fin(5)
	assert ReproductorFalso.instancias and ReproductorFalso.instancias[-1].bytes_entregados > 0, "se recupera solo"
	sin_errores(nvda)


def test_una_excepcion_en_el_hilo_se_registra_y_no_lo_mata(sint, nvda, ordenes):
	testigo = Testigo(nvda)
	original = ReproductorFalso.feed
	fallos = []

	def feed_roto(self, data, size=None, onDone=None):  # noqa: N803
		if not fallos:
			fallos.append(1)
			raise RuntimeError("fallo simulado del reproductor")
		return original(self, data, size, onDone)

	ReproductorFalso.feed = feed_roto
	try:
		sint.speak(["hola", ordenes.IndexCommand(1)])
		assert testigo.esperar_fin(5), "aun con el fallo, NVDA recibe el fin"
		sint.speak(["adiós", ordenes.IndexCommand(2)])
		assert testigo.esperar_fin(5)
	finally:
		ReproductorFalso.feed = original
	assert testigo.resumen() == [1, "fin", 2, "fin"]
	assert len(nvda.registro.de_nivel("error")) == 1
	assert sint._hilo.is_alive()


def test_un_manejador_de_nvda_que_falla_no_duplica_el_fin(sint, nvda, ordenes):
	testigo = Testigo(nvda)
	veces = []

	def manejador_roto(synth=None):
		veces.append(1)
		if len(veces) == 1:
			raise RuntimeError("manejador roto")

	nvda.fin.register(manejador_roto)
	sint.speak(["hola"])
	sint.speak(["adiós"])
	assert testigo.esperar_fin(5) and testigo.esperar_fin(5)
	esperar_reposo(sint)
	assert testigo.cuenta_fines() == 2 and len(veces) == 2


# ── Cancelar, pausar y terminar ────────────────────────────────────────────

def test_cancel_corta_al_instante_y_no_avisa_del_fin(sint, nvda, ordenes, medidas):
	testigo = Testigo(nvda)
	ReproductorFalso.tiempo_real = True
	largo = "Esta frase es larga para que dé tiempo a cancelarla a la mitad. " * 30
	duraciones, reposos = [], []
	for vuelta in range(15):
		sint.speak([ordenes.IndexCommand(100 + vuelta), largo, ordenes.IndexCommand(900 + vuelta)])
		time.sleep(0.12)
		reproductor = ReproductorFalso.instancias[-1]
		assert reproductor.bytes_entregados > 0
		t0 = time.perf_counter()
		sint.cancel()
		t1 = time.perf_counter()
		esperar_fin_de_frase = time.perf_counter() + 2
		while sint._frase is not None and time.perf_counter() < esperar_fin_de_frase:
			time.sleep(0.0002)
		t2 = time.perf_counter()
		assert sint._frase is None
		duraciones.append((t1 - t0) * 1000)
		reposos.append((t2 - t0) * 1000)
		esperar_reposo(sint)
		assert reproductor.bytes_tras_parada == 0, "no queda sonido viejo tras la parada"
		assert "stop" in reproductor.nombres()
	time.sleep(0.2)
	resumen = testigo.resumen()
	assert "fin" not in resumen, "tras cancel no se avisa synthDoneSpeaking"
	assert all(indice < 900 for indice in resumen), "no se avisan índices que no llegaron a sonar"
	assert resumen == [100 + v for v in range(15)]
	medidas.append(
		f"Controlador: cancel() vuelve en {statistics.median(duraciones):.3f} ms de mediana (máximo {max(duraciones):.3f} ms); "
		f"el hilo de síntesis suelta la frase a los {statistics.median(reposos):.2f} ms de mediana "
		f"(máximo {max(reposos):.2f} ms) en {len(reposos)} cancelaciones a mitad de frase.",
	)
	assert max(duraciones) < 50 and max(reposos) < 100
	# Tras cancelar se puede seguir hablando con normalidad.
	ReproductorFalso.tiempo_real = False
	sint.speak(["hola", ordenes.IndexCommand(1)])
	assert testigo.esperar_fin(5)
	assert testigo.resumen()[-2:] == [1, "fin"]
	sin_errores(nvda)


def test_cancel_vacia_la_cola(sint, nvda, ordenes):
	testigo = Testigo(nvda)
	ReproductorFalso.tiempo_real = True
	for numero in range(20):
		sint.speak([f"frase número {numero} bastante larga para que tarde", ordenes.IndexCommand(numero)])
	time.sleep(0.05)
	sint.cancel()
	esperar_reposo(sint)
	time.sleep(0.2)
	assert "fin" not in testigo.resumen() and testigo.resumen() == []
	assert sint._cola.empty()


def test_rafaga_de_200_speak_y_cancel(sint, nvda, ordenes, medidas):
	testigo = Testigo(nvda)
	ReproductorFalso.tiempo_real = True
	t0 = time.perf_counter()
	for numero in range(200):
		sint.speak([f"tecla {numero} con algo de texto detrás", ordenes.IndexCommand(numero)])
		if numero % 3 == 0:
			time.sleep(0.003)
		sint.cancel()
	rafaga = time.perf_counter() - t0
	sint.speak(["final", ordenes.IndexCommand(1000)])
	assert testigo.esperar_fin(10), "tras la ráfaga el controlador sigue vivo"
	esperar_reposo(sint)
	resumen = testigo.resumen()
	assert resumen.count("fin") == 1 and resumen[-2:] == [1000, "fin"]
	assert sint._hilo.is_alive()
	sin_errores(nvda)
	medidas.append(f"Controlador: ráfaga de 200 speak+cancel en {rafaga * 1000:.0f} ms ({rafaga * 5:.2f} ms por par), sin bloqueos ni errores.")


def test_rafaga_desde_dos_hilos_no_bloquea(sint, nvda, ordenes):
	"""Más duro que el uso real: cancel y speak a la vez desde dos hilos."""
	testigo = Testigo(nvda)

	def trabajo(base):
		for numero in range(150):
			sint.speak([f"texto {numero}", ordenes.IndexCommand(base + numero)])
			sint.cancel()

	hilos = [threading.Thread(target=trabajo, args=(base,)) for base in (0, 10000)]
	for hilo in hilos:
		hilo.start()
	for hilo in hilos:
		hilo.join(20)
		assert not hilo.is_alive(), "interbloqueo"
	sint.cancel()
	esperar_reposo(sint)
	sint.speak(["final"])
	assert testigo.esperar_fin(10)
	sin_errores(nvda)


def test_pausa(sint, nvda):
	testigo = Testigo(nvda)
	sint.speak(["hola"])
	assert testigo.esperar_fin(5)
	sint.pause(True)
	sint.pause(False)
	assert [e for e in ReproductorFalso.instancias[-1].eventos if e[0] == "pause"] == [("pause", True), ("pause", False)]


def test_terminate_para_el_hilo_cierra_y_guarda(nvda, monkeypatch, ordenes):
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	testigo = Testigo(nvda)
	ReproductorFalso.tiempo_real = True
	sintetizador.speak(["Una frase larga que estará sonando cuando NVDA cierre el sintetizador. " * 10])
	time.sleep(0.1)
	hilo = sintetizador._hilo
	reproductor = ReproductorFalso.instancias[-1]
	guardados = sintetizador.guardados
	t0 = time.perf_counter()
	sintetizador.terminate()
	assert time.perf_counter() - t0 < 2
	assert not hilo.is_alive() and sintetizador._hilo is None
	assert reproductor.cerrado and sintetizador._reproductor is None
	assert not sintetizador._motor.vivo and sintetizador._retorno_c is None
	assert sintetizador.guardados == guardados + 1, "super().terminate() guarda los ajustes"
	assert testigo.resumen() == []
	sintetizador.speak(["ya no hay nadie"])  # no debe lanzar
	sin_errores(nvda)


def test_crear_y_terminar_muchas_veces_no_deja_hilos(nvda, monkeypatch):
	modulo = nvda_falso.cargar_controlador(monkeypatch, nvda)
	antes = threading.active_count()
	for _ in range(30):
		sintetizador = modulo.SynthDriver()
		nvda.sintetizador = sintetizador
		sintetizador.initSettings()
		sintetizador.speak(["hola"])
		sintetizador.terminate()
	nvda.sintetizador = None
	assert threading.active_count() == antes


# ── Diccionario ────────────────────────────────────────────────────────────

def test_el_diccionario_se_carga_al_iniciar_y_al_recargar(nvda, monkeypatch, tmp_path):
	dic = None
	modulo = nvda_falso.cargar_controlador(monkeypatch, nvda)
	dic = sys.modules["synthDrivers._tiresias_diccionario"]
	ruta = dic.ruta_por_defecto()
	assert ruta.startswith(str(tmp_path)), "el diccionario vive en la configuración de NVDA, no en el complemento"
	assert "addon" not in ruta
	dic.guardar([("zzyx", "a " * 60)])
	sintetizador = modulo.SynthDriver()
	nvda.sintetizador = sintetizador
	sintetizador.initSettings()
	assert sintetizador._hilo_listo.wait(5)
	testigo = Testigo(nvda)

	def bytes_de(texto):
		reproductor = ReproductorFalso.instancias[-1]
		antes = reproductor.bytes_entregados
		sintetizador.speak([texto])
		assert testigo.esperar_fin(10)
		return reproductor.bytes_entregados - antes

	con_entrada = bytes_de("zzyx")
	dic.guardar([])
	assert sintetizador.recargarDiccionario() == 0
	sin_entrada = bytes_de("zzyx")
	assert con_entrada > sin_entrada * 3, "la entrada del diccionario cambia lo que se dice"
	assert sintetizador.cargarDiccionarioTexto("zzyx=hola\notra=cosa\n") == 2


# ── Integración real de principio a fin ────────────────────────────────────

def test_integracion_real_hablar_cancelar_cambiar_voz_e_idioma(nvda, monkeypatch, ordenes, medidas):
	"""La DLL real y el controlador completo, como en una sesión de NVDA.

	Habla varias frases seguidas, cancela a mitad, cambia de voz y de idioma,
	usa el cambio automático de idioma, el deletreo y el tono de las mayúsculas,
	y comprueba que llegan todos los índices, en orden, y un fin por frase.
	"""
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	testigo = Testigo(nvda)
	ReproductorFalso.tiempo_real = True
	sonido: list[bytes] = []
	original = ReproductorFalso.feed

	def feed(self, data, size=None, onDone=None):  # noqa: N803
		if data:
			sonido.append(data)
		return original(self, data, size, onDone)

	monkeypatch.setattr(ReproductorFalso, "feed", feed)

	def hablar(secuencia, espera=20):
		sonido.clear()
		sintetizador.speak(secuencia)
		assert testigo.esperar_fin(espera), "no llegó synthDoneSpeaking"
		return b"".join(sonido)

	# 1. Varias frases seguidas, encoladas de golpe.
	t0 = time.perf_counter()
	sintetizador.speak(["Primera frase.", ordenes.IndexCommand(1)])
	sintetizador.speak(["Segunda frase, con coma.", ordenes.IndexCommand(2)])
	sintetizador.speak([ordenes.IndexCommand(3), "Tercera frase.", ordenes.IndexCommand(4)])
	for _ in range(3):
		assert testigo.esperar_fin(20)
	assert testigo.resumen() == [1, "fin", 2, "fin", 3, 4, "fin"]
	tres = time.perf_counter() - t0

	# 2. Cancelar a mitad: ni índices posteriores ni fin, y el sonido se corta.
	largo = "Este párrafo es largo para poder cancelarlo cuando todavía está sonando. " * 20
	sintetizador.speak([ordenes.IndexCommand(10), largo, ordenes.IndexCommand(11)])
	time.sleep(0.4)
	reproductor = ReproductorFalso.instancias[-1]
	entregado = reproductor.bytes_entregados
	sintetizador.cancel()
	esperar_reposo(sintetizador)
	time.sleep(0.15)
	assert reproductor.bytes_entregados - entregado < 11025 * 2 * 0.1, "tras cancel no se sigue entregando sonido"
	assert testigo.resumen()[7:] == [10], "solo el índice que ya había sonado; ni el 11 ni el fin"

	# 3. Cambio de voz: el sonido cambia y los avisos siguen llegando.
	frase = "La voz cambia de personaje."
	con_tiresias = hablar([frase, ordenes.IndexCommand(20)])
	sintetizador.voice = "manto"
	con_manto = hablar([frase, ordenes.IndexCommand(21)])
	assert con_tiresias and con_manto and con_tiresias != con_manto
	assert any(con_manto), "hay sonido de verdad, no solo silencio"

	# 4. Cambio de idioma de la voz y cambio automático dentro de la frase.
	texto = "one two three four five six seven"
	en_espanol = hablar([texto, ordenes.IndexCommand(30)])
	sintetizador.variant = "en-US"
	assert sintetizador.language == "en_US"
	en_ingles = hablar([texto, ordenes.IndexCommand(31)])
	assert en_espanol != en_ingles, "el mismo texto no suena igual en otro idioma"
	sintetizador.variant = "es-ES"
	mezclado = hablar(
		[
			"Dijo ",
			ordenes.LangChangeCommand("en_US"),
			texto,
			ordenes.IndexCommand(32),
			ordenes.LangChangeCommand(None),
			" y siguió en español.",
			ordenes.IndexCommand(33),
		],
	)
	assert len(mezclado) > len(en_ingles)

	# 5. Deletreo con tono de mayúsculas, pausa y órdenes de velocidad y volumen.
	hablar(
		[
			ordenes.CharacterModeCommand(True),
			ordenes.PitchCommand(offset=30),
			"A",
			ordenes.PitchCommand(),
			"b",
			ordenes.CharacterModeCommand(False),
			ordenes.IndexCommand(40),
			ordenes.BreakCommand(200),
			ordenes.RateCommand(offset=20),
			ordenes.VolumeCommand(offset=-20),
			"rápido y bajo",
			ordenes.RateCommand(),
			ordenes.VolumeCommand(),
			ordenes.IndexCommand(41),
		],
	)

	# 6. Agudos clásicos y acelerador: siguen llegando sonido, índices y fin.
	# A 11025 Hz, el valor inicial, los agudos ya son los clásicos: solo se notan por encima.
	sintetizador.sampleRate = "22050"
	sin_clasico = hablar([frase, ordenes.IndexCommand(52)])
	sintetizador._soundStyle = 1
	clasico = hablar([frase, ordenes.IndexCommand(50)])
	sintetizador._soundStyle = 0
	sintetizador.sampleRate = "11025"
	sintetizador.rateBoost = True
	acelerado = hablar([frase, ordenes.IndexCommand(51)])
	sintetizador.rateBoost = False
	assert clasico != sin_clasico, "los agudos clásicos cambian el sonido"
	assert len(acelerado) < len(con_manto) * 0.6, "el acelerador acorta la frase"

	assert testigo.resumen()[8:] == [
		20, "fin", 21, "fin", 30, "fin", 31, "fin", 32, 33, "fin", 40, 41, "fin", 52, "fin", 50, "fin", 51, "fin",
	]
	hilos = {e[3] for e in testigo.eventos}
	assert hilos == {"synthDrivers.tiresias.sintesis"}
	sintetizador.terminate()
	nvda.sintetizador = None
	sin_errores(nvda)
	medidas.append(f"Integración: tres frases encoladas dichas en {tres:.2f} s; sesión completa sin errores en el registro.")


def test_los_ajustes_de_una_version_antigua_se_renuevan(nvda, monkeypatch):
	"""Una sección guardada con la escala antigua (sin versión) no se carga tal cual: valores de fábrica.

	Se conservan la voz y el idioma, y no se mira la configuración de ningún otro sintetizador.
	"""
	nvda.nueva_configuracion({"speech": {
		"ibmeci": {"rate": "71", "pitch": "80", "inflection": "35", "volume": "95"},
		"tiresias": {"voice": "dafne", "variant": "en-GB", "volume": "100", "rate": "57", "sampleRate": "48000", "inflection": "50"},
	}})
	modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	rasgos = sys.modules["synthDrivers._tiresias_motor"].rasgos()["dafne"]
	motor = sys.modules["synthDrivers._tiresias_motor"]
	assert (sintetizador.rate, sintetizador.volume, sintetizador.sampleRate) == (50, 92, "11025")
	assert (sintetizador.pitch, sintetizador.inflection) == (rasgos[motor.RASGO_TONO], rasgos[motor.RASGO_INFLEXION])
	assert sintetizador.variant == "en-GB" and sintetizador.voice == "dafne"
	guardado = nvda.conf["speech"]["tiresias"]
	assert guardado["_settingsVersion"] == modulo.VERSION_AJUSTES and guardado["rate"] == 50
	assert any("otra versión" in m for m in nvda.registro.de_nivel("info"))
	# La segunda vez ya no se toca nada.
	sintetizador.rate = 80
	sys.modules["synthDriverHandler"].setSynth(None)
	nvda.reiniciar_configuracion()
	_modulo, segundo = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	assert segundo.rate == 80 and segundo.voice == "dafne" and segundo.variant == "en-GB"
	assert len([m for m in nvda.registro.de_nivel("info") if "otra versión" in m]) == 1, "solo se renueva una vez"
	sin_errores(nvda)


def test_terminar_dos_veces_no_estropea_lo_guardado(nvda, monkeypatch):
	"""Un controlador ya terminado no tiene motor: si guardase, escribiría ceros en la configuración."""
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, nvda)
	sintetizador.rate = 73
	sintetizador._brightness = 61
	sintetizador.terminate()
	guardado = dict(nvda.datos["speech"]["tiresias"])
	assert guardado["rate"] == 73 and guardado["_brightness"] == 61
	sintetizador.terminate()
	sintetizador.saveSettings()
	nvda.conf.save()
	assert nvda.datos["speech"]["tiresias"] == guardado
	nvda.sintetizador = None
	sin_errores(nvda)


def test_cancelar_el_dialogo_de_nvda_no_falla(sint):
	"""NVDA, al cancelar, busca un control «<id>List» por cada ajuste que no sea numérico ni casilla.

	De los ocultos (identificador con «_») no crea control: ninguno puede ser una lista.
	"""
	modulo = sys.modules["synthDrivers.tiresias"]
	for ajuste in sint.supportedSettings:
		if ajuste.id.startswith("_"):
			assert isinstance(ajuste, (modulo.NumericDriverSetting, modulo.BooleanDriverSetting)), ajuste.id
