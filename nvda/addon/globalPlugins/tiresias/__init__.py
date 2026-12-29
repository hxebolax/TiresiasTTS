# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Complemento global de Tiresias TTS.

Qué hace, y en qué módulo está cada cosa:

- Añade la categoría «Tiresias TTS» a las preferencias de NVDA, repartida en
  pestañas (``panel``), y la orden que la abre.
- Da ayuda con Control+H en esa categoría y, mientras Tiresias es el
  sintetizador, también en la categoría Voz (``synthDrivers._tiresias_ayuda``).
- Pone al día la categoría Voz cuando se cambia de sintetizador con las
  opciones abiertas (``reparacion``): sin esto, NVDA 2026.3 deja a veces los
  controles del sintetizador anterior y «las opciones de voz no funcionan».
- Busca versiones nuevas del complemento (``actualizador``) y traducciones y
  documentación nuevas (``recursos``), si la persona no lo ha desactivado.

En modo seguro (pantalla de inicio de sesión, UAC) no se registra nada: ni el
panel, ni la orden, ni las búsquedas.
"""

from __future__ import annotations

import addonHandler
import globalPluginHandler
import globalVars
import synthDriverHandler
import ui
import wx
from gui.settingsDialogs import NVDASettingsDialog, VoiceSettingsPanel
from logHandler import log
from scriptHandler import script
from synthDrivers import _tiresias_ayuda as _ayuda
from synthDrivers import _tiresias_perfiles as _perfiles

from . import actualizador, recursos, reparacion
from .comun import NOMBRE, sintetizador
from .panel import DialogoEntrada, PanelTiresias, abrir_panel

addonHandler.initTranslation()

__all__ = ["DialogoEntrada", "GlobalPlugin", "PanelTiresias", "abrir_panel", "poner_al_dia_las_opciones"]


def poner_al_dia_las_opciones() -> int:
	"""Tras un cambio de sintetizador: rehace lo que las opciones abiertas muestren del anterior.

	Devuelve cuántos paneles de Voz de NVDA ha habido que rehacer.
	"""
	rehechos = reparacion.reparar()
	PanelTiresias.ponerAlDiaLosAbiertos()
	return rehechos


if globalVars.appArgs.secure:
	# En modo seguro no se registra nada: ni panel, ni órdenes, ni búsquedas.
	GlobalPlugin = globalPluginHandler.GlobalPlugin
else:

	class GlobalPlugin(globalPluginHandler.GlobalPlugin):
		"""Registra el panel de preferencias, la orden que lo abre y las tareas de fondo."""

		def __init__(self):
			super().__init__()
			#: Último perfil elegido con la orden «siguiente perfil».
			self._perfil = ""
			if PanelTiresias not in NVDASettingsDialog.categoryClasses:
				NVDASettingsDialog.categoryClasses.append(PanelTiresias)
			self._ayudaEnVoz = _ayuda.AyudaEnVoz(lambda: sintetizador() is not None, VoiceSettingsPanel)
			# NVDA avisa aquí cada vez que cambia de sintetizador. Guarda el método
			# con una referencia débil: vive mientras viva este complemento.
			synthDriverHandler.synthChanged.register(self._alCambiarSintetizador)
			for buscador in (actualizador.obtener(), recursos.obtener()):
				try:
					buscador.iniciar()
				except Exception:
					log.error("Tiresias: no se pudo programar la búsqueda de actualizaciones", exc_info=True)

		def _alCambiarSintetizador(self, **_datos) -> None:  # noqa: N802 - estilo de NVDA
			# NVDA llama aquí en mitad del cambio, con el diálogo de elegir
			# sintetizador aún abierto: el arreglo se hace justo después, ya en calma.
			wx.CallAfter(self._ponerAlDia)

		@staticmethod
		def _ponerAlDia() -> None:  # noqa: N802 - estilo de NVDA
			try:
				poner_al_dia_las_opciones()
			except Exception:
				log.error("Tiresias: no se pudieron poner al día las opciones tras cambiar de sintetizador", exc_info=True)

		def terminate(self):
			for buscador in (actualizador.obtener(), recursos.obtener()):
				buscador.detener()
			synthDriverHandler.synthChanged.unregister(self._alCambiarSintetizador)
			self._ayudaEnVoz.quitar()
			try:
				NVDASettingsDialog.categoryClasses.remove(PanelTiresias)
			except ValueError:
				log.debugWarning("Tiresias: el panel de preferencias ya no estaba registrado")
			super().terminate()

		@script(
			# Translators: Description of a command, shown in the Input gestures dialog of NVDA.
			description=_("Opens the Tiresias TTS settings: pronunciation dictionary, voice profiles, advanced voice settings, updates and help"),
			category=NOMBRE,
		)
		def script_abrirAjustes(self, gesture):  # noqa: N802 - estilo de NVDA
			# El diálogo se abre fuera del gesto para no bloquear la entrada de NVDA.
			wx.CallAfter(abrir_panel)

		@script(
			# Translators: Description of a command, shown in the Input gestures dialog of NVDA.
			description=_("Changes to the next Tiresias voice profile"),
			category=NOMBRE,
		)
		def script_siguientePerfil(self, gesture):  # noqa: N802 - estilo de NVDA
			actual = sintetizador()
			if actual is None:
				# Translators: Said when a Tiresias command is used while NVDA has another synthesizer.
				ui.message(_("Tiresias is not the current synthesizer"))
				return
			perfiles = _perfiles.leer()
			if not perfiles:
				# Translators: Said by the command that changes the voice profile when there is none.
				ui.message(_("There are no voice profiles. Save them in the Tiresias TTS settings, Profiles tab."))
				return
			nombres = sorted(perfiles, key=str.casefold)
			siguiente = nombres[(nombres.index(self._perfil) + 1) % len(nombres)] if self._perfil in nombres else nombres[0]
			actual.aplicarPerfil(perfiles[siguiente])
			self._perfil = siguiente
			ui.message(siguiente)
