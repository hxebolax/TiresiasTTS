# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# SPDX-License-Identifier: GPL-2.0-or-later

"""Construye el complemento de NVDA de Tiresias TTS (.nvda-addon).

Un ``.nvda-addon`` es un ZIP con ``manifest.ini`` en la raíz y las carpetas del
complemento. Este script, con Python puro (biblioteca estándar; usa el paquete
``markdown`` solo si está instalado):

1. Toma la versión del ``Cargo.toml`` de la raíz del proyecto y la pone en el
   manifiesto, y valida este y los manifiestos traducidos con las reglas de NVDA.
2. Comprueba que cada ``.py`` compila.
3. Copia el motor desde ``target/release/tiresias.dll`` (la DLL no se guarda
   duplicada en el repositorio). Si no existe, la compila con
   ``cargo build --release -p tiresias``, reintentando si el núcleo no compila
   en ese momento.
4. Genera ``addon/locale/nvda.pot`` a partir del código y comprueba que cada
   ``nvda.po`` traduce todas las cadenas.
5. Compila cada ``nvda.po`` a ``nvda.mo`` con un compilador propio.
6. Convierte ``addon/doc/<idioma>/readme.md`` en ``readme.html``.
7. Escribe ``dist/tiresiasTTS-<versión>.nvda-addon`` y vuelve a validar el ZIP.

Uso::

	python construir.py [--destino CARPETA] [--dll RUTA] [--solo-pot] [--no-compilar]

Nunca instala nada: solo genera el archivo.
"""

from __future__ import annotations

import argparse
import ast
import html
import io
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import tokenize
import zipfile
from dataclasses import dataclass, field
from pathlib import Path

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent

# ── CONFIGURACIÓN ────────────────────────────────────────────────────────────
ORIGEN = AQUI
DESTINO = RAIZ / "dist"
DLL = RAIZ / "target" / "release" / "tiresias.dll"
#: Dónde va el motor dentro del paquete.
DLL_EN_PAQUETE = "synthDrivers/tiresias/tiresias.dll"
#: Dirección del proyecto. RELLENAR cuando exista una página pública (debe
#: empezar por https://). Mientras esté vacía, el manifiesto no lleva «url».
URL = ""
#: Fichero del complemento donde está escrita, UNA sola vez, la dirección del
#: proyecto en GitHub (constante ``REPOSITORIO``). De ahí salen el campo «url»
#: del manifiesto y las direcciones que firma ``firmar.py``.
FUENTE_DEL_REPOSITORIO = Path("addon") / "globalPlugins" / "tiresias" / "actualizador.py"
PATRON_REPOSITORIO = re.compile(r'^REPOSITORIO\s*=\s*"([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)"', re.M)
#: Revisión de las traducciones y los manuales que viajan en el paquete.
FICHERO_REVISION = "recursos_info.json"
#: Lo que viaja también en el paquete de idiomas (``--recursos``).
PATRON_RECURSO = re.compile(r"locale/[^/]+/(?:LC_MESSAGES/nvda\.mo|manifest\.ini)|doc/[^/]+/[A-Za-z0-9_-]+\.html|doc/style\.css")
#: Ficheros de licencia que viajan en la raíz del paquete (todo es GPL-2.0-or-later).
LICENCIAS = ("COPYING.txt",)
#: De aquí sale la versión del complemento: la del espacio de trabajo de Cargo.
CARGO = RAIZ / "Cargo.toml"
#: Orden que compila el motor, y reintentos si falla (otra persona puede estar
#: editando el núcleo en ese momento).
ORDEN_CARGO = ("cargo", "build", "--release", "-p", "tiresias")
REINTENTOS_CARGO = 2
ESPERA_CARGO_S = 120
# ─────────────────────────────────────────────────────────────────────────────

CAMPOS_OBLIGATORIOS = ("name", "summary", "author", "version", "minimumNVDAVersion", "lastTestedNVDAVersion")
CAMPOS_CONOCIDOS = set(CAMPOS_OBLIGATORIOS) | {"description", "changelog", "url", "docFileName"}

PATRON_NOMBRE = re.compile(r"^[A-Za-z0-9_-]+$")
PATRON_VERSION = re.compile(r"^\d+\.\d+(?:\.\d+)?$")
#: La misma expresión que usa NVDA (addonAPIVersion.ADDON_API_VERSION_REGEX).
PATRON_VERSION_NVDA = re.compile(r"^(0|\d{4})\.(\d)(?:\.(\d))?$")

CARPETAS_EXCLUIDAS = {"__pycache__", ".git", ".svn", ".vscode", ".idea", ".mypy_cache", ".pytest_cache", ".ruff_cache"}
SUFIJOS_EXCLUIDOS = {".pyc", ".pyo", ".po", ".pot", ".bak", ".tmp", ".orig", ".swp"}
ARCHIVOS_EXCLUIDOS = {"Thumbs.db", "desktop.ini", ".DS_Store"}


class ErrorComplemento(Exception):
	"""Error de construcción con un mensaje en español para la persona."""


@dataclass
class Informe:
	"""Resultado de una construcción: ruta, archivos incluidos y avisos."""

	ruta: Path
	archivos: list[str] = field(default_factory=list)
	avisos: list[str] = field(default_factory=list)


# ════════════════════════════════════════════════════════════════════════════
# Manifiesto
# ════════════════════════════════════════════════════════════════════════════

def _quitar_comillas(valor: str) -> str:
	valor = valor.strip()
	if len(valor) >= 2 and valor[0] == valor[-1] and valor[0] in "\"'":
		return valor[1:-1]
	return valor.split("#", 1)[0].strip()


def leer_manifiesto(texto: str) -> dict[str, str]:
	"""Lee los campos de primer nivel de un manifest.ini (subconjunto de configobj)."""
	campos: dict[str, str] = {}
	lineas = texto.splitlines()
	i = 0
	while i < len(lineas):
		linea = lineas[i].strip()
		i += 1
		if not linea or linea.startswith("#"):
			continue
		if linea.startswith("["):
			break
		if "=" not in linea:
			raise ErrorComplemento(f"Línea {i} del manifiesto sin «clave = valor»: {linea}")
		clave, valor = (parte.strip() for parte in linea.split("=", 1))
		if clave in campos:
			raise ErrorComplemento(f"Clave repetida en el manifiesto: {clave}")
		for triple in ('"""', "'''"):
			if valor.startswith(triple):
				partes = [valor[3:]]
				while triple not in partes[-1]:
					if i >= len(lineas):
						raise ErrorComplemento(f"Comillas triples sin cerrar en «{clave}».")
					partes.append(lineas[i])
					i += 1
				completo = "\n".join(partes)
				valor = completo[: completo.index(triple)]
				break
		else:
			valor = _quitar_comillas(valor)
		campos[clave] = valor
	return campos


def _tupla_nvda(version: str) -> tuple[int, int, int]:
	anio, mayor, menor = PATRON_VERSION_NVDA.match(version).groups()
	return int(anio), int(mayor), int(menor or 0)


def validar_manifiesto(campos: dict[str, str], traducido: bool = False) -> list[str]:
	"""Devuelve avisos y lanza ErrorComplemento con todos los errores encontrados."""
	errores: list[str] = []
	avisos: list[str] = []
	if traducido:
		sobrantes = set(campos) - {"summary", "description", "changelog"}
		if sobrantes:
			avisos.append(f"El manifiesto traducido trae campos que NVDA ignora: {', '.join(sorted(sobrantes))}")
		if not campos.get("summary", "").strip():
			errores.append("El manifiesto traducido no tiene «summary».")
	else:
		for clave in CAMPOS_OBLIGATORIOS:
			if not campos.get(clave, "").strip():
				errores.append(f"Falta el campo obligatorio «{clave}».")
		nombre = campos.get("name", "")
		if nombre and not PATRON_NOMBRE.match(nombre):
			errores.append(f"«name» ({nombre}) solo admite letras, números, «_» y «-».")
		version = campos.get("version", "")
		if version and not PATRON_VERSION.match(version):
			errores.append(f"«version» ({version}) debe ser mayor.menor o mayor.menor.parche.")
		for clave in ("minimumNVDAVersion", "lastTestedNVDAVersion"):
			valor = campos.get(clave, "")
			if valor and not PATRON_VERSION_NVDA.match(valor):
				errores.append(f"«{clave}» ({valor}) debe ser año.mayor o año.mayor.menor.")
		minima, probada = campos.get("minimumNVDAVersion", ""), campos.get("lastTestedNVDAVersion", "")
		if PATRON_VERSION_NVDA.match(minima) and PATRON_VERSION_NVDA.match(probada):
			if _tupla_nvda(minima) > _tupla_nvda(probada):
				errores.append(f"minimumNVDAVersion ({minima}) no puede ser mayor que lastTestedNVDAVersion ({probada}).")
		desconocidos = set(campos) - CAMPOS_CONOCIDOS
		if desconocidos:
			avisos.append(f"Campos que NVDA no conoce: {', '.join(sorted(desconocidos))}")
		if "description" not in campos:
			avisos.append("Sin «description»: el gestor de complementos no explicará qué hace.")
	url = campos.get("url", "")
	if url and not url.startswith("https://"):
		errores.append(f"«url» ({url}) debe empezar por https://.")
	if errores:
		raise ErrorComplemento("Manifiesto no válido:\n- " + "\n- ".join(errores))
	return avisos


def version_de_cargo(cargo: Path = CARGO) -> str:
	"""Versión del proyecto: ``version`` de ``[workspace.package]`` (o ``[package]``)."""
	if not cargo.is_file():
		raise ErrorComplemento(f"No existe {cargo}: de ahí se toma la versión del complemento.")
	seccion = ""
	for bruta in cargo.read_text(encoding="utf-8-sig").splitlines():
		linea = bruta.split("#", 1)[0].strip()
		if linea.startswith("["):
			seccion = linea.strip("[] ")
			continue
		coincidencia = re.fullmatch(r'version\s*=\s*"([^"]+)"', linea)
		if coincidencia and seccion in ("workspace.package", "package"):
			version = coincidencia.group(1)
			if not PATRON_VERSION.match(version):
				raise ErrorComplemento(f"La versión de {cargo.name} ({version}) debe ser mayor.menor.parche.")
			return version
	raise ErrorComplemento(f"{cargo} no tiene «version» en [workspace.package].")


def repositorio(origen: Path = ORIGEN) -> str:
	"""«usuario/proyecto» de GitHub según el complemento; vacío si no lo declara."""
	ruta = Path(origen) / FUENTE_DEL_REPOSITORIO
	if not ruta.is_file():
		return ""
	encontrado = PATRON_REPOSITORIO.search(ruta.read_text(encoding="utf-8"))
	return encontrado.group(1) if encontrado else ""


def url_del_proyecto(origen: Path = ORIGEN) -> str:
	nombre = repositorio(origen)
	return f"https://github.com/{nombre}" if nombre else URL


def preparar_manifiesto(texto: str, url: str = URL, version: str | None = None) -> str:
	"""Quita comentarios, fija la versión y añade «url» si está configurada."""
	lineas = [linea for linea in texto.splitlines() if not linea.lstrip().startswith("#")]
	if version is not None:
		for numero, linea in enumerate(lineas):
			if linea.split("=", 1)[0].strip() == "version":
				lineas[numero] = f"version = {version}"
				break
		else:
			lineas.append(f"version = {version}")
	if url and not any(linea.split("=", 1)[0].strip() == "url" for linea in lineas):
		lineas.append(f"url = {url}")
	return "\n".join(lineas).strip() + "\n"


# ════════════════════════════════════════════════════════════════════════════
# Traducciones: extracción (.pot), lectura (.po) y compilación (.mo)
# ════════════════════════════════════════════════════════════════════════════

@dataclass
class Cadena:
	"""Una cadena traducible encontrada en el código."""

	msgid: str
	comentarios: list[str] = field(default_factory=list)
	lugares: list[str] = field(default_factory=list)


def extraer_cadenas(carpeta: Path) -> dict[str, Cadena]:
	"""Busca las llamadas ``_("...")`` de todos los .py y sus comentarios «Translators:»."""
	cadenas: dict[str, Cadena] = {}
	for ruta in sorted(carpeta.rglob("*.py")):
		if any(parte in CARPETAS_EXCLUIDAS for parte in ruta.parts):
			continue
		relativo = ruta.relative_to(carpeta).as_posix()
		fichas = list(tokenize.generate_tokens(io.StringIO(ruta.read_text(encoding="utf-8")).readline))
		significativas = [f for f in fichas if f.type not in (tokenize.NL, tokenize.NEWLINE, tokenize.INDENT, tokenize.DEDENT)]
		comentario: list[str] = []
		for i, ficha in enumerate(significativas):
			if ficha.type == tokenize.COMMENT:
				texto = ficha.string.lstrip("#").strip()
				if texto.startswith("Translators:"):
					comentario = [texto]
				elif comentario:
					comentario.append(texto)
				continue
			if not (ficha.type == tokenize.NAME and ficha.string == "_"):
				continue
			if i + 2 >= len(significativas) or significativas[i + 1].string != "(":
				continue
			trozos = []
			j = i + 2
			while j < len(significativas) and significativas[j].type in (tokenize.STRING, tokenize.COMMENT):
				if significativas[j].type == tokenize.STRING:
					trozos.append(ast.literal_eval(significativas[j].string))
				j += 1
			if not trozos or j >= len(significativas) or significativas[j].string not in (")", ","):
				raise ErrorComplemento(f"{relativo}:{ficha.start[0]}: «_(» debe recibir una cadena literal.")
			msgid = "".join(trozos)
			cadena = cadenas.setdefault(msgid, Cadena(msgid))
			cadena.lugares.append(f"{relativo}:{ficha.start[0]}")
			if comentario and not cadena.comentarios:
				cadena.comentarios = comentario
			comentario = []
	return cadenas


def _escapar_po(texto: str) -> str:
	return texto.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n").replace("\t", "\\t")


def generar_pot(cadenas: dict[str, Cadena], nombre: str, version: str) -> str:
	"""Texto del .pot: la plantilla para traducir el complemento a más idiomas."""
	salida = [
		f"# Translation template of the {nombre} add-on for NVDA.",
		"# Generated by construir.py; do not edit by hand.",
		"#",
		'msgid ""',
		'msgstr ""',
		f'"Project-Id-Version: {nombre} {version}\\n"',
		'"MIME-Version: 1.0\\n"',
		'"Content-Type: text/plain; charset=UTF-8\\n"',
		'"Content-Transfer-Encoding: 8bit\\n"',
		"",
	]
	for cadena in cadenas.values():
		for linea in cadena.comentarios:
			salida.append(f"#. {linea}")
		salida.append("#: " + " ".join(cadena.lugares))
		salida.append(f'msgid "{_escapar_po(cadena.msgid)}"')
		salida.append('msgstr ""')
		salida.append("")
	return "\n".join(salida)


def _cadena_po(texto: str, archivo: Path, numero: int) -> str:
	try:
		valor = ast.literal_eval(texto)
	except (SyntaxError, ValueError) as error:
		raise ErrorComplemento(f"{archivo.name}:{numero}: cadena mal formada: {texto}") from error
	if not isinstance(valor, str):
		raise ErrorComplemento(f"{archivo.name}:{numero}: se esperaba una cadena entre comillas.")
	return valor


def leer_po(archivo: Path) -> dict[str, str]:
	"""Lee un .po y devuelve {clave: traducción} listo para el .mo.

	Sigue el criterio de msgfmt: omite las entradas sin traducir y las marcadas
	«fuzzy» (salvo la cabecera) y une contexto y msgid con «\\x04».
	"""
	entradas: list[dict] = []
	actual: dict = {}
	campo = None
	difusa = False

	def completa() -> bool:
		return any(clave.startswith("msgstr") for clave in actual)

	def cerrar():
		nonlocal actual, difusa
		if "msgid" in actual:
			actual["fuzzy"] = difusa
			entradas.append(actual)
		actual, difusa = {}, False

	for numero, bruta in enumerate(archivo.read_text(encoding="utf-8-sig").splitlines(), start=1):
		linea = bruta.strip()
		if not linea:
			continue
		if linea.startswith("#"):
			if completa():
				cerrar()
				campo = None
			if linea.startswith("#,") and "fuzzy" in linea:
				difusa = True
			continue
		if linea.startswith('"'):
			if campo is None:
				raise ErrorComplemento(f"{archivo.name}:{numero}: continuación sin campo previo.")
			actual[campo] += _cadena_po(linea, archivo, numero)
			continue
		clave, _separador, resto = linea.partition(" ")
		if clave not in ("msgctxt", "msgid", "msgid_plural", "msgstr") and not re.match(r"^msgstr\[\d+\]$", clave):
			raise ErrorComplemento(f"{archivo.name}:{numero}: palabra clave desconocida: {clave}")
		if clave in ("msgctxt", "msgid") and completa():
			cerrar()
		campo = clave
		actual[campo] = _cadena_po(resto.strip(), archivo, numero)
	cerrar()

	catalogo: dict[str, str] = {}
	for entrada in entradas:
		msgid = entrada["msgid"]
		if entrada["fuzzy"] and msgid:
			continue
		if "msgid_plural" in entrada:
			indices = sorted(int(k[7:-1]) for k in entrada if k.startswith("msgstr["))
			formas = [entrada[f"msgstr[{i}]"] for i in indices]
			if not any(formas):
				continue
			clave = msgid + "\x00" + entrada["msgid_plural"]
			valor = "\x00".join(formas)
		else:
			valor = entrada.get("msgstr", "")
			if not valor:
				continue
			clave = msgid
		if "msgctxt" in entrada:
			clave = entrada["msgctxt"] + "\x04" + clave
		catalogo[clave] = valor
	juego = re.search(r"charset=([\w-]+)", catalogo.get("", ""))
	if juego and juego.group(1).lower().replace("_", "-") not in ("utf-8", "utf8"):
		raise ErrorComplemento(f"{archivo.name}: el juego de caracteres debe ser UTF-8 (es {juego.group(1)}).")
	return catalogo


PATRON_CAMPO = re.compile(r"\{[^{}]*\}")


def _aceleradores(texto: str) -> int:
	return len(re.findall(r"&(?!&)", texto.replace("&&", "")))


def comprobar_traduccion(cadenas: dict[str, Cadena], catalogo: dict[str, str], nombre: str) -> list[str]:
	"""Devuelve los problemas de un catálogo: cadenas sin traducir o marcadores rotos."""
	problemas = []
	for msgid in cadenas:
		traduccion = catalogo.get(msgid, "")
		if not traduccion.strip():
			problemas.append(f"{nombre}: falta la traducción de «{msgid}».")
			continue
		if sorted(PATRON_CAMPO.findall(msgid)) != sorted(PATRON_CAMPO.findall(traduccion)):
			problemas.append(f"{nombre}: los marcadores {{...}} de «{msgid}» no coinciden con los de su traducción.")
		if _aceleradores(msgid) != _aceleradores(traduccion):
			problemas.append(f"{nombre}: «{msgid}» y su traducción no tienen el mismo número de aceleradores (&).")
	sobrantes = [clave for clave in catalogo if clave and clave not in cadenas]
	for clave in sobrantes:
		problemas.append(f"{nombre}: la entrada «{clave}» ya no existe en el código.")
	return problemas


def compilar_mo(catalogo: dict[str, str]) -> bytes:
	"""Genera un .mo (formato GNU gettext, little-endian) a partir del catálogo."""
	claves = sorted(catalogo)
	ids = b""
	textos = b""
	desplazamientos = []
	for clave in claves:
		id_bytes = clave.encode("utf-8")
		texto_bytes = catalogo[clave].encode("utf-8")
		desplazamientos.append((len(ids), len(id_bytes), len(textos), len(texto_bytes)))
		ids += id_bytes + b"\x00"
		textos += texto_bytes + b"\x00"
	cantidad = len(claves)
	inicio_ids = 7 * 4 + cantidad * 8 * 2
	inicio_textos = inicio_ids + len(ids)
	tabla_ids = []
	tabla_textos = []
	for pos_id, largo_id, pos_texto, largo_texto in desplazamientos:
		tabla_ids += [largo_id, pos_id + inicio_ids]
		tabla_textos += [largo_texto, pos_texto + inicio_textos]
	cabecera = struct.pack("<7I", 0x950412DE, 0, cantidad, 7 * 4, 7 * 4 + cantidad * 8, 0, 0)
	return (
		cabecera
		+ struct.pack(f"<{len(tabla_ids)}I", *tabla_ids)
		+ struct.pack(f"<{len(tabla_textos)}I", *tabla_textos)
		+ ids
		+ textos
	)


# ════════════════════════════════════════════════════════════════════════════
# Documentación: readme.md → readme.html
# ════════════════════════════════════════════════════════════════════════════

def _en_linea(texto: str) -> str:
	texto = html.escape(texto, quote=False)
	texto = re.sub(r"`([^`]+)`", r"<code>\1</code>", texto)
	texto = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", texto)
	texto = re.sub(r"(?<!\*)\*([^*]+)\*(?!\*)", r"<em>\1</em>", texto)
	return texto


def markdown_minimo(texto: str) -> str:
	"""Conversor mínimo para cuando no está el paquete ``markdown``.

	Cubre lo que usa el readme: encabezados, listas con guion o número y
	párrafos. Conserva la estructura que usa un lector de pantalla para navegar.
	"""
	salida: list[str] = []
	parrafo: list[str] = []
	lista: str | None = None

	def cerrar_parrafo():
		if parrafo:
			salida.append("<p>" + _en_linea(" ".join(parrafo)) + "</p>")
			parrafo.clear()

	def cerrar_lista():
		nonlocal lista
		if lista:
			salida.append(f"</{lista}>")
			lista = None

	for bruta in texto.splitlines():
		linea = bruta.rstrip()
		encabezado = re.match(r"^(#{1,6})\s+(.*)$", linea)
		punto = re.match(r"^\s*[-*+]\s+(.*)$", linea)
		numero = re.match(r"^\s*\d+[.)]\s+(.*)$", linea)
		if not linea.strip():
			cerrar_parrafo()
			cerrar_lista()
		elif encabezado:
			cerrar_parrafo()
			cerrar_lista()
			nivel = len(encabezado.group(1))
			salida.append(f"<h{nivel}>{_en_linea(encabezado.group(2).strip())}</h{nivel}>")
		elif punto or numero:
			cerrar_parrafo()
			tipo = "ul" if punto else "ol"
			if lista != tipo:
				cerrar_lista()
				salida.append(f"<{tipo}>")
				lista = tipo
			salida.append("<li>" + _en_linea((punto or numero).group(1)) + "</li>")
		else:
			cerrar_lista()
			parrafo.append(linea.strip())
	cerrar_parrafo()
	cerrar_lista()
	return "\n".join(salida)


def convertir_documentacion(texto_md: str, idioma: str, titulo: str) -> str:
	"""Devuelve una página HTML completa a partir del Markdown del readme."""
	try:
		import markdown  # opcional: mejor conversión si está instalado
	except ImportError:
		cuerpo = markdown_minimo(texto_md)
	else:
		cuerpo = markdown.markdown(texto_md, extensions=["extra"])
	return (
		"<!DOCTYPE html>\n"
		f'<html lang="{html.escape(idioma)}">\n<head>\n<meta charset="utf-8">\n'
		f"<title>{html.escape(titulo)}</title>\n</head>\n<body>\n{cuerpo}\n</body>\n</html>\n"
	)


# ════════════════════════════════════════════════════════════════════════════
# Construcción
# ════════════════════════════════════════════════════════════════════════════

def _excluido(relativo: Path) -> bool:
	if any(parte in CARPETAS_EXCLUIDAS for parte in relativo.parts):
		return True
	nombre = relativo.name
	return relativo.suffix.lower() in SUFIJOS_EXCLUIDOS or nombre in ARCHIVOS_EXCLUIDOS or nombre.endswith("~")


def _compila(ruta: Path) -> None:
	try:
		compile(ruta.read_text(encoding="utf-8"), str(ruta), "exec", dont_inherit=True)
	except SyntaxError as error:
		raise ErrorComplemento(f"{ruta.name}:{error.lineno}: error de sintaxis: {error.msg}") from error


def compilar_motor(dll: Path = DLL, raiz: Path = RAIZ, reintentos: int = REINTENTOS_CARGO, espera: float = ESPERA_CARGO_S) -> None:
	"""Compila el motor con cargo si la DLL no existe.

	Si la compilación falla (por ejemplo, porque alguien está editando el núcleo
	en ese momento), espera y lo vuelve a intentar. Nunca modifica el núcleo.
	"""
	if dll.is_file():
		return
	if shutil.which(ORDEN_CARGO[0]) is None:
		raise ErrorComplemento(
			f"No existe el motor {dll} y no se encuentra «cargo» para compilarlo.\n"
			"Instale Rust o compile el motor con: cargo build --release -p tiresias",
		)
	for intento in range(reintentos + 1):
		print(f"Compilando el motor: {' '.join(ORDEN_CARGO)} (intento {intento + 1} de {reintentos + 1})...", flush=True)
		resultado = subprocess.run(ORDEN_CARGO, cwd=raiz, check=False)
		if resultado.returncode == 0 and dll.is_file():
			return
		if intento < reintentos:
			print(f"La compilación ha fallado; se reintenta dentro de {espera:.0f} segundos.", flush=True)
			time.sleep(espera)
	raise ErrorComplemento(
		f"No se pudo compilar el motor {dll}.\n"
		"Revise los errores de: cargo build --release -p tiresias",
	)


def leer_dll(dll: Path) -> bytes:
	"""Lee el motor y comprueba que es una DLL de 64 bits (x64)."""
	if not dll.is_file():
		raise ErrorComplemento(
			f"No existe el motor {dll}.\n"
			"Compílelo antes en la raíz del proyecto con: cargo build --release -p tiresias",
		)
	datos = dll.read_bytes()
	try:
		if datos[:2] != b"MZ":
			raise ValueError
		pe = struct.unpack_from("<I", datos, 0x3C)[0]
		if datos[pe : pe + 4] != b"PE\x00\x00":
			raise ValueError
		maquina = struct.unpack_from("<H", datos, pe + 4)[0]
	except (ValueError, struct.error):
		raise ErrorComplemento(f"{dll} no es una biblioteca de Windows válida.") from None
	if maquina != 0x8664:
		raise ErrorComplemento(f"{dll} no es de 64 bits (x64): NVDA 2026.1 y posteriores solo cargan DLL de 64 bits.")
	return datos


def generar_contenido(origen: Path = ORIGEN, dll: Path = DLL, cargo: Path = CARGO) -> tuple[dict[str, bytes], list[str]]:
	"""Calcula {ruta dentro del ZIP: bytes} y los avisos. Solo escribe el .pot."""
	archivo_manifiesto = origen / "manifest.ini"
	carpeta = origen / "addon"
	if not archivo_manifiesto.is_file():
		raise ErrorComplemento(f"No existe {archivo_manifiesto}.")
	if not carpeta.is_dir():
		raise ErrorComplemento(f"No existe la carpeta del complemento {carpeta}.")

	contenido: dict[str, bytes] = {}
	manifiesto = preparar_manifiesto(
		archivo_manifiesto.read_text(encoding="utf-8-sig"),
		url=url_del_proyecto(origen),
		version=version_de_cargo(cargo),
	)
	campos = leer_manifiesto(manifiesto)
	avisos = validar_manifiesto(campos)
	contenido["manifest.ini"] = manifiesto.encode("utf-8")

	for ruta in sorted(carpeta.rglob("*")):
		relativo = ruta.relative_to(carpeta)
		if not ruta.is_file() or _excluido(relativo):
			continue
		interno = relativo.as_posix()
		partes = relativo.parts
		if ruta.suffix == ".py":
			_compila(ruta)
		if interno == "manifest.ini":
			raise ErrorComplemento("El manifest.ini raíz va junto a construir.py, no dentro de addon/.")
		if interno.lower().endswith(".dll"):
			raise ErrorComplemento(f"{interno}: la DLL no se guarda en addon/; se copia de target/release al construir.")
		if len(partes) == 3 and partes[0] == "locale" and ruta.name == "manifest.ini":
			traducido = preparar_manifiesto(ruta.read_text(encoding="utf-8-sig"), url="")
			avisos += validar_manifiesto(leer_manifiesto(traducido), traducido=True)
			contenido[interno] = traducido.encode("utf-8")
		elif len(partes) == 3 and partes[0] == "doc" and ruta.suffix.lower() == ".md":
			html_doc = convertir_documentacion(ruta.read_text(encoding="utf-8-sig"), partes[1], campos["summary"])
			contenido[relativo.with_suffix(".html").as_posix()] = html_doc.encode("utf-8")
		else:
			contenido[interno] = ruta.read_bytes()

	contenido[DLL_EN_PAQUETE] = leer_dll(dll)
	for licencia in LICENCIAS:
		ruta = origen / licencia
		if not ruta.is_file():
			raise ErrorComplemento(f"Falta el fichero de licencia {ruta}.")
		contenido[licencia] = ruta.read_bytes()

	cadenas = extraer_cadenas(carpeta)
	escribir_pot(origen, cadenas, campos)
	problemas: list[str] = []
	for po in sorted(carpeta.glob("locale/*/LC_MESSAGES/*.po")):
		catalogo = leer_po(po)
		problemas += comprobar_traduccion(cadenas, catalogo, po.relative_to(carpeta).as_posix())
		contenido[po.relative_to(carpeta).with_suffix(".mo").as_posix()] = compilar_mo(catalogo)
	if problemas:
		raise ErrorComplemento("Traducciones incompletas:\n- " + "\n- ".join(problemas))

	documento = campos.get("docFileName", "")
	if documento and not any(re.fullmatch(rf"doc/[^/]+/{re.escape(documento)}", k) for k in contenido):
		raise ErrorComplemento(f"docFileName = {documento}, pero no hay doc/<idioma>/{documento} en el paquete.")
	if FICHERO_REVISION in contenido:
		revision_de_recursos(contenido)
	return contenido, avisos


def revision_de_recursos(contenido: dict[str, bytes]) -> int:
	"""Revisión de las traducciones y los manuales del paquete (``addon/recursos_info.json``)."""
	try:
		revision = json.loads(contenido[FICHERO_REVISION].decode("utf-8")).get("revision")
	except (KeyError, ValueError, AttributeError):
		revision = None
	if type(revision) is not int or revision <= 0:
		raise ErrorComplemento(f"addon/{FICHERO_REVISION} debe ser un JSON con «revision» (un entero mayor que cero).")
	return revision


def construir_recursos(revision: int, origen: Path = ORIGEN, destino: Path = DESTINO, dll: Path = DLL, cargo: Path = CARGO) -> Path:
	"""Genera ``<destino>/<nombre>_recursos.zip``: solo traducciones y manuales, con su revisión.

	Sirve para publicar traducciones o manuales nuevos sin sacar otra versión
	del complemento. La revisión debe ser mayor que la del paquete publicado
	(``addon/recursos_info.json``): si no, las instalaciones no la tomarían.
	"""
	contenido, _avisos = generar_contenido(Path(origen), Path(dll), Path(cargo))
	incluida = revision_de_recursos(contenido) if FICHERO_REVISION in contenido else 0
	if type(revision) is not int or revision <= incluida:
		raise ErrorComplemento(f"La revisión de los recursos debe ser mayor que {incluida}, la que lleva el complemento.")
	recursos = {interno: datos for interno, datos in contenido.items() if PATRON_RECURSO.fullmatch(interno)}
	if not recursos:
		raise ErrorComplemento("No hay traducciones ni manuales que empaquetar.")
	recursos[FICHERO_REVISION] = (json.dumps({"revision": revision}) + "\n").encode("utf-8")
	campos = leer_manifiesto(contenido["manifest.ini"].decode("utf-8"))
	destino = Path(destino)
	destino.mkdir(parents=True, exist_ok=True)
	ruta = destino / f"{campos['name']}_recursos.zip"
	descriptor, temporal = tempfile.mkstemp(prefix=f".{campos['name']}-", suffix=".tmp", dir=destino)
	os.close(descriptor)
	try:
		with zipfile.ZipFile(temporal, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as paquete:
			for interno in sorted(recursos):
				paquete.writestr(interno, recursos[interno])
		os.replace(temporal, ruta)
	finally:
		if os.path.exists(temporal):
			os.remove(temporal)
	return ruta


def escribir_pot(origen: Path, cadenas: dict[str, Cadena], campos: dict[str, str]) -> Path:
	"""Escribe addon/locale/nvda.pot (no viaja en el paquete)."""
	ruta = origen / "addon" / "locale" / "nvda.pot"
	ruta.parent.mkdir(parents=True, exist_ok=True)
	texto = generar_pot(cadenas, campos.get("name", ""), campos.get("version", ""))
	if not ruta.is_file() or ruta.read_text(encoding="utf-8") != texto:
		ruta.write_text(texto, encoding="utf-8", newline="\n")
	return ruta


def verificar_paquete(ruta: Path) -> list[str]:
	"""Abre el .nvda-addon generado y comprueba lo esencial. Devuelve los nombres."""
	with zipfile.ZipFile(ruta) as paquete:
		nombres = paquete.namelist()
		if "manifest.ini" not in nombres:
			raise ErrorComplemento("El paquete no tiene manifest.ini en la raíz.")
		validar_manifiesto(leer_manifiesto(paquete.read("manifest.ini").decode("utf-8")))
		if DLL_EN_PAQUETE not in nombres:
			raise ErrorComplemento(f"El paquete no contiene {DLL_EN_PAQUETE}.")
		prohibidos = [n for n in nombres if _excluido(Path(n))]
		if prohibidos:
			raise ErrorComplemento(f"El paquete contiene archivos excluidos: {', '.join(prohibidos)}")
		if paquete.testzip() is not None:
			raise ErrorComplemento("El ZIP generado está dañado.")
	return nombres


def construir(origen: Path = ORIGEN, destino: Path = DESTINO, dll: Path = DLL, cargo: Path = CARGO) -> Informe:
	"""Genera ``<destino>/<nombre>-<versión>.nvda-addon`` y devuelve el informe.

	Escribe primero un temporal en la misma carpeta y lo renombra al final:
	nunca queda un ZIP a medias con el nombre definitivo.
	"""
	contenido, avisos = generar_contenido(Path(origen), Path(dll), Path(cargo))
	destino = Path(destino)
	destino.mkdir(parents=True, exist_ok=True)
	campos = leer_manifiesto(contenido["manifest.ini"].decode("utf-8"))
	ruta = destino / f"{campos['name']}-{campos['version']}.nvda-addon"
	descriptor, temporal = tempfile.mkstemp(prefix=f".{campos['name']}-", suffix=".tmp", dir=destino)
	os.close(descriptor)
	try:
		with zipfile.ZipFile(temporal, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as paquete:
			for interno in sorted(contenido):
				paquete.writestr(interno, contenido[interno])
		verificar_paquete(Path(temporal))
		os.replace(temporal, ruta)
	finally:
		if os.path.exists(temporal):
			os.remove(temporal)
	return Informe(ruta=ruta, archivos=sorted(contenido), avisos=avisos)


def main(argv: list[str] | None = None) -> int:
	for flujo in (sys.stdout, sys.stderr):
		if hasattr(flujo, "reconfigure"):
			flujo.reconfigure(encoding="utf-8", errors="replace")
	analizador = argparse.ArgumentParser(description="Construye el complemento de NVDA de Tiresias TTS (.nvda-addon).")
	analizador.add_argument("--origen", type=Path, default=ORIGEN, help="Carpeta fuente (con manifest.ini y addon/).")
	analizador.add_argument("--destino", type=Path, default=DESTINO, help="Carpeta de salida (por defecto, dist).")
	analizador.add_argument("--dll", type=Path, default=DLL, help="Ruta de tiresias.dll (por defecto, target/release).")
	analizador.add_argument("--solo-pot", action="store_true", help="Solo regenera addon/locale/nvda.pot.")
	analizador.add_argument("--no-compilar", action="store_true", help="No compila el motor con cargo si falta la DLL.")
	analizador.add_argument(
		"--recursos",
		type=int,
		metavar="REVISION",
		help="En lugar del complemento, genera el paquete de traducciones y manuales con esa revisión.",
	)
	argumentos = analizador.parse_args(argv)
	try:
		if argumentos.solo_pot:
			campos = leer_manifiesto(
				preparar_manifiesto((argumentos.origen / "manifest.ini").read_text(encoding="utf-8-sig"), version=version_de_cargo()),
			)
			ruta = escribir_pot(argumentos.origen, extraer_cadenas(argumentos.origen / "addon"), campos)
			print(f"Plantilla de traducción generada: {ruta}")
			return 0
		if not argumentos.no_compilar:
			compilar_motor(argumentos.dll)
		if argumentos.recursos is not None:
			ruta = construir_recursos(argumentos.recursos, argumentos.origen, argumentos.destino, argumentos.dll)
			print(f"Paquete de traducciones y manuales generado: {ruta} (revisión {argumentos.recursos})")
			return 0
		informe = construir(argumentos.origen, argumentos.destino, argumentos.dll)
	except ErrorComplemento as error:
		print(f"ERROR: {error}", file=sys.stderr)
		return 1
	tamano = informe.ruta.stat().st_size
	print(f"Complemento generado: {informe.ruta} ({len(informe.archivos)} archivos, {tamano} bytes)")
	for aviso in informe.avisos:
		print(f"AVISO: {aviso}")
	return 0


if __name__ == "__main__":
	sys.exit(main())
