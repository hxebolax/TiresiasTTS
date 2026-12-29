"""Lecturas inglesas y alemanas corregidas por los usuarios de Eloquence.

Uso: python comunidad.py carpeta [excepciones.txt]

`carpeta` es la que tiene `ENURoot.dic`, `ENUmain.dic`, `DEURoot.dic` y `DEUmain.dic`,
el diccionario comunitario de pronunciación que Reloq-C reparte con licencia CC0.
A esas palabras se suman las de `tecnicas_en.txt` y `tecnicas_de.txt`, propias.
Escribe, junto a las lecturas de la referencia:

- `en-US.comunidad.tsv`: palabra, uso y lectura de las que la referencia no tenía
  en su lista o que los usuarios leen de otra manera; mandan sobre las suyas;
- `en-GB.comunidad.tsv`: las mismas en inglés británico. El diccionario es
  estadounidense; el paso de una pronunciación a otra se aprende con las palabras
  que la referencia dice en las dos variantes. Con `excepciones.txt` (la lista de
  `entrenar_lectura.py en-US --excepciones`) solo entran las que se leen mal por
  las letras, que son las que ganan con el cambio;
- `de-DE.comunidad.tsv`: las alemanas.

`entrenar_lectura.py` las usa si están.
"""
import collections, os, re, sys
from concurrent.futures import ProcessPoolExecutor
import numpy as np
import entrenar_lectura as E

PROCESOS = int(os.environ.get("PROCESOS", "16"))


def diccionario(carpeta, lengua="EN"):
    """Palabra → lectura fonética, sin las que se escriben con letras corrientes."""
    D = {}
    for n in (f"{lengua}Umain.dic", f"{lengua}URoot.dic"):
        for l in open(os.path.join(carpeta, n), encoding="latin-1"):
            p = l.rstrip("\r\n").split("\t")
            if len(p) == 2 and p[1].startswith("`[") and p[0].replace("'", "").isalpha() and p[0].islower() and (lengua != "EN" or p[0].isascii()): D.setdefault(p[0], p[1])
    mapa, out = E.MAPA[{"EN": "en", "DE": "de"}[lengua]], {}
    for w, x in D.items():
        s = E.trocear(x)
        if not s: continue
        # «sh.k»: la «h» era un truco para que sonara mejor el grupo; aquí no hace falta.
        s = [(a, b) for k, (a, b) in enumerate(s) if not (lengua == "EN" and a == "h" and k and s[k - 1][0] == "s")]
        if all(a in mapa for a, _ in s) and sum(b == 1 for a, b in s if "'" in mapa[a]) >= 1: out[w] = tuple(a + str(b) if "'" in mapa[a] else a for a, b in s)
    return out


def tecnicas(idioma):
    """Lecturas de `tecnicas_<lengua>.txt`: la primera parte lleva el acento principal."""
    import comparar_fonemas as cf
    mapa = E.MAPA.get(idioma, E.MAPA[idioma[:2]]); W, F, S = E.cargar(idioma, mapa); lee = dict(zip(W, S))
    abc = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    sonidos = lambda x: tuple(a + str(b) if "'" in mapa[a] else a for a, b in E.trocear(x))
    for c, (f, _) in zip(abc, cf.referencia(list(abc.lower()), E.CODIGOS[idioma])):
        x = [re.sub(r"\d$", "", y) for y in f]; v = [k for k, y in enumerate(x) if "'" in mapa[y]]
        lee[c] = tuple(y + ("1" if k == v[-1] else "0") * (k in v) for k, y in enumerate(x)) if (c, idioma[:2]) != ("W", "en") else sonidos("`[1dHb0xl2yu]")
    out = {}
    for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), f"tecnicas_{idioma[:2]}.txt"), encoding="utf-8"):
        if not l.strip() or l[0] == "#": continue
        w, x = l.strip().split(" ", 1); L = x.split(" / "); L = L[-1] if idioma == "en-GB" else L[0]
        P = [sonidos("`" + p) if p[0] == "[" else lee.get(p) for p in L.split()]
        if None in P: print("  sin lectura:", w, L); continue
        baja = lambda s: tuple(y[:-1] + "2" if y[-1] == "1" else y for y in s)
        out[w] = tuple(y for k, p in enumerate(P) for y in (p if k == 0 else baja(p)))
    return out


def escrita(s):
    """La lectura en la notación de `lecturas/*.tsv` (sin partir en sílabas)."""
    signo = lambda x: f"'{x}'" if len(x) > 1 else x
    return "`[" + "".join(x[-1] + signo(x[:-1]) if x[-1].isdigit() else signo(x) for x in s) + "]."


def rasgos_gb(us, ac, letras, sitio, k, der):
    """Lo que decide el sonido británico que toca al americano `us[k]`: los de al
    lado, las letras de donde salen y los británicos ya decididos a la derecha."""
    n = len(us); m = len(letras)
    u = lambda j: us[j] if 0 <= j < n else 0
    q = sitio[k]; c = lambda j: letras[j] if 0 <= j < m else 0
    voc = [a for _, a in der if a >= 0]
    # Acento propio y el de las vocales vecinas (3: no hay).
    sig = next((ac[j] for j in range(k + 1, n) if ac[j] >= 0), 3); ant = next((ac[j] for j in range(k - 1, -1, -1) if ac[j] >= 0), 3)
    return [u(k - 3), u(k - 2), u(k - 1), u(k + 1), u(k + 2), u(k + 3), c(q - 1), c(q), c(q + 1), c(q + 2), der[0][0] if der else 0, c(q + 3),
            min(15, k), min(15, n - 1 - k), min(15, q), min(15, m - 1 - q), min(7, len(voc)), voc[0] + 1 if voc else 0, ac[k] + 1, sig, ant]


def _pasar(a):
    L, arboles, trozos = a
    out = []
    for us, ac, letras, sitio in L:
        der, res = [], []
        for k in range(len(us) - 1, -1, -1):
            if us[k] not in arboles: continue
            c = trozos[E.caer(arboles[us[k]], rasgos_gb(us, ac, letras, sitio, k, der))]
            res.append(c); der = list(c) + der
        out.append(tuple(x for c in res[::-1] for x in c))
    return out


def a_britanico(nuevas):
    """Lecturas británicas de unas palabras de las que se tiene la americana."""
    R = {}
    for i in ("en-US", "en-GB"):
        W, F, S = E.cargar(i, E.MAPA.get(i, E.MAPA["en"])); R[i] = dict(zip(W, S))
    corriente = lambda w: all(c == "'" or "a" <= c <= "z" for c in w)
    comunes = [w for w in R["en-US"] if w in R["en-GB"] and corriente(w)]
    abc = "'abcdefghijklmnopqrstuvwxyz"; n = len(comunes)
    signos = [""] + sorted(E.MAPA["en-GB"]); ns = {s: k for k, s in enumerate(signos)}
    par = lambda x: (ns[x[:-1]], int(x[-1])) if x[-1].isdigit() else (ns[x], -1)
    W = comunes + [w for w in nuevas if corriente(w)]
    US = [R["en-US"][w] if k < n else nuevas[w] for k, w in enumerate(W)]
    limpio = lambda x: x.rstrip("012")
    num = {s: k + 1 for k, s in enumerate(sorted({limpio(x) for s in US for x in s}))}
    with ProcessPoolExecutor(PROCESOS) as ex:
        de_letras = E.emparejar(W, US, ex, PROCESOS)  # qué letra da cada sonido americano
        a_gb = E.emparejar([tuple(limpio(x) for x in s) for s in US[:n]], [R["en-GB"][w] for w in comunes], ex, PROCESOS)  # y qué sonidos británicos le tocan
        us = [[num[limpio(x)] for x in s] for s in US]; ac = [[int(x[-1]) if x[-1].isdigit() else -1 for x in s] for s in US]; letras = [[abc.index(c) + 1 for c in w] for w in W]
        sitio = [[k for k, ch in enumerate(x[0]) for _ in ch] if x else None for x in de_letras]
        trozos, nt = [], {}; filas, clases, aparte = (collections.defaultdict(list) for _ in range(3))
        for i, x in enumerate(a_gb):
            if x is None or sitio[i] is None: continue
            der = []; ap = E.hash_estable(W[i]) % 10 == 0
            for k in range(len(us[i]) - 1, -1, -1):
                ch = tuple(par(y) for y in x[0][k])
                if ch not in nt: nt[ch] = len(trozos); trozos.append(ch)
                q = us[i][k]; filas[q].append(rasgos_gb(us[i], ac[i], letras[i], sitio[i], k, der)); clases[q].append(nt[ch]); aparte[q].append(ap)
                der = list(ch) + der
        X = {q: np.array(v, np.uint8) for q, v in filas.items()}; Y = {q: np.array(v) for q, v in clases.items()}; A = {q: np.array(v) for q, v in aparte.items()}
        def leer(I, arboles):
            P = list(ex.map(_pasar, [([(us[i], ac[i], letras[i], sitio[i]) for i in I[k::PROCESOS]], arboles, trozos) for k in range(PROCESOS)]))
            return [P[k % PROCESOS][k // PROCESOS] for k in range(len(I))]
        ajustar = lambda f, m, g: dict(zip(X, ex.map(E.arbol, [(X[q][f(q)], Y[q][f(q)], m, g) for q in X])))
        I = [i for i in range(n) if sitio[i] is not None and E.hash_estable(W[i]) % 10 == 0]; mejor = (0, 1, 2.0)
        for m, g in ((1, 2.0), (2, 5.0), (3, 8.0), (4, 12.0), (6, 20.0)):
            ok = [x == tuple(par(y) for y in R["en-GB"][W[i]]) for i, x in zip(I, leer(I, ajustar(lambda q: ~A[q] if (~A[q]).any() else A[q], m, g)))]
            print(f"  al británico, hojas de {m} o más: {100 * np.mean(ok):.1f} % de las {len(I)} palabras apartadas salen iguales que en la referencia")
            # Entre iguales, el más sencillo: las palabras nuevas se parecen poco a las conocidas.
            if np.mean(ok) > mejor[0] - 0.008: mejor = (max(mejor[0], np.mean(ok)), m, g)
        I = [i for i in range(n, len(W)) if sitio[i] is not None]
        return {W[i]: tuple(signos[a] + (str(b) if b >= 0 else "") for a, b in x) for i, x in zip(I, leer(I, ajustar(lambda q: slice(None), *mejor[1:])))}


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    E.COMUNIDAD = False
    D = diccionario(sys.argv[1])
    W, F, S = E.cargar("en-US", E.MAPA["en"]); ref = dict(zip(W, S)); uso = dict(zip(W, F))
    sin = lambda s: (tuple(x.rstrip("012") for x in s), [k for k, x in enumerate(s) if x.endswith("1")])
    # Lo que solo cambia en un acento secundario se deja como estaba.
    N = {w: s for w, s in D.items() if w not in ref or sin(s) != sin(ref[w])}
    print(f"{len(D)} lecturas; nuevas {sum(w not in ref for w in N)}, corregidas {sum(w in ref for w in N)}")
    X = set(open(sys.argv[2], encoding="utf-8").read().split()) if len(sys.argv) > 2 else set(N)
    GB = a_britanico({w: s for w, s in N.items() if w in X or w in ref})
    for i, L in (("en-US", N), ("en-GB", GB), ("de-DE", diccionario(sys.argv[1], "DE"))):
        L.update(tecnicas(i))
        with open(os.path.join(E.LECTURAS, i + ".comunidad.tsv"), "w", encoding="utf-8", newline="\n") as h:
            for w, s in L.items(): h.write(f"{w}\t{uso.get(w, 1)}\t{escrita(s)}\n")
    for w in ("clara", "wagner", "javier", "anisotropy", "microwatt", "symposiac", "karaoke", "greenwich", "postfixes"): print("  ", w, escrita(N[w]) if w in N else "=", escrita(GB[w]) if w in GB else "=")


if __name__ == "__main__":
    main()
