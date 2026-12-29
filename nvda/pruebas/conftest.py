"""Configuración común de las pruebas del complemento de NVDA de Tiresias."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

AQUI = Path(__file__).resolve().parent
for carpeta in (AQUI, AQUI.parent):
	if str(carpeta) not in sys.path:
		sys.path.insert(0, str(carpeta))

import nvda_falso  # noqa: E402

#: Medidas reales que las pruebas quieren mostrar al final (tiempos, tamaños).
MEDIDAS: list[str] = []


@pytest.fixture
def medidas():
	return MEDIDAS


@pytest.fixture(scope="session", autouse=True)
def _dll_presente():
	if not nvda_falso.DLL.is_file():
		pytest.exit(
			f"No existe {nvda_falso.DLL}. Compile el motor con: cargo build --release -p tiresias",
			returncode=2,
		)


@pytest.fixture(scope="session")
def aplicacion():
	"""Una sola aplicación de wx para todas las pruebas de interfaz, y un marco que hace de padre.

	Nada se muestra nunca en pantalla ni se pulsa ninguna tecla: las ventanas se
	crean, se inspeccionan y se destruyen. Sin wxPython, estas pruebas se omiten.
	"""
	wx = pytest.importorskip("wx")
	app = wx.App(False)
	marco = wx.Frame(None)
	yield marco
	for ventana in list(wx.GetTopLevelWindows()):
		ventana.Destroy()
	# Las ventanas de primer nivel se destruyen de verdad en el siguiente reposo.
	nvda_falso.reposo()
	app.Destroy()


def traductor_es():
	"""La traducción al español del complemento, compilada del ``.po`` (como la que lleva el paquete)."""
	import gettext
	import io

	import construir

	catalogo = construir.leer_po(nvda_falso.CARPETA_COMPLEMENTO / "locale" / "es" / "LC_MESSAGES" / "nvda.po")
	return gettext.GNUTranslations(io.BytesIO(construir.compilar_mo(catalogo))).gettext


@pytest.fixture
def nvda(monkeypatch, tmp_path):
	"""NVDA simulada con su carpeta de configuración en un temporal."""
	estado = nvda_falso.instalar(monkeypatch, tmp_path / "config")
	yield estado
	if estado.sintetizador is not None and estado.sintetizador._hilo is not None:
		estado.sintetizador.terminate()


def pytest_terminal_summary(terminalreporter):
	if MEDIDAS:
		terminalreporter.section("Medidas reales")
		for linea in MEDIDAS:
			terminalreporter.write_line(linea)
