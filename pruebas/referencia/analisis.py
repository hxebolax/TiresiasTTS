"""Cómo analiza la voz de referencia cada frase: qué es cada palabra y qué acento lleva.

Uso: IDIOMA=0x30000,fr-FR python analisis.py "frase" ["otra frase" ...]

Escribe, por cada frase, sus grupos de entonación y sus palabras con la
categoría, el grado de acento y el tipo de tono que les da la referencia. Lo usan
`clases_palabras.py`, para agrupar las palabras que la referencia trata igual, y
quien quiera saber por qué una frase suena como suena. Hace falta
`palabras.exe` (`compilar_fonemas.sh`). Variables: PROCESOS.
"""
import os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
import comparar_fonemas as CF

MODULO = {"0x20000": "eses", "0x20001": "esus", "0x10000": "enus", "0x10001": "engb", "0x30000": "frfr", "0x40000": "dede",
          "0x50000": "itit", "0x70000": "ptbr", "0x30001": "frca", "0x90000": "fifi", "0x110000": "plpl"}


def campos(cod):
    """Nombres de los campos de `word` y de sus valores, como los declara el idioma."""
    f = os.path.join(CF.BASE, "openevv", "lang", MODULO[cod], MODULO[cod] + ".statements")
    out, dentro = [], False
    for l in open(f, encoding="latin-1"):
        c = l.split()
        if not c: continue
        if c[0] == "statement": dentro = c[1] == "word"
        elif dentro and c[0] == "field": out.append((c[1], []))
        elif dentro and c[0] == "value": out[-1][1].append(l.strip()[6:].strip())
    return out[1:]


def pedir(cod, frases, procesos=None, lote=20):
    """Por frase, una lista de grupos; cada grupo, su cabecera y sus palabras `(letras, [valores])`."""
    # Lotes pequeños: el programa tarda mucho más por frase cuanto más largo es el fichero.
    exe = os.path.join(CF.BASE, "bin_mas" if cod in CF.MAS else "bin", "palabras.exe")
    procesos = procesos or int(os.environ.get("PROCESOS", "18"))
    def uno(P):
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "p.txt")
            open(f, "wb").write(b"\n".join(p.encode("cp1252", "replace") for p in P) + b"\n")
            r = subprocess.run([exe, cod, f], capture_output=True)
        out = [[]]
        for l in r.stdout.decode("cp1252", "replace").replace("\r", "").split("\n"):
            if not l: out.append([]); continue
            c = l.split(" ")
            if c[0] == "F": out[-1].append(([int(x) for x in c[1:]], []))
            elif c[0] == "W" and out[-1]:
                n = next((i for i in range(2, len(c)) if all(re.fullmatch(r"-?\d+", x) for x in c[i:])), len(c))
                out[-1][-1][1].append((" ".join(c[1:n]), [int(x) for x in c[n:]]))
        if len(out) >= len(P): return out[:len(P)]
        # Una frase ha cerrado el programa: se parte el lote hasta dejarla sola.
        m = len(P) // 2
        return uno(P[:m]) + uno(P[m:]) if m else [[]]
    with ThreadPoolExecutor(procesos) as ex:
        return [x for r in ex.map(uno, [frases[k:k + lote] for k in range(0, len(frases), lote)]) for x in r]


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    cod = os.environ["IDIOMA"].split(",")[0]; K = campos(cod)
    for f, G in zip(sys.argv[1:], pedir(cod, sys.argv[1:], 1)):
        print(f)
        for cab, W in G:
            print("  grupo", *cab)
            for w, v in W: print(f"    {w}: " + ", ".join(n[x] if n and 0 <= x < len(n) else f"{k} {x}" for (k, n), x in zip(K, v) if x or k == "stress_level"))


if __name__ == "__main__":
    main()
