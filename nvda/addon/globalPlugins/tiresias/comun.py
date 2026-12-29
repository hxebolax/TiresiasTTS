# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Lo que comparten los módulos del complemento global de Tiresias TTS.

Nombres del producto, acceso al sintetizador activo, versiones, el texto de
«Acerca de», los mensajes de error del diccionario y de los perfiles, y la
apertura del manual.
"""

from __future__ import annotations

import os

import addonHandler
import gui
import synthDriverHandler
import wx
from logHandler import log
from synthDrivers import _tiresias_diccionario as _diccionarios
from synthDrivers import _tiresias_motor as _motor
from synthDrivers import _tiresias_perfiles as _perfiles

addonHandler.initTranslation()

#: Nombre del producto: no se traduce. Es el título del panel y la categoría
#: de la orden en «Gestos de entrada».
NOMBRE = "Tiresias TTS"
#: Nombre del controlador del sintetizador (el módulo de ``synthDrivers``).
NOMBRE_CONTROLADOR = "tiresias"
#: Nombre interno del complemento: el campo «name» de su manifiesto.
NOMBRE_COMPLEMENTO = "tiresiasTTS"
AUTOR = "Héctor J. Benítez Corredera"


def sintetizador():
	"""Devuelve el controlador de Tiresias si es el sintetizador activo, o None."""
	actual = synthDriverHandler.getSynth()
	if actual is not None and actual.name == NOMBRE_CONTROLADOR:
		return actual
	return None


def version_complemento() -> str:
	try:
		return str(addonHandler.getCodeAddon().manifest["version"])
	except Exception:
		log.debugWarning("Tiresias: no se pudo leer la versión del complemento", exc_info=True)
		# Translators: Shown in the About box of the Tiresias settings panel when a version number
		# cannot be determined.
		return _("unknown")


def version_motor() -> str:
	try:
		return _motor.version()
	except Exception:
		log.debugWarning("Tiresias: no se pudo leer la versión del motor", exc_info=True)
		return _("unknown")


def texto_acerca_de() -> str:
	"""Texto del cuadro «Acerca de» del panel."""
	return "\n".join(
		(
			# Translators: First line of the About box of the Tiresias settings panel.
			_("Tiresias TTS, a formant speech synthesizer designed for screen reader users."),
			# Translators: A line of the About box of the Tiresias settings panel.
			# {name} is the name of the author of the add-on.
			_("Author: {name}.").format(name=AUTOR),
			# Translators: A line of the About box of the Tiresias settings panel.
			# {version} is a version number such as 1.0.0.
			_("Add-on version: {version}").format(version=version_complemento()),
			# Translators: A line of the About box of the Tiresias settings panel.
			# {version} is a version number such as 1.0.0.
			_("Speech engine version: {version}").format(version=version_motor()),
			# Translators: A line of the About box of the Tiresias settings panel.
			_(
				"The add-on and its speech engine (tiresias.dll) are free software under the GNU General "
				"Public License, version 2 or any later version. They come with no warranty.",
			),
			# Translators: A line of the About box of the Tiresias settings panel.
			_("Emoji names come from Unicode CLDR, under the Unicode License v3."),
		),
	)


def mensaje_de_error(codigo: str) -> str:
	"""Mensaje para la persona de un código de error de ``_diccionarios.validar``."""
	if codigo == _diccionarios.ERROR_PALABRA_VACIA:
		# Translators: Error shown when adding an entry to the Tiresias pronunciation dictionary.
		return _("Type the word you want to change.")
	if codigo == _diccionarios.ERROR_TEXTO_VACIO:
		# Translators: Error shown when adding an entry to the Tiresias pronunciation dictionary.
		return _("Type how the word should be spoken.")
	if codigo == _diccionarios.ERROR_PALABRA_IGUAL:
		# Translators: Error shown when adding an entry to the Tiresias pronunciation dictionary.
		return _("The word cannot contain the equals sign.")
	if codigo == _diccionarios.ERROR_PALABRA_ALMOHADILLA:
		# Translators: Error shown when adding an entry to the Tiresias pronunciation dictionary.
		return _("The word cannot start with the number sign.")
	if codigo == _diccionarios.ERROR_PALABRA_LARGA:
		# Translators: Error shown when adding an entry to the Tiresias pronunciation dictionary.
		# {limit} is a number of characters.
		return _("The word is too long: the limit is {limit} characters.").format(limit=_diccionarios.MAX_PALABRA)
	# Translators: Error shown when adding an entry to the Tiresias pronunciation dictionary.
	# {limit} is a number of characters.
	return _("The replacement text is too long: the limit is {limit} characters.").format(limit=_diccionarios.MAX_TEXTO)


def mensaje_de_error_de_nombre(codigo: str) -> str:
	"""Mensaje para la persona de un código de error de ``_perfiles.validar_nombre``."""
	if codigo == _perfiles.ERROR_NOMBRE_VACIO:
		# Translators: Error shown when saving a Tiresias voice profile without a name.
		return _("Type a name for the profile.")
	# Translators: Error shown when saving a Tiresias voice profile. {limit} is a number of characters.
	return _("The profile name is too long: the limit is {limit} characters.").format(limit=_perfiles.MAX_NOMBRE)


def aviso(padre, mensaje: str, icono: int = wx.ICON_INFORMATION) -> None:
	"""Mensaje con el título del producto y un solo botón."""
	gui.messageBox(mensaje, NOMBRE, wx.OK | icono, padre)


def ruta_de_la_ayuda() -> str | None:
	"""Ruta del manual del complemento en el idioma de NVDA, o None si no se encuentra."""
	try:
		ruta = addonHandler.getCodeAddon().getDocFilePath()
	except Exception:
		log.debugWarning("Tiresias: no se pudo localizar el manual del complemento", exc_info=True)
		return None
	return ruta if ruta and os.path.isfile(ruta) else None


def abrir_ayuda(padre=None) -> bool:
	"""Abre el manual en el navegador predeterminado. Devuelve False si no se pudo."""
	ruta = ruta_de_la_ayuda()
	if ruta is not None:
		try:
			os.startfile(ruta)
			return True
		except OSError:
			log.error(f"Tiresias: no se pudo abrir el manual {ruta}", exc_info=True)
	aviso(
		padre,
		# Translators: Error shown when the user guide of the Tiresias add-on cannot be opened.
		_("The user guide could not be opened. You can also open it from the NVDA Add-on Store."),
		wx.ICON_ERROR,
	)
	return False
