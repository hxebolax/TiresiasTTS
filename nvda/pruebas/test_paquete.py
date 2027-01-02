"""Manifiesto, traducciones, documentación, diccionario y paquete .nvda-addon."""

from __future__ import annotations

import ast
import gettext
import io
import re
import sys
import zipfile
from pathlib import Path

import pytest

import construir
import nvda_falso

ORIGEN = nvda_falso.CARPETA_NVDA
COMPLEMENTO = nvda_falso.CARPETA_COMPLEMENTO
PO_ES = COMPLEMENTO / "locale" / "es" / "LC_MESSAGES" / "nvda.po"


# ── Manifiesto ─────────────────────────────────────────────────────────────

def test_manifiesto_valido_y_con_los_valores_pedidos():
	campos = construir.leer_manifiesto((ORIGEN / "manifest.ini").read_text(encoding="utf-8"))
	assert construir.validar_manifiesto(campos) == []
	assert campos["name"] == "tiresiasTTS"
	assert campos["summary"] == "Tiresias TTS"
	assert campos["author"] == "Héctor J. Benítez Corredera"
	assert campos["minimumNVDAVersion"] == "2026.1" and campos["lastTestedNVDAVersion"] == "2027.1"
	assert campos["docFileName"] == "readme.html"
	assert campos["description"]
	assert set(campos) <= construir.CAMPOS_CONOCIDOS


def test_la_version_sale_del_cargo_toml_de_la_raiz(tmp_path):
	version = construir.version_de_cargo()
	cargo = (nvda_falso.RAIZ_PROYECTO / "Cargo.toml").read_text(encoding="utf-8")
	assert f'version = "{version}"' in cargo and re.fullmatch(r"\d+\.\d+\.\d+", version)
	preparado = construir.preparar_manifiesto("# c\nname = x\nversion = 0.0.1\nsummary = y\n", version="7.8.9")
	assert construir.leer_manifiesto(preparado) == {"name": "x", "version": "7.8.9", "summary": "y"}
	assert construir.leer_manifiesto(construir.preparar_manifiesto("name = x\n", version="7.8.9"))["version"] == "7.8.9"
	otro = tmp_path / "Cargo.toml"
	otro.write_text('[package]\nname = "x"\n[dependencies]\nversion = "9.9.9"\n[workspace.package]\nversion = "2.3.4" # comentario\n', encoding="utf-8")
	assert construir.version_de_cargo(otro) == "2.3.4"
	otro.write_text('[workspace]\nmembers = []\n', encoding="utf-8")
	with pytest.raises(construir.ErrorComplemento):
		construir.version_de_cargo(otro)
	with pytest.raises(construir.ErrorComplemento):
		construir.version_de_cargo(tmp_path / "no_existe.toml")


def test_la_compatibilidad_declarada_cuadra_con_la_nvda_adjunta():
	"""lastTestedNVDAVersion no puede quedar por debajo de BACK_COMPAT_TO de la NVDA de adjuntos."""
	fuente = nvda_falso.RAIZ_PROYECTO / "adjuntos" / "nvda" / "source" / "addonAPIVersion.py"
	if not fuente.is_file():
		pytest.skip("no está el código fuente de NVDA en adjuntos")
	coincidencia = re.search(r"BACK_COMPAT_TO[^=]*=\s*\((\d+),\s*(\d+),\s*(\d+)\)", fuente.read_text(encoding="utf-8"))
	assert coincidencia, "no se encontró BACK_COMPAT_TO"
	compatible_desde = tuple(int(n) for n in coincidencia.groups())
	campos = construir.leer_manifiesto((ORIGEN / "manifest.ini").read_text(encoding="utf-8"))
	assert construir._tupla_nvda(campos["lastTestedNVDAVersion"]) >= compatible_desde
	assert construir._tupla_nvda(campos["minimumNVDAVersion"]) == (2026, 1, 0)


def test_manifiesto_traducido():
	campos = construir.leer_manifiesto((COMPLEMENTO / "locale" / "es" / "manifest.ini").read_text(encoding="utf-8"))
	assert construir.validar_manifiesto(campos, traducido=True) == []
	assert set(campos) == {"summary", "description", "changelog"}
	assert campos["summary"] == "Tiresias TTS"


@pytest.mark.parametrize(
	"cambio",
	[
		{"name": "con espacios"},
		{"version": "uno"},
		{"minimumNVDAVersion": "2026.10"},
		{"minimumNVDAVersion": "2027.2"},
		{"author": ""},
		{"url": "http://sin-https.example"},
	],
)
def test_el_validador_rechaza_manifiestos_malos(cambio):
	campos = construir.leer_manifiesto((ORIGEN / "manifest.ini").read_text(encoding="utf-8"))
	campos.update(cambio)
	with pytest.raises(construir.ErrorComplemento):
		construir.validar_manifiesto(campos)


# ── Traducciones ───────────────────────────────────────────────────────────

def test_el_po_traduce_todas_las_cadenas_sin_marcadores_rotos():
	cadenas = construir.extraer_cadenas(COMPLEMENTO)
	assert len(cadenas) > 100
	catalogo = construir.leer_po(PO_ES)
	assert construir.comprobar_traduccion(cadenas, catalogo, "es") == []
	assert "charset=UTF-8" in catalogo[""]


def test_el_po_no_tiene_entradas_vacias_ni_difusas():
	texto = PO_ES.read_text(encoding="utf-8")
	assert "fuzzy" not in texto
	bloques = [b for b in texto.split("\n\n") if "msgid" in b]
	for bloque in bloques[1:]:
		assert not re.search(r'^msgstr ""\s*$', bloque, flags=re.M) or re.search(r'^msgstr ""\n"', bloque, flags=re.M), bloque
	assert len(bloques) - 1 == len(construir.extraer_cadenas(COMPLEMENTO))


def test_cada_cadena_tiene_comentario_para_traductores():
	sin_comentario = [c.msgid for c in construir.extraer_cadenas(COMPLEMENTO).values() if not c.comentarios]
	assert sin_comentario == [], sin_comentario


def test_el_pot_esta_al_dia():
	campos = construir.leer_manifiesto((ORIGEN / "manifest.ini").read_text(encoding="utf-8"))
	esperado = construir.generar_pot(construir.extraer_cadenas(COMPLEMENTO), campos["name"], construir.version_de_cargo())
	pot = COMPLEMENTO / "locale" / "nvda.pot"
	assert pot.is_file(), "ejecute: python construir.py --solo-pot"
	assert pot.read_text(encoding="utf-8") == esperado


def test_el_mo_compilado_lo_lee_gettext():
	catalogo = construir.leer_po(PO_ES)
	traduccion = gettext.GNUTranslations(io.BytesIO(construir.compilar_mo(catalogo)))
	assert traduccion.gettext("Head size") == "Tamaño de cabeza"
	assert traduccion.gettext("Text reading") == "Lectura del texto"
	assert traduccion.gettext("Shorten all pauses") == "Acortar todas las pausas"
	assert traduccion.gettext("Long numbers digit by digit") == "Números largos, cifra a cifra"
	assert traduccion.gettext("Entries imported: {count}.").format(count=3) == "Entradas importadas: 3."
	assert traduccion.gettext("cadena que no existe") == "cadena que no existe"


def test_los_msgid_estan_en_ingles():
	for msgid in construir.extraer_cadenas(COMPLEMENTO):
		assert not re.search(r"[áéíóúñ¿¡«»]", msgid.replace("Néstor", "")), msgid


def test_comprobar_traduccion_detecta_fallos():
	cadenas = {"Hola {x}": construir.Cadena("Hola {x}"), "&Ok": construir.Cadena("&Ok"), "Falta": construir.Cadena("Falta")}
	problemas = construir.comprobar_traduccion(cadenas, {"Hola {x}": "Hola {y}", "&Ok": "Vale", "Vieja": "x"}, "prueba")
	assert len(problemas) == 4


# ── Código del complemento ─────────────────────────────────────────────────

def _modulos_importados(ruta: Path) -> set[str]:
	arbol = ast.parse(ruta.read_text(encoding="utf-8"))
	nombres = set()
	for nodo in ast.walk(arbol):
		if isinstance(nodo, ast.Import):
			nombres |= {alias.name.split(".")[0] for alias in nodo.names}
		elif isinstance(nodo, ast.ImportFrom) and nodo.level == 0 and nodo.module:
			nombres.add(nodo.module.split(".")[0])
	return nombres


def test_el_complemento_solo_importa_nvda_y_biblioteca_estandar():
	"""Dentro de NVDA no hay paquetes de pip: solo sus módulos y la biblioteca estándar que incluye."""
	de_nvda = {
		"addonHandler", "config", "languageHandler", "nvwave", "autoSettingsUtils", "logHandler", "speech",
		"synthDriverHandler", "globalPluginHandler", "globalVars", "gui", "wx", "scriptHandler", "synthDrivers", "NVDAState", "ui",
		"core", "addonAPIVersion", "addonStore", "systemUtils",
	}
	estandar = {
		"__future__", "ctypes", "functools", "queue", "re", "threading", "collections", "os", "tempfile", "typing",
		"json", "math", "base64", "builtins", "email", "hashlib", "hmac", "io", "shutil", "stat", "time", "urllib", "weakref", "zipfile",
	}
	for ruta in COMPLEMENTO.rglob("*.py"):
		extra = _modulos_importados(ruta) - de_nvda - estandar
		assert not extra, f"{ruta.name} importa {extra}"


def test_no_hay_except_mudos_ni_dll_en_el_arbol_de_fuentes():
	for ruta in COMPLEMENTO.rglob("*.py"):
		arbol = ast.parse(ruta.read_text(encoding="utf-8"))
		for nodo in ast.walk(arbol):
			if isinstance(nodo, ast.ExceptHandler):
				assert nodo.type is not None, f"{ruta.name}:{nodo.lineno}: except sin tipo"
				solo_pass = len(nodo.body) == 1 and isinstance(nodo.body[0], ast.Pass)
				es_cola_vacia = "Empty" in ast.unparse(nodo.type)
				assert not solo_pass or es_cola_vacia, f"{ruta.name}:{nodo.lineno}: except mudo"
				# Un «except Exception» siempre deja rastro en el registro o relanza.
				if ast.unparse(nodo.type) == "Exception":
					cuerpo = "\n".join(ast.unparse(n) for n in nodo.body)
					assert "log." in cuerpo or "raise" in cuerpo, f"{ruta.name}:{nodo.lineno}: excepción tragada sin registrar"
	assert list(COMPLEMENTO.rglob("*.dll")) == [], "la DLL se copia al construir, no se guarda duplicada"


def test_licencia_gpl_y_autor_en_todos_los_ficheros():
	"""Todo es GPL-2.0-or-later, de Héctor J. Benítez Corredera; nada habla de un motor propietario."""
	assert not (ORIGEN / "LICENCIA_MOTOR.txt").exists()
	fuentes = [*COMPLEMENTO.rglob("*.py"), ORIGEN / "construir.py", ORIGEN / "firmar.py"]
	assert len(fuentes) >= 16
	for ruta in fuentes:
		cabecera = "\n".join(ruta.read_text(encoding="utf-8").splitlines()[:6])
		assert "Copyright (C) 2026 Héctor J. Benítez Corredera" in cabecera, ruta.name
		assert "GPL-2.0-or-later" in cabecera, ruta.name
	prohibidas = re.compile(r"propietari|proprietary|Proyecto Tiresias|All rights reserved|Todos los derechos reservados|LICENCIA_MOTOR|Di[áa]fana", re.I)
	revisados = 0
	for ruta in ORIGEN.rglob("*"):
		if not ruta.is_file() or "__pycache__" in ruta.parts or ruta.suffix.lower() in {".pyc", ".mo"}:
			continue
		if ruta.parent.name == "pruebas" or ruta.name == "COPYING.txt":
			continue  # las pruebas nombran esas palabras; el texto de la GPL dice «proprietary»
		revisados += 1
		coincidencia = prohibidas.search(ruta.read_text(encoding="utf-8", errors="replace"))
		assert not coincidencia, f"{ruta.relative_to(ORIGEN)}: «{coincidencia.group(0)}»"
	assert revisados >= 12
	copying = (ORIGEN / "COPYING.txt").read_text(encoding="utf-8")
	assert "GNU GENERAL PUBLIC LICENSE" in copying and "Version 2, June 1991" in copying
	assert "any later version" in copying


# ── Diccionario ────────────────────────────────────────────────────────────

@pytest.fixture
def dic():
	import importlib.util

	ruta = COMPLEMENTO / "synthDrivers" / "_tiresias_diccionario.py"
	especificacion = importlib.util.spec_from_file_location("_tiresias_diccionario_prueba", ruta)
	modulo = importlib.util.module_from_spec(especificacion)
	especificacion.loader.exec_module(modulo)
	return modulo


def test_diccionario_leer_guardar_y_validar(dic, tmp_path):
	ruta = str(tmp_path / "sub" / "diccionario.txt")
	assert dic.leer(ruta) == []
	dic.guardar([("nvda", "ene uve de a"), ("año", "a = b")], ruta)
	assert Path(ruta).read_text(encoding="utf-8") == "nvda=ene uve de a\naño=a = b\n"
	assert dic.leer(ruta) == [("nvda", "ene uve de a"), ("año", "a = b")]
	assert [p.name for p in Path(ruta).parent.iterdir()] == ["diccionario.txt"], "no quedan temporales"
	assert dic.validar("hola", "ola") is None
	assert dic.validar(" ", "x") == dic.ERROR_PALABRA_VACIA
	assert dic.validar("x", "\n") == dic.ERROR_TEXTO_VACIO
	assert dic.validar("a=b", "x") == dic.ERROR_PALABRA_IGUAL
	assert dic.validar("#a", "x") == dic.ERROR_PALABRA_ALMOHADILLA
	assert dic.validar("p" * 65, "x") == dic.ERROR_PALABRA_LARGA
	assert dic.validar("p" * 64, "t" * 256) is None
	assert dic.validar("x", "t" * 257) == dic.ERROR_TEXTO_LARGO
	assert dic.normalizar(" HoLa\n", " o\tla ") == ("hola", "o la")
	assert dic.analizar("# c\n\nA=1\nmal\nb = 2 \na=3\n=x\n") == [("b", "2"), ("a", "3")]
	assert dic.fusionar([("a", "1"), ("b", "2")], [("b", "9"), ("c", "3")]) == [("a", "1"), ("b", "9"), ("c", "3")]


def test_el_motor_acepta_lo_que_el_diccionario_da_por_valido(dic):
	"""Comprobación REAL contra la DLL: cada entrada válida se carga."""
	sys.path.insert(0, str(COMPLEMENTO / "synthDrivers"))
	try:
		import importlib.util

		ruta = COMPLEMENTO / "synthDrivers" / "_tiresias_motor.py"
		especificacion = importlib.util.spec_from_file_location("_tiresias_motor_dic", ruta)
		motor_mod = importlib.util.module_from_spec(especificacion)
		especificacion.loader.exec_module(motor_mod)
	finally:
		sys.path.pop(0)
	motor = motor_mod.Motor(str(nvda_falso.DLL))
	try:
		entradas = [("p" * 64, "t" * 256), ("año", "a = b"), ("c++", "ce más más"), ("a.b", "x")]
		assert all(dic.validar(*e) is None for e in entradas)
		assert motor.diccionario(dic.a_texto(entradas)) == len(entradas)
	finally:
		motor.destruir()


# ── Documentación ──────────────────────────────────────────────────────────

@pytest.mark.parametrize("idioma", ["es", "en"])
def test_documentacion_completa_y_con_la_misma_estructura(idioma):
	texto = (COMPLEMENTO / "doc" / idioma / "readme.md").read_text(encoding="utf-8")
	otro = (COMPLEMENTO / "doc" / ("en" if idioma == "es" else "es") / "readme.md").read_text(encoding="utf-8")

	def niveles(md):
		return [len(m) for m in re.findall(r"^(#+) ", md, flags=re.M)]

	assert niveles(texto) == niveles(otro), "es y en tienen los mismos encabezados"
	assert niveles(texto)[0] == 1 and niveles(texto).count(1) == 1
	catalogo = construir.leer_po(PO_ES)
	# Todos los ajustes propios, sacados del propio controlador: ninguno se queda sin explicar.
	cadenas = construir.extraer_cadenas(COMPLEMENTO)
	ajustes = [
		c.msgid for c in cadenas.values()
		if any("settings of the Tiresias synthesizer" in linea or "tab of the Tiresias settings panel" in linea for linea in c.comentarios)
		and any("synthDrivers/tiresias.py" in str(lugar) for lugar in c.lugares)
		and any(
			linea.startswith(("Translators: Label of a slider", "Translators: Label of a checkbox", "Translators: Label of a list", "Translators: Label of a number field"))
			for linea in c.comentarios
		)
	]
	assert len(ajustes) == 22, ajustes
	opciones_de_pausa = ["Do not shorten", "Shorten at end of text only", "Shorten all pauses", "Custom (in the Tiresias TTS category)"]
	for opcion in opciones_de_pausa:
		assert (catalogo[opcion] if idioma == "es" else opcion) in texto, opcion
	assert "1,6" in texto.replace("1.6", "1,6") and "400 ms" in texto and "30 ms" in texto
	assert "IBMTTS" not in texto, "Tiresias ya no copia ajustes de otros sintetizadores: el manual tampoco lo ofrece"
	assert "Control+Tab" in texto and ("Control+Page Down" in texto or "Control+Avance de página" in texto), "cómo cambiar de pestaña"
	for ajuste in ajustes:
		nombre = catalogo[ajuste] if idioma == "es" else ajuste
		assert f"**{nombre}**" in texto, f"falta explicar el ajuste «{nombre}» en doc/{idioma}"
	estandar = {"es": ["Voz", "Variante", "Velocidad", "Potenciador de velocidad", "Tono", "Entonación", "Volumen"], "en": ["Voice", "Variant", "Rate", "Rate boost", "Pitch", "Inflection", "Volume"]}
	for nombre in estandar[idioma]:
		assert f"**{nombre}**" in texto, nombre
	for voz in ("Tiresias", "Manto", "Ícaro", "Atlas", "Orfeo", "Dafne", "Hécuba", "Néstor", "Eco", "Talos"):
		assert f"- {voz}:" in texto, f"falta la voz {voz} en doc/{idioma}"
	for trozo in ("Control+H", "tiresiasTTS", "2026.1", "2027.1", "Héctor J. Benítez Corredera", "GPL", "COPYING.txt", "diccionario.txt", "perfiles.json"):
		assert trozo in texto, f"falta «{trozo}» en doc/{idioma}"
	html_doc = construir.convertir_documentacion(texto, idioma, "Tiresias TTS")
	assert f'<html lang="{idioma}">' in html_doc and "<h1>" in html_doc and "<h2>" in html_doc and "<li>" in html_doc
	assert "<h1>" in construir.markdown_minimo(texto), "el conversor propio también sirve"


#: Etiquetas con tecla de acceso de cada pestaña del panel y de cada diálogo, en el orden del manual.
ETIQUETAS_POR_PANTALLA = {
	"pestaña Diccionario": ["&Pronunciation dictionary:", "A&dd...", "&Edit...", "&Remove", "&Test", "&Import...", "E&xport..."],
	"pestaña Perfiles": [
		"Voice pro&files:", "&Save current voice as a profile...", "&Load profile", "Delete pr&ofile",
		"Reset voice to factor&y defaults",
	],
	"pestaña Actualizaciones": [
		"Check for new versions of Tiresias TTS a&utomatically", "Update the &languages and the user guide automatically",
		"Check for a new &version now", "Check for new languages and &documentation now",
		"&Remove every trace of Tiresias TTS when the add-on is uninstalled",
	],
	"diálogo de versión nueva": ["&Version:", "What's &new:", "&Status:", "&Download and install", "Remind me &later", "S&kip this version"],
	"pestaña Acerca de": ["A&bout:", "&Help"],
}


def test_los_aceleradores_documentados_son_los_reales():
	"""Alt+letra del manual = letra del acelerador en el .po (es) y en el código (en), sin repetirse en cada pantalla."""
	catalogo = construir.leer_po(PO_ES)
	etiquetas = [etiqueta for grupo in ETIQUETAS_POR_PANTALLA.values() for etiqueta in grupo]
	del_codigo = [m for m in construir.extraer_cadenas(COMPLEMENTO) if "&" in m]
	assert sorted(del_codigo) == sorted([*etiquetas, "&Word:", "&Spoken as:"]), "hay una etiqueta con acelerador sin documentar"

	def letra(msgid, idioma):
		return re.search(r"&(\w)", catalogo[msgid] if idioma == "es" else msgid).group(1).upper()

	for idioma in ("en", "es"):
		texto = (COMPLEMENTO / "doc" / idioma / "readme.md").read_text(encoding="utf-8")
		documentadas = re.findall(r"\(Alt\+(\w)", texto)
		assert documentadas == [letra(m, idioma) for m in etiquetas], idioma
		# Y cada tecla va junto al nombre del control tal como se ve (y se oye) en la pantalla.
		for msgid in etiquetas:
			visible = (catalogo[msgid] if idioma == "es" else msgid).replace("&", "").rstrip(":").removesuffix("...")
			patron = re.escape(visible) + r'(\*\*|»|")( button| box)? \(Alt\+' + letra(msgid, idioma) + r"[,)]"
			assert re.search(patron, texto), f"el manual ({idioma}) no nombra «{visible}» junto a su tecla"
		for pantalla, grupo in ETIQUETAS_POR_PANTALLA.items():
			letras = [letra(m, idioma) for m in grupo]
			assert len(set(letras)) == len(letras), f"teclas de acceso repetidas en {pantalla} ({idioma}): {letras}"
			assert all(c.isascii() for c in letras), f"tecla de acceso con acento en {pantalla} ({idioma}): {letras}"
			if pantalla.startswith("pestaña"):
				# «A» y «C» son de Aplicar y Categorías en el diálogo de opciones de NVDA (inglés y español).
				assert not {"A", "C"} & set(letras), (pantalla, idioma)
		entrada = [letra(m, idioma) for m in ("&Word:", "&Spoken as:")]
		assert len(set(entrada)) == 2, idioma


# ── Paquete ────────────────────────────────────────────────────────────────

def test_construir_genera_un_paquete_completo(tmp_path, medidas):
	informe = construir.construir(destino=tmp_path)
	version = construir.version_de_cargo()
	assert informe.ruta.name == f"tiresiasTTS-{version}.nvda-addon"
	with zipfile.ZipFile(informe.ruta) as paquete:
		nombres = set(paquete.namelist())
		assert paquete.testzip() is None
		esperados = {
			"manifest.ini",
			"COPYING.txt",
			"synthDrivers/tiresias.py",
			"synthDrivers/_tiresias_motor.py",
			"synthDrivers/_tiresias_diccionario.py",
			"synthDrivers/_tiresias_perfiles.py",
			"synthDrivers/_tiresias_anillo.py",
			"synthDrivers/_tiresias_ayuda.py",
			"synthDrivers/tiresias/tiresias.dll",
			"globalPlugins/tiresias/__init__.py",
			"globalPlugins/tiresias/actualizador.py",
			"globalPlugins/tiresias/comun.py",
			"globalPlugins/tiresias/firma.py",
			"globalPlugins/tiresias/opciones.py",
			"globalPlugins/tiresias/panel.py",
			"globalPlugins/tiresias/recursos.py",
			"globalPlugins/tiresias/reparacion.py",
			"installTasks.py",
			"recursos_info.json",
			"locale/es/LC_MESSAGES/nvda.mo",
			"locale/es/manifest.ini",
			"doc/es/readme.html",
			"doc/en/readme.html",
		}
		assert nombres == esperados, nombres ^ esperados
		assert paquete.read("synthDrivers/tiresias/tiresias.dll") == nvda_falso.DLL.read_bytes()
		campos = construir.leer_manifiesto(paquete.read("manifest.ini").decode("utf-8"))
		assert campos["name"] == "tiresiasTTS" and campos["summary"] == "Tiresias TTS"
		assert campos["version"] == version, "la versión del paquete es la del Cargo.toml"
		assert campos["author"] == "Héctor J. Benítez Corredera"
		assert campos["minimumNVDAVersion"] == "2026.1" and campos["lastTestedNVDAVersion"] == "2027.1"
		assert campos["url"] == "https://github.com/hxebolax/TiresiasTTS" == construir.url_del_proyecto()
		assert paquete.read("recursos_info.json") == b'{"revision": 1}\n'
		traduccion = gettext.GNUTranslations(io.BytesIO(paquete.read("locale/es/LC_MESSAGES/nvda.mo")))
		assert traduccion.gettext("Pauses") == "Pausas"
		html_es = paquete.read("doc/es/readme.html").decode("utf-8")
		assert '<html lang="es">' in html_es and "<h1>" in html_es and "Diccionario de pronunciación" in html_es
		assert "<title>Tiresias TTS</title>" in html_es and "Perfiles de voz" in html_es
		html_en = paquete.read("doc/en/readme.html").decode("utf-8")
		assert '<html lang="en">' in html_en and "Voice profiles" in html_en
		assert "GNU GENERAL PUBLIC LICENSE" in paquete.read("COPYING.txt").decode("utf-8")
		assert "Version 2, June 1991" in paquete.read("COPYING.txt").decode("utf-8")
		for nombre in nombres:
			if nombre.endswith((".py", ".ini", ".html")):
				texto = paquete.read(nombre).decode("utf-8")
				assert not re.search(r"propietari|proprietary|Proyecto Tiresias", texto, re.I), nombre
	assert [p.name for p in tmp_path.iterdir()] == [informe.ruta.name], "no quedan temporales"
	medidas.append(f"Paquete: {informe.ruta.name}, {informe.ruta.stat().st_size} bytes, {len(informe.archivos)} archivos.")


def test_el_paquete_lo_acepta_el_validador_de_manifiestos_de_nvda(tmp_path):
	"""Valida el manifest.ini generado con la especificación REAL de NVDA (configobj), si está disponible."""
	configobj = pytest.importorskip("configobj")
	validate = pytest.importorskip("configobj.validate")
	fuente = nvda_falso.RAIZ_PROYECTO / "adjuntos" / "nvda" / "source" / "addonHandler" / "__init__.py"
	if not fuente.is_file():
		pytest.skip("no está el código fuente de NVDA en adjuntos")
	codigo = fuente.read_text(encoding="utf-8")
	especificacion = re.search(r'configspec = ConfigObj\(\s*StringIO\(\s*"""(.*?)"""', codigo, re.S).group(1)
	informe = construir.construir(destino=tmp_path)
	with zipfile.ZipFile(informe.ruta) as paquete:
		manifiesto = paquete.read("manifest.ini")

	def api_version(valor):
		assert construir.PATRON_VERSION_NVDA.match(valor), valor
		return construir._tupla_nvda(valor)

	leido = configobj.ConfigObj(io.BytesIO(manifiesto), configspec=io.StringIO(especificacion), encoding="utf-8", default_encoding="utf-8")
	validador = validate.Validator({"apiVersion": api_version})
	assert leido.validate(validador, copy=True) is True
	assert leido["minimumNVDAVersion"] == (2026, 1, 0) and leido["lastTestedNVDAVersion"] == (2027, 1, 0)
	assert leido["name"] == "tiresiasTTS" and leido["author"] == "Héctor J. Benítez Corredera"


def test_construir_falla_claro_sin_dll(tmp_path):
	with pytest.raises(construir.ErrorComplemento, match="cargo build --release -p tiresias"):
		construir.construir(destino=tmp_path, dll=tmp_path / "no_existe.dll")
	assert list(tmp_path.iterdir()) == []
	falsa = tmp_path / "falsa.dll"
	falsa.write_bytes(b"esto no es una DLL")
	with pytest.raises(construir.ErrorComplemento, match="no es una biblioteca"):
		construir.leer_dll(falsa)


def test_el_bat_tiene_crlf_y_utf8_sin_bom():
	datos = (ORIGEN / "compilar_nvda.bat").read_bytes()
	assert not datos.startswith(b"\xef\xbb\xbf"), "sin BOM"
	datos.decode("utf-8")
	assert b"\r\n" in datos and b"\n" not in datos.replace(b"\r\n", b""), "todas las líneas en CRLF"
	texto = datos.decode("utf-8").lower()
	for trozo in ("chcp 65001", "setlocal", "exit /b %codigo%", "complemento", "pruebas", "limpiar", "tiresiastts-", "cargo build --release -p tiresias"):
		assert trozo in texto, trozo
	lineas = [linea.strip() for linea in texto.splitlines()]
	assert "cls" not in lineas and not any(linea.startswith("cls ") for linea in lineas), "sin cls"
	assert not any(linea == "pause" for linea in lineas), "sin pausas que bloqueen un uso automático"


def test_compilar_motor_reintenta_y_no_toca_nada_si_la_dll_existe(tmp_path, monkeypatch):
	llamadas = []
	monkeypatch.setattr(construir.subprocess, "run", lambda *a, **k: llamadas.append((a, k)) or __import__("types").SimpleNamespace(returncode=1))
	monkeypatch.setattr(construir.shutil, "which", lambda nombre: "cargo")
	esperas = []
	monkeypatch.setattr(construir.time, "sleep", esperas.append)
	construir.compilar_motor(nvda_falso.DLL)
	assert llamadas == [], "con la DLL presente no se llama a cargo"
	with pytest.raises(construir.ErrorComplemento, match="No se pudo compilar"):
		construir.compilar_motor(tmp_path / "falta.dll", raiz=tmp_path, reintentos=2, espera=120)
	assert len(llamadas) == 3 and esperas == [120, 120], "dos reintentos, esperando dos minutos entre ellos"
	assert llamadas[0][0][0] == ("cargo", "build", "--release", "-p", "tiresias") and llamadas[0][1]["cwd"] == tmp_path
	monkeypatch.setattr(construir.shutil, "which", lambda nombre: None)
	with pytest.raises(construir.ErrorComplemento, match="cargo"):
		construir.compilar_motor(tmp_path / "falta.dll", raiz=tmp_path)


# ── Perfiles de voz ────────────────────────────────────────────────────────

def test_perfiles_leer_guardar_y_validar(tmp_path):
	import importlib.util

	ruta_modulo = COMPLEMENTO / "synthDrivers" / "_tiresias_perfiles.py"
	especificacion = importlib.util.spec_from_file_location("_tiresias_perfiles_prueba", ruta_modulo)
	perfiles = importlib.util.module_from_spec(especificacion)
	especificacion.loader.exec_module(perfiles)
	ruta = str(tmp_path / "sub" / "perfiles.json")
	assert perfiles.leer(ruta) == {}
	datos = {"Trabajo rápido": {"rate": 90, "rateBoost": True, "voice": "atlas"}, "Lectura": {"rate": 40}}
	perfiles.guardar(datos, ruta)
	assert perfiles.leer(ruta) == datos
	assert [p.name for p in Path(ruta).parent.iterdir()] == ["perfiles.json"], "no quedan temporales"
	assert "Trabajo rápido" in Path(ruta).read_text(encoding="utf-8"), "UTF-8 legible, sin escapes"
	assert perfiles.validar_nombre("  ") == perfiles.ERROR_NOMBRE_VACIO
	assert perfiles.validar_nombre("x" * 61) == perfiles.ERROR_NOMBRE_LARGO
	assert perfiles.validar_nombre("x" * 60) is None
	assert perfiles.normalizar_nombre("  Mi\tperfil \n nuevo ") == "Mi perfil nuevo"
	assert perfiles.buscar(datos, "LECTURA") == "Lectura" and perfiles.buscar(datos, "otro") is None
	# Un fichero estropeado o con cosas raras no rompe nada: se queda lo que vale.
	Path(ruta).write_text('{"perfiles": {"a": {"rate": 1, "x": [1], "y": null, "z": 1.5}, "": {}, "b": 3}}', encoding="utf-8")
	assert perfiles.leer(ruta) == {"a": {"rate": 1}}
	Path(ruta).write_text("[1, 2]", encoding="utf-8")
	assert perfiles.leer(ruta) == {}
	Path(ruta).write_text("esto no es JSON", encoding="utf-8")
	with pytest.raises(ValueError):
		perfiles.leer(ruta)


