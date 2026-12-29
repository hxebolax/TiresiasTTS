"""El fallo de «las opciones de voz no funcionan»: cambiar de sintetizador con las opciones de NVDA abiertas.

NVDA 2026.3 solo rehace los controles de la categoría Voz cuando el controlador
anterior ya ha sido destruido (incidencia 6469 de NVDA, corregida en su rama
principal). Un sintetizador cuyo controlador sigue vivo después de descargarse
deja la categoría Voz mostrando SUS controles, atados a un controlador que ya
no habla: se mueven y no cambian nada, faltan los de Tiresias y Cancelar falla.
NVDA no apunta nada en su registro.

Aquí se reproduce con los mismos pasos que da NVDA (``nvda_falso`` copia su
lógica, la de 2026.3.2 y la de la rama principal) y se comprueba que el
complemento lo deja bien. Nada se muestra en pantalla.
"""

from __future__ import annotations

import gc
import sys
import weakref
from collections import OrderedDict

import pytest

import nvda_falso

wx = pytest.importorskip("wx")


def _registrar_anterior(monkeypatch, con_ciclo: bool = True):
	"""Deja disponible «anterior»: un sintetizador que, como Reloq-C, sigue vivo tras descargarse."""
	manejador = sys.modules["synthDriverHandler"]
	ajustes = sys.modules["autoSettingsUtils.driverSetting"]
	utilidades = sys.modules["autoSettingsUtils.utils"]

	class Anterior(manejador.SynthDriver):
		name = "anterior"
		description = "Sintetizador anterior"
		supportedSettings = (
			manejador.SynthDriver.VoiceSetting(),
			manejador.SynthDriver.RateSetting(),
			manejador.SynthDriver.PitchSetting(),
			# Un ajuste de lista que Tiresias no tiene.
			ajustes.DriverSetting("dialecto", "&Dialecto", displayName="Dialecto"),
		)

		@classmethod
		def check(cls):
			return True

		def __init__(self):
			super().__init__()
			self._voice, self._rate, self._pitch, self._dialecto = "uno", 40, 50, "a"
			self.descargado = False
			#: Órdenes recibidas después de descargarse: ya no llegan a ningún motor.
			self.ordenes_perdidas: list[tuple] = []
			if con_ciclo:
				# Lo que lo mantiene vivo: un ciclo de referencias, que Python solo
				# libera cuando pasa su recolector.
				self._yo = self

		def terminate(self):
			super().terminate()
			self.descargado = True

		def speak(self, speechSequence):  # noqa: N803 - firma de NVDA
			return None

		def _poner(self, nombre, valor):
			if self.descargado:
				self.ordenes_perdidas.append((nombre, valor))
			else:
				setattr(self, f"_{nombre}", valor)

		def _getAvailableVoices(self):  # noqa: N802
			return OrderedDict((v, manejador.VoiceInfo(v, v.title(), "es")) for v in ("uno", "dos"))

		def _get_voice(self):
			return self._voice

		def _set_voice(self, valor):
			self._poner("voice", valor)

		def _get_rate(self):
			return self._rate

		def _set_rate(self, valor):
			self._poner("rate", valor)

		def _get_pitch(self):
			return self._pitch

		def _set_pitch(self, valor):
			self._poner("pitch", valor)

		def _get_availableDialectos(self):  # noqa: N802
			return OrderedDict((d, utilidades.StringParameterInfo(d, d.upper())) for d in ("a", "b"))

		def _get_dialecto(self):
			return self._dialecto

		def _set_dialecto(self, valor):
			self._poner("dialecto", valor)

	nvda_falso.registrar_controlador(monkeypatch, "anterior", Anterior)
	return Anterior


@pytest.fixture
def opciones(monkeypatch, tmp_path, aplicacion):
	"""NVDA simulada, con «anterior» como sintetizador y sin el complemento global cargado todavía."""
	estado = nvda_falso.instalar(monkeypatch, tmp_path / "config")
	complemento = nvda_falso.instalar_gui(monkeypatch, estado)
	nvda_falso.cargar_controlador(monkeypatch, estado)
	_registrar_anterior(monkeypatch)
	manejador = sys.modules["synthDriverHandler"]
	assert manejador.setSynth("anterior")
	yield estado, complemento
	nvda_falso.cerrar_ventanas(estado)
	manejador.setSynth(None)
	nvda_falso.procesar_eventos()
	gc.collect()


def _panel_de_voz(dialogo):
	habla = next(iter(dialogo.catIdToInstanceMap.values()))
	return habla, habla.voicePanel


def _vivo(ventana) -> bool:
	try:
		return bool(ventana)
	except RuntimeError:
		return False


def _deslizar(control, valor: int) -> None:
	"""Lo que hace wx cuando la persona mueve un deslizador."""
	control.SetValue(valor)
	evento = wx.CommandEvent(wx.wxEVT_SLIDER, control.GetId())
	evento.SetEventObject(control)
	evento.SetInt(valor)
	control.GetEventHandler().ProcessEvent(evento)


def _elegir(control, indice: int) -> None:
	"""Lo que hace wx cuando la persona elige otra opción de una lista desplegable."""
	control.SetSelection(indice)
	evento = wx.CommandEvent(wx.wxEVT_CHOICE, control.GetId())
	evento.SetEventObject(control)
	evento.SetInt(indice)
	control.GetEventHandler().ProcessEvent(evento)


def _marcar(control, marcada: bool) -> None:
	"""Lo que hace wx cuando la persona marca o desmarca una casilla."""
	control.SetValue(marcada)
	evento = wx.CommandEvent(wx.wxEVT_CHECKBOX, control.GetId())
	evento.SetEventObject(control)
	evento.SetInt(int(marcada))
	control.GetEventHandler().ProcessEvent(evento)


def _ajustes_a_la_vista(sintetizador) -> list:
	return [a for a in sintetizador.supportedSettings if not a.id.startswith("_")]


def _comprobar_que_cada_control_manda_en_tiresias(voz, tiresias) -> int:
	"""Mueve todos los controles de la categoría Voz y mira el valor que le llega al controlador."""
	numeros = sys.modules["autoSettingsUtils.driverSetting"].NumericDriverSetting
	casillas = sys.modules["autoSettingsUtils.driverSetting"].BooleanDriverSetting
	probados = 0
	for ajuste in _ajustes_a_la_vista(tiresias):
		if isinstance(ajuste, numeros):
			control = getattr(voz, f"{ajuste.id}Slider")
			nuevo = 37 if getattr(tiresias, ajuste.id) != 37 else 61
			_deslizar(control, nuevo)
			assert getattr(tiresias, ajuste.id) == nuevo, ajuste.id
		elif isinstance(ajuste, casillas):
			control = getattr(voz, f"{ajuste.id}Checkbox")
			nuevo = not getattr(tiresias, ajuste.id)
			_marcar(control, nuevo)
			assert getattr(tiresias, ajuste.id) is nuevo, ajuste.id
		else:
			control = getattr(voz, f"{ajuste.id}List")
			opciones_de_la_lista = getattr(voz, f"_{ajuste.id}s")
			assert control.GetCount() == len(opciones_de_la_lista) >= 2, ajuste.id
			actual = [o.id for o in opciones_de_la_lista].index(getattr(tiresias, ajuste.id))
			nuevo = (actual + 1) % len(opciones_de_la_lista)
			_elegir(control, nuevo)
			assert getattr(tiresias, ajuste.id) == opciones_de_la_lista[nuevo].id, ajuste.id
		assert _vivo(control) and control.GetParent() is voz, ajuste.id
		probados += 1
	return probados


# ── El fallo, tal cual, en una NVDA 2026.3 sin el complemento ───────────────

def test_el_fallo_de_nvda_las_opciones_de_voz_se_quedan_con_el_sintetizador_anterior(opciones):
	estado, _complemento = opciones
	anterior = estado.sintetizador
	dialogo = nvda_falso.abrir_opciones()
	habla, voz = _panel_de_voz(dialogo)
	assert list(voz.sizerDict) == ["voice", "rate", "pitch", "dialecto"]
	_deslizar(voz.rateSlider, 55)
	assert anterior.rate == 55, "antes del cambio los controles mandan en su sintetizador"

	assert nvda_falso.elegir_sintetizador(dialogo, "tiresias")
	nvda_falso.procesar_eventos()
	tiresias = estado.sintetizador
	assert tiresias.name == "tiresias" and anterior.descargado
	assert habla.synthNameCtrl.GetValue() == tiresias.description, "el nombre sí cambia: parece que todo ha ido bien"
	# Pero la categoría Voz sigue con los controles del anterior, atados a él.
	assert voz._currentSettingsRef() is anterior
	assert list(voz.sizerDict) == ["voice", "rate", "pitch", "dialecto"]
	assert not hasattr(voz, "inflectionSlider") and not hasattr(voz, "variantList"), "faltan los ajustes de Tiresias"
	velocidad = tiresias.rate
	_deslizar(voz.rateSlider, 90)
	_elegir(voz.dialectoList, 1)
	assert tiresias.rate == velocidad, "mover el deslizador no cambia nada en Tiresias"
	assert anterior.ordenes_perdidas == [("rate", 90), ("dialecto", "b")], "las órdenes van al controlador ya descargado"
	with pytest.raises(AttributeError):
		dialogo.onCancel()
	assert estado.registro.de_nivel("error") == [], "y NVDA no apunta nada en su registro"

	# Se arregla solo cuando Python destruye por fin el controlador anterior.
	testigo = weakref.ref(anterior)
	del anterior
	gc.collect()
	nvda_falso.procesar_eventos()
	assert testigo() is None
	assert voz._currentSettingsRef() is tiresias and hasattr(voz, "inflectionSlider")


# ── Lo mismo con el complemento cargado ─────────────────────────────────────

def test_con_el_complemento_la_categoria_voz_pasa_a_ser_la_de_tiresias(opciones):
	estado, complemento = opciones
	anterior = estado.sintetizador
	extension = complemento.GlobalPlugin()
	try:
		dialogo = nvda_falso.abrir_opciones()
		habla, voz = _panel_de_voz(dialogo)
		controles_del_anterior = [voz.voiceList, voz.rateSlider, voz.pitchSlider, voz.dialectoList]
		avisos = dialogo.avisos_de_recolocar

		assert nvda_falso.elegir_sintetizador(dialogo, "tiresias")
		# NVDA avisa del cambio a media operación; el arreglo llega justo después.
		assert voz._currentSettingsRef() is anterior
		nvda_falso.procesar_eventos()

		tiresias = estado.sintetizador
		assert tiresias.name == "tiresias"
		assert voz._currentSettingsRef() is tiresias
		a_la_vista = _ajustes_a_la_vista(tiresias)
		assert list(voz.sizerDict) == [a.id for a in a_la_vista] and len(a_la_vista) == 14
		assert not any(_vivo(control) for control in controles_del_anterior), "los controles del anterior se han destruido"
		assert anterior.ordenes_perdidas == []
		assert habla.synthNameCtrl.GetValue() == tiresias.description
		assert dialogo.avisos_de_recolocar > avisos, "el diálogo recoloca la categoría con los controles nuevos"
		# Primera vez de Tiresias: valores de fábrica, sin copiar los del anterior.
		assert (tiresias.rate, tiresias.pitch, tiresias.inflection, tiresias.volume) == (50, 65, 30, 92)
		assert voz.rateSlider.GetValue() == 50 and voz.pitchSlider.GetValue() == 65

		# Todos los controles mandan ya en Tiresias.
		assert _comprobar_que_cada_control_manda_en_tiresias(voz, tiresias) == 14
		assert anterior.ordenes_perdidas == []

		# Aceptar o Aplicar guarda lo cambiado; Cancelar ya no falla y devuelve lo guardado.
		dialogo._doSave()
		guardado = sys.modules["config"].conf["speech"]["tiresias"]["rate"]
		assert guardado == tiresias.rate == 37
		_deslizar(voz.rateSlider, 80)
		assert tiresias.rate == 80
		dialogo.onCancel()
		assert tiresias.rate == 37

		rehechos = [m for m in estado.registro.de_nivel("info") if "categoría Voz" in m]
		assert len(rehechos) == 1, "queda apuntado en el registro, una sola vez"
		assert estado.registro.de_nivel("error") == []
	finally:
		extension.terminate()


def test_ida_y_vuelta_entre_sintetizadores_con_las_opciones_abiertas(opciones):
	"""De Tiresias a otro y de vuelta: la categoría Voz y las pestañas de Tiresias siguen al sintetizador."""
	estado, complemento = opciones
	manejador = sys.modules["synthDriverHandler"]
	extension = complemento.GlobalPlugin()
	try:
		dialogo = nvda_falso.abrir_opciones()
		_habla, voz = _panel_de_voz(dialogo)
		panel = dialogo.cambiar_a(complemento.PanelTiresias)
		assert panel.controlesAvanzados == {} and len(panel.notasAvanzadas) == 4, "con otro sintetizador, solo la explicación"

		assert nvda_falso.elegir_sintetizador(dialogo, "tiresias")
		nvda_falso.procesar_eventos()
		tiresias = estado.sintetizador
		assert voz._currentSettingsRef() is tiresias
		assert len(panel.controlesAvanzados) == 15 and panel.notasAvanzadas == {}, "los ajustes avanzados aparecen sin cerrar las opciones"
		assert all(_vivo(control) for control in panel.controlesAvanzados.values())
		assert panel.pestanas.GetPageCount() == 8

		assert nvda_falso.elegir_sintetizador(dialogo, "anterior")
		nvda_falso.procesar_eventos()
		otro = estado.sintetizador
		assert otro.name == "anterior" and voz._currentSettingsRef() is otro
		assert list(voz.sizerDict) == ["voice", "rate", "pitch", "dialecto"]
		_deslizar(voz.rateSlider, 70)
		_elegir(voz.dialectoList, 1)
		assert (otro.rate, otro.dialecto) == (70, "b") and otro.ordenes_perdidas == []
		assert panel.controlesAvanzados == {} and len(panel.notasAvanzadas) == 4
		dialogo.onCancel()

		assert nvda_falso.elegir_sintetizador(dialogo, "tiresias")
		nvda_falso.procesar_eventos()
		assert voz._currentSettingsRef() is estado.sintetizador is manejador.getSynth()
		assert _comprobar_que_cada_control_manda_en_tiresias(voz, estado.sintetizador) == 14
		assert len(panel.controlesAvanzados) == 15
		assert estado.registro.de_nivel("error") == []
	finally:
		extension.terminate()


def test_en_una_nvda_que_ya_trae_la_correccion_no_se_toca_nada(opciones):
	estado, complemento = opciones
	estado.nvda_corregida = True
	extension = complemento.GlobalPlugin()
	try:
		dialogo = nvda_falso.abrir_opciones()
		_habla, voz = _panel_de_voz(dialogo)
		assert nvda_falso.elegir_sintetizador(dialogo, "tiresias")
		tiresias = estado.sintetizador
		assert voz._currentSettingsRef() is tiresias, "NVDA ya lo ha rehecho por su cuenta"
		controles = [voz.rateSlider, voz.variantList]
		nvda_falso.procesar_eventos()
		assert complemento.poner_al_dia_las_opciones() == 0
		assert [voz.rateSlider, voz.variantList] == controles and all(_vivo(c) for c in controles), "no se rehace dos veces"
		assert not [m for m in estado.registro.de_nivel("info") if "categoría Voz" in m]
		assert _comprobar_que_cada_control_manda_en_tiresias(voz, tiresias) == 14
		dialogo.onCancel()
		assert estado.registro.de_nivel("error") == []
	finally:
		extension.terminate()


def test_sin_las_opciones_abiertas_no_hay_nada_que_reparar(opciones):
	estado, complemento = opciones
	extension = complemento.GlobalPlugin()
	try:
		assert sys.modules["synthDriverHandler"].setSynth("tiresias")
		nvda_falso.procesar_eventos()
		assert complemento.poner_al_dia_las_opciones() == 0
		dialogo = nvda_falso.abrir_opciones()
		_habla, voz = _panel_de_voz(dialogo)
		tiresias = estado.sintetizador
		assert voz._currentSettingsRef() is tiresias
		assert _comprobar_que_cada_control_manda_en_tiresias(voz, tiresias) == 14
		dialogo.onCancel()
		assert not [m for m in estado.registro.de_nivel("info") if "categoría Voz" in m]
		assert estado.registro.de_nivel("error") == []
	finally:
		extension.terminate()


def test_si_la_reparacion_falla_nvda_sigue_como_estaba(opciones, monkeypatch):
	estado, complemento = opciones
	reparacion = sys.modules["globalPlugins.tiresias.reparacion"]
	anterior = estado.sintetizador
	extension = complemento.GlobalPlugin()
	try:
		dialogo = nvda_falso.abrir_opciones()
		_habla, voz = _panel_de_voz(dialogo)

		def falla(panel):
			raise RuntimeError("fallo de prueba")

		with monkeypatch.context() as parche:
			parche.setattr(reparacion, "_rehacer", falla)
			assert nvda_falso.elegir_sintetizador(dialogo, "tiresias")
			nvda_falso.procesar_eventos()
			assert voz._currentSettingsRef() is anterior, "se queda como lo deja NVDA, ni mejor ni peor"
			errores = estado.registro.de_nivel("error")
			assert len(errores) == 1 and "categoría Voz" in errores[0]
		# En cuanto se puede, se arregla: basta volver a intentarlo.
		assert reparacion.reparar() == 1 and voz._currentSettingsRef() is estado.sintetizador
		assert len(estado.registro.de_nivel("error")) == 1
	finally:
		extension.terminate()


def test_que_paneles_se_consideran_desfasados(opciones):
	estado, complemento = opciones
	reparacion = sys.modules["globalPlugins.tiresias.reparacion"]
	dialogo = nvda_falso.abrir_opciones()
	habla, voz = _panel_de_voz(dialogo)
	assert not reparacion.esta_desfasado(voz) and not reparacion.reparar_panel(voz), "muestra el sintetizador actual"
	assert not reparacion.reparar_panel(habla), "la categoría Habla no es un panel de ajustes del controlador"
	assert not reparacion.esta_desfasado(object())
	assert reparacion.reparar() == 0
	assert nvda_falso.elegir_sintetizador(dialogo, "tiresias")
	assert reparacion.esta_desfasado(voz)
	# Sin sintetizador (NVDA a medio cambiar) no se toca nada.
	actual, estado.sintetizador = estado.sintetizador, None
	assert not reparacion.esta_desfasado(voz)
	estado.sintetizador = actual
	# Un diálogo que ya se ha cerrado (wx aún no lo ha destruido) no se toca.
	dialogo.Destroy()
	assert reparacion.reparar() == 0 and voz._currentSettingsRef() is not estado.sintetizador
	# Y un panel ya destruido se ignora.
	nvda_falso.cerrar_ventanas(estado)
	assert not _vivo(voz)
	assert not reparacion.reparar_panel(voz) and reparacion.reparar() == 0
	assert estado.registro.de_nivel("error") == []
