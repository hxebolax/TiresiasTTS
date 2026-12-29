"""Frases muy cortas, como las que más dice un lector de pantalla.

Uso: python corpus_lector.py es-ES salida.txt [cuántas]

Palabras sueltas («Aceptar», «no», «dos»), letras y parejas («Sí, gracias»)
que en los textos corrientes casi no salen y en un lector de pantalla son lo
más frecuente. Las palabras son las más usadas del idioma.
"""
import random, string, sys


def frases(idioma, n=1800):
    r = random.Random(5)
    argumentos, sys.argv = sys.argv, sys.argv[:1]
    import leer_referencia as L
    W = [w for _, w in sorted(((f, w) for w, f in L.vocabulario(idioma).items() if f > 0), reverse=True)]
    sys.argv = argumentos
    cortas = [w for w in W[:6000] if len(w) <= 4][:n // 4]
    base = list(dict.fromkeys(W[:n // 4] + cortas + r.sample(W[:12000], n // 3)))
    mayus = lambda w: w[0].upper() + w[1:]
    out = [mayus(w) + r.choices((".", "?", "!"), (8, 1, 1))[0] for w in base]
    while len(out) < n:
        a, b = r.choice(W[:1500]), r.choice(W[:3000])
        out.append(mayus(a) + r.choice((", ", ": ", " ", " ")) + b + r.choices((".", "?", "!"), (6, 2, 1))[0])
    return [c + "." for c in string.ascii_lowercase] + out


if __name__ == "__main__":
    L = frases(sys.argv[1], int(sys.argv[3]) if len(sys.argv) > 3 else 1800)
    open(sys.argv[2], "w", encoding="utf-8", newline="\n").write("\n".join(L) + "\n")
    print(sys.argv[1], len(L), L[:6], L[-4:])
