# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Pone al día la categoría Voz de NVDA cuando se cambia de sintetizador con las opciones abiertas.

El fallo es de NVDA (incidencia 6469 de su proyecto), sigue en NVDA 2026.3.x y
está corregido a partir de 2027.1: el panel de Voz solo rehace sus controles
cuando el controlador anterior ya ha sido destruido. Hay sintetizadores cuyo
controlador sigue vivo un rato después de descargarse (basta un ciclo de
referencias, que Python libera más tarde). Mientras tanto, la categoría Voz
conserva los controles del sintetizador ANTERIOR, atados a ese controlador ya
descargado: se mueven, pero no cambian nada del sintetizador nuevo, faltan los
ajustes propios del nuevo y Cancelar falla. Visto desde fuera: «las opciones de
voz no funcionan» justo después de elegir otro sintetizador.

Este módulo hace lo mismo que la corrección oficial de NVDA, sin tocar su
código: cuando NVDA avisa de que el sintetizador ha cambiado, busca los paneles
de Voz abiertos y, si siguen atados a un controlador que ya no es el actual, los
rehace con el actual. En una NVDA que ya trae la corrección no hace nada.
"""

from __future__ import annotations

import weakref

import wx
from gui.settingsDialogs import VoiceSettingsPanel
from logHandler import log


def _vivo(ventana) -> bool:
	"""False si wx ya ha destruido la ventana, aunque el objeto de Python siga existiendo."""
	try:
		return bool(ventana)
	except RuntimeError:
		return False


def esta_desfasado(panel) -> bool:
	"""Indica si un panel de Voz sigue atado a un controlador que ya no es el sintetizador actual."""
	referencia = getattr(panel, "_currentSettingsRef", None)
	if referencia is None or not hasattr(panel, "sizerDict") or not hasattr(panel, "settingsSizer"):
		return False
	actual = panel.getSettings()
	return actual is not None and referencia() is not actual


def _refrescar_si_vive(referencia_panel) -> None:
	"""Lo que NVDA hace cuando muere el controlador mostrado, pero solo si el panel sigue abierto."""
	panel = referencia_panel()
	if panel is not None and _vivo(panel):
		panel.refreshGui()


def _contiene_el_foco(panel) -> bool:
	ventana = wx.Window.FindFocus()
	while ventana is not None:
		if ventana is panel:
			return True
		ventana = ventana.GetParent()
	return False


def _rehacer(panel) -> None:
	"""Los mismos pasos que ``AutoSettingsMixin.refreshGui`` en la NVDA ya corregida."""
	actual = panel.getSettings()
	tenia_el_foco = _contiene_el_foco(panel)
	panel.sizerDict.clear()
	panel.settingsSizer.Clear(delete_windows=True)
	# El último control creado ya no existe: no puede servir de referencia para el orden de tabulación.
	if hasattr(panel, "lastControl"):
		panel.lastControl = None
	referencia_panel = weakref.ref(panel)
	panel._currentSettingsRef = weakref.ref(
		actual,
		lambda _referencia: wx.CallAfter(_refrescar_si_vive, referencia_panel),
	)
	panel.makeSettings(panel.settingsSizer)
	panel.settingsSizer.Layout()
	avisar = getattr(panel, "_sendLayoutUpdatedEvent", None)
	if avisar is not None:
		# El diálogo de opciones recoloca y vuelve a calcular el desplazamiento.
		avisar()
	if tenia_el_foco:
		# El control que tenía el foco se ha destruido: el foco vuelve al principio del panel.
		panel.SetFocus()


def reparar_panel(panel) -> bool:
	"""Rehace un panel de Voz desfasado. Devuelve True si hubo que rehacerlo."""
	if not isinstance(panel, VoiceSettingsPanel) or not _vivo(panel) or not esta_desfasado(panel):
		return False
	# Una NVDA con la corrección oficial se arregla sola con su propio método.
	panel.refreshGui()
	if esta_desfasado(panel):
		_rehacer(panel)
	return True


def _paneles_abiertos():
	"""Paneles de los diálogos de opciones de NVDA que estén abiertos."""
	aplicacion = wx.GetApp()
	for ventana in wx.GetTopLevelWindows():
		if aplicacion is not None and aplicacion.IsScheduledForDestruction(ventana):
			# Ya se ha cerrado: wx lo destruirá en cuanto la aplicación quede en reposo.
			continue
		mapa = getattr(ventana, "catIdToInstanceMap", None)
		if isinstance(mapa, dict):
			yield from list(mapa.values())


def reparar() -> int:
	"""Repasa los diálogos de opciones abiertos. Devuelve cuántos paneles de Voz se han rehecho.

	Si algo falla, queda apuntado en el registro y NVDA sigue como estaba: esto
	nunca puede dejar las opciones peor de lo que ya las deja el fallo.
	"""
	rehechos = 0
	for panel in _paneles_abiertos():
		try:
			# El panel de Voz va dentro de la categoría Habla (``voicePanel``); en
			# versiones antiguas de NVDA era una categoría por sí mismo.
			aqui = 0
			for candidato in (panel, getattr(panel, "voicePanel", None)):
				if candidato is not None and reparar_panel(candidato):
					aqui += 1
			if aqui and hasattr(panel, "updateCurrentSynth"):
				# El nombre del sintetizador que muestra la categoría Habla.
				panel.updateCurrentSynth()
			rehechos += aqui
		except Exception:
			log.error("Tiresias: no se pudo poner al día la categoría Voz de NVDA", exc_info=True)
	if rehechos:
		log.info(
			"Tiresias: la categoría Voz de NVDA seguía mostrando los controles del sintetizador anterior "
			"y se ha rehecho con los del actual.",
		)
	return rehechos
