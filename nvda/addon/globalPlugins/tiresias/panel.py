# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Categoría «Tiresias TTS» de las preferencias de NVDA, repartida en pestañas.

Pestañas, en este orden:

1. Diccionario: el diccionario de pronunciación del motor.
2. Perfiles: fotografías con nombre de todos los ajustes de la voz, y el botón
   que devuelve la voz a los valores de fábrica.
3. Sonido, 4. Entonación y pausas y 5. Lectura: los ajustes avanzados del motor (los que
   no están en la categoría Voz de NVDA), agrupados por lo que cambian.
6. Actualizaciones: versiones nuevas, idiomas nuevos y el borrado completo al
   desinstalar.
7. Acerca de: versiones, licencias y el manual.

Accesibilidad:

- Cada etiqueta se crea justo antes de su control y con el mismo padre (la
  página), y el orden de creación es el de tabulación.
- Cada página lleva como nombre el título de su pestaña.
- Las teclas de acceso no se repiten dentro de una misma página ni coinciden con
  las del propio diálogo de NVDA (Categorías y Aplicar). Las de las tres
  pestañas de ajustes avanzados se reparten solas, porque sus controles salen de
  los ajustes que declara el controlador.
- Control+H dice la ayuda del control enfocado, también en la fila de pestañas.
- Las pestañas se cambian con las flechas en la fila de pestañas o con
  Control+Av Pág y Control+Re Pág desde cualquier control. Control+Tab no se
  toca: es de NVDA, para cambiar de categoría.
"""

from __future__ import annotations

import builtins
import weakref

import addonHandler
import gui
import speech
import wx
from autoSettingsUtils.driverSetting import BooleanDriverSetting, NumericDriverSetting
from gui import guiHelper, nvdaControls
from gui.settingsDialogs import NVDASettingsDialog, SettingsPanel
from logHandler import log
from synthDrivers import _tiresias_ayuda as _ayuda
from synthDrivers import _tiresias_diccionario as _diccionarios
from synthDrivers import _tiresias_perfiles as _perfiles

from . import actualizador, opciones, recursos
from .comun import NOMBRE, abrir_ayuda, aviso, mensaje_de_error, mensaje_de_error_de_nombre, sintetizador, texto_acerca_de

addonHandler.initTranslation()

#: Qué ajustes avanzados van en cada pestaña, en orden de tabulación. Un ajuste
#: nuevo del controlador que no esté aquí aparece al final de la última.
AJUSTES_POR_PESTANA: dict[str, tuple[str, ...]] = {
	"sonido": ("_soundStyle", "_brightness", "_bass", "_clarity", "_tension"),
	"entonacion": ("_questionMode", "_emphasis", "_sentencePauseMs", "_commaPauseMs"),
	"lectura": ("_longNumberDigits", "_emojiMode", "_repetitions", "_foreignWords", "_spellingRate", "_phoneticSpelling"),
}
PESTANA_POR_DEFECTO = "lectura"
PESTANA_ANILLO = "anillo"

#: Ajustes que solo valen con una opción concreta de una lista de la categoría
#: Voz: cambiarlos elige esa opción, para que nunca parezca que no hacen nada.
OPCION_QUE_NECESITA: dict[str, tuple[str, str]] = {
	"_sentencePauseMs": ("pauseMode", "3"),
	"_commaPauseMs": ("pauseMode", "3"),
	"_longNumberDigits": ("numberMode", "3"),
}


def letra_de_acceso(etiqueta: str) -> str | None:
	"""Letra de acceso de una etiqueta (la que sigue a un «&» simple), en minúscula."""
	limpia = etiqueta.replace("&&", "")
	posicion = limpia.find("&")
	return limpia[posicion + 1].lower() if 0 <= posicion < len(limpia) - 1 else None


def repartir_aceleradores(etiquetas: list[str], reservadas) -> list[str]:
	"""Pone a cada etiqueta una letra de acceso distinta de las demás y de las reservadas.

	Prefiere la inicial de una palabra y, si no queda ninguna libre, cualquier
	otra letra. Solo usa letras sin acento. La etiqueta que no encuentre letra
	se queda sin ella: se sigue llegando con el tabulador.
	"""
	usadas = {letra.lower() for letra in reservadas}
	resultado = []
	for etiqueta in etiquetas:
		iniciales = [i for i in range(len(etiqueta)) if i == 0 or not etiqueta[i - 1].isalnum()]
		candidatas = iniciales + [i for i in range(len(etiqueta)) if i not in iniciales]
		elegida = next(
			(i for i in candidatas if etiqueta[i].isascii() and etiqueta[i].isalpha() and etiqueta[i].lower() not in usadas),
			None,
		)
		if elegida is None:
			resultado.append(etiqueta.replace("&", "&&"))
			continue
		usadas.add(etiqueta[elegida].lower())
		resultado.append(etiqueta[:elegida].replace("&", "&&") + "&" + etiqueta[elegida:].replace("&", "&&"))
	return resultado


def letras_del_dialogo() -> set[str]:
	"""Letras de acceso que ya usa el diálogo de opciones de NVDA: Categorías y Aplicar.

	En inglés y en español son «c» y «a». En otros idiomas se preguntan a la
	traducción de NVDA y a la de wx, que es de donde salen esas dos etiquetas.
	"""
	letras = {"a", "c"}
	traducir_de_nvda = getattr(builtins, "_", None)
	for etiqueta in (
		traducir_de_nvda("&Categories:") if callable(traducir_de_nvda) else "",
		wx.GetStockLabel(wx.ID_APPLY),
	):
		letra = letra_de_acceso(etiqueta or "")
		if letra:
			letras.add(letra)
	return letras


class DialogoEntrada(wx.Dialog):
	"""Diálogo para añadir o editar una entrada del diccionario."""

	def __init__(self, padre, titulo: str, palabra: str = "", texto: str = ""):
		super().__init__(padre, title=titulo)
		principal = wx.BoxSizer(wx.VERTICAL)
		ayudante = guiHelper.BoxSizerHelper(self, orientation=wx.VERTICAL)
		# Translators: Label of an edit field in the dialog to add or edit an entry of the Tiresias
		# pronunciation dictionary: the word as it is written.
		self.campoPalabra = ayudante.addLabeledControl(_("&Word:"), wx.TextCtrl)
		self.campoPalabra.SetValue(palabra)
		# Translators: Label of an edit field in the dialog to add or edit an entry of the Tiresias
		# pronunciation dictionary: the text that will be spoken instead of the word.
		self.campoTexto = ayudante.addLabeledControl(_("&Spoken as:"), wx.TextCtrl)
		self.campoTexto.SetValue(texto)
		ayudante.addDialogDismissButtons(wx.OK | wx.CANCEL, separated=True)
		principal.Add(ayudante.sizer, border=guiHelper.BORDER_FOR_DIALOGS, flag=wx.ALL)
		principal.Fit(self)
		self.SetSizer(principal)
		# Translators: Help (Control+H) of the Word field of the pronunciation dictionary.
		_ayuda.poner(self.campoPalabra, _("Type the word exactly as it is written in the text. Capital and small letters are the same."))
		# Translators: Help (Control+H) of the Spoken as field of the pronunciation dictionary.
		_ayuda.poner(self.campoTexto, _("Type how you want it to sound, with ordinary letters. You can use several words."))
		# Los botones los crea wx: su ayuda se guarda por identificador.
		self.ayudas_por_id = {
			# Translators: Help (Control+H) of the OK button of a Tiresias dialog.
			wx.ID_OK: _("Accepts the entry and returns to the list. The dictionary is saved when you accept the settings."),
			# Translators: Help (Control+H) of the Cancel button of a Tiresias dialog.
			wx.ID_CANCEL: _("Closes without changing anything."),
		}
		_ayuda.instalar(self)
		self.Bind(wx.EVT_BUTTON, self._alAceptar, id=wx.ID_OK)
		self.campoPalabra.SetFocus()
		self.CentreOnParent()

	@property
	def entrada(self) -> tuple[str, str]:
		return _diccionarios.normalizar(self.campoPalabra.GetValue(), self.campoTexto.GetValue())

	def _alAceptar(self, evento):  # noqa: N802 - estilo de NVDA
		error = _diccionarios.validar(self.campoPalabra.GetValue(), self.campoTexto.GetValue())
		if error is None:
			evento.Skip()
			return
		aviso(self, mensaje_de_error(error), wx.ICON_ERROR)
		if error in (_diccionarios.ERROR_TEXTO_VACIO, _diccionarios.ERROR_TEXTO_LARGO):
			self.campoTexto.SetFocus()
		else:
			self.campoPalabra.SetFocus()


class PanelTiresias(SettingsPanel):
	"""Panel de la categoría «Tiresias TTS» de las preferencias de NVDA."""

	title = NOMBRE
	#: Paneles abiertos, para ponerlos al día cuando NVDA cambia de sintetizador.
	_abiertos: "weakref.WeakSet[PanelTiresias]" = weakref.WeakSet()

	def makeSettings(self, settingsSizer):  # noqa: N803 - firma de NVDA
		self._entradas: list[tuple[str, str]] = []
		self._cambiado = False
		#: Si «Probar» ha cargado en el motor un diccionario aún sin guardar.
		self._motorConTemporal = False
		self._perfiles: dict[str, dict] = {}
		#: Identificador del ajuste avanzado → control, en orden de tabulación.
		self.controlesAvanzados: dict[str, wx.Window] = {}
		self._avanzadosCargados: dict[str, object] = {}
		#: Clave de la pestaña → campo con el aviso de que Tiresias no es el sintetizador.
		self.notasAvanzadas: dict[str, wx.TextCtrl] = {}
		#: Clave de la pestaña → su página, y título → ayuda de Control+H de la pestaña.
		self.paginas: dict[str, wx.Panel] = {}
		self._ayudasDePestana: dict[str, str] = {}
		self._avanzadasConTiresias: bool | None = None
		#: Lista de casillas del anillo de opciones (sin ella si Tiresias no es el sintetizador).
		self.listaAnillo: nvdaControls.CustomCheckListBox | None = None

		self.pestanas = wx.Notebook(self)
		settingsSizer.Add(self.pestanas, flag=wx.EXPAND)
		self._crearDiccionario()
		self._crearPerfiles()
		self._crearAvanzadas()
		self._crearActualizaciones()
		self._crearAcercaDe()
		_ayuda.poner(self.pestanas, self._ayudaDeLaPestanaActual)
		_ayuda.instalar(self)
		self._rellenar()
		self._rellenarPerfiles()
		type(self)._abiertos.add(self)

	# ── Pestañas ───────────────────────────────────────────────────────────

	def _nuevaPagina(self, clave: str, titulo: str, ayuda: str):  # noqa: N802 - estilo de NVDA
		"""Añade una pestaña vacía. Devuelve la página y el ayudante para llenarla."""
		# El nombre de la página es el título de su pestaña: el lector lo dice al entrar en ella.
		pagina = wx.Panel(self.pestanas, name=titulo)
		pagina.SetLabel(titulo)
		self.pestanas.AddPage(pagina, titulo)
		self.paginas[clave] = pagina
		self._ayudasDePestana[titulo] = ayuda
		return pagina, self._ayudanteDe(pagina)

	@staticmethod
	def _ayudanteDe(pagina):  # noqa: N802 - estilo de NVDA
		ayudante = guiHelper.BoxSizerHelper(pagina, orientation=wx.VERTICAL)
		borde = wx.BoxSizer(wx.VERTICAL)
		borde.Add(ayudante.sizer, proportion=1, flag=wx.EXPAND | wx.ALL, border=guiHelper.BORDER_FOR_DIALOGS)
		pagina.SetSizer(borde)
		return ayudante

	def _ayudaDeLaPestanaActual(self) -> str:  # noqa: N802 - estilo de NVDA
		indice = self.pestanas.GetSelection()
		ayuda = self._ayudasDePestana.get(self.pestanas.GetPageText(indice), "") if indice != wx.NOT_FOUND else ""
		# Translators: Help (Control+H) of the row of tabs of the Tiresias settings panel. It is said after
		# the help of the selected tab.
		comun = _("Change tab with the left and right arrows here, or with Control+Page Down and Control+Page Up from any control.")
		return f"{ayuda} {comun}".strip()

	# ── Pestaña «Diccionario» ──────────────────────────────────────────────

	def _crearDiccionario(self) -> None:  # noqa: N802 - estilo de NVDA
		pagina, ayudante = self._nuevaPagina(
			"diccionario",
			# Translators: Title of a tab of the Tiresias settings panel.
			_("Dictionary"),
			# Translators: Help (Control+H) of a tab of the Tiresias settings panel.
			_("Words that Tiresias must say in a different way from how they are written."),
		)
		try:
			self._entradas = sorted(_diccionarios.leer())
		except Exception:
			log.error("Tiresias: no se pudo leer el diccionario de pronunciación", exc_info=True)
		self.lista = ayudante.addLabeledControl(
			# Translators: Label of the list of entries of the pronunciation dictionary in the
			# Tiresias settings panel.
			_("&Pronunciation dictionary:"),
			wx.ListCtrl,
			style=wx.LC_REPORT | wx.LC_SINGLE_SEL,
			size=self.scaleSize((520, 200)),
		)
		# Translators: Header of a column of the pronunciation dictionary in the Tiresias settings
		# panel: the word as it is written.
		self.lista.InsertColumn(0, _("Word"), width=self.scaleSize(180))
		# Translators: Header of a column of the pronunciation dictionary in the Tiresias settings
		# panel: the text that is spoken instead of the word.
		self.lista.InsertColumn(1, _("Spoken as"), width=self.scaleSize(320))
		self.lista.Bind(wx.EVT_LIST_ITEM_SELECTED, self._alCambiarSeleccion)
		self.lista.Bind(wx.EVT_LIST_ITEM_DESELECTED, self._alCambiarSeleccion)
		self.lista.Bind(wx.EVT_LIST_ITEM_ACTIVATED, self._alEditar)

		botones = guiHelper.ButtonHelper(wx.HORIZONTAL)
		# Translators: Label of a button in the Tiresias settings panel: adds an entry to the
		# pronunciation dictionary.
		self.botonAnadir = botones.addButton(pagina, label=_("A&dd..."))
		self.botonAnadir.Bind(wx.EVT_BUTTON, self._alAnadir)
		# Translators: Label of a button in the Tiresias settings panel: edits the selected entry of
		# the pronunciation dictionary.
		self.botonEditar = botones.addButton(pagina, label=_("&Edit..."))
		self.botonEditar.Bind(wx.EVT_BUTTON, self._alEditar)
		# Translators: Label of a button in the Tiresias settings panel: removes the selected entry
		# of the pronunciation dictionary.
		self.botonEliminar = botones.addButton(pagina, label=_("&Remove"))
		self.botonEliminar.Bind(wx.EVT_BUTTON, self._alEliminar)
		# Translators: Label of a button in the Tiresias settings panel: speaks the selected entry
		# of the pronunciation dictionary.
		self.botonProbar = botones.addButton(pagina, label=_("&Test"))
		self.botonProbar.Bind(wx.EVT_BUTTON, self._alProbar)
		ayudante.addItem(botones)

		botonesFichero = guiHelper.ButtonHelper(wx.HORIZONTAL)
		# Translators: Label of a button in the Tiresias settings panel: adds to the pronunciation
		# dictionary the entries of a text file.
		self.botonImportar = botonesFichero.addButton(pagina, label=_("&Import..."))
		self.botonImportar.Bind(wx.EVT_BUTTON, self._alImportar)
		# Translators: Label of a button in the Tiresias settings panel: saves the pronunciation
		# dictionary to a text file.
		self.botonExportar = botonesFichero.addButton(pagina, label=_("E&xport..."))
		self.botonExportar.Bind(wx.EVT_BUTTON, self._alExportar)
		ayudante.addItem(botonesFichero)
		for control, texto in (
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.lista, _("Words that Tiresias says in a different way from how they are written. Press Enter on an entry to edit it.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonAnadir, _("Adds a word to the dictionary and asks how it should sound.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonEditar, _("Changes the selected entry.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonEliminar, _("Removes the selected entry from the list. It is not saved until you accept or apply.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonProbar, _("Speaks the selected word with the dictionary as it is in the list, even if it is not saved yet.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonImportar, _("Adds the entries of a text file with one word=pronunciation per line. If a word already exists, it is replaced.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonExportar, _("Saves a copy of the dictionary in a text file, to share it or to use it on another computer.")),
		):
			_ayuda.poner(control, texto)

	# ── Pestaña «Perfiles» ─────────────────────────────────────────────────

	def _crearPerfiles(self) -> None:  # noqa: N802 - estilo de NVDA
		pagina, ayudante = self._nuevaPagina(
			"perfiles",
			# Translators: Title of a tab of the Tiresias settings panel.
			_("Profiles"),
			# Translators: Help (Control+H) of a tab of the Tiresias settings panel.
			_("Saved combinations of all the voice settings, and the button that returns the voice to its factory values."),
		)
		try:
			self._perfiles = _perfiles.leer()
		except Exception:
			log.error("Tiresias: no se pudieron leer los perfiles de voz", exc_info=True)
		self.listaPerfiles = ayudante.addLabeledControl(
			# Translators: Label of the list of saved voice profiles in the Tiresias settings panel.
			# A voice profile is a named snapshot of every setting of the synthesizer.
			_("Voice pro&files:"),
			wx.Choice,
			choices=[],
		)
		self.listaPerfiles.Bind(wx.EVT_CHOICE, self._alCambiarPerfil)
		botonesPerfil = guiHelper.ButtonHelper(wx.HORIZONTAL)
		# Translators: Label of a button in the Tiresias settings panel: saves every current setting
		# of the synthesizer as a named voice profile.
		self.botonGuardarPerfil = botonesPerfil.addButton(pagina, label=_("&Save current voice as a profile..."))
		self.botonGuardarPerfil.Bind(wx.EVT_BUTTON, self._alGuardarPerfil)
		# Translators: Label of a button in the Tiresias settings panel: applies the selected voice
		# profile to the synthesizer.
		self.botonCargarPerfil = botonesPerfil.addButton(pagina, label=_("&Load profile"))
		self.botonCargarPerfil.Bind(wx.EVT_BUTTON, self._alCargarPerfil)
		# Translators: Label of a button in the Tiresias settings panel: deletes the selected voice
		# profile.
		self.botonBorrarPerfil = botonesPerfil.addButton(pagina, label=_("Delete pr&ofile"))
		self.botonBorrarPerfil.Bind(wx.EVT_BUTTON, self._alBorrarPerfil)
		ayudante.addItem(botonesPerfil)
		# Translators: Label of a button in the Tiresias settings panel.
		self.botonRestablecer = ayudante.addItem(wx.Button(pagina, label=_("Reset voice to factor&y defaults")))
		self.botonRestablecer.Bind(wx.EVT_BUTTON, self._alRestablecer)
		for control, texto in (
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.listaPerfiles, _("Saved combinations of all the voice settings. Choose one and press Load profile.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonGuardarPerfil, _("Asks for a name and saves all the current voice settings with it, so that you can return to them later.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonCargarPerfil, _("Applies the chosen profile right away and saves the settings.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonBorrarPerfil, _("Deletes the chosen profile after asking. The current voice does not change.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonRestablecer, _("Returns all the voice settings to their factory values after asking. The language, the dictionary and the profiles do not change.")),
		):
			_ayuda.poner(control, texto)

	# ── Pestañas de ajustes avanzados: «Sonido», «Entonación y pausas» y «Lectura» ──

	# Son los parámetros del motor que no están en la categoría Voz de NVDA. Los
	# controles se crean a partir de los ajustes que declara el controlador (los
	# de identificador con «_»), así que uno nuevo aparece aquí sin tocar el
	# panel. Se aplican con Aceptar o Aplicar.

	def _crearAvanzadas(self) -> None:  # noqa: N802 - estilo de NVDA
		for clave, titulo, ayuda in (
			(
				"sonido",
				# Translators: Title of a tab of the Tiresias settings panel: the colour of the voice.
				_("Sound"),
				# Translators: Help (Control+H) of a tab of the Tiresias settings panel.
				_("How the voice sounds: its character, treble, bass, clarity of the consonants and tension."),
			),
			(
				"entonacion",
				# Translators: Title of a tab of the Tiresias settings panel: melody and pauses of speech.
				_("Intonation and pauses"),
				# Translators: Help (Control+H) of a tab of the Tiresias settings panel.
				_("The melody of questions, the emphasis and the length of the pauses."),
			),
			(
				"lectura",
				# Translators: Title of a tab of the Tiresias settings panel: how text is read.
				_("Reading"),
				# Translators: Help (Control+H) of a tab of the Tiresias settings panel.
				_("Long numbers, emojis, English words and spelling. How much is said in full is chosen with Text reading, in the Speech category."),
			),
			(
				PESTANA_ANILLO,
				# Translators: Title of a tab of the Tiresias settings panel: which settings appear in the
				# synth settings ring of NVDA (NVDA+Control+arrows).
				_("Settings ring"),
				# Translators: Help (Control+H) of a tab of the Tiresias settings panel.
				_("Which settings of the voice you go through with NVDA+Control+arrows (NVDA+Shift+Control+arrows on laptops)."),
			),
		):
			self._nuevaPagina(clave, titulo, ayuda)
		self._llenarAvanzadas()

	def _llenarAvanzadas(self) -> None:  # noqa: N802 - estilo de NVDA
		"""Crea los controles de las cuatro pestañas según haya o no Tiresias como sintetizador."""
		self.controlesAvanzados = {}
		self._avanzadosCargados = {}
		self.notasAvanzadas = {}
		actual = sintetizador()
		self._avanzadasConTiresias = actual is not None
		reservadas = letras_del_dialogo()
		ajustes = {}
		if actual is not None:
			try:
				ajustes = {ajuste.id: ajuste for ajuste in actual.ajustesAvanzados()}
			except Exception:
				log.error("Tiresias: no se pudieron leer los ajustes avanzados", exc_info=True)
		repartidos = {ident for idents in AJUSTES_POR_PESTANA.values() for ident in idents}
		ayudas = _ayuda.ayudas_de_ajustes()
		for clave, idents in AJUSTES_POR_PESTANA.items():
			pagina = self.paginas[clave]
			ayudante = self._ayudanteDe(pagina)
			if actual is None:
				self._crearNota(clave, pagina, ayudante, reservadas)
				continue
			propios = [ident for ident in idents if ident in ajustes]
			if clave == PESTANA_POR_DEFECTO:
				propios += [ident for ident in ajustes if ident not in repartidos]
			try:
				etiquetas = repartir_aceleradores([self._etiquetaDe(actual, ajustes[i]) for i in propios], reservadas)
				for ident, etiqueta in zip(propios, etiquetas):
					control = self._crearControlAvanzado(actual, ajustes[ident], etiqueta, pagina, ayudante)
					_ayuda.poner(control, ayudas.get(ident, ""))
					self.controlesAvanzados[ident] = control
			except Exception:
				log.error(f"Tiresias: no se pudieron crear los ajustes de la pestaña {clave!r}", exc_info=True)
		self._llenarAnillo(actual, reservadas)
		self._rellenarAvanzados()

	def _llenarAnillo(self, actual, reservadas) -> None:  # noqa: N802 - estilo de NVDA
		"""Crea la lista de casillas de los ajustes que salen en el anillo de opciones."""
		self.listaAnillo = None
		self._idsAnillo: list[str] = []
		pagina = self.paginas[PESTANA_ANILLO]
		ayudante = self._ayudanteDe(pagina)
		if actual is None:
			self._crearNota(PESTANA_ANILLO, pagina, ayudante, reservadas)
			return
		try:
			ajustes = actual.ajustesDelAnillo()
			self._idsAnillo = [ajuste.id for ajuste in ajustes]
			# Translators: Label of a list of checkboxes in the Settings ring tab of the Tiresias settings panel.
			etiqueta = repartir_aceleradores([_("Settings that appear in the ring:")], reservadas)[0]
			self.listaAnillo = ayudante.addLabeledControl(
				etiqueta,
				nvdaControls.CustomCheckListBox,
				choices=[ajuste.displayName for ajuste in ajustes],
			)
			for indice, ajuste in enumerate(ajustes):
				self.listaAnillo.Check(indice, bool(ajuste.availableInSettingsRing))
			self.listaAnillo.SetSelection(0)
			self._anilloCargado = self._valorDelAnillo()
			_ayuda.poner(
				self.listaAnillo,
				# Translators: Help (Control+H) of the list of the Settings ring tab of the Tiresias settings panel.
				_("Press Space to check or uncheck each setting. Those checked appear when you go through the settings of the voice with NVDA+Control+left and right arrows, and are changed with the up and down arrows. If you uncheck them all, Rate stays. The order cannot be changed."),
			)
		except Exception:
			log.error("Tiresias: no se pudo crear la lista del anillo de opciones", exc_info=True)

	def _valorDelAnillo(self) -> dict[str, bool]:  # noqa: N802 - estilo de NVDA
		return {ident: bool(self.listaAnillo.IsChecked(indice)) for indice, ident in enumerate(self._idsAnillo)}

	def _guardarAnillo(self) -> None:  # noqa: N802 - estilo de NVDA
		actual = sintetizador()
		if actual is None or self.listaAnillo is None:
			return
		elegidos = self._valorDelAnillo()
		if elegidos == self._anilloCargado:
			return
		try:
			actual.elegirAnillo(elegidos)
			self._anilloCargado = elegidos
		except Exception:
			log.error("Tiresias: no se pudo guardar la elección del anillo de opciones", exc_info=True)
			wx.CallAfter(
				aviso,
				None,
				# Translators: Error shown when the choice of the Settings ring tab of Tiresias cannot be saved.
				_("The settings of the ring could not be saved. See the NVDA log for details."),
				wx.ICON_ERROR,
			)

	@staticmethod
	def _etiquetaDe(actual, ajuste) -> str:  # noqa: N802 - estilo de NVDA
		if isinstance(ajuste, BooleanDriverSetting):
			return ajuste.displayName
		return f"{ajuste.displayName}:"

	@staticmethod
	def _crearControlAvanzado(actual, ajuste, etiqueta: str, pagina, ayudante):  # noqa: N802 - estilo de NVDA
		if isinstance(ajuste, BooleanDriverSetting):
			return ayudante.addItem(wx.CheckBox(pagina, label=etiqueta))
		if isinstance(ajuste, NumericDriverSetting) and not actual.tieneOpciones(ajuste.id):
			return ayudante.addLabeledControl(etiqueta, wx.SpinCtrl, min=ajuste.minVal, max=ajuste.maxVal)
		opciones_del_ajuste = actual.opcionesDe(ajuste.id)
		return ayudante.addLabeledControl(
			etiqueta,
			wx.Choice,
			choices=[opcion.displayName for opcion in opciones_del_ajuste.values()],
		)

	def _crearNota(self, clave: str, pagina, ayudante, reservadas) -> None:  # noqa: N802 - estilo de NVDA
		"""Sin Tiresias como sintetizador no hay ajustes que mostrar: se explica en un campo que se puede leer."""
		# Translators: Label of a read-only field shown in the Sound, Intonation and pauses and Reading tabs of the
		# Tiresias settings panel while NVDA is using another synthesizer.
		etiqueta = repartir_aceleradores([_("Information:")], reservadas)[0]
		nota = ayudante.addLabeledControl(
			etiqueta,
			wx.TextCtrl,
			# Translators: Shown in the Sound, Intonation and pauses and Reading tabs of the Tiresias settings panel
			# while NVDA is using another synthesizer.
			value=_("Choose Tiresias as the synthesizer in the Speech category to change these settings."),
			style=wx.TE_MULTILINE | wx.TE_READONLY,
			size=self.scaleSize((500, 60)),
		)
		# Translators: Help (Control+H) of a control in the Tiresias settings panel.
		_ayuda.poner(nota, _("These settings belong to the Tiresias synthesizer. They appear here as soon as Tiresias is the synthesizer of NVDA."))
		self.notasAvanzadas[clave] = nota

	def _rellenarAvanzados(self) -> None:  # noqa: N802 - estilo de NVDA
		"""Pone en los controles los valores actuales del sintetizador."""
		actual = sintetizador()
		if actual is None:
			return
		for ident, control in self.controlesAvanzados.items():
			try:
				valor = getattr(actual, ident)
				if isinstance(control, wx.CheckBox):
					control.SetValue(bool(valor))
				elif isinstance(control, wx.SpinCtrl):
					control.SetValue(int(valor))
				else:
					claves = list(actual.opcionesDe(ident))
					control.SetSelection(claves.index(str(valor)) if str(valor) in claves else 0)
				self._avanzadosCargados[ident] = self._valorAvanzado(actual, ident, control)
			except Exception:
				log.debugWarning(f"Tiresias: no se pudo mostrar el ajuste avanzado {ident!r}", exc_info=True)

	@staticmethod
	def _valorAvanzado(actual, ident: str, control):  # noqa: N802 - estilo de NVDA
		if isinstance(control, wx.CheckBox):
			return bool(control.GetValue())
		if isinstance(control, wx.SpinCtrl):
			return int(control.GetValue())
		claves = list(actual.opcionesDe(ident))
		return claves[control.GetSelection()]

	def _guardarAvanzados(self) -> None:  # noqa: N802 - estilo de NVDA
		"""Aplica al sintetizador los ajustes avanzados que se han cambiado y los guarda."""
		actual = sintetizador()
		if actual is None or not self.controlesAvanzados:
			return
		cambiado = refrescar = False
		for ident, control in self.controlesAvanzados.items():
			try:
				valor = self._valorAvanzado(actual, ident, control)
				# Solo lo que la persona ha tocado: lo demás pudo cambiar por otra
				# vía (un perfil cargado, el propio NVDA) y no debe pisarse.
				if valor == self._avanzadosCargados.get(ident):
					continue
				setattr(actual, ident, valor)
				if ident in OPCION_QUE_NECESITA:
					setattr(actual, *OPCION_QUE_NECESITA[ident])
					refrescar = True
				self._avanzadosCargados[ident] = valor
				cambiado = True
			except Exception:
				log.error(f"Tiresias: no se pudo aplicar el ajuste avanzado {ident!r}", exc_info=True)
		if cambiado:
			try:
				actual.saveSettings()
			except Exception:
				log.error("Tiresias: no se pudieron guardar los ajustes avanzados", exc_info=True)
		if refrescar:
			self._refrescarPanelDeVoz()

	def alCambiarSintetizador(self) -> None:  # noqa: N802 - estilo de NVDA
		"""NVDA ha cambiado de sintetizador con el panel abierto: las pestañas de ajustes se ponen al día."""
		if (sintetizador() is not None) == self._avanzadasConTiresias:
			# Mismos controles (o las mismas notas): solo cambian los valores.
			self._rellenarAvanzados()
			return
		foco = wx.Window.FindFocus()
		paginas = [self.paginas[clave] for clave in (*AJUSTES_POR_PESTANA, PESTANA_ANILLO)]
		tenia_el_foco = False
		while foco is not None and not tenia_el_foco:
			tenia_el_foco = foco in paginas
			foco = foco.GetParent()
		for pagina in paginas:
			pagina.DestroyChildren()
		self._llenarAvanzadas()
		for pagina in paginas:
			pagina.Layout()
		self.Layout()
		avisar = getattr(self, "_sendLayoutUpdatedEvent", None)
		if avisar is not None:
			avisar()
		if tenia_el_foco:
			# El control enfocado ya no existe: el foco vuelve a la fila de pestañas.
			self.pestanas.SetFocus()

	@classmethod
	def ponerAlDiaLosAbiertos(cls) -> None:  # noqa: N802 - estilo de NVDA
		for panel in list(cls._abiertos):
			try:
				if panel:
					panel.alCambiarSintetizador()
			except Exception:
				log.error("Tiresias: no se pudo poner al día el panel tras cambiar de sintetizador", exc_info=True)

	# ── Pestaña «Actualizaciones» ──────────────────────────────────────────

	def _crearActualizaciones(self) -> None:  # noqa: N802 - estilo de NVDA
		pagina, ayudante = self._nuevaPagina(
			"actualizaciones",
			# Translators: Title of a tab of the Tiresias settings panel.
			_("Updates"),
			# Translators: Help (Control+H) of a tab of the Tiresias settings panel.
			_("New versions of the add-on, new translations and what is removed when the add-on is uninstalled."),
		)
		guardadas = opciones.opciones()
		self._opcionesCargadas = dict(guardadas)
		self.casillaActualizaciones = ayudante.addItem(
			# Translators: Label of a checkbox in the Updates tab of the Tiresias settings panel.
			wx.CheckBox(pagina, label=_("Check for new versions of Tiresias TTS a&utomatically")),
		)
		self.casillaActualizaciones.SetValue(guardadas["buscarActualizaciones"])
		self.casillaRecursos = ayudante.addItem(
			# Translators: Label of a checkbox in the Updates tab of the Tiresias settings panel.
			wx.CheckBox(pagina, label=_("Update the &languages and the user guide automatically")),
		)
		self.casillaRecursos.SetValue(guardadas["actualizarRecursos"])
		botones = guiHelper.ButtonHelper(wx.HORIZONTAL)
		# Translators: Label of a button in the Updates tab of the Tiresias settings panel.
		self.botonBuscarVersion = botones.addButton(pagina, label=_("Check for a new &version now"))
		self.botonBuscarVersion.Bind(wx.EVT_BUTTON, self._alBuscarVersion)
		# Translators: Label of a button in the Updates tab of the Tiresias settings panel.
		self.botonBuscarRecursos = botones.addButton(pagina, label=_("Check for new languages and &documentation now"))
		self.botonBuscarRecursos.Bind(wx.EVT_BUTTON, self._alBuscarRecursos)
		ayudante.addItem(botones)
		self.casillaBorrar = ayudante.addItem(
			# Translators: Label of a checkbox in the Updates tab of the Tiresias settings panel.
			wx.CheckBox(pagina, label=_("&Remove every trace of Tiresias TTS when the add-on is uninstalled")),
		)
		self.casillaBorrar.SetValue(guardadas["borrarAlDesinstalar"])
		for control, texto in (
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.casillaActualizaciones, _("Once a day, Tiresias asks GitHub whether there is a newer version of the add-on and offers to install it. Nothing about you or your computer is sent. Only versions signed by the author are accepted.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.casillaRecursos, _("Once a day, Tiresias downloads new translations of the add-on and of its user guide when there are any, without waiting for a new version. They are seen after restarting NVDA. The languages in which the voice speaks are part of the speech engine and only change with a new version of the add-on.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonBuscarVersion, _("Checks right now whether there is a newer version of the add-on and tells you the result.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.botonBuscarRecursos, _("Checks right now whether there are newer translations or a newer user guide, installs them and tells you the result.")),
			# Translators: Help (Control+H) of a control in the Tiresias settings panel.
			(self.casillaBorrar, _("If it is checked, uninstalling the add-on also deletes everything it has left in NVDA: the voice settings of Tiresias in every configuration profile, the NVDA voice dictionaries of its voices, the pronunciation dictionary, the voice profiles, these options and the gestures assigned to its commands. If it is not checked, all that is kept for a later installation. Updating the add-on never deletes anything.")),
		):
			_ayuda.poner(control, texto)

	def _alBuscarVersion(self, evento):  # noqa: N802 - estilo de NVDA
		actualizador.obtener().comprobar(manual=True)

	def _alBuscarRecursos(self, evento):  # noqa: N802 - estilo de NVDA
		recursos.obtener().comprobar(manual=True)

	def _guardarOpciones(self) -> None:  # noqa: N802 - estilo de NVDA
		nuevas = {
			"buscarActualizaciones": bool(self.casillaActualizaciones.GetValue()),
			"actualizarRecursos": bool(self.casillaRecursos.GetValue()),
			"borrarAlDesinstalar": bool(self.casillaBorrar.GetValue()),
		}
		if nuevas == self._opcionesCargadas:
			return
		if not opciones.guardar_opciones(nuevas):
			wx.CallAfter(
				aviso,
				None,
				# Translators: Error shown when the options of the Updates tab of Tiresias cannot be saved.
				_("The update options could not be saved. See the NVDA log for details."),
				wx.ICON_ERROR,
			)
			return
		self._opcionesCargadas = nuevas
		# La búsqueda automática se activa o se para al momento, sin reiniciar NVDA.
		actualizador.obtener().al_cambiar_opciones()
		recursos.obtener().al_cambiar_opciones()

	# ── Pestaña «Acerca de» ────────────────────────────────────────────────

	def _crearAcercaDe(self) -> None:  # noqa: N802 - estilo de NVDA
		pagina, ayudante = self._nuevaPagina(
			"acerca",
			# Translators: Title of a tab of the Tiresias settings panel.
			_("About"),
			# Translators: Help (Control+H) of a tab of the Tiresias settings panel.
			_("Author, versions, licenses and the user guide."),
		)
		self.acercaDe = ayudante.addLabeledControl(
			# Translators: Label of a read-only text box in the Tiresias settings panel with the
			# versions and the licenses of the add-on.
			_("A&bout:"),
			wx.TextCtrl,
			value=texto_acerca_de(),
			style=wx.TE_MULTILINE | wx.TE_READONLY,
			size=self.scaleSize((500, 110)),
		)
		# Translators: Label of a button in the Tiresias settings panel: opens the user guide of
		# the add-on.
		self.botonAyuda = ayudante.addItem(wx.Button(pagina, label=_("&Help")))
		self.botonAyuda.Bind(wx.EVT_BUTTON, self._alAyuda)
		# Translators: Help (Control+H) of a control in the Tiresias settings panel.
		_ayuda.poner(self.acercaDe, _("Author, versions and licenses. Read it with the arrow keys."))
		# Translators: Help (Control+H) of a control in the Tiresias settings panel.
		_ayuda.poner(self.botonAyuda, _("Opens the complete user guide. For the help of a single control, press Control+H on it."))

	def _alAyuda(self, evento):  # noqa: N802 - estilo de NVDA
		abrir_ayuda(self)

	# ── Lista del diccionario ──────────────────────────────────────────────

	def _seleccionada(self) -> int:
		return self.lista.GetFirstSelected()

	def _rellenar(self, seleccionar: int | None = None) -> None:
		self.lista.DeleteAllItems()
		for palabra, texto in self._entradas:
			self.lista.Append((palabra, texto))
		if self._entradas and seleccionar is not None:
			indice = max(0, min(seleccionar, len(self._entradas) - 1))
			self.lista.Select(indice)
			self.lista.Focus(indice)
		self._actualizarBotones()

	def _actualizarBotones(self) -> None:  # noqa: N802 - estilo de NVDA
		hay = self._seleccionada() >= 0
		for boton in (self.botonEditar, self.botonEliminar, self.botonProbar):
			boton.Enable(hay)
		self.botonExportar.Enable(bool(self._entradas))

	def _alCambiarSeleccion(self, evento):  # noqa: N802 - estilo de NVDA
		evento.Skip()
		self._actualizarBotones()

	def _guardarEntrada(self, entrada: tuple[str, str], sustituye: str | None = None) -> None:  # noqa: N802
		"""Añade o cambia una entrada y deja la lista ordenada con ella seleccionada."""
		actuales = dict(self._entradas)
		if sustituye is not None:
			actuales.pop(sustituye, None)
		actuales[entrada[0]] = entrada[1]
		self._entradas = sorted(actuales.items())
		self._cambiado = True
		self._rellenar(seleccionar=[palabra for palabra, _texto in self._entradas].index(entrada[0]))
		self.lista.SetFocus()

	def _pedirEntrada(self, titulo: str, palabra: str = "", texto: str = "") -> tuple[str, str] | None:  # noqa: N802
		with DialogoEntrada(self, titulo, palabra, texto) as dialogo:
			if dialogo.ShowModal() != wx.ID_OK:
				return None
			return dialogo.entrada

	def _alAnadir(self, evento):  # noqa: N802 - estilo de NVDA
		# Translators: Title of the dialog to add an entry to the Tiresias pronunciation dictionary.
		entrada = self._pedirEntrada(_("Add dictionary entry"))
		if entrada is None:
			return
		if entrada[0] in dict(self._entradas):
			respuesta = gui.messageBox(
				# Translators: Question shown when the word typed in the Tiresias pronunciation
				# dictionary already has an entry. {word} is that word.
				_("The dictionary already has an entry for {word}. Do you want to replace it?").format(
					word=entrada[0],
				),
				NOMBRE,
				wx.YES_NO | wx.NO_DEFAULT | wx.ICON_QUESTION,
				self,
			)
			if respuesta != wx.YES:
				return
		self._guardarEntrada(entrada)

	def _alEditar(self, evento):  # noqa: N802 - estilo de NVDA
		indice = self._seleccionada()
		if indice < 0:
			return
		palabra, texto = self._entradas[indice]
		# Translators: Title of the dialog to edit an entry of the Tiresias pronunciation dictionary.
		entrada = self._pedirEntrada(_("Edit dictionary entry"), palabra, texto)
		if entrada is not None:
			self._guardarEntrada(entrada, sustituye=palabra)

	def _alEliminar(self, evento):  # noqa: N802 - estilo de NVDA
		indice = self._seleccionada()
		if indice < 0:
			return
		del self._entradas[indice]
		self._cambiado = True
		self._rellenar(seleccionar=indice)
		# El botón puede haber quedado desactivado: el foco no debe perderse.
		self.lista.SetFocus()

	def _alProbar(self, evento):  # noqa: N802 - estilo de NVDA
		indice = self._seleccionada()
		if indice < 0:
			return
		actual = sintetizador()
		if actual is None:
			aviso(
				self,
				# Translators: Shown when the Test button of the Tiresias pronunciation dictionary is
				# pressed while NVDA is using another synthesizer.
				_("To test an entry, first choose Tiresias as the synthesizer in the Speech category."),
			)
			return
		try:
			# El motor recibe el diccionario tal como está en la lista, aunque aún
			# no se haya guardado; al cancelar se vuelve a cargar el guardado.
			actual.cargarDiccionarioTexto(_diccionarios.a_texto(self._entradas))
			self._motorConTemporal = True
			speech.cancelSpeech()
			speech.speakMessage(self._entradas[indice][0])
		except Exception:
			log.error("Tiresias: no se pudo probar la entrada del diccionario", exc_info=True)

	# ── Importar y exportar ────────────────────────────────────────────────

	def _comodin(self) -> str:
		# Translators: File type shown in the dialogs to import or export the Tiresias
		# pronunciation dictionary.
		texto = _("Text files (*.txt)")
		# Translators: File type shown in the dialogs to import or export the Tiresias
		# pronunciation dictionary.
		todos = _("All files (*.*)")
		return f"{texto}|*.txt|{todos}|*.*"

	def _alImportar(self, evento):  # noqa: N802 - estilo de NVDA
		with wx.FileDialog(
			self,
			# Translators: Title of the dialog to choose a pronunciation dictionary file to import
			# into Tiresias.
			_("Import pronunciation dictionary"),
			wildcard=self._comodin(),
			style=wx.FD_OPEN | wx.FD_FILE_MUST_EXIST,
		) as dialogo:
			if dialogo.ShowModal() != wx.ID_OK:
				return
			ruta = dialogo.GetPath()
		try:
			nuevas = _diccionarios.leer(ruta)
		except Exception:
			log.error(f"Tiresias: no se pudo importar el diccionario {ruta}", exc_info=True)
			# Translators: Error shown when a pronunciation dictionary file cannot be read.
			aviso(self, _("The file could not be read."), wx.ICON_ERROR)
			return
		if not nuevas:
			aviso(
				self,
				# Translators: Shown when the file chosen to import into the Tiresias pronunciation
				# dictionary has no valid entries. Each line must look like word=text.
				_("The file has no valid entries. Each line must have the form word=text."),
				wx.ICON_WARNING,
			)
			return
		self._entradas = sorted(_diccionarios.fusionar(self._entradas, nuevas))
		self._cambiado = True
		self._rellenar(seleccionar=0)
		aviso(
			self,
			# Translators: Shown after importing a file into the Tiresias pronunciation dictionary.
			# {count} is the number of entries read from the file.
			_("Entries imported: {count}.").format(count=len(nuevas)),
		)
		self.lista.SetFocus()

	def _alExportar(self, evento):  # noqa: N802 - estilo de NVDA
		with wx.FileDialog(
			self,
			# Translators: Title of the dialog to choose where to save a copy of the Tiresias
			# pronunciation dictionary.
			_("Export pronunciation dictionary"),
			defaultFile=_diccionarios.NOMBRE_FICHERO,
			wildcard=self._comodin(),
			style=wx.FD_SAVE | wx.FD_OVERWRITE_PROMPT,
		) as dialogo:
			if dialogo.ShowModal() != wx.ID_OK:
				return
			ruta = dialogo.GetPath()
		try:
			_diccionarios.guardar(self._entradas, ruta)
		except Exception:
			log.error(f"Tiresias: no se pudo exportar el diccionario a {ruta}", exc_info=True)
			# Translators: Error shown when a pronunciation dictionary file cannot be written.
			aviso(self, _("The file could not be saved."), wx.ICON_ERROR)
			return
		aviso(
			self,
			# Translators: Shown after exporting the Tiresias pronunciation dictionary to a file.
			# {count} is the number of entries written.
			_("Entries exported: {count}.").format(count=len(self._entradas)),
		)

	# ── Perfiles de voz ────────────────────────────────────────────────────

	# Las órdenes de los perfiles actúan al momento (no esperan a «Aceptar»):
	# guardar escribe el fichero, cargar cambia la voz y borrar quita el perfil.

	def _perfilSeleccionado(self) -> str | None:  # noqa: N802 - estilo de NVDA
		indice = self.listaPerfiles.GetSelection()
		if indice == wx.NOT_FOUND:
			return None
		return self.listaPerfiles.GetString(indice)

	def _rellenarPerfiles(self, seleccionar: str | None = None) -> None:  # noqa: N802 - estilo de NVDA
		nombres = sorted(self._perfiles, key=str.casefold)
		self.listaPerfiles.Set(nombres)
		if nombres:
			self.listaPerfiles.SetSelection(nombres.index(seleccionar) if seleccionar in nombres else 0)
		self._actualizarBotonesPerfil()

	def _actualizarBotonesPerfil(self) -> None:  # noqa: N802 - estilo de NVDA
		hay = self._perfilSeleccionado() is not None
		self.listaPerfiles.Enable(bool(self._perfiles))
		self.botonCargarPerfil.Enable(hay)
		self.botonBorrarPerfil.Enable(hay)

	def _alCambiarPerfil(self, evento):  # noqa: N802 - estilo de NVDA
		evento.Skip()
		self._actualizarBotonesPerfil()

	def _guardarPerfiles(self) -> bool:  # noqa: N802 - estilo de NVDA
		try:
			_perfiles.guardar(self._perfiles)
		except Exception:
			log.error("Tiresias: no se pudieron guardar los perfiles de voz", exc_info=True)
			# Translators: Error shown when the Tiresias voice profiles cannot be saved.
			aviso(self, _("The voice profiles could not be saved. See the NVDA log for details."), wx.ICON_ERROR)
			return False
		return True

	def _pedirNombre(self, propuesto: str = "") -> str | None:  # noqa: N802 - estilo de NVDA
		with wx.TextEntryDialog(
			self,
			# Translators: Label of the edit field of the dialog that asks for the name of a Tiresias
			# voice profile.
			_("Profile name:"),
			# Translators: Title of the dialog that asks for the name of a Tiresias voice profile.
			_("Save voice profile"),
			propuesto,
		) as dialogo:
			if dialogo.ShowModal() != wx.ID_OK:
				return None
			return dialogo.GetValue()

	def _avisarSinTiresias(self) -> None:  # noqa: N802 - estilo de NVDA
		aviso(
			self,
			# Translators: Shown when a voice profile button of the Tiresias settings panel is pressed
			# while NVDA is using another synthesizer.
			_("To use voice profiles, first choose Tiresias as the synthesizer in the Speech category."),
		)

	def _alGuardarPerfil(self, evento):  # noqa: N802 - estilo de NVDA
		actual = sintetizador()
		if actual is None:
			self._avisarSinTiresias()
			return
		nombre = self._pedirNombre(self._perfilSeleccionado() or "")
		if nombre is None:
			return
		error = _perfiles.validar_nombre(nombre)
		if error is not None:
			aviso(self, mensaje_de_error_de_nombre(error), wx.ICON_ERROR)
			return
		nombre = _perfiles.normalizar_nombre(nombre)
		existente = _perfiles.buscar(self._perfiles, nombre)
		if existente is not None:
			respuesta = gui.messageBox(
				# Translators: Question shown when saving a Tiresias voice profile with a name that
				# already exists. {name} is that name.
				_("There is already a profile called {name}. Do you want to replace it?").format(name=existente),
				NOMBRE,
				wx.YES_NO | wx.NO_DEFAULT | wx.ICON_QUESTION,
				self,
			)
			if respuesta != wx.YES:
				return
		try:
			perfil = actual.obtenerPerfil()
		except Exception:
			log.error("Tiresias: no se pudieron leer los ajustes de la voz", exc_info=True)
			# Translators: Error shown when a Tiresias voice profile cannot be created.
			aviso(self, _("The profile could not be saved. See the NVDA log for details."), wx.ICON_ERROR)
			return
		anteriores = dict(self._perfiles)
		if existente is not None:
			del self._perfiles[existente]
		self._perfiles[nombre] = perfil
		if not self._guardarPerfiles():
			self._perfiles = anteriores
			return
		self._rellenarPerfiles(seleccionar=nombre)
		# Translators: Shown after saving a Tiresias voice profile. {name} is the name of the profile.
		aviso(self, _("Profile {name} saved.").format(name=nombre))
		self.listaPerfiles.SetFocus()

	def _alCargarPerfil(self, evento):  # noqa: N802 - estilo de NVDA
		nombre = self._perfilSeleccionado()
		if nombre is None:
			return
		actual = sintetizador()
		if actual is None:
			self._avisarSinTiresias()
			return
		try:
			rechazados = actual.aplicarPerfil(self._perfiles[nombre])
		except Exception:
			log.error("Tiresias: no se pudo aplicar el perfil de voz", exc_info=True)
			# Translators: Error shown when a Tiresias voice profile cannot be applied.
			aviso(self, _("The profile could not be loaded. See the NVDA log for details."), wx.ICON_ERROR)
			return
		self._refrescarPanelDeVoz()
		if rechazados:
			aviso(
				self,
				# Translators: Shown after loading a Tiresias voice profile that has settings this version
				# does not know. {name} is the name of the profile and {count} a number of settings.
				_("Profile {name} loaded. Settings that could not be applied: {count}.").format(
					name=nombre,
					count=len(rechazados),
				),
				wx.ICON_WARNING,
			)
		else:
			# Translators: Shown after loading a Tiresias voice profile. {name} is the name of the profile.
			aviso(self, _("Profile {name} loaded.").format(name=nombre))
		self.listaPerfiles.SetFocus()

	def _alBorrarPerfil(self, evento):  # noqa: N802 - estilo de NVDA
		nombre = self._perfilSeleccionado()
		if nombre is None:
			return
		respuesta = gui.messageBox(
			# Translators: Confirmation question before deleting a Tiresias voice profile.
			# {name} is the name of the profile.
			_("Do you want to delete the profile {name}? This cannot be undone.").format(name=nombre),
			NOMBRE,
			wx.YES_NO | wx.NO_DEFAULT | wx.ICON_QUESTION,
			self,
		)
		if respuesta != wx.YES:
			return
		anteriores = dict(self._perfiles)
		self._perfiles.pop(nombre, None)
		if not self._guardarPerfiles():
			self._perfiles = anteriores
			return
		self._rellenarPerfiles()
		# Los botones pueden haber quedado desactivados: el foco no debe perderse.
		if self._perfiles:
			self.listaPerfiles.SetFocus()
		else:
			self.botonGuardarPerfil.SetFocus()

	def _refrescarPanelDeVoz(self) -> None:  # noqa: N802 - estilo de NVDA
		"""Pone al día los controles de la categoría Voz si ya se había visitado.

		NVDA crea esos controles con los valores del momento; tras cargar un
		perfil o restablecer la voz mostrarían los antiguos. Si algo falla solo
		queda desfasado lo que se ve: los valores reales ya están aplicados.
		"""
		self._rellenarAvanzados()
		try:
			dialogo = wx.GetTopLevelParent(self)
			for panel in list(getattr(dialogo, "catIdToInstanceMap", {}).values()):
				for candidato in (panel, getattr(panel, "voicePanel", None)):
					actualizar = getattr(candidato, "updateDriverSettings", None)
					if actualizar is not None:
						actualizar()
		except Exception:
			log.debugWarning("Tiresias: no se pudo refrescar la categoría Voz", exc_info=True)

	# ── Valores de fábrica ─────────────────────────────────────────────────

	def _alRestablecer(self, evento):  # noqa: N802 - estilo de NVDA
		actual = sintetizador()
		if actual is None:
			aviso(
				self,
				# Translators: Shown when the button to reset the voice is pressed in the Tiresias
				# settings panel while NVDA is using another synthesizer.
				_("To reset the voice, first choose Tiresias as the synthesizer in the Speech category."),
			)
			return
		respuesta = gui.messageBox(
			# Translators: Confirmation question of the button that resets the Tiresias voice.
			_(
				"All the voice settings of Tiresias (voice, rate, pitch, timbre, pauses and reading "
				"options) will return to their factory values. The language, the pronunciation "
				"dictionary and the saved profiles will not change. Do you want to continue?",
			),
			NOMBRE,
			wx.YES_NO | wx.NO_DEFAULT | wx.ICON_QUESTION,
			self,
		)
		if respuesta != wx.YES:
			return
		try:
			actual.restablecerFabrica()
		except Exception:
			log.error("Tiresias: no se pudo restablecer la voz", exc_info=True)
			# Translators: Error shown when the Tiresias voice cannot be reset.
			aviso(self, _("The voice could not be reset. See the NVDA log for details."), wx.ICON_ERROR)
			return
		self._refrescarPanelDeVoz()
		# Translators: Shown after resetting the Tiresias voice to its factory values.
		aviso(self, _("The voice has been reset to its factory values."))

	# ── Guardar y descartar ────────────────────────────────────────────────

	def onSave(self):  # noqa: N802 - firma de NVDA
		self._guardarAvanzados()
		self._guardarAnillo()
		self._guardarOpciones()
		if self._cambiado:
			try:
				_diccionarios.guardar(self._entradas)
			except Exception:
				log.error("Tiresias: no se pudo guardar el diccionario de pronunciación", exc_info=True)
				wx.CallAfter(
					aviso,
					None,
					# Translators: Error shown when the Tiresias pronunciation dictionary cannot be saved.
					_("The pronunciation dictionary could not be saved. See the NVDA log for details."),
					wx.ICON_ERROR,
				)
				return
			self._cambiado = False
		self._recargarMotor()

	def onDiscard(self):  # noqa: N802 - firma de NVDA
		if self._motorConTemporal:
			self._recargarMotor()

	def _recargarMotor(self) -> None:  # noqa: N802 - estilo de NVDA
		self._motorConTemporal = False
		actual = sintetizador()
		if actual is None:
			return
		try:
			actual.recargarDiccionario()
		except Exception:
			log.error("Tiresias: no se pudo recargar el diccionario en el motor", exc_info=True)


def abrir_panel() -> None:
	"""Abre las preferencias de NVDA en la categoría «Tiresias TTS»."""
	gui.mainFrame.popupSettingsDialog(NVDASettingsDialog, PanelTiresias)
