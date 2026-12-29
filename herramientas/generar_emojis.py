"""Genera las tablas de emojis y símbolos del motor a partir de Unicode CLDR.

Lee los ficheros «annotations» y «annotationsDerived» de CLDR (nombres para
síntesis de voz, atributo type="tts") y escribe un fichero de texto por idioma
en nucleo/datos/emojis_<idioma>.tsv con el formato:

    secuencia<TAB>nombre

Las variantes regionales (es_419, es_MX, pt_PT) solo guardan las diferencias
con su idioma base, que puede ser a su vez otra variante (es_MX se apoya en
es_419, y este en es). Uso:

    python herramientas/generar_emojis.py [carpeta_cldr]

No necesita nada fuera de la biblioteca estándar.
"""

from __future__ import annotations

import html
import re
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
CLDR_DEFECTO = RAIZ / "adjuntos" / "Documentacion" / "cldr"
SALIDA = RAIZ / "nucleo" / "datos"

# idioma de salida -> (base o None, [ficheros CLDR que se superponen en orden])
IDIOMAS: dict[str, tuple[str | None, list[str]]] = {
	"es": (None, ["es"]),
	"es_419": ("es", ["es_419"]),
	"es_MX": ("es_419", ["es_MX"]),
	"en": (None, ["en"]),
	"pt": (None, ["pt"]),
	"pt_PT": ("pt", ["pt_PT"]),
	"it": (None, ["it"]),
	"fr": (None, ["fr"]),
	"de": (None, ["de"]),
	"ca": (None, ["ca"]),
	"gl": (None, ["gl"]),
	"eu": (None, ["eu"]),
	"fi": (None, ["fi"]),
}

PATRON = re.compile(r'<annotation cp="([^"]+)" type="tts">([^<]*)</annotation>')
SELECTOR = "️"


def leer(carpeta: Path, nombre: str) -> dict[str, str]:
	"""Devuelve {secuencia: nombre} de un idioma CLDR (anotaciones y derivadas)."""
	datos: dict[str, str] = {}
	for sub in ("annotations", "annotationsDerived"):
		fichero = carpeta / sub / f"{nombre}.xml"
		if not fichero.is_file():
			continue
		texto = fichero.read_text(encoding="utf-8")
		for cp, tts in PATRON.findall(texto):
			clave = html.unescape(cp).replace(SELECTOR, "")
			valor = " ".join(html.unescape(tts).split())
			if not clave or not valor or "\t" in clave:
				continue
			# Las letras y cifras sueltas las nombra el propio idioma.
			if len(clave) == 1 and (clave.isalnum() or clave.isspace()):
				continue
			datos[clave] = valor
	return datos


def principal() -> int:
	carpeta = Path(sys.argv[1]) if len(sys.argv) > 1 else CLDR_DEFECTO
	if not (carpeta / "annotations").is_dir():
		print(f"No encuentro los datos de CLDR en {carpeta}", file=sys.stderr)
		return 1
	SALIDA.mkdir(parents=True, exist_ok=True)
	completos: dict[str, dict[str, str]] = {}
	for idioma, (base, ficheros) in IDIOMAS.items():
		propio: dict[str, str] = {}
		for f in ficheros:
			propio.update(leer(carpeta, f))
		if base is not None:
			padre = completos[base]
			propio = {k: v for k, v in propio.items() if padre.get(k) != v}
			# Tabla completa de la variante, por si otra se apoya en ella.
			completos[idioma] = {**padre, **propio}
		else:
			completos[idioma] = propio
		if not propio:
			print(f"{idioma}: sin datos", file=sys.stderr)
			return 1
		lineas = [f"{k}\t{v}" for k, v in sorted(propio.items())]
		destino = SALIDA / f"emojis_{idioma}.tsv"
		destino.write_text("\n".join(lineas) + "\n", encoding="utf-8", newline="\n")
		print(f"{idioma}: {len(lineas)} entradas -> {destino.relative_to(RAIZ)}")
	return 0


if __name__ == "__main__":
	sys.exit(principal())
