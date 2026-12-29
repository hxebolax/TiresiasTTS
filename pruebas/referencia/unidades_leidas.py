"""Qué abreviaturas de unidades, monedas y teclas dice por su nombre Reloq-C, y cuáles deletrea.

Uso: python unidades_leidas.py salida.txt

Para cada fila de `nucleo/src/unidades.rs` pide a la referencia «5 km» y «5 kilómetros»: si suenan igual, la
expande. Escribe una línea por idioma con las que expande. De aquí salen `CORRIENTES` y `CORRIENTES_EN`, en ese mismo fichero,
que usa el modo de lectura inicial (`abreviaturas = 1`): «5 km» son cinco kilómetros, pero «1 GB» es «uno ge be».
"""
import os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
AQUI = os.path.dirname(os.path.abspath(__file__)); RAIZ = os.path.join(AQUI, "..", "..")
EXE = os.path.join(RAIZ, "entorno", "referencia", "bin61", "fonemas61.exe")
IDIOMAS = ["es", "gl", "ca", "pt", "it", "fr", "de", "en", "eu", "fi"]
CODIGOS = {"es": 0x20000, "ca": 0x140000, "pt": 0x70000, "it": 0x50000, "fr": 0x30000, "de": 0x40000, "en": 0x10000, "fi": 0x90000}


def filas():
    t = open(os.path.join(RAIZ, "nucleo", "src", "unidades.rs"), encoding="utf-8").read()
    t = t[t.index("const FILAS"):]; t = t[:t.index("\n];")]
    return re.findall(r'\("((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)"\)', t)


def fonemas(codigo, lineas):
    """Los fonemas de cada línea. De veinte en veinte: el programa se frena con ficheros largos."""
    def lote(k):
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "t.txt"); open(f, "w", encoding="cp1252", errors="replace", newline="\n").write("\n".join(lineas[k:k + 20]) + "\n")
            r = subprocess.run([EXE, hex(codigo), f], capture_output=True, timeout=300).stdout.decode("cp1252", "replace").split("\n")
        return (r + [""] * 20)[:len(lineas[k:k + 20])]
    with ThreadPoolExecutor(12) as p: return [x.strip() for l in p.map(lote, range(0, len(lineas), 20)) for x in l]


def limpio(s): return re.sub(r"`\d+|[\[\]`.\s\d]", "", s)


if __name__ == "__main__":
    F = filas(); fuera = []
    for l, cod in CODIGOS.items():
        casos = []
        for escritas, nombres in F:
            n = nombres.split("|")[IDIOMAS.index(l)] if nombres.count("|") else ""
            n = n.split("~")[0]
            if not n: continue
            plural = n.replace("/f", "").split("/")[-1].replace("mil l", "mill")
            for a in escritas.split(): casos.append((a.lstrip("=!"), plural))
        r = fonemas(cod, [x for a, p in casos for x in (f"5 {a}", f"5 {p}")])
        si = [a for k, (a, p) in enumerate(casos) if limpio(r[2 * k]) == limpio(r[2 * k + 1])]
        no = [a for a, _ in casos if a not in si]
        print(l, len(si), "sí:", " ".join(si)); print("   no:", " ".join(no)); fuera.append(f"{l}: {' '.join(dict.fromkeys(si))}")
    open(sys.argv[1], "w", encoding="utf-8", newline="\n").write("\n".join(fuera) + "\n")
