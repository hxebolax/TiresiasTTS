# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright (C) 2026 Héctor J. Benítez Corredera
"""Genera ``nucleo/src/letras.rs``: cada letra con marcas, su letra base y su marca.

Los datos salen de Unicode (módulo ``unicodedata`` de Python). Sirven para
juntar «e» y «´» en «é» cuando un texto las trae separadas, y para saber que
«č» es una «c».

Uso: python herramientas/generar_letras.py
"""

import pathlib
import unicodedata

RAIZ = pathlib.Path(__file__).resolve().parent.parent
BLOQUES = [(0xC0, 0x250), (0x386, 0x3CF), (0x400, 0x460), (0x1E00, 0x1F00)]


def main() -> None:
	filas = []
	for desde, hasta in BLOQUES:
		for u in range(desde, hasta):
			partes = unicodedata.decomposition(chr(u)).split()
			if len(partes) == 2 and not partes[0].startswith("<"):
				base, marca = (int(p, 16) for p in partes)
				filas.append(f"    ('{chr(u)}', '{chr(base)}', '\\u{{{marca:x}}}'),")
	texto = [
		"//! Letras con marcas: la letra, la letra sin la marca y la marca.",
		"//! Fichero generado por `herramientas/generar_letras.py`; no se edita a mano.",
		"",
		"/// Ordenada por la primera columna.",
		"#[rustfmt::skip]",
		"pub static CON_MARCA: &[(char, char, char)] = &[",
		*filas,
		"];",
		"",
	]
	destino = RAIZ / "nucleo" / "src" / "letras.rs"
	destino.write_text("\n".join(texto), encoding="utf-8", newline="\n")
	print(f"{destino}: {len(filas)} letras")


if __name__ == "__main__":
	main()
