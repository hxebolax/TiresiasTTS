"""Frases nuevas con la forma de las de verdad: cambia palabras por otras de su misma clase.

Uso: python corpus_sustituido.py pt-BR textos.txt salida.txt [cuántas]

Qué palabras destacan en la voz de referencia depende de lo que es cada una (nombre, verbo,
artículo...) y de cuántas sílabas las separan. Con las mismas frases y otras palabras se ven
muchos más repartos de sílabas sin inventar una sintaxis rara. La clase sale de
`nucleo/datos/acentos_<idioma>.txt`; para que las palabras sigan concordando, la nueva acaba en las
mismas letras. Se añaden frases sin sentido como las de `pruebas/comprension.py`, pero otras.
"""
import collections, os, random, re, sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.dirname(AQUI)]
sys.stdout.reconfigure(encoding="utf-8")
import comprension as K  # noqa: E402

idioma, textos, salida = sys.argv[1:4]
cuantas = int(sys.argv[4]) if len(sys.argv) > 4 else 5000
azar = random.Random(11)
CLASE = {}
for l in open(os.path.join(AQUI, "..", "..", "nucleo", "datos", f"acentos_{idioma.replace('-', '_')}.txt"), encoding="utf-8"):
    if l[0] == "#": continue
    c, *p = l.split()
    for w in p: CLASE.setdefault(w, int(c))
sufijos = sorted((w for w in CLASE if w[0] == "-" and len(w) > 1), key=len, reverse=True)


def clase(w):
    if w in CLASE: return CLASE[w]
    return next((CLASE[s] for s in sufijos if w.endswith(s[1:])), 0)


frases = [l.strip() for l in open(textos, encoding="utf-8")]
frases = [f for f in frases if 3 <= len(f.split()) <= 14 and not re.search(r"\d", f)]
palabra = re.compile(r"[^\W\d_]+(?:['’][^\W\d_]+)?")
veces = collections.Counter(w for f in frases for w in palabra.findall(f) if w == w.lower())
final = 1 if idioma[:2] in ("en", "de", "fi") else 2
cajon = collections.defaultdict(list)
for w, n in veces.items():
    # Las palabras de enlace (artículos, preposiciones...) mandan en la forma de la frase: no se tocan.
    if n >= 2 and len(w) > 3 and clase(w) % 8 in (0, 1, 6, 7): cajon[clase(w), w[-final:]].append(w)
out = []
while len(out) < cuantas - 600:
    f = azar.choice(frases)
    def cambia(m):
        w = m.group()
        L = cajon.get((clase(w), w[-final:]), ()) if w == w.lower() else ()
        return azar.choice(L) if len(L) > 3 and azar.random() < 0.6 else w
    n = palabra.sub(cambia, f)
    if n != f: out.append(n)
out += [f for s in (101, 102, 103) for f in K.frases_sin_sentido(idioma, 200, s)]
vistas = set(frases) | set(K.frases_sin_sentido(idioma, 400))
out = [f for f in dict.fromkeys(out) if f not in vistas]
open(salida, "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
print(f"{idioma}: {len(out)} frases; {len(cajon)} grupos de palabras")
for f in azar.sample(out, 6): print("   ", f)
