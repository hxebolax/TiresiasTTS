"""Pruebas del panel de preferencias con wxPython real y una NVDA simulada.

Si wxPython no está instalado en el Python de las pruebas, se omiten.
"""

from __future__ import annotations

import os
import re
import sys

import pytest

import nvda_falso

wx = pytest.importorskip("wx")


from conftest import traductor_es as _traductor_es  # noqa: E402 - tras comprobar que hay wxPython


@pytest.fixture(params=["en", "es"])
def entorno(request, monkeypatch, tmp_path, aplicacion):
	"""(estado, módulo del complemento, panel) en inglés y en español."""
	traducir = _traductor_es() if request.param == "es" else None
	estado = nvda_falso.instalar(monkeypatch, tmp_path / "config", traducir=traducir)
	dic = __import__("importlib").import_module("synthDrivers._tiresias_diccionario")
	dic.guardar([("nvda", "ene uve de a"), ("github", "guit jab")])
	complemento = nvda_falso.instalar_gui(monkeypatch, estado)
	panel = complemento.PanelTiresias(aplicacion)
	yield estado, complemento, panel
	panel.Destroy()
	nvda_falso.cerrar_ventanas(estado)
	if estado.sintetizador is not None:
		estado.sintetizador.terminate()


def _letra(etiqueta: str) -> str | None:
	coincidencia = re.search(r"&(\w)", etiqueta.replace("&&", ""))
	return coincidencia.group(1).lower() if coincidencia else None


def _filas(panel):
	return [(panel.lista.GetItemText(i, 0), panel.lista.GetItemText(i, 1)) for i in range(panel.lista.GetItemCount())]


def test_panel_muestra_el_diccionario_ordenado(entorno):
	estado, complemento, panel = entorno
	assert panel.title == "Tiresias TTS"
	assert _filas(panel) == [("github", "guit jab"), ("nvda", "ene uve de a")]
	assert panel.lista.GetColumnCount() == 2
	assert not panel.botonEditar.IsEnabled() and not panel.botonEliminar.IsEnabled() and not panel.botonProbar.IsEnabled()
	panel.lista.Select(0)
	panel._actualizarBotones()
	assert panel.botonEditar.IsEnabled() and panel.botonEliminar.IsEnabled() and panel.botonProbar.IsEnabled()


CLAVES_DE_PESTANA = ["diccionario", "perfiles", "sonido", "entonacion", "lectura", "anillo", "actualizaciones", "acerca"]
NOMBRES_DE_PESTANA = {
	"en": ["Dictionary", "Profiles", "Sound", "Intonation and pauses", "Reading", "Settings ring", "Updates", "About"],
	"es": ["Diccionario", "Perfiles", "Sonido", "Entonación y pausas", "Lectura", "Anillo de opciones", "Actualizaciones", "Acerca de"],
}


def _revisar_pagina(pagina, reservadas=("a", "c")):
	"""Lo que un lector de pantalla necesita de una pestaña. Devuelve sus letras de acceso.

	- Cada campo (lista, cuadro de texto, número, desplegable) tiene su etiqueta
	  creada justo antes y con el mismo padre: de ahí toma NVDA su nombre.
	- Cada etiqueta, botón y casilla tiene letra de acceso, sin acento, que no se
	  repite en la pestaña ni es una de las del diálogo de opciones de NVDA.
	"""
	hijos = list(pagina.GetChildren())
	assert hijos, "pestaña vacía"
	letras = []
	for indice, hijo in enumerate(hijos):
		if isinstance(hijo, (wx.Button, wx.CheckBox)):
			letras.append((_letra(hijo.GetLabel()), hijo.GetLabel()))
		elif isinstance(hijo, wx.StaticText):
			siguiente = hijos[indice + 1] if indice + 1 < len(hijos) else None
			assert siguiente is not None and not isinstance(siguiente, (wx.StaticText, wx.Button, wx.CheckBox)), f"etiqueta sin campo: {hijo.GetLabel()!r}"
			letras.append((_letra(hijo.GetLabel()), hijo.GetLabel()))
		else:
			assert isinstance(hijo, (wx.ListCtrl, wx.TextCtrl, wx.SpinCtrl, wx.Choice)), f"control inesperado: {type(hijo).__name__}"
			anterior = hijos[indice - 1] if indice else None
			assert isinstance(anterior, wx.StaticText) and anterior.GetLabel().strip(), f"campo sin etiqueta: {type(hijo).__name__}"
			assert anterior.GetParent() is hijo.GetParent() is pagina
			assert hijo.AcceptsFocusFromKeyboard(), "se llega con el teclado"
	sin_letra = [etiqueta for letra, etiqueta in letras if not letra]
	assert not sin_letra, f"sin letra de acceso: {sin_letra}"
	solo = [letra for letra, _etiqueta in letras]
	assert len(set(solo)) == len(solo), f"letras de acceso repetidas: {letras}"
	assert not set(reservadas) & set(solo), f"letra del diálogo de NVDA (Aplicar, Categorías): {letras}"
	assert all(letra.isascii() for letra in solo), f"letra de acceso con acento: {letras}"
	return solo


def test_el_panel_esta_repartido_en_pestanas(entorno, request):
	estado, complemento, panel = entorno
	idioma = request.node.callspec.params["entorno"]
	assert [type(h).__name__ for h in panel.GetChildren()] == ["Notebook"], "todo va dentro de las pestañas"
	pestanas = panel.pestanas
	assert list(panel.paginas) == CLAVES_DE_PESTANA
	titulos = [pestanas.GetPageText(i) for i in range(pestanas.GetPageCount())]
	assert titulos == NOMBRES_DE_PESTANA[idioma]
	assert all(len(titulo) <= 21 and "&" not in titulo for titulo in titulos), "nombres cortos y sin tecla de acceso propia"
	for indice, clave in enumerate(CLAVES_DE_PESTANA):
		pagina = pestanas.GetPage(indice)
		assert pagina is panel.paginas[clave] and pagina.GetParent() is pestanas
		assert pagina.GetName() == titulos[indice], "la página lleva el nombre de su pestaña"
	assert pestanas.GetSelection() == 0, "se abre por la primera pestaña"
	assert pestanas.AcceptsFocusFromKeyboard(), "la fila de pestañas es la primera parada del tabulador"


def test_cada_pestana_tiene_etiquetas_y_letras_de_acceso_sin_choques(entorno):
	estado, complemento, panel = entorno
	modulo_panel = sys.modules["globalPlugins.tiresias.panel"]
	assert modulo_panel.letras_del_dialogo() >= {"a", "c"}
	letras = {clave: _revisar_pagina(panel.paginas[clave]) for clave in CLAVES_DE_PESTANA}
	assert len(letras["diccionario"]) == 7 and len(letras["perfiles"]) == 5
	assert len(letras["actualizaciones"]) == 5 and len(letras["acerca"]) == 2
	# Orden de creación = orden de tabulación.
	diccionario = list(panel.paginas["diccionario"].GetChildren())
	assert diccionario[1:] == [
		panel.lista, panel.botonAnadir, panel.botonEditar, panel.botonEliminar, panel.botonProbar,
		panel.botonImportar, panel.botonExportar,
	]
	perfiles = list(panel.paginas["perfiles"].GetChildren())
	assert perfiles[1:] == [
		panel.listaPerfiles, panel.botonGuardarPerfil, panel.botonCargarPerfil, panel.botonBorrarPerfil, panel.botonRestablecer,
	]
	assert list(panel.paginas["actualizaciones"].GetChildren()) == [
		panel.casillaActualizaciones, panel.casillaRecursos, panel.botonBuscarVersion, panel.botonBuscarRecursos, panel.casillaBorrar,
	]
	assert list(panel.paginas["acerca"].GetChildren())[1:] == [panel.acercaDe, panel.botonAyuda]
	# Sin Tiresias activo, las tres pestañas de ajustes lo explican en un campo que se puede leer.
	assert panel.controlesAvanzados == {} and set(panel.notasAvanzadas) == {"sonido", "entonacion", "lectura", "anillo"}
	for clave, nota in panel.notasAvanzadas.items():
		assert nota.GetParent() is panel.paginas[clave] and nota.GetWindowStyle() & wx.TE_READONLY and "Tiresias" in nota.GetValue()
	assert panel.acercaDe.GetWindowStyle() & wx.TE_READONLY
	texto = panel.acercaDe.GetValue()
	assert "1.3.8" in texto and texto.count("1.3.8") == 2, "versión del complemento y del motor"
	assert "GNU" in texto and "tiresias.dll" in texto and "Unicode" in texto
	assert "Héctor J. Benítez Corredera" in texto and "Tiresias TTS" in texto
	assert not re.search(r"propiet|proprietary|All rights reserved|derechos reservados", texto, re.I)
	assert estado.registro.de_nivel("error") == []


def test_no_queda_nada_de_ibmtts_en_el_panel(entorno):
	estado, complemento, panel = entorno
	assert not hasattr(panel, "botonCopiarIbmtts") and not hasattr(panel, "_alCopiarIbmtts")
	textos = [panel.pestanas.GetPageText(i) for i in range(panel.pestanas.GetPageCount())]
	textos += [v.GetLabel() for v in _descendientes(panel)] + [panel.acercaDe.GetValue()]
	assert not [t for t in textos if "ibm" in t.lower()]


def test_cambiar_de_pestana_con_control_avance_de_pagina(entorno):
	"""wx convierte Control+Avance/Retroceso de página en un aviso de navegación que la fila de pestañas atiende.

	Aquí se envía ese aviso desde un control de la página (las teclas no se
	pueden pulsar de verdad en las pruebas). Control+Tabulador no se usa: NVDA
	lo reserva para cambiar de categoría.
	"""
	estado, complemento, panel = entorno

	def navegar(desde, adelante):
		evento = wx.NavigationKeyEvent()
		evento.SetWindowChange(True)
		evento.SetDirection(adelante)
		evento.SetFromTab(False)
		evento.SetEventObject(desde)
		evento.SetCurrentFocus(desde)
		return desde.GetParent().GetEventHandler().ProcessEvent(evento)

	assert panel.pestanas.GetSelection() == 0
	assert navegar(panel.lista, True) and panel.pestanas.GetSelection() == 1
	assert navegar(panel.listaPerfiles, True) and panel.pestanas.GetSelection() == 2
	assert navegar(panel.listaPerfiles, False) and panel.pestanas.GetSelection() == 1
	assert navegar(panel.lista, False) and panel.pestanas.GetSelection() == 0
	assert navegar(panel.lista, False) and panel.pestanas.GetSelection() == 7, "da la vuelta"


def test_anadir_editar_eliminar_y_guardar(entorno, monkeypatch):
	estado, complemento, panel = entorno
	dic = sys.modules["synthDrivers._tiresias_diccionario"]
	respuestas = [("wifi", "güifi")]
	monkeypatch.setattr(panel, "_pedirEntrada", lambda *a, **k: respuestas.pop(0))
	panel._alAnadir(None)
	assert ("wifi", "güifi") in _filas(panel)
	assert panel.lista.GetFirstSelected() == _filas(panel).index(("wifi", "güifi")), "la entrada nueva queda seleccionada"
	# Editar cambiando también la palabra.
	respuestas.append(("wi-fi", "güifi"))
	panel._alEditar(None)
	assert ("wi-fi", "güifi") in _filas(panel) and ("wifi", "güifi") not in _filas(panel)
	# Añadir una que ya existe: pregunta; con No, no cambia.
	respuestas.append(("nvda", "otra cosa"))
	estado.respuesta_mensaje = wx.NO
	panel._alAnadir(None)
	assert ("nvda", "ene uve de a") in _filas(panel)
	respuestas.append(("nvda", "otra cosa"))
	estado.respuesta_mensaje = wx.YES
	panel._alAnadir(None)
	assert ("nvda", "otra cosa") in _filas(panel)
	# Eliminar la seleccionada; la selección pasa a una vecina.
	panel.lista.Select(0)
	panel._alEliminar(None)
	assert len(_filas(panel)) == 2 and panel.lista.GetFirstSelected() == 0
	# Nada llega al disco hasta guardar.
	assert dic.leer() == [("nvda", "ene uve de a"), ("github", "guit jab")]
	panel.onSave()
	assert sorted(dic.leer()) == sorted(_filas(panel))
	assert estado.registro.de_nivel("error") == []


def test_cancelar_no_guarda(entorno, monkeypatch):
	estado, complemento, panel = entorno
	dic = sys.modules["synthDrivers._tiresias_diccionario"]
	monkeypatch.setattr(panel, "_pedirEntrada", lambda *a, **k: ("nueva", "cosa"))
	panel._alAnadir(None)
	panel.onDiscard()
	assert len(dic.leer()) == 2


def test_dialogo_de_entrada_valida(entorno):
	estado, complemento, panel = entorno
	dic = sys.modules["synthDrivers._tiresias_diccionario"]

	class Evento:
		saltado = False

		def Skip(self):  # noqa: N802
			self.saltado = True

	casos = [("", "x"), ("x", ""), ("a=b", "x"), ("#a", "x"), ("p" * 65, "x"), ("x", "t" * 257)]
	for palabra, texto in casos:
		dialogo = complemento.DialogoEntrada(panel, "título", palabra, texto)
		evento = Evento()
		estado.mensajes.clear()
		dialogo._alAceptar(evento)
		assert not evento.saltado and len(estado.mensajes) == 1, (palabra, texto)
		assert estado.mensajes[0][0] == sys.modules["globalPlugins.tiresias.comun"].mensaje_de_error(dic.validar(palabra, texto))
		dialogo.Destroy()
	dialogo = complemento.DialogoEntrada(panel, "título", " Hola ", " ola ")
	evento = Evento()
	dialogo._alAceptar(evento)
	assert evento.saltado and dialogo.entrada == ("hola", "ola")
	etiquetas = [h.GetLabel() for h in dialogo.GetChildren() if isinstance(h, wx.StaticText)]
	assert len(etiquetas) == 2 and len({_letra(e) for e in etiquetas}) == 2
	dialogo.Destroy()


def test_importar_y_exportar(entorno, monkeypatch, tmp_path):
	estado, complemento, panel = entorno
	origen = tmp_path / "importar.txt"
	origen.write_text("# comentario\nNVDA=nueva forma\nlinux\tlínux\nfonemas\t`[.1fo]\nlínea mala\n", encoding="utf-8")
	destino = tmp_path / "exportado.txt"
	rutas = [str(origen), str(destino)]

	class DialogoFalso:
		def __init__(self, *a, **k):
			pass

		def __enter__(self):
			return self

		def __exit__(self, *a):
			return False

		def ShowModal(self):  # noqa: N802
			return wx.ID_OK

		def GetPath(self):  # noqa: N802
			return rutas.pop(0)

	monkeypatch.setattr(wx, "FileDialog", DialogoFalso)
	panel._alImportar(None)
	assert _filas(panel) == [("github", "guit jab"), ("linux", "línux"), ("nvda", "nueva forma")]
	assert "2" in estado.mensajes[-1][0]
	panel._alExportar(None)
	assert destino.read_text(encoding="utf-8") == "github=guit jab\nlinux=línux\nnvda=nueva forma\n"
	assert estado.registro.de_nivel("error") == []


def test_probar_y_restablecer_piden_tiresias_activo(entorno):
	estado, complemento, panel = entorno
	panel.lista.Select(0)
	panel._alProbar(None)
	panel._alRestablecer(None)
	panel._alGuardarPerfil(None)
	assert len(estado.mensajes) == 3 and estado.dichos == []
	assert len({m[0] for m in estado.mensajes}) == 3, "cada orden explica lo suyo"
	panel.onSave()
	assert estado.registro.de_nivel("error") == [], "guardar sin Tiresias activo no falla"


def test_probar_y_restablecer_con_tiresias_activo(entorno, monkeypatch):
	estado, complemento, panel = entorno
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, estado)
	cargados = []
	original = sintetizador.cargarDiccionarioTexto
	monkeypatch.setattr(sintetizador, "cargarDiccionarioTexto", lambda texto: cargados.append(texto) or original(texto))
	monkeypatch.setattr(panel, "_pedirEntrada", lambda *a, **k: ("zeta", "ceta"))
	panel._alAnadir(None)
	panel._alProbar(None)
	assert estado.dichos == ["zeta"] and estado.cancelaciones == 1
	assert "zeta=ceta\n" in cargados[0], "se prueba con el diccionario aún sin guardar"
	recargas = []
	monkeypatch.setattr(sintetizador, "recargarDiccionario", lambda: recargas.append(1))
	panel.onDiscard()
	assert recargas == [1], "al cancelar, el motor vuelve al diccionario guardado"
	# Restablecer: con No no hace nada; con Sí vuelve a fábrica.
	sintetizador.rate = 99
	estado.respuesta_mensaje = wx.NO
	panel._alRestablecer(None)
	assert sintetizador.rate == 99
	estado.respuesta_mensaje = wx.YES
	panel._alRestablecer(None)
	assert sintetizador.rate == 50
	panel.onSave()
	assert recargas == [1, 1]
	assert estado.registro.de_nivel("error") == []


def test_complemento_global_registra_panel_y_orden(entorno, monkeypatch):
	estado, complemento, panel = entorno
	de_nvda = list(estado.categorias)
	plugin = complemento.GlobalPlugin()
	assert estado.categorias == [*de_nvda, complemento.PanelTiresias], "la categoría se añade tras las de NVDA"
	orden = complemento.GlobalPlugin.script_abrirAjustes
	assert orden.category == "Tiresias TTS" and orden.__doc__ and orden.gestures == [], "sin gesto asignado de fábrica"
	# NVDA crea el diálogo de verdad: si la categoría no fuese válida, fallaría aquí.
	_modulo, _sintetizador = nvda_falso.crear_sintetizador(monkeypatch, estado)
	complemento.abrir_panel()
	clase, argumentos, dialogo = estado.dialogos_abiertos[0]
	assert argumentos == (complemento.PanelTiresias,)
	assert isinstance(dialogo.currentCategory, complemento.PanelTiresias), "se abre directamente en la categoría de Tiresias"
	plugin.terminate()
	assert estado.categorias == de_nvda and plugin.terminado
	assert estado.registro.de_nivel("error") == []


def test_orden_de_siguiente_perfil(entorno, monkeypatch):
	estado, complemento, panel = entorno
	perfiles = sys.modules["synthDrivers._tiresias_perfiles"]
	plugin = complemento.GlobalPlugin()
	orden = complemento.GlobalPlugin.script_siguientePerfil
	assert orden.category == "Tiresias TTS" and orden.__doc__ and orden.gestures == []

	def pulsar():
		estado.dichos.clear()
		plugin.script_siguientePerfil(None)
		assert len(estado.dichos) == 1
		return estado.dichos[0]

	assert "Tiresias" in pulsar(), "avisa si hay otro sintetizador"
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, estado)
	assert len(pulsar()) > 20, "sin perfiles, dice dónde se guardan"
	perfiles.guardar({"Lento": {"rate": 30}, "ágil": {"rate": 90}, "Medio": {"rate": 60}})
	assert [(pulsar(), sintetizador.rate) for _ in range(4)] == [("Lento", 30), ("Medio", 60), ("ágil", 90), ("Lento", 30)]
	perfiles.guardar({"Medio": {"rate": 61}})
	assert pulsar() == "Medio" and sintetizador.rate == 61, "si el perfil anterior ya no existe, empieza por el primero"
	plugin.terminate()
	assert estado.registro.de_nivel("error") == []


def test_en_modo_seguro_no_se_registra_nada(monkeypatch, tmp_path, aplicacion):
	estado = nvda_falso.instalar(monkeypatch, tmp_path / "config", seguro=True)
	complemento = nvda_falso.instalar_gui(monkeypatch, estado)
	base = sys.modules["globalPluginHandler"].GlobalPlugin
	assert complemento.GlobalPlugin is base
	complemento.GlobalPlugin()
	assert complemento.PanelTiresias not in estado.categorias
	assert not hasattr(complemento.GlobalPlugin, "script_abrirAjustes")
	assert estado.temporizadores == [] and estado.peticiones == [], "ni búsquedas programadas ni red"


# ── Perfiles de voz y ayuda ────────────────────────────────────────────────

def test_perfiles_guardar_cargar_y_borrar(entorno, monkeypatch):
	estado, complemento, panel = entorno
	perfiles = sys.modules["synthDrivers._tiresias_perfiles"]
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, estado)
	assert panel.listaPerfiles.GetCount() == 0 and not panel.listaPerfiles.IsEnabled()
	assert not panel.botonCargarPerfil.IsEnabled() and not panel.botonBorrarPerfil.IsEnabled()
	assert panel.botonGuardarPerfil.IsEnabled()
	nombres = ["  Trabajo  rápido "]
	monkeypatch.setattr(panel, "_pedirNombre", lambda propuesto="": nombres.pop(0))
	sintetizador.rate = 90
	sintetizador.voice = "atlas"
	sintetizador.variant = "en-GB"
	sintetizador._soundStyle = 1
	panel._alGuardarPerfil(None)
	assert panel.listaPerfiles.GetStrings() == ["Trabajo rápido"], "el nombre se guarda limpio"
	assert panel.listaPerfiles.GetStringSelection() == "Trabajo rápido"
	assert panel.botonCargarPerfil.IsEnabled() and panel.botonBorrarPerfil.IsEnabled() and panel.listaPerfiles.IsEnabled()
	guardado = perfiles.leer()
	assert guardado["Trabajo rápido"]["rate"] == 90 and guardado["Trabajo rápido"]["voice"] == "atlas", "se escribe al momento"
	assert set(guardado["Trabajo rápido"]) == {a.id for a in sintetizador.supportedSettings} - {"_settingsVersion"}, "el perfil lo incluye todo"
	# Otro perfil con otros valores.
	sintetizador.rate = 35
	sintetizador.voice = "dafne"
	sintetizador.variant = "es-ES"
	sintetizador._soundStyle = 0
	nombres.append("Lectura")
	panel._alGuardarPerfil(None)
	assert panel.listaPerfiles.GetStrings() == ["Lectura", "Trabajo rápido"], "ordenados"
	# Cargar el primero cambia la voz de verdad y lo guarda en la configuración.
	panel.listaPerfiles.SetStringSelection("Trabajo rápido")
	panel._alCargarPerfil(None)
	assert (sintetizador.rate, sintetizador.voice, sintetizador.variant, sintetizador._soundStyle) == (90, "atlas", "en-GB", 1)
	assert estado.conf["speech"]["tiresias"]["rate"] == 90
	# Guardar con un nombre que ya existe (sin distinguir mayúsculas): pregunta.
	sintetizador.rate = 60
	nombres.append("lectura")
	estado.respuesta_mensaje = wx.NO
	panel._alGuardarPerfil(None)
	assert perfiles.leer()["Lectura"]["rate"] == 35
	nombres.append("lectura")
	estado.respuesta_mensaje = wx.YES
	panel._alGuardarPerfil(None)
	assert "Lectura" not in perfiles.leer() and perfiles.leer()["lectura"]["rate"] == 60
	assert panel.listaPerfiles.GetCount() == 2
	# Nombre no válido o cancelado: no cambia nada.
	antes = perfiles.leer()
	for malo in ("   ", "x" * 61, None):
		nombres.append(malo)
		panel._alGuardarPerfil(None)
	assert perfiles.leer() == antes
	# Borrar: con No, nada; con Sí, desaparece del fichero y de la lista.
	panel.listaPerfiles.SetStringSelection("lectura")
	estado.respuesta_mensaje = wx.NO
	panel._alBorrarPerfil(None)
	assert panel.listaPerfiles.GetCount() == 2
	estado.respuesta_mensaje = wx.YES
	panel._alBorrarPerfil(None)
	assert panel.listaPerfiles.GetStrings() == ["Trabajo rápido"] and list(perfiles.leer()) == ["Trabajo rápido"]
	panel._alBorrarPerfil(None)
	assert panel.listaPerfiles.GetCount() == 0 and perfiles.leer() == {}
	assert not panel.botonCargarPerfil.IsEnabled() and not panel.botonBorrarPerfil.IsEnabled()
	# Cancelar el diálogo de opciones no deshace los perfiles (actúan al momento).
	panel.onDiscard()
	assert estado.registro.de_nivel("error") == []


def test_perfil_de_otra_version_avisa_y_no_rompe(entorno, monkeypatch):
	estado, complemento, panel = entorno
	perfiles = sys.modules["synthDrivers._tiresias_perfiles"]
	perfiles.guardar({"Viejo": {"rate": 70, "voice": "mateo", "ajusteDelPasado": 3}})
	panel._perfiles = perfiles.leer()
	panel._rellenarPerfiles()
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, estado)
	estado.mensajes.clear()
	panel._alCargarPerfil(None)
	assert sintetizador.rate == 70 and sintetizador.voice == "tiresias"
	assert len(estado.mensajes) == 1 and "2" in estado.mensajes[0][0] and estado.mensajes[0][2] & wx.ICON_WARNING
	assert estado.registro.de_nivel("error") == []


def test_los_perfiles_se_leen_al_abrir_el_panel_y_un_fichero_roto_no_lo_impide(monkeypatch, tmp_path, aplicacion):
	estado = nvda_falso.instalar(monkeypatch, tmp_path / "config")
	perfiles = __import__("importlib").import_module("synthDrivers._tiresias_perfiles")
	perfiles.guardar({"zeta": {"rate": 1}, "Alfa": {"rate": 2}})
	complemento = nvda_falso.instalar_gui(monkeypatch, estado)
	panel = complemento.PanelTiresias(aplicacion)
	assert panel.listaPerfiles.GetStrings() == ["Alfa", "zeta"] and panel.listaPerfiles.GetSelection() == 0
	panel.Destroy()
	with open(perfiles.ruta_por_defecto(), "w", encoding="utf-8") as fichero:
		fichero.write("{roto")
	panel = complemento.PanelTiresias(aplicacion)
	assert panel.listaPerfiles.GetCount() == 0
	assert len(estado.registro.de_nivel("error")) == 1, "queda en el registro, pero el panel se abre"
	panel.Destroy()


def test_ayuda_abre_el_manual_o_avisa(entorno, monkeypatch, tmp_path):
	estado, complemento, panel = entorno
	abiertos = []
	comun = sys.modules["globalPlugins.tiresias.comun"]
	monkeypatch.setattr(comun.os, "startfile", abiertos.append, raising=False)
	panel._alAyuda(None)
	assert abiertos == [] and len(estado.mensajes) == 1, "sin manual: avisa en lugar de callar"
	manual = tmp_path / "readme.html"
	manual.write_text("<html></html>", encoding="utf-8")
	estado.ruta_doc = str(manual)
	panel._alAyuda(None)
	assert abiertos == [str(manual)] and len(estado.mensajes) == 1

	def falla(ruta):
		raise OSError("sin navegador")

	monkeypatch.setattr(comun.os, "startfile", falla, raising=False)
	panel._alAyuda(None)
	assert len(estado.mensajes) == 2 and len(estado.registro.de_nivel("error")) == 1


def test_cargar_un_perfil_refresca_la_categoria_voz_si_esta_abierta(entorno, monkeypatch):
	estado, complemento, panel = entorno
	perfiles = sys.modules["synthDrivers._tiresias_perfiles"]
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, estado)
	refrescos = []

	class PanelDeVoz:
		def updateDriverSettings(self):  # noqa: N802 - API de NVDA
			refrescos.append(sintetizador.rate)

	class PanelRoto:
		def updateDriverSettings(self):  # noqa: N802 - API de NVDA
			raise RuntimeError("panel destruido")

	dialogo = wx.GetTopLevelParent(panel)
	monkeypatch.setattr(dialogo, "catIdToInstanceMap", {0: __import__("types").SimpleNamespace(voicePanel=PanelDeVoz()), 1: panel}, raising=False)
	panel._perfiles = {"Rápido": {"rate": 88}}
	perfiles.guardar(panel._perfiles)
	panel._rellenarPerfiles()
	panel._alCargarPerfil(None)
	assert refrescos == [88], "los controles de Voz se refrescan con el valor ya aplicado"
	estado.respuesta_mensaje = wx.YES
	panel._alRestablecer(None)
	assert refrescos == [88, 50]
	# Si el refresco falla, la orden se completa igual y queda anotado sin ser un error.
	dialogo.catIdToInstanceMap[0] = PanelRoto()
	panel._alCargarPerfil(None)
	assert sintetizador.rate == 88 and estado.registro.de_nivel("error") == []
	assert any("Voz" in m for m in estado.registro.de_nivel("debugWarning"))


# ── Ajustes avanzados: pestañas Sonido, Entonación y pausas, y Lectura ───────────────

@pytest.fixture(params=["en", "es"])
def con_tiresias(request, monkeypatch, tmp_path, aplicacion):
	"""(estado, complemento, panel, sintetizador) con Tiresias ya activo al abrir el panel."""
	traducir = _traductor_es() if request.param == "es" else None
	estado = nvda_falso.instalar(monkeypatch, tmp_path / "config", traducir=traducir)
	_modulo, sintetizador = nvda_falso.crear_sintetizador(monkeypatch, estado)
	complemento = nvda_falso.instalar_gui(monkeypatch, estado)
	panel = complemento.PanelTiresias(aplicacion)
	yield estado, complemento, panel, sintetizador
	panel.Destroy()
	nvda_falso.cerrar_ventanas(estado)
	if estado.sintetizador is not None:
		estado.sintetizador.terminate()
	sintetizador.terminate()


def test_anillo_de_opciones_se_elige_y_nvda_se_entera(con_tiresias):
	estado, complemento, panel, sintetizador = con_tiresias
	variables = sys.modules["globalVars"]
	clase = sys.modules["synthSettingsRing"].SynthSettingsRing
	variables.settingsRing = anillo = clase(sintetizador)
	lista = panel.listaAnillo
	idents = panel._idsAnillo
	assert lista.GetItems() == [a.displayName for a in sintetizador.ajustesDelAnillo()]
	assert "_soundStyle" not in idents and "_bass" in idents and "_settingsVersion" not in idents
	de_fabrica = [a.id for a in sintetizador.supportedSettings if a.availableInSettingsRing]
	assert [i for n, i in enumerate(idents) if lista.IsChecked(n)] == de_fabrica
	fichero = os.path.join(os.path.dirname(sys.modules["synthDrivers._tiresias_diccionario"].ruta_por_defecto()), "anillo.json")
	panel.onSave()
	assert not os.path.exists(fichero), "sin cambios no se escribe nada"
	try:
		for ident in ("voice", "variant", "roughness", "_bass"):
			lista.Check(idents.index(ident), ident == "_bass")
		panel.onSave()
		assert [s.setting.id for s in anillo.settings] == [i for i in de_fabrica if i not in ("voice", "variant", "roughness")] + ["_bass"]
		assert anillo.currentSettingName is not None and sintetizador.initialSettingsRingSetting == 0
		# Otra sesión: el controlador lo recuerda, y su anillo empieza en la velocidad.
		sintetizador._aplicar_anillo(sys.modules["synthDrivers._tiresias_anillo"].leer())
		nuevo = clase(sintetizador)
		assert nuevo.settings[nuevo._current].setting.id == "rate" and nuevo.settings[-1].setting.id == "_bass"
		# Con todo sin marcar queda la velocidad: NVDA falla con el anillo vacío.
		for indice in range(len(idents)):
			lista.Check(indice, False)
		panel.onSave()
		assert [s.setting.id for s in anillo.settings] == ["rate"]
	finally:
		sintetizador._aplicar_anillo({})
		variables.settingsRing = None


def test_ajustes_avanzados_un_control_por_ajuste_con_su_etiqueta(con_tiresias):
	estado, complemento, panel, sintetizador = con_tiresias
	modulo_panel = sys.modules["globalPlugins.tiresias.panel"]
	avanzados = {a.id: a for a in sintetizador.ajustesAvanzados()}
	repartidos = [ident for idents in modulo_panel.AJUSTES_POR_PESTANA.values() for ident in idents]
	assert len(avanzados) == 15 and sorted(repartidos) == sorted(avanzados), "cada ajuste avanzado está en una pestaña, y solo en una"
	assert list(panel.controlesAvanzados) == repartidos and panel.notasAvanzadas == {}
	tipos = {"SpinCtrl": 0, "CheckBox": 0, "Choice": 0}
	etiquetas = []
	for clave, idents in modulo_panel.AJUSTES_POR_PESTANA.items():
		pagina = panel.paginas[clave]
		hijos = list(pagina.GetChildren())
		for ident in idents:
			control = panel.controlesAvanzados[ident]
			assert control.GetParent() is pagina, ident
			tipos[next(nombre for nombre in tipos if isinstance(control, getattr(wx, nombre)))] += 1
			if isinstance(control, wx.CheckBox):
				etiqueta = control.GetLabel()
			else:
				# La etiqueta es el control creado justo antes: así la lee el lector de pantalla.
				anterior = hijos[hijos.index(control) - 1]
				assert isinstance(anterior, wx.StaticText), ident
				etiqueta = anterior.GetLabel()
			assert etiqueta.replace("&", "").rstrip(":") == avanzados[ident].displayName, ident
			etiquetas.append(etiqueta)
		# Etiquetas, letras de acceso únicas en la pestaña y ninguna del diálogo de NVDA.
		assert len(_revisar_pagina(pagina)) == len(idents)
	assert tipos == {"SpinCtrl": 9, "CheckBox": 3, "Choice": 3}
	assert len(set(etiquetas)) == len(etiquetas)
	# Los controles muestran los valores neutros de fábrica.
	assert panel.controlesAvanzados["_brightness"].GetValue() == 50
	assert panel.controlesAvanzados["_sentencePauseMs"].GetValue() == 400
	assert panel.controlesAvanzados["_foreignWords"].GetValue() is True
	assert panel.controlesAvanzados["_phoneticSpelling"].GetValue() is False
	assert panel.controlesAvanzados["_soundStyle"].GetSelection() == 0 and panel.controlesAvanzados["_soundStyle"].GetCount() == 4
	assert panel.controlesAvanzados["_emojiMode"].GetSelection() == 2 and panel.controlesAvanzados["_emojiMode"].GetCount() == 3
	# La entonación de las preguntas es una lista de tres modos y empieza en «Como la voz clásica».
	preguntas = panel.controlesAvanzados["_questionMode"]
	assert preguntas.GetParent() is panel.paginas["entonacion"]
	assert preguntas.GetCount() == 3 and preguntas.GetSelection() == 2
	esperadas = [opcion.displayName for opcion in sintetizador.opcionesDe("_questionMode").values()]
	assert [preguntas.GetString(i) for i in range(3)] == esperadas and len(set(esperadas)) == 3
	assert (panel.controlesAvanzados["_spellingRate"].GetMin(), panel.controlesAvanzados["_spellingRate"].GetMax()) == (25, 200)
	assert (panel.controlesAvanzados["_longNumberDigits"].GetMin(), panel.controlesAvanzados["_longNumberDigits"].GetMax()) == (2, 20)
	assert estado.registro.de_nivel("error") == []


def test_ajustes_avanzados_se_aplican_al_aceptar_y_no_al_cancelar(con_tiresias):
	estado, complemento, panel, sintetizador = con_tiresias
	panel.controlesAvanzados["_brightness"].SetValue(70)
	panel.controlesAvanzados["_phoneticSpelling"].SetValue(True)
	panel.controlesAvanzados["_soundStyle"].SetSelection(2)
	panel.controlesAvanzados["_questionMode"].SetSelection(1)
	panel.controlesAvanzados["_sentencePauseMs"].SetValue(800)
	assert sintetizador._brightness == 50, "nada cambia hasta Aceptar o Aplicar"
	panel.onDiscard()
	assert (sintetizador._brightness, sintetizador._phoneticSpelling, sintetizador._soundStyle, sintetizador.pauseMode) == (50, False, 0, "0")
	assert sintetizador._questionMode == 2
	guardados = sintetizador.guardados
	# Un ajuste que cambió por otra vía mientras el panel estaba abierto no se pisa.
	sintetizador._tension = 33
	panel.onSave()
	assert (sintetizador._brightness, sintetizador._phoneticSpelling, sintetizador._soundStyle, sintetizador._sentencePauseMs) == (70, True, 2, 800)
	assert sintetizador.pauseMode == "3" == estado.conf["speech"]["tiresias"]["pauseMode"], "cambiar una pausa elige «Personalizadas»"
	assert sintetizador.numberMode == "0", "el modo de números no se toca si no se cambia su campo"
	assert sintetizador._tension == 33
	assert sintetizador._questionMode == 1 and estado.conf["speech"]["tiresias"]["_questionMode"] == 1
	assert sintetizador.guardados == guardados + 1
	assert estado.conf["speech"]["tiresias"]["_brightness"] == 70
	panel.onSave()
	assert sintetizador.guardados == guardados + 1, "sin cambios no se vuelve a guardar"
	# Restablecer pone al día los controles.
	estado.respuesta_mensaje = wx.YES
	panel._alRestablecer(None)
	assert panel.controlesAvanzados["_brightness"].GetValue() == 50
	assert panel.controlesAvanzados["_phoneticSpelling"].GetValue() is False
	assert panel.controlesAvanzados["_soundStyle"].GetSelection() == 0
	assert panel.controlesAvanzados["_questionMode"].GetSelection() == 2
	panel.onSave()
	assert sintetizador._brightness == 50 and sintetizador._questionMode == 2
	assert estado.registro.de_nivel("error") == []


# ── Ayuda contextual con Control+H ─────────────────────────────────────────


def _descendientes(ventana):
	for hijo in ventana.GetChildren():
		yield hijo
		yield from _descendientes(hijo)


def _enfocables(ventana):
	tipos = (wx.Button, wx.CheckBox, wx.Choice, wx.ListCtrl, wx.TextCtrl, wx.SpinCtrl, wx.Slider)
	return [v for v in _descendientes(ventana) if isinstance(v, tipos)]


def _control_h(ventana):
	evento = wx.KeyEvent(wx.wxEVT_CHAR_HOOK)
	evento.SetKeyCode(ord("H"))
	evento.SetControlDown(True)
	return ventana.GetEventHandler().ProcessEvent(evento), evento


def test_todos_los_controles_del_panel_tienen_ayuda(con_tiresias, monkeypatch):
	estado, complemento, panel, sintetizador = con_tiresias
	controles = _enfocables(panel)
	assert len(controles) >= 15 + 15
	dichos = set()
	for control in controles:
		monkeypatch.setattr(wx.Window, "FindFocus", staticmethod(lambda c=control: c))
		estado.dichos.clear()
		_control_h(panel)
		assert len(estado.dichos) == 1, control
		nombre, _dos, ayuda = estado.dichos[0].partition(": ")
		assert nombre and "&" not in nombre and len(ayuda) > 15, estado.dichos
		dichos.add(estado.dichos[0])
	assert len(dichos) == len(controles), "cada control tiene su propia ayuda"


def test_control_h_en_el_dialogo_de_entrada(entorno, monkeypatch):
	estado, complemento, panel = entorno
	dialogo = complemento.DialogoEntrada(panel, "Prueba")
	try:
		controles = _enfocables(dialogo)
		assert len(controles) == 4
		for control in controles:
			monkeypatch.setattr(wx.Window, "FindFocus", staticmethod(lambda c=control: c))
			estado.dichos.clear()
			_control_h(dialogo)
			assert estado.dichos and ": " in estado.dichos[0], control.GetLabel()
	finally:
		dialogo.Destroy()


def test_otras_teclas_siguen_su_camino(entorno):
	estado, complemento, panel = entorno
	evento = wx.KeyEvent(wx.wxEVT_CHAR_HOOK)
	evento.SetKeyCode(ord("J"))
	evento.SetControlDown(True)
	panel.GetEventHandler().ProcessEvent(evento)
	assert evento.GetSkipped() and estado.dichos == []


def test_control_h_en_la_categoria_voz_de_nvda(con_tiresias, aplicacion, monkeypatch):
	estado, complemento, panel, sintetizador = con_tiresias
	clase = sys.modules["gui.settingsDialogs"].VoiceSettingsPanel
	voz = clase(aplicacion)
	extension = complemento.GlobalPlugin()
	try:
		ajustes = [a for a in sintetizador.supportedSettings if not a.id.startswith("_")]
		# Además de los controles del sintetizador, el panel de Voz tiene los propios de NVDA.
		de_nvda = voz.autoLanguageSwitchingCheckbox
		controles = [c for c in _enfocables(voz) if c is not de_nvda]
		assert len(controles) == len(ajustes)
		monkeypatch.setattr(wx.Window, "FindFocus", staticmethod(lambda: de_nvda))
		_procesado, evento = _control_h(voz)
		assert estado.dichos == [] and evento.GetSkipped(), "en un control de NVDA la tecla sigue su camino"
		nombres = []
		for control in controles:
			monkeypatch.setattr(wx.Window, "FindFocus", staticmethod(lambda c=control: c))
			estado.dichos.clear()
			_control_h(voz)
			assert len(estado.dichos) == 1 and ": " in estado.dichos[0]
			nombres.append(estado.dichos[0].partition(": ")[0])
		# NVDA recoloca los controles (MoveAfterInTabOrder) y las etiquetas dejan de ir
		# justo antes de cada uno: aun así, la ayuda empieza por el nombre de cada ajuste.
		assert sorted(nombres) == sorted(a.displayName for a in ajustes)
		assert not isinstance(voz.GetChildren()[voz.GetChildren().index(voz.variantList) - 1], wx.StaticText)
		# Con otro sintetizador no dice nada.
		estado.sintetizador = None
		estado.dichos.clear()
		_control_h(voz)
		assert estado.dichos == []
		estado.sintetizador = sintetizador
	finally:
		extension.terminate()
	# Al quitar el complemento, la aplicación deja de escuchar.
	_control_h(voz)
	assert estado.dichos == []
	voz.Destroy()


def test_todo_ajuste_del_sintetizador_tiene_ayuda(con_tiresias):
	estado, complemento, panel, sintetizador = con_tiresias
	ayudas = complemento._ayuda.ayudas_de_ajustes()
	assert set(ayudas) == {a.id for a in sintetizador.supportedSettings} - {"_settingsVersion"}
