# Tiresias TTS: complemento para NVDA.
# Copyright (C) 2026 Héctor J. Benítez Corredera.
# Este fichero es software libre: se distribuye bajo la Licencia Pública General
# de GNU, versión 2 o (a su elección) cualquier versión posterior.
# Véase el fichero COPYING.txt del complemento. SPDX-License-Identifier: GPL-2.0-or-later

"""Comprobación de la firma de las actualizaciones (RSA con PKCS#1 v1.5 y SHA-256).

Usa solo la biblioteca estándar, porque dentro de NVDA no hay paquetes de pip.
Es el mismo esquema que usa el complemento Limpia NVDA del mismo autor, y la
misma clave: la parte pública está aquí y la privada la guarda el autor fuera
del repositorio (``nvda/firmar.py`` explica cómo firmar y cómo cambiar de clave).

Lo que se firma es el manifiesto de la actualización: un JSON pequeño con el
nombre del complemento, la versión, la dirección exacta del paquete, su tamaño y
su SHA-256. Así, aunque alguien consiguiera publicar un fichero en GitHub, NVDA
no lo instalaría sin la firma del autor.
"""

from __future__ import annotations

import base64
import hashlib
import hmac
import json

#: Módulo de la clave pública del autor (RSA de 3072 bits), en base64.
CLAVE_PUBLICA = (
	"lqEdMeiuiEvQCpsF+SQWt+ms2OxPWacJx8zWGdlg1xyvpOaQNhCHjDv3XdCc3QBqWLk5SQutSHbDj1MItRMwIDI6Hwmo5AzA"
	"N91biEJKdA3jBDyqCJTo2BZHRDmC3v/nlsDjAiUfyrflhIhysTCOJEauH4kBsg/Ess6uuRg5DKv0WB5yykD8dvbFOm+usLPa"
	"XqrqCtknXk5pizITm1SK9Ipf4FJd9lvu7hAqAJzk/rT8JX7jEtlnjDfNbghKjaONpu2oVFei9EbfNWlG5qBThNQAAXIoJQNp"
	"m2AneS0lMTGOywDbCMpOcYiBAoADTm+AHT3FtSbkm9tLK+J/j3qXBk+5B/pnr5emZBH+JB6BEORbbMMTHEbxM/y07a5sj5os"
	"UwwzS8zjZZDoLRaC/ccEZ3+/2iW6YPEul2WLnArdXj+SIoV6zBEUIXKzKQwWpfKk4h3mB6k9jmHXJVgMyV/EwAUuWmsiwp7F"
	"4cpGPP7GQtayj5ppLJqJqW2FLL6MGs5r"
)
EXPONENTE = 65537
#: Prefijo DigestInfo de SHA-256 que manda PKCS#1 v1.5.
_INFO_DIGEST_SHA256 = bytes.fromhex("3031300d060960864801650304020105000420")


def carga(info: dict) -> bytes:
	"""Bytes que se firman: el JSON sin «firma», con las claves ordenadas y sin espacios."""
	sin_firma = {clave: valor for clave, valor in info.items() if clave != "firma"}
	return json.dumps(sin_firma, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode("utf-8")


def firma_valida(info: dict, clave_publica: str = CLAVE_PUBLICA) -> bool:
	"""Indica si ``info["firma"]`` es la firma del resto del manifiesto con la clave del autor."""
	try:
		firma = base64.b64decode(info["firma"], validate=True)
		modulo = int.from_bytes(base64.b64decode(clave_publica, validate=True), "big")
		mensaje = carga(info)
	except (KeyError, ValueError, TypeError):
		return False
	longitud = (modulo.bit_length() + 7) // 8
	valor = int.from_bytes(firma, "big")
	if modulo.bit_length() < 2048 or len(firma) != longitud or valor >= modulo:
		return False
	resumen = _INFO_DIGEST_SHA256 + hashlib.sha256(mensaje).digest()
	esperado = b"\x00\x01" + b"\xff" * (longitud - len(resumen) - 3) + b"\x00" + resumen
	return hmac.compare_digest(pow(valor, EXPONENTE, modulo).to_bytes(longitud, "big"), esperado)
