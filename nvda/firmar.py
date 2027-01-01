# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Firma las actualizaciones de Tiresias TTS (solo biblioteca estándar).

El complemento solo instala lo que lleve la firma del autor. Lo que se firma no
es el paquete, sino un manifiesto pequeño (JSON) con su dirección exacta, su
tamaño y su SHA-256; el complemento comprueba la firma del manifiesto y después
que lo descargado coincide con él.

Qué se sube a GitHub en cada caso:

- Versión nueva del complemento (etiqueta ``vX.Y.Z``): el paquete
  ``tiresiasTTS-X.Y.Z.nvda-addon`` y su manifiesto
  ``tiresiasTTS-actualizacion.json``::

      python firmar.py manifiesto dist/tiresiasTTS-1.3.7.nvda-addon \
          --novedades-es "Qué cambia." --novedades-en "What changes."

- Traducciones o manuales nuevos sin publicar otra versión (etiqueta
  ``recursos_X.Y``, la misma para todas las revisiones de la serie X.Y): el
  paquete ``tiresiasTTS_recursos.zip`` (lo genera ``construir.py --recursos N``)
  y su manifiesto ``tiresiasTTS-recursos.json``::

      python firmar.py recursos dist/tiresiasTTS_recursos.zip --version 1.3.7

- Voces de SAPI 5 (la misma etiqueta ``vX.Y.Z``): el instalador y su manifiesto
  ``TiresiasTTS-SAPI5-actualizacion.txt``::

      python firmar.py sapi dist/TiresiasTTS-1.3.7-SAPI5.exe \
          --novedades-es "Qué cambia." --novedades-en "What changes."

La clave privada NO está en el repositorio ni debe estarlo. Por defecto se lee
de ``firma/clave_firma.json``, en la raíz del proyecto, una carpeta que Git no
sube nunca (su parte pública es la que llevan ``addon/globalPlugins/tiresias/
firma.py`` y ``sapi/src/actualizador.rs``). Para usar otra clave: ``python firmar.py generar --clave RUTA``,
copiar la clave pública que imprime en ``CLAVE_PUBLICA`` de ``firma.py`` y
firmar con ``--clave RUTA``. Quien pierda la clave privada no podrá publicar
actualizaciones que las instalaciones existentes acepten.
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import importlib.util
import json
import re
import secrets
import sys
import zipfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
#: La comprobación de la firma es la del propio complemento: así nunca difieren.
MODULO_FIRMA = AQUI / "addon" / "globalPlugins" / "tiresias" / "firma.py"
#: Donde está escrita, una sola vez, la dirección del proyecto en GitHub.
FUENTE_DEL_REPOSITORIO = AQUI / "addon" / "globalPlugins" / "tiresias" / "actualizador.py"
CLAVE_POR_DEFECTO = AQUI.parent / "firma" / "clave_firma.json"
NOMBRE_COMPLEMENTO = "tiresiasTTS"
MANIFIESTO_VERSION = f"{NOMBRE_COMPLEMENTO}-actualizacion.json"
MANIFIESTO_RECURSOS = f"{NOMBRE_COMPLEMENTO}-recursos.json"
MANIFIESTO_SAPI = "TiresiasTTS-SAPI5-actualizacion.txt"
PAQUETE_RECURSOS = f"{NOMBRE_COMPLEMENTO}_recursos.zip"
BITS = 3072
EXPONENTE = 65537


class ErrorFirma(Exception):
	"""Fallo que se explica tal cual a quien ejecuta el script."""


def _modulo_del_complemento():
	especificacion = importlib.util.spec_from_file_location("_tiresias_firma", MODULO_FIRMA)
	modulo = importlib.util.module_from_spec(especificacion)
	especificacion.loader.exec_module(modulo)
	return modulo


def repositorio() -> str:
	"""«usuario/proyecto» de GitHub, leído de la constante REPOSITORIO del complemento."""
	encontrado = re.search(r'^REPOSITORIO\s*=\s*"([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)"', FUENTE_DEL_REPOSITORIO.read_text(encoding="utf-8"), re.M)
	if not encontrado:
		raise ErrorFirma(f"No se encuentra la constante REPOSITORIO en {FUENTE_DEL_REPOSITORIO}.")
	return encontrado.group(1)


def url_del_proyecto() -> str:
	return f"https://github.com/{repositorio()}"


# ── Claves ─────────────────────────────────────────────────────────────────

_PRIMOS_PEQUENOS = [p for p in range(3, 2000, 2) if all(p % d for d in range(3, int(p**0.5) + 1, 2))]


def _es_primo(numero: int, rondas: int = 40) -> bool:
	"""Miller-Rabin con testigos aleatorios."""
	if numero < 2 or numero % 2 == 0:
		return numero == 2
	for primo in _PRIMOS_PEQUENOS:
		if numero % primo == 0:
			return numero == primo
	exponente, potencia = numero - 1, 0
	while exponente % 2 == 0:
		exponente //= 2
		potencia += 1
	for _ in range(rondas):
		testigo = secrets.randbelow(numero - 3) + 2
		valor = pow(testigo, exponente, numero)
		if valor in (1, numero - 1):
			continue
		for _ in range(potencia - 1):
			valor = pow(valor, 2, numero)
			if valor == numero - 1:
				break
		else:
			return False
	return True


def _primo(bits: int) -> int:
	while True:
		# Los dos bits altos a 1: el producto de dos primos así tiene el doble de bits justo.
		candidato = secrets.randbits(bits) | (3 << (bits - 2)) | 1
		if candidato % EXPONENTE != 1 and _es_primo(candidato):
			return candidato


def generar_clave(bits: int = BITS) -> dict:
	"""Par de claves RSA nuevo: {"n", "e", "d"} con los números en decimal."""
	while True:
		p, q = _primo(bits // 2), _primo(bits - bits // 2)
		if p == q:
			continue
		modulo = p * q
		if modulo.bit_length() != bits:
			continue
		privado = pow(EXPONENTE, -1, (p - 1) * (q - 1))
		return {"n": str(modulo), "e": str(EXPONENTE), "d": str(privado)}


def leer_clave(ruta: Path) -> tuple[int, int, int]:
	"""(módulo, exponente público, exponente privado) del fichero de clave."""
	try:
		datos = json.loads(Path(ruta).read_text(encoding="utf-8"))
		modulo, publico, privado = int(str(datos["n"]), 0), int(str(datos["e"]), 0), int(str(datos["d"]), 0)
	except OSError as error:
		raise ErrorFirma(f"No se puede leer la clave privada {ruta}: {error}") from None
	except (KeyError, ValueError, TypeError):
		raise ErrorFirma(f"{ruta} no es un fichero de clave válido (JSON con «n», «e» y «d»).") from None
	if publico != EXPONENTE or modulo.bit_length() < 2048:
		raise ErrorFirma("La clave debe ser RSA de 2048 bits o más con exponente público 65537.")
	return modulo, publico, privado


def clave_publica_en_base64(modulo: int) -> str:
	"""El módulo como lo guarda ``firma.py`` del complemento en ``CLAVE_PUBLICA``."""
	return base64.b64encode(modulo.to_bytes((modulo.bit_length() + 7) // 8, "big")).decode("ascii")


# ── Firma ──────────────────────────────────────────────────────────────────

def _firma(mensaje: bytes, clave: tuple[int, int, int]) -> str:
	"""La firma de ``mensaje`` en base64: RSA PKCS#1 v1.5 con SHA-256."""
	modulo, _publico, privado = clave
	longitud = (modulo.bit_length() + 7) // 8
	resumen = _modulo_del_complemento()._INFO_DIGEST_SHA256 + hashlib.sha256(mensaje).digest()
	bloque = b"\x00\x01" + b"\xff" * (longitud - len(resumen) - 3) + b"\x00" + resumen
	return base64.b64encode(pow(int.from_bytes(bloque, "big"), privado, modulo).to_bytes(longitud, "big")).decode("ascii")


def firmar(info: dict, clave: tuple[int, int, int]) -> dict:
	"""Devuelve una copia del manifiesto con su campo «firma»."""
	complemento = _modulo_del_complemento()
	modulo = clave[0]
	sin_firma = {campo: valor for campo, valor in info.items() if campo != "firma"}
	firmado = dict(sin_firma, firma=_firma(complemento.carga(sin_firma), clave))
	if not complemento.firma_valida(firmado, clave_publica_en_base64(modulo)):
		raise ErrorFirma("La firma recién hecha no se verifica: la clave privada está dañada.")
	return firmado


def la_acepta_el_complemento(info: dict) -> bool:
	"""Indica si el complemento, con la clave pública que lleva dentro, daría por buena esta firma."""
	return _modulo_del_complemento().firma_valida(info)


def _sha256(ruta: Path) -> str:
	resumen = hashlib.sha256()
	with open(ruta, "rb") as fichero:
		for bloque in iter(lambda: fichero.read(1 << 20), b""):
			resumen.update(bloque)
	return resumen.hexdigest()


def _campos_del_manifiesto(paquete: Path) -> dict[str, str]:
	try:
		with zipfile.ZipFile(paquete) as comprimido:
			texto = comprimido.read("manifest.ini").decode("utf-8")
	except (OSError, KeyError, zipfile.BadZipFile) as error:
		raise ErrorFirma(f"{paquete} no es un paquete de complemento válido: {error}") from None
	campos = {}
	for linea in texto.splitlines():
		if "=" in linea and not linea.lstrip().startswith("#"):
			campo, valor = linea.split("=", 1)
			campos[campo.strip()] = valor.strip().strip('"')
	return campos


def manifiesto_de_version(paquete: Path, novedades: dict[str, str] | None = None) -> dict:
	"""Manifiesto (sin firmar) de una versión del complemento a partir de su ``.nvda-addon``."""
	paquete = Path(paquete)
	campos = _campos_del_manifiesto(paquete)
	version = campos.get("version", "")
	if campos.get("name") != NOMBRE_COMPLEMENTO or not re.fullmatch(r"\d+(\.\d+){1,3}", version):
		raise ErrorFirma(f"{paquete.name} no es un paquete de {NOMBRE_COMPLEMENTO} con una versión válida.")
	esperado = f"{NOMBRE_COMPLEMENTO}-{version}.nvda-addon"
	if paquete.name != esperado:
		raise ErrorFirma(f"El paquete debe llamarse {esperado}: es el nombre con el que se descarga.")
	info = {
		"addon": NOMBRE_COMPLEMENTO,
		"version": version,
		"url": f"{url_del_proyecto()}/releases/download/v{version}/{esperado}",
		"tamano": paquete.stat().st_size,
		"sha256": _sha256(paquete),
		"nvdaMinimo": campos.get("minimumNVDAVersion", "0"),
	}
	limpias = {idioma: texto.strip() for idioma, texto in (novedades or {}).items() if texto and texto.strip()}
	if limpias:
		info["novedades"] = limpias
	return info


def manifiesto_de_sapi(instalador: Path, novedades: dict[str, str], clave: tuple[int, int, int]) -> str:
	"""Manifiesto firmado del instalador de SAPI 5: una línea «firma=» y, debajo, lo que firma.

	Lo lee ``sapi/src/actualizador.rs``.
	"""
	instalador = Path(instalador)
	encontrado = re.fullmatch(r"TiresiasTTS-(\d+(?:\.\d+){1,3})-SAPI5\.exe", instalador.name)
	if not encontrado or not instalador.is_file():
		raise ErrorFirma("El instalador debe existir y llamarse TiresiasTTS-X.Y.Z-SAPI5.exe.")
	campos = {
		"programa": "TiresiasTTS-SAPI5",
		"version": encontrado.group(1),
		"tamano": instalador.stat().st_size,
		"sha256": _sha256(instalador),
		**{idioma: " ".join(texto.split()) for idioma, texto in novedades.items()},
	}
	carga = "".join(f"{campo}={valor}\n" for campo, valor in campos.items())
	return f"firma={_firma(carga.encode('utf-8'), clave)}\n{carga}"


def serie(version: str) -> str:
	"""«1.2.3» → «1.2»: los recursos valen para todas las revisiones de una serie."""
	numeros = re.findall(r"\d+", version)
	if len(numeros) < 2:
		raise ErrorFirma(f"Versión no válida: {version!r}.")
	return f"{int(numeros[0])}.{int(numeros[1])}"


def manifiesto_de_recursos(paquete: Path, version: str) -> dict:
	"""Manifiesto (sin firmar) de un paquete de traducciones y manuales para la serie de ``version``."""
	paquete = Path(paquete)
	try:
		with zipfile.ZipFile(paquete) as comprimido:
			revision = json.loads(comprimido.read("recursos_info.json").decode("utf-8")).get("revision")
	except (OSError, KeyError, ValueError, AttributeError, zipfile.BadZipFile) as error:
		raise ErrorFirma(f"{paquete} no es un paquete de recursos válido: {error}") from None
	if type(revision) is not int or revision <= 0:
		raise ErrorFirma("recursos_info.json no tiene una revisión válida.")
	if paquete.name != PAQUETE_RECURSOS:
		raise ErrorFirma(f"El paquete debe llamarse {PAQUETE_RECURSOS}: es el nombre con el que se descarga.")
	return {
		"addon": NOMBRE_COMPLEMENTO,
		"tipo": "recursos",
		"serie": serie(version),
		"url": f"{url_del_proyecto()}/releases/download/recursos_{serie(version)}/{PAQUETE_RECURSOS}",
		"revision": revision,
		"tamano": paquete.stat().st_size,
		"sha256": _sha256(paquete),
	}


def _guardar(info: dict, salida: Path) -> None:
	salida.write_text(json.dumps(info, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8", newline="\n")


# ── Línea de órdenes ───────────────────────────────────────────────────────

def main(argv: list[str] | None = None) -> int:
	for flujo in (sys.stdout, sys.stderr):
		if hasattr(flujo, "reconfigure"):
			flujo.reconfigure(encoding="utf-8", errors="replace")
	analizador = argparse.ArgumentParser(description="Firma las actualizaciones del complemento Tiresias TTS.")
	ordenes = analizador.add_subparsers(dest="orden", required=True)

	generar = ordenes.add_parser("generar", help="Crea un par de claves nuevo (solo para cambiar de clave).")
	generar.add_argument("--clave", type=Path, default=CLAVE_POR_DEFECTO, help="Dónde guardar la clave privada.")
	generar.add_argument("--forzar", action="store_true", help="Sobrescribe una clave que ya exista.")
	generar.add_argument("--bits", type=int, default=BITS, help=argparse.SUPPRESS)

	version = ordenes.add_parser("manifiesto", help="Firma una versión del complemento (.nvda-addon).")
	version.add_argument("paquete", type=Path)
	version.add_argument("salida", type=Path, nargs="?", help=f"Por defecto, {MANIFIESTO_VERSION} junto al paquete.")
	version.add_argument("--novedades-es", default="", help="Qué cambia en la versión, en español.")
	version.add_argument("--novedades-en", default="", help="Qué cambia en la versión, en inglés.")
	version.add_argument("--clave", type=Path, default=CLAVE_POR_DEFECTO)

	recursos = ordenes.add_parser("recursos", help="Firma un paquete de traducciones y manuales.")
	recursos.add_argument("paquete", type=Path)
	recursos.add_argument("salida", type=Path, nargs="?", help=f"Por defecto, {MANIFIESTO_RECURSOS} junto al paquete.")
	recursos.add_argument("--version", required=True, help="Versión del complemento a cuya serie pertenecen (1.3.7 → serie 1.3).")
	recursos.add_argument("--clave", type=Path, default=CLAVE_POR_DEFECTO)

	sapi = ordenes.add_parser("sapi", help="Firma el instalador de las voces de SAPI 5.")
	sapi.add_argument("paquete", type=Path)
	sapi.add_argument("--novedades-es", default="", help="Qué cambia en la versión, en español.")
	sapi.add_argument("--novedades-en", default="", help="Qué cambia en la versión, en inglés.")
	sapi.add_argument("--clave", type=Path, default=CLAVE_POR_DEFECTO)

	verificar = ordenes.add_parser("verificar", help="Comprueba que el complemento aceptaría un manifiesto firmado.")
	verificar.add_argument("manifiesto", type=Path)

	argumentos = analizador.parse_args(argv)
	try:
		if argumentos.orden == "generar":
			if argumentos.clave.exists() and not argumentos.forzar:
				raise ErrorFirma(f"Ya existe {argumentos.clave}. Use --forzar para sustituirla (las instalaciones existentes dejarán de aceptar actualizaciones).")
			if argumentos.bits < 2048:
				raise ErrorFirma("La clave debe tener 2048 bits o más.")
			clave = generar_clave(argumentos.bits)
			argumentos.clave.parent.mkdir(parents=True, exist_ok=True)
			argumentos.clave.write_text(json.dumps(clave, indent=1) + "\n", encoding="utf-8")
			print(f"Clave privada guardada en {argumentos.clave}. No la suba a ningún repositorio.")
			print("Clave pública para CLAVE_PUBLICA de addon/globalPlugins/tiresias/firma.py:")
			print(clave_publica_en_base64(int(clave["n"])))
			return 0
		if argumentos.orden == "verificar":
			try:
				info = json.loads(argumentos.manifiesto.read_text(encoding="utf-8"))
			except (OSError, ValueError) as error:
				raise ErrorFirma(f"No se puede leer {argumentos.manifiesto}: {error}") from None
			if not isinstance(info, dict) or not la_acepta_el_complemento(info):
				raise ErrorFirma("La firma NO es válida para la clave pública del complemento.")
			print("Firma válida: el complemento aceptará este manifiesto.")
			return 0
		clave = leer_clave(argumentos.clave)
		if argumentos.orden == "sapi":
			novedades = {"es": argumentos.novedades_es, "en": argumentos.novedades_en}
			salida = argumentos.paquete.with_name(MANIFIESTO_SAPI)
			salida.write_text(manifiesto_de_sapi(argumentos.paquete, novedades, clave), encoding="utf-8", newline="\n")
			print(f"Manifiesto firmado: {salida}")
			return 0
		if argumentos.orden == "manifiesto":
			info = manifiesto_de_version(argumentos.paquete, {"es": argumentos.novedades_es, "en": argumentos.novedades_en})
			salida = argumentos.salida or argumentos.paquete.with_name(MANIFIESTO_VERSION)
		else:
			info = manifiesto_de_recursos(argumentos.paquete, argumentos.version)
			salida = argumentos.salida or argumentos.paquete.with_name(MANIFIESTO_RECURSOS)
		firmado = firmar(info, clave)
		_guardar(firmado, salida)
		print(f"Manifiesto firmado: {salida}")
		print(f"Súbalo junto a {argumentos.paquete.name} a la versión de GitHub que corresponde a {firmado['url']}")
		if not la_acepta_el_complemento(firmado):
			print("AVISO: esta clave no es la que lleva el complemento en firma.py; las instalaciones no aceptarán la firma.")
		return 0
	except ErrorFirma as error:
		print(f"ERROR: {error}", file=sys.stderr)
		return 1


if __name__ == "__main__":
	sys.exit(main())
