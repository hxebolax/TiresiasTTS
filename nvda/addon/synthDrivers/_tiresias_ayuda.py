# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Ayuda contextual con Control+H, como en TranslatePRO.

Con el foco en un control, Control+H dice para qué sirve, qué cambia y qué
valor se aconseja. Funciona en la categoría «Tiresias TTS» (en cada control de
cada pestaña y en la propia fila de pestañas), en sus diálogos y, mientras
Tiresias es el sintetizador, también en la categoría Voz de NVDA.

La ayuda de un control es un texto o una función sin argumentos que lo devuelve
(para lo que cambia con el estado, como la pestaña elegida).
"""

from __future__ import annotations

import addonHandler
import ui
import wx

addonHandler.initTranslation()

#: Cuántos padres se miran si el control enfocado no tiene ayuda propia (el
#: campo interior de un cuadro numérico, por ejemplo, la tiene su padre).
_NIVELES = 3

#: Controles que NVDA crea para cada ajuste en la categoría Voz.
_SUFIJOS = ("Slider", "List", "Checkbox")


def ayudas_de_ajustes() -> dict[str, str]:
	"""Identificador de cada ajuste del sintetizador → su ayuda, ya traducida."""
	return {
		# Translators: Help (Control+H) of the Voice setting of Tiresias.
		"voice": _("The character that speaks. Any voice speaks any language. When you change it, pitch, inflection, head size, roughness and breathiness move to the values of the new voice."),
		# Translators: Help (Control+H) of the Variant setting of Tiresias.
		"variant": _("The language or dialect of the voice. NVDA can also change it by itself while reading if automatic language switching is on."),
		# Translators: Help (Control+H) of the Rate setting of Tiresias.
		"rate": _("How fast it speaks, from 0 to 100. The initial value is 50. The higher the value, the faster the speech; pauses shorten in the same proportion."),
		# Translators: Help (Control+H) of the Rate boost setting of Tiresias.
		"rateBoost": _("Multiplies the rate by 1.6, for people who need to read very fast. If speech becomes hard to follow, uncheck it or raise Consonant clarity in the Tiresias TTS category, Sound tab."),
		# Translators: Help (Control+H) of the Pitch setting of Tiresias.
		"pitch": _("How high or low the voice is, from 0 to 100. The Tiresias voice has 65. Higher values give a higher voice."),
		# Translators: Help (Control+H) of the Inflection setting of Tiresias.
		"inflection": _("How much the voice rises and falls while speaking. With 0 it is monotone; the Tiresias voice has 30. Low values tire less when reading very fast."),
		# Translators: Help (Control+H) of the Volume setting of Tiresias.
		"volume": _("The loudness of the voice, from 0 to 100. At 92 it is as loud as the classic synthesizers. From there to 100 it gets clearly louder without distorting, in case you find it too quiet."),
		# Translators: Help (Control+H) of the Head size setting of Tiresias.
		"headSize": _("The size of the head that speaks: 50 is medium. Higher values give a larger, deeper voice; lower values, a smaller and thinner one."),
		# Translators: Help (Control+H) of the Roughness setting of Tiresias.
		"roughness": _("Makes the voice hoarse or creaky. With 0 it is clean, which is the clearest choice at high rates."),
		# Translators: Help (Control+H) of the Breathiness setting of Tiresias.
		"breathiness": _("Adds air to the voice; at 100 it whispers. With 0 the voice is firm, which is the clearest choice at high rates."),
		# Translators: Help (Control+H) of the Pauses setting of Tiresias.
		"pauseMode": _("What to do with the pauses of punctuation. Do not shorten, the initial value, keeps the natural pauses and is the best choice for reading; Shorten all pauses is the most agile choice for moving around. With Custom, the pauses last what you choose in the Tiresias TTS category, Intonation and pauses tab."),
		# Translators: Help (Control+H) of the Sample rate setting of Tiresias.
		"sampleRate": _("The sample rate of the sound, in hertz. 11025 is the initial value and the classic sound. From 16000 up the voice is brighter and s, f and t have more air; above 22050 there is hardly any difference. With 8000 the voice sounds duller, as over the telephone."),
		# Translators: Help (Control+H) of the Text reading setting of Tiresias. The names in quotation
		# marks are the options of that list and must match their translations.
		"readingMode": _("How much of what is written in short form is said in full. \"Exactly as written\": nothing is expanded; 5 km is read five k m, and a date is three numbers. \"Like Eloquence\", the initial value: everyday abbreviations and measures are said in full, such as 5 km or Dr., but technical ones are spelled: 1 GB is read one g b. \"Everything in full\": 1 GB is read one gigabyte, 10 USD ten dollars and Ctrl control."),
		# Translators: Help (Control+H) of the Number reading setting of Tiresias. The name in quotation
		# marks is an option of that list and must match its translation.
		"numberMode": _("How numbers are read: as quantities, digit by digit or in pairs. With \"Long numbers digit by digit\", 2026 is still a quantity, but the digits of a telephone or order number are read one by one. You choose how many digits make a number long in the Tiresias TTS category, Reading tab."),
		# Translators: Help (Control+H) of the Sound character setting of Tiresias. The names in quotation
		# marks are the options of that list and must match their translations.
		"_soundStyle": _("The general colour of the voice. \"Like Eloquence\", the initial value, changes in tiny steps and has a crisp, dry attack. \"Grainy, as in the 1990s\" has brighter and rougher treble. \"Soft\" makes each sound glide into the next. \"Crisp, with extra treble\" adds high frequencies for good headphones and speakers. The second and the last are only noticeable with a sample rate of 16000 or more."),
		# Translators: Help (Control+H) of the Treble setting of Tiresias.
		"_brightness": _("Boosts or softens the high frequencies. 50 is neutral. Raise it if the voice sounds dull on your speakers; lower it if the s sounds bother you."),
		# Translators: Help (Control+H) of the Bass setting of Tiresias.
		"_bass": _("Strengthens or weakens the low frequencies. 50 is neutral. Lower it if the voice booms in your headphones; raise it if it sounds thin on small speakers."),
		# Translators: Help (Control+H) of the Consonant clarity setting of Tiresias.
		"_clarity": _("Makes the consonants a little longer and louder, above all the burst of p, t and k and the hiss of s, f and similar sounds, so that words stay clear at high rates. 50 is neutral and lower values soften them. Between 60 and 80 is a good choice if you read very fast."),
		# Translators: Help (Control+H) of the Voice tension setting of Tiresias.
		"_tension": _("Goes from a relaxed voice to a tense, pressed one. 50 is neutral."),
		# Translators: Help (Control+H) of the Emphasis setting of Tiresias.
		"_emphasis": _("How much the stressed syllables stand out, by making them longer. 50 is neutral."),
		# Translators: Help (Control+H) of the Question intonation setting of Tiresias. The names in
		# quotation marks are the options of that list and must match their translations.
		"_questionMode": _("How the voice ends questions. \"As in everyday speech\": those answered with yes or no go up, and those that start with a word such as who or when, or that offer a choice, go down. \"Every question goes up\": the voice goes up at the end of all of them, in every language, so that you never miss one. \"As the classic voice\", the initial value: in American English and German every question goes up, as in the classic synthesizers, and the other languages ask as in everyday speech."),
		# Translators: Help (Control+H) of the Pause at the end of a sentence setting of Tiresias.
		"_sentencePauseMs": _("How long the voice waits after a full stop, a question or an exclamation, at normal rate; it shortens as the rate goes up. The natural pause is 400. If you change it, Pauses, in the Speech category, is set to Custom."),
		# Translators: Help (Control+H) of the Pause after a comma setting of Tiresias.
		"_commaPauseMs": _("How long the voice waits after a comma, at normal rate; it shortens as the rate goes up. The pauses of the semicolon and the colon change in the same proportion. The natural pause is 150. If you change it, Pauses, in the Speech category, is set to Custom."),
		# Translators: Help (Control+H) of the A number is long from this many digits setting of Tiresias.
		"_longNumberDigits": _("From how many digits a number is read digit by digit. If you change it, Number reading, in the Speech category, is set to Long numbers digit by digit. Dates, times, amounts of money and numbers with thousands separators are always read as such."),
		# Translators: Help (Control+H) of the Emojis setting of Tiresias.
		"_emojiMode": _("What the voice does with the emojis that NVDA sends as they are. If NVDA has already turned them into words, because its Unicode Consortium data option is checked, those words are always read."),
		# Translators: Help (Control+H) of the Count repeated emojis setting of Tiresias.
		"_repetitions": _("When checked, several equal emojis in a row are read once, followed by how many there are. When unchecked, they are read one by one."),
		# Translators: Help (Control+H) of the Read English words and brands as people say them setting of Tiresias.
		"_foreignWords": _("When checked, common English words and brands, such as YouTube, software or online, are read as people say them in each language. Uncheck it to hear them with the spelling rules of the language, which lets you know how they are written."),
		# Translators: Help (Control+H) of the Spelling rate setting of Tiresias.
		"_spellingRate": _("The rate of single letters, also when you move by characters, and of spelling, compared with the rate of reading. With 100 they are the same; with 50, letters take twice as long. Lower it if you read fast and miss letters."),
		# Translators: Help (Control+H) of the Phonetic spelling setting of Tiresias.
		"_phoneticSpelling": _("When checked, spelling uses words such as alfa, bravo, charlie instead of the names of the letters. Useful for telling b from v or m from n."),
	}


def poner(control, texto):
	"""Asocia la ayuda (un texto o una función que lo devuelve) a un control y lo devuelve."""
	control.ayuda_tiresias = texto
	return control


def _limpia(etiqueta: str) -> str:
	return (etiqueta or "").replace("&", "").strip().rstrip(":").strip()


def nombre_de(control) -> str:
	"""Nombre del control: su etiqueta visible, nunca un nombre interno de wx."""
	if isinstance(control, (wx.Button, wx.CheckBox)):
		return _limpia(control.GetLabel())
	if isinstance(control, wx.Notebook):
		# La fila de pestañas se llama como la pestaña elegida.
		elegida = control.GetSelection()
		return _limpia(control.GetPageText(elegida)) if elegida != wx.NOT_FOUND else ""
	# Los demás los nombra el texto creado justo antes, como hace el lector.
	padre = control.GetParent()
	anterior = None
	for hermano in padre.GetChildren() if padre else ():
		if hermano is control or hermano.GetId() == control.GetId():
			break
		anterior = hermano
	return _limpia(anterior.GetLabel()) if isinstance(anterior, wx.StaticText) else ""


def texto_para(control) -> str:
	"""Lo que dice Control+H con el foco en ``control``."""
	actual = control
	for _i in range(_NIVELES):
		if actual is None:
			break
		ayuda = getattr(actual, "ayuda_tiresias", "")
		if callable(ayuda):
			ayuda = ayuda()
		if not ayuda:
			# Botones que crea wx (Aceptar, Cancelar): los conoce la ventana.
			ayuda = getattr(actual, "ayudas_por_id", {}).get(control.GetId(), "")
			if ayuda:
				return f"{nombre_de(control)}: {ayuda}"
		if ayuda:
			nombre = nombre_de(actual)
			return f"{nombre}: {ayuda}" if nombre else ayuda
		actual = actual.GetParent()
	# Translators: Said by Control+H when the focused control has no help.
	return _("There is no help for this control.")


def _es_control_h(evento) -> bool:
	return evento.GetKeyCode() == ord("H") and evento.GetModifiers() == wx.MOD_CONTROL


def instalar(ventana) -> None:
	"""Activa Control+H en todos los controles de una ventana."""

	def al_teclear(evento):
		if _es_control_h(evento):
			ui.message(texto_para(wx.Window.FindFocus()))
			return
		evento.Skip()

	ventana.Bind(wx.EVT_CHAR_HOOK, al_teclear)


def _nombres_de_los_ajustes(panel) -> dict[str, str]:
	"""Nombre visible de cada ajuste del sintetizador que muestra la categoría Voz."""
	try:
		ajustes = panel.getSettings().supportedSettings
	except AttributeError:
		return {}
	return {ajuste.id: _limpia(ajuste.displayName) for ajuste in ajustes}


def ayuda_del_panel_de_voz(panel, control) -> str | None:
	"""Ayuda de un control de la categoría Voz de NVDA, o None si no es un ajuste nuestro."""
	for ident, ayuda in ayudas_de_ajustes().items():
		for sufijo in _SUFIJOS:
			propio = getattr(panel, f"{ident}{sufijo}", None)
			if propio is not None and propio is control:
				# NVDA recoloca sus controles en el orden de tabulación y la
				# etiqueta deja de ser el control anterior: el nombre que vale
				# es el del propio ajuste.
				nombre = _nombres_de_los_ajustes(panel).get(ident) or nombre_de(control)
				return f"{nombre}: {ayuda}" if nombre else ayuda
	return None


class AyudaEnVoz:
	"""Control+H en la categoría Voz de NVDA mientras Tiresias es el sintetizador.

	No modifica el diálogo de NVDA: escucha en la aplicación las teclas que
	ningún control ha querido y deja pasar todo lo que no es suyo.
	"""

	def __init__(self, esta_activo, clase_panel):
		self._esta_activo = esta_activo
		self._clase_panel = clase_panel
		self._aplicacion = wx.GetApp()
		if self._aplicacion is not None:
			self._aplicacion.Bind(wx.EVT_CHAR_HOOK, self._al_teclear)

	def quitar(self) -> None:
		if self._aplicacion is not None:
			self._aplicacion.Unbind(wx.EVT_CHAR_HOOK, handler=self._al_teclear)
			self._aplicacion = None

	def _al_teclear(self, evento) -> None:
		if _es_control_h(evento) and self._esta_activo():
			control = wx.Window.FindFocus()
			panel = control.GetParent() if control is not None else None
			while panel is not None and not isinstance(panel, self._clase_panel):
				panel = panel.GetParent()
			ayuda = ayuda_del_panel_de_voz(panel, control) if panel is not None else None
			if ayuda:
				ui.message(ayuda)
				return
		evento.Skip()
