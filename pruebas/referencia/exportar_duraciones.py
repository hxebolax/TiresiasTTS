"""Escribe las duraciones de referencia que comprueba `nucleo/tests/duraciones.rs`.

Uso: IDIOMA=0x20000,es-ES python exportar_duraciones.py salida.txt medidas.json...

De cada frase de las medidas (las que guarda `medir_plantillas.py`) apunta lo
que dura cada sonido en la voz de referencia y qué puesto ocupa entre los
sonidos de la frase. La salida es un fichero de texto con una frase por línea:

    frase<tabulador>puesto:fonema:ms puesto:fonema:ms ...

y una cabecera con el idioma y con el error del motor de hoy frente a esas
medidas: la media en milisegundos por sonido y el tanto por ciento de sonidos
que se apartan 15 ms o más. La prueba `duraciones.rs` vuelve a calcular las
dos cifras cada vez que se pasan las pruebas y falla si alguna sube. Así, un
cambio en las reglas o un aprendizaje nuevo no puede estropear sin aviso una
frase que ya coincidía.

Hay que volver a escribir estos ficheros, a propósito y mirando las cifras,
cuando se cambian las tablas de duración o la lectura de alguna palabra.
Las frases que ya no se leen igual que cuando se midieron se dejan fuera.
Variables: TIRESIAS_CLI, PROCESOS.
"""
import json, os, sys
from concurrent.futures import ThreadPoolExecutor
import medir_corpus as C
import medir_plantillas as P
import melodia as M
from recontexto import CAMBIAN


def casar(d):
    """Por cada sonido medido: (puesto en la frase, fonema, ms en la referencia, ms en el motor)."""
    frase, L = d
    try:
        segs = [s for s in C.cli("--segmentos", frase) if len(s) > 8]
    except Exception:
        return frase, None
    ctx = [[int(x) for x in s[8].split(",")] for s in segs]
    fijo = lambda c: [x for i, x in enumerate(c[:48]) if i not in CAMBIAN]
    out, k = [], 0
    for x in L:
        while k < len(segs) and (P.mudo(segs[k]) or not (int(segs[k][7]) == x[0] and fijo(ctx[k]) == fijo(x[2]))): k += 1
        if k == len(segs): return frase, None
        out.append((k, x[0], float(x[4]), float(segs[k][4]))); k += 1
    return frase, out


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    salida, rutas = sys.argv[1], sys.argv[2:]
    D, vistas = [], set()
    for r in rutas:
        for d in json.load(open(r, encoding="utf-8")):
            if d[0] not in vistas and "\t" not in d[0] and d[1]:
                vistas.add(d[0]); D.append(d)
    with ThreadPoolExecutor(int(os.environ.get("PROCESOS", "12"))) as ex: R = list(ex.map(casar, D))
    bien = [(f, r) for f, r in R if r]
    err = [abs(m - q) for _, r in bien for _, _, q, m in r]
    media = sum(err) / len(err)
    lejos = 100 * sum(e >= 15 for e in err) / len(err)
    with open(salida, "w", encoding="utf-8", newline="\n") as f:
        f.write("# Duraciones medidas en la voz de referencia. Lo escribe pruebas/referencia/exportar_duraciones.py.\n")
        f.write(f"# idioma={M.IDI}\n# error_ms={media:.3f}\n# lejos_pct={lejos:.3f}\n")
        for frase, r in bien:
            f.write(frase + "\t" + " ".join(f"{k}:{fon}:{q:g}" for k, fon, q, _ in r) + "\n")
    print(f"{M.IDI}: {len(bien)} frases ({len(R) - len(bien)} que ya no casan), {len(err)} sonidos; error medio {media:.3f} ms; a 15 ms o más {lejos:.3f} %")


if __name__ == "__main__":
    main()
