"""Pruebas REALES de la capa ctypes contra target/release/tiresias.dll."""

from __future__ import annotations

import ctypes
import importlib.util
import statistics
import threading
import time

import pytest

import nvda_falso

RUTA = str(nvda_falso.DLL)


@pytest.fixture(scope="module")
def m():
	ruta = nvda_falso.CARPETA_COMPLEMENTO / "synthDrivers" / "_tiresias_motor.py"
	especificacion = importlib.util.spec_from_file_location("_tiresias_motor_prueba", ruta)
	modulo = importlib.util.module_from_spec(especificacion)
	especificacion.loader.exec_module(modulo)
	return modulo


@pytest.fixture
def motor(m):
	motor = m.Motor(RUTA)
	yield motor
	motor.destruir()


def sintetizar(m, motor, texto, al_bloque=None):
	"""Sintetiza y devuelve (resultado, eventos). Cada evento: (tipo, dato, muestras acumuladas)."""
	eventos = []
	muestras_totales = 0

	def retorno(_usuario, tipo, muestras, cantidad, marca):
		nonlocal muestras_totales
		if tipo == m.TRS_AUDIO:
			datos = ctypes.string_at(muestras, cantidad * 2)
			muestras_totales += cantidad
			eventos.append(("audio", datos, muestras_totales))
			if al_bloque is not None:
				return al_bloque(len(eventos))
		elif tipo == m.TRS_MARCA:
			eventos.append(("marca", marca, muestras_totales))
		elif tipo == m.TRS_FIN:
			eventos.append(("fin", None, muestras_totales))
		return 0

	retorno_c = m.TipoRetorno(retorno)
	return motor.sintetizar(texto, retorno_c), eventos


def test_la_dll_carga_y_dice_su_version(m):
	assert m.disponible(RUTA)
	assert m.version(RUTA).count(".") == 2


def test_dll_inexistente_no_lanza_en_disponible(m, tmp_path):
	assert not m.disponible(str(tmp_path / "no_existe.dll"))
	with pytest.raises(m.ErrorMotor):
		m.cargar(str(tmp_path / "no_existe.dll"))


def test_todas_las_funciones_tienen_tipos_declarados(m):
	dll = m.cargar(RUTA)
	cabecera = (nvda_falso.RAIZ_PROYECTO / "nucleo" / "include" / "tiresias.h").read_text(encoding="utf-8")
	import re

	funciones = set(re.findall(r"\b(trs_[a-z_]+)\s*\(", cabecera))
	assert len(funciones) >= 24
	for nombre in funciones:
		funcion = getattr(dll, nombre)
		assert funcion.argtypes is not None, f"{nombre} sin argtypes"


def test_listas_de_voces_idiomas_y_parametros(m, motor):
	voces = m.voces(RUTA)
	assert [v.id for v in voces] == ["tiresias", "manto", "icaro", "atlas", "orfeo", "dafne", "hecuba", "nestor", "eco", "talos"]
	assert any(v.nombre == "Ícaro" for v in voces), "los nombres deben llegar en UTF-8"
	assert all(v.descripcion_es and v.descripcion_en for v in voces)
	idiomas = m.idiomas(RUTA)
	assert [i.codigo for i in idiomas][:3] == ["es-ES", "es-MX", "en-US"]
	assert len(idiomas) >= 11, "los idiomas se enumeran; pueden añadirse más"
	assert len({i.codigo for i in idiomas}) == len(idiomas) and all(i.nombre_es and i.nombre_en for i in idiomas)
	assert all(m.idioma_disponible(i.codigo, RUTA) for i in idiomas)
	parametros = {p.id: p for p in m.parametros(RUTA)}
	assert parametros[m.P_VELOCIDAD].defecto == 50
	assert parametros[m.P_FRECUENCIA_MUESTREO].maximo == 48000
	assert set(m.FRECUENCIAS) >= {parametros[m.P_FRECUENCIA_MUESTREO].defecto}
	# Todas las constantes P_ del módulo existen en el motor.
	constantes = {nombre: getattr(m, nombre) for nombre in dir(m) if nombre.startswith("P_")}
	for nombre, valor in constantes.items():
		assert valor in parametros, nombre
	assert set(constantes.values()) == set(parametros), "cada parámetro del motor tiene su constante P_"
	assert constantes["P_AGUDOS_CLASICOS"] == 29 and parametros[29].clave == "agudos_clasicos"
	assert constantes["P_EXTRANJERISMOS"] == 30 and parametros[30].clave == "extranjerismos"
	assert constantes["P_AGUDOS_EXTENDIDOS"] == 31 and parametros[31].clave == "agudos_extendidos"
	assert constantes["P_GRAVES"] == 32 and parametros[32].clave == "graves"
	assert constantes["P_PREGUNTAS"] == 33 and parametros[33].clave == "preguntas"
	assert constantes["P_CIFRAS_DESDE"] == 34 and parametros[34].clave == "cifras_desde"
	assert constantes["P_TRANSICIONES"] == 35 and parametros[35].clave == "transiciones"
	assert constantes["P_VELOCIDAD_DELETREO"] == 36 and parametros[36].clave == "velocidad_deletreo"
	# Las constantes coinciden con la cabecera en C.
	import re

	cabecera = (nvda_falso.RAIZ_PROYECTO / "nucleo" / "include" / "tiresias.h").read_text(encoding="utf-8")
	de_cabecera = {nombre: int(valor) for nombre, valor in re.findall(r"#define TRS_([A-Z_]+) (\d+)", cabecera)}
	for nombre, valor in constantes.items():
		assert de_cabecera[nombre[2:]] == valor, nombre
	assert (m.TRS_AUDIO, m.TRS_MARCA, m.TRS_FIN) == (de_cabecera["AUDIO"], de_cabecera["MARCA"], de_cabecera["FIN"])


def test_parametros_voz_e_idioma(m, motor):
	assert motor.fijar(m.P_VELOCIDAD, 80) and motor.leer(m.P_VELOCIDAD) == 80
	assert motor.fijar(m.P_VELOCIDAD, 999) and motor.leer(m.P_VELOCIDAD) == 250, "el motor recorta al rango"
	assert not motor.fijar(9999, 1) and motor.leer(9999) == -1
	assert motor.fijar_voz("manto") and motor.voz_actual() == "manto"
	assert not motor.fijar_voz("nadie") and motor.voz_actual() == "manto"
	assert motor.fijar_idioma("en_GB") and motor.idioma_actual() == "en-GB"
	assert not motor.fijar_idioma("zz")
	assert m.idioma_disponible("pt-BR", RUTA) and not m.idioma_disponible("zz", RUTA)
	assert motor.muestra()
	motor.fijar(m.P_FRECUENCIA_MUESTREO, 44100)
	assert motor.frecuencia() == 44100
	assert motor.diccionario("nvda=ene uve de a\n# comentario\nmal\n") == 1
	assert motor.modo_caracter(True) and motor.modo_caracter(False)


def test_sintesis_con_marcas_audio_y_fin(m, motor, medidas):
	esc = m.ESC
	texto = f"{esc}{{i=1}}Hola mundo, {esc}{{i=2}}esto es una prueba. {esc}{{i=3}}Adiós.{esc}{{i=4}}"
	inicio = time.perf_counter()
	primer_bloque = []

	def al_bloque(numero):
		if not primer_bloque:
			primer_bloque.append(time.perf_counter() - inicio)
		return 0

	resultado, eventos = sintetizar(m, motor, texto, al_bloque)
	assert resultado == 0
	tipos = [e[0] for e in eventos]
	assert tipos[-1] == "fin" and tipos.count("fin") == 1, "TRS_FIN llega una vez y al final"
	assert [e[1] for e in eventos if e[0] == "marca"] == [1, 2, 3, 4], "marcas en orden"
	bloques = [e[1] for e in eventos if e[0] == "audio"]
	assert len(bloques) > 20
	assert any(any(bloque) for bloque in bloques), "tiene que haber sonido, no solo silencio"
	frecuencia = motor.frecuencia()
	mayor = max(len(b) for b in bloques) / 2 / frecuencia * 1000
	# La latencia la marca lo que tarda el primer bloque, no el tamaño de los
	# demás: el motor sintetiza cientos de veces más deprisa que el tiempo real.
	# Bloques de 50 o 60 ms incluso convienen (cada bloque es una entrada en
	# Python, y con el hilo principal de NVDA ocupado cada entrada espera). Lo
	# que no puede ser es que el motor entregue la frase entera de una vez.
	assert mayor <= 120, f"bloques de {mayor:.1f} ms: demasiado grandes"
	# Las marcas avanzan con el sonido: la 1 al principio, la 4 al final.
	posiciones = {e[1]: e[2] for e in eventos if e[0] == "marca"}
	assert posiciones[1] == 0 < posiciones[2] < posiciones[3] < posiciones[4] <= eventos[-1][2]
	# Tras la última marca el motor solo puede dejar la cola con la que apaga la voz.
	cola = (eventos[-1][2] - posiciones[4]) / frecuencia * 1000
	assert cola <= 50, f"quedan {cola:.1f} ms de sonido tras la última marca"
	medidas.append(
		f"Motor: primer bloque a los {primer_bloque[0] * 1000:.3f} ms de llamar a trs_sintetizar; "
		f"bloque mayor de {mayor:.1f} ms; {len(bloques)} bloques.",
	)


def test_texto_vacio_y_solo_marcas(m, motor):
	resultado, eventos = sintetizar(m, motor, "")
	assert resultado == 0 and [e[0] for e in eventos] == ["fin"]
	resultado, eventos = sintetizar(m, motor, f"{m.ESC}{{i=7}}")
	assert resultado == 0 and [(e[0], e[1]) for e in eventos] == [("marca", 7), ("fin", None)]


def test_el_retorno_puede_interrumpir(m, motor):
	resultado, eventos = sintetizar(m, motor, "uno dos tres cuatro cinco seis siete ocho " * 20, lambda n: 1 if n >= 5 else 0)
	assert resultado == 1
	assert "fin" not in [e[0] for e in eventos], "tras interrumpir no llega TRS_FIN"
	assert len([e for e in eventos if e[0] == "audio"]) == 5


def test_entrada_hostil_no_cuelga(m, motor):
	hostil = "\x1b{i=}\x1b{zz=9}\x1b{\x1b\x1b}{}}{ \ud800 \x00 caesura h'w " + "á" * 300 + "\x1b{i=99999999999999999999}"
	resultado, eventos = sintetizar(m, motor, hostil)
	assert resultado == 0 and eventos[-1][0] == "fin"


def test_cancelar_desde_otro_hilo_vuelve_en_pocos_ms(m, motor, medidas):
	"""trs_detener desde otro hilo, con el retorno frenado como lo frena un reproductor real."""
	texto = "Esta es una frase bastante larga para que la síntesis dure mucho tiempo. " * 200
	tiempos = []
	for _vuelta in range(10):
		empezado = threading.Event()
		vuelta_a = []

		def al_bloque(numero):
			if numero == 3:
				empezado.set()
			time.sleep(0.002)  # el reproductor frena al motor: un bloque cada pocos ms
			return 0

		def trabajo():
			resultado, eventos = sintetizar(m, motor, texto, al_bloque)
			vuelta_a.append((time.perf_counter(), resultado, [e[0] for e in eventos]))

		hilo = threading.Thread(target=trabajo)
		hilo.start()
		assert empezado.wait(5)
		time.sleep(0.03)
		t0 = time.perf_counter()
		motor.detener()
		hilo.join(5)
		assert not hilo.is_alive()
		instante, resultado, tipos = vuelta_a[0]
		assert resultado == 1 and "fin" not in tipos
		tiempos.append((instante - t0) * 1000)
	medidas.append(
		f"Motor: trs_detener desde otro hilo → trs_sintetizar vuelve en {statistics.median(tiempos):.2f} ms "
		f"de mediana (máximo {max(tiempos):.2f} ms en {len(tiempos)} repeticiones; el retorno duerme 2 ms por bloque).",
	)
	assert max(tiempos) < 50, f"cancelación lenta: {tiempos}"
	# El motor sigue sirviendo después de cancelar.
	resultado, eventos = sintetizar(m, motor, "hola")
	assert resultado == 0 and eventos[-1][0] == "fin"


def test_crear_y_destruir_muchos_motores(m):
	for _ in range(200):
		motor = m.Motor(RUTA)
		motor.fijar(m.P_VELOCIDAD, 50)
		motor.destruir()
		motor.destruir()  # destruir dos veces no debe fallar


def test_velocidad_y_acelerador_siguen_la_curva_documentada(m, motor):
	"""50 = ritmo normal; 100 ≈ 2,7 veces; el acelerador suma 60 puntos."""
	texto = "la casa de la pradera tiene ventanas grandes y un tejado rojo"

	def muestras(velocidad, acelerar=0):
		motor.fijar(m.P_VELOCIDAD, velocidad)
		motor.fijar(m.P_ACELERAR, acelerar)
		_resultado, eventos = sintetizar(m, motor, texto)
		return eventos[-1][2]

	normal = muestras(50)
	assert 2.2 < normal / muestras(100) < 3.2
	assert 2.6 < normal / muestras(50, 1) < 4.2, "el acelerador equivale a 60 puntos más"
	assert muestras(0) > normal * 2


def test_los_ajustes_de_timbre_y_de_lectura_cambian_el_sonido(m, motor):
	def sonido(texto):
		_resultado, eventos = sintetizar(m, motor, texto)
		return b"".join(e[1] for e in eventos if e[0] == "audio")

	for parametro, valor, texto, misma_duracion in (
		(m.P_AGUDOS_CLASICOS, 1, "hola", True),
		(m.P_AGUDOS_EXTENDIDOS, 100, "seis casas", True),
		(m.P_GRAVES, 0, "hola", True),
		(m.P_TRANSICIONES, 1, "hola", True),
		# La pregunta que sube tiene su propio ritmo.
		(m.P_PREGUNTAS, 1, "¿Dónde está el archivo?", None),
		(m.P_CIFRAS_DESDE, 4, "12345", False),
	):
		antes = motor.leer(parametro)
		normal = sonido(texto)
		assert motor.fijar(parametro, valor) and motor.leer(parametro) == valor
		cambiado = sonido(texto)
		assert normal != cambiado, parametro
		assert misma_duracion is None or (len(normal) == len(cambiado)) is misma_duracion, parametro
		motor.fijar(parametro, antes)
		assert sonido(texto) == normal, "al volver al valor inicial, suena igual que antes"


def test_rasgos_de_las_voces(m):
	"""trs_voz_rasgo: género, cabeza, tono, inflexión, rugosidad y soplo de cada voz."""
	rasgos = m.rasgos(RUTA)
	assert list(rasgos) == [v.id for v in m.voces(RUTA)]
	assert all(len(r) == 6 and r[m.RASGO_GENERO] in (0, 1, 2) for r in rasgos.values())
	assert all(0 <= valor <= 100 for r in rasgos.values() for valor in r[1:])
	assert rasgos["tiresias"][m.RASGO_TONO] == 65, "como el tono de la voz masculina normal de IBMTTS"
	assert rasgos["manto"][m.RASGO_TONO] > rasgos["tiresias"][m.RASGO_TONO] > rasgos["atlas"][m.RASGO_TONO]
	dll = m.cargar(RUTA)
	assert dll.trs_voz_rasgo(0, 99) == -1 and dll.trs_voz_rasgo(999, 2) == -1


def test_el_motor_no_deja_silencio_tras_la_ultima_clausula(m, motor):
	import array

	_resultado, eventos = sintetizar(m, motor, "Hola mundo.")
	muestras = array.array("h", b"".join(e[1] for e in eventos if e[0] == "audio"))
	fin = len(muestras)
	while fin > 0 and abs(muestras[fin - 1]) < 40:
		fin -= 1
	assert (len(muestras) - fin) * 1000 / motor.frecuencia() < 10
