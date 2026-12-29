"""Enseña a Tiresias a leer un idioma: de letras a sonidos.

Uso: python entrenar_lectura.py en-US [--salida nucleo/datos/lectura_en_US.bin]

Parte de `entorno/referencia/lecturas/<idioma>.tsv` (véase
`leer_referencia.py`): cómo se lee cada palabra del vocabulario. Hace tres
cosas:

1. Empareja cada letra con los sonidos que le tocan (ninguno, uno o varios).
2. Para cada letra ajusta un árbol de decisión que dice sus sonidos según las
   letras vecinas y los sonidos y el acento ya decididos a su derecha: las
   palabras se leen de atrás adelante porque las terminaciones mandan en el
   acento. Una décima parte de las palabras se aparta para saber cuánto
   acierta con palabras que no ha visto.
3. Guarda como excepciones las palabras usuales que los árboles leen mal, las
   formas débiles que toman algunas dentro de la frase (`leer_debiles.py`),
   las palabras cortas conocidas, para distinguirlas de las siglas, y las que
   tienen dos lecturas (`homografos.py`).

El fichero que escribe lo usa `nucleo/src/lectura.rs`, que explica el formato.
Los signos de la notación de la referencia se convierten en fonemas de
Tiresias con las tablas `MAPA` de este programa.
"""
import argparse, collections, math, os, re, struct, sys, time, unicodedata
from concurrent.futures import ProcessPoolExecutor

os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")
import numpy as np  # noqa: E402
import homografos  # noqa: E402

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(os.path.dirname(AQUI))
LECTURAS = os.path.join(RAIZ, "entorno", "referencia", "lecturas")

# Signo de la referencia → fonemas de Tiresias (nombres de `Fon`). Marcas tras
# el nombre: «'» lleva el acento de la sílaba, «2» acento secundario fijo (las
# semivocales con que acaba un diptongo), «:» largo, «~» nasal.
_CONS = {"p": "P", "b": "B", "t": "T", "d": "D", "k": "K", "g": "G", "f": "F", "v": "V", "s": "S", "z": "Z",
         "m": "M", "n": "N", "l": "L", "S": "Sh", "Z": "Zh"}
MAPA = {
    "en": {**_CONS, "C": "Ch", "J": "Jh", "G": "Ng", "T": "Th", "D": "Dh", "h": "H", "w": "W", "y": "J", "r": "Ra",
           "F": "R", "?": "Tg", "N": "Nn", "M": "Schwa' M", "L": "Schwa' Lv",
           "i": "I'", "I": "Ih'", "E": "Ea'", "A": "Ae'", "a": "Aa'", "c": "Oa'", "o": "O'", "u": "U'", "U": "Uh'",
           "H": "Ah'", "x": "Schwa'", "X": "Iu'", "R": "Er'", "e": "E'", "Y": "A' J2", "W": "A' W2", "O": "On' J2",
           },
    "de": {**_CONS, "C": "Ch", "J": "Jh", "G": "Ng", "h": "H", "w": "W", "j": "J", "r": "Ru", "T": "Ts", "P": "P F",
           "X": "Ch2", "x": "X", "@": "Schwa'", "R": "Ah'", "A": "A'", "a": "Aa'", "E": "Ea'", "E:": "Ae'", "e": "E'",
           "I": "Ih'", "i": "I'", "O": "Oa'", "o": "O'", "U": "Uh'", "u": "U'", "Y": "Iu'", "y": "Y'", "oe": "Oe'",
           "OE": "Oeo'", "aj": "A' J2", "aw": "A' W2", "oj": "Oa' J2", "a~": "An'~", "o~": "On'~", "E~": "En'~", "oe~": "Oeo'~"},
    "fr": {**_CONS, "C": "Ch", "J": "Jh", "ng": "Ng", "nj": "Ny", "w": "W", "j": "J", "H": "Hw", "r": "Ru", "a": "A'",
           "E": "Ea'", "e": "E'", "i": "I'", "c": "Oa'", "o": "O'", "u": "U'", "y": "Y'", "eu": "Oe'", "oe": "Oeo'",
           "x": "Schwa'", "a~": "An'~", "o~": "On'~", "E~": "En'~", "oe~": "Oeo'~"},
    "it": {**_CONS, "C": "Ch", "J": "Jh", "T": "Ts", "D": "Dz", "N": "Ny", "L": "Ly", "w": "W", "y": "J", "r": "R", "R": "Rr",
           "a": "A'", "E": "Ea'", "e": "E'", "i": "I'", "c": "Oa'", "o": "O'", "u": "U'"},
    "pt": {**_CONS, "C": "Ch", "J": "Jh", "N": "Ny", "ly": "Ly", "w": "W", "y": "J", "W": "W2", "Y": "J2", "r": "R", "R": "H",
           "a": "A'", "E": "Ea'", "e": "E'", "i": "I'", "c": "Oa'", "o": "O'", "u": "U'", "a~": "An'~", "e~": "En'~",
           "i~": "I'~", "o~": "On'~", "u~": "U'~"},
}
# El español se lee con reglas propias; esta tabla solo sirve para comparar
# (`comparar_frases.py`). «ll» e «y» son sonidos distintos en la referencia.
MAPA["es"] = {**_CONS, "C": "Ch", "J": "Jh", "T": "Th", "j": "X", "R": "Rr", "r": "R", "N": "Ny", "w": "W", "y": "J", "L": "Jj:", "Y": "Jj",
              "G": "Ng", "h": "H", "a": "A'", "e": "E'", "i": "I'", "o": "O'", "u": "U'"}
MAPA["es-MX"] = {**MAPA["es"], "L": "Jj"}
# El catalán central de Reloq-C: «A» es la vocal neutra y «E», «O» son las abiertas.
MAPA["ca"] = {**MAPA["es"], "L": "Ly", "Y": "J", "S": "Sh", "Z": "Zh", "H": "Ng", "A": "Ah'", "E": "Ea'", "O": "Oa'"}
# El francés de Canadá tiene vocales relajadas, largas (casi diptongos) y «ts», «dz».
MAPA["fr-CA"] = {**MAPA["fr"], "A": "Aa'", "I": "Ih'", "U": "Uh'", "Y": "Iu'", "@E": "Schwa'", "ts": "Ts", "dz": "Dz", "T": "Ts", "D": "Dz",
                 **{f"{s}:": x.replace("'", "':") for s, x in MAPA["fr"].items() if "'" in x}, "A:": "Aa':"}
# El finés: «y», «i», «u» en segundo lugar de un diptongo son otros signos.
MAPA["fi"] = {**_CONS, "C": "Ch", "G": "Ng", "h": "H", "w": "W", "j": "J", "r": "R", "R": "Rr", "I": "J2", "U": "W2", "Y": "Hw2",
              **{s + d: x + "'" + d for s, x in (("a", "Aa"), ("A", "Ae"), ("e", "E"), ("i", "I"), ("o", "O"), ("O", "Oe"), ("u", "U"), ("y", "Y")) for d in ("", ":")}}
MIN_CORTA = {}
MAPA["en-GB"] = {**MAPA["en"], "@": "Oa'", "c": "On'"}
CODIGOS = {"en-US": "0x10000", "en-GB": "0x10001", "de-DE": "0x40000", "fr-FR": "0x30000", "it-IT": "0x50000", "pt-BR": "0x70000",
           "es-ES": "0x20000", "es-MX": "0x20001", "fr-CA": "0x30001", "fi-FI": "0x90000", "ca-ES": "0x140000"}
VOCAL = re.compile(r"'")
RASGOS = 18  # véase `rasgos`
NOMBRES = list(range(0, 12)) + [17]  # rasgos que se comparan por igualdad
ORDEN = [12, 13, 14, 15, 16]


def fonemas_rust():
    """Número de cada fonema según `nucleo/src/fonemas.rs`."""
    t = open(os.path.join(RAIZ, "nucleo", "src", "fonemas.rs"), encoding="utf-8").read()
    t = t[t.index("pub enum Fon {") + 14:]
    t = re.sub(r"//.*", "", t[:t.index("\n}")])
    return {n.strip(): k for k, n in enumerate(x for x in t.split(",") if x.strip())}


def partir(x, fon):
    """«Er'» → ("Er", "'"); «J2» → ("J", "2"); «Ch2» es un fonema entero."""
    n = re.match(r"[A-Za-z]+2?", x).group()
    if n not in fon: n = n.rstrip("2")
    return n, x[len(n):]


def trocear(x):
    """Signos de una lectura con su acento: [('k', None), ('x', 0), ...]; None si trae varias palabras."""
    G = re.findall(r"`\[(.*?)\]", x)
    if len(G) != 1: return None
    out, cifra = [], 0
    for m in re.finditer(r"'([^']*)'|(\d)|(.)", G[0]):
        a, d, c = m.groups()
        if d is not None: cifra = int(d)
        elif a is not None: out.append((a, cifra))
        elif c not in ". _": out.append((c, cifra))
    return out


COMUNIDAD = True
DELETREADAS = {}  # palabras que la referencia dice letra a letra
CORREGIDAS = {}  # palabra → (lectura de la referencia, la buena), de `homografos.py`


def cargar(idioma, mapa):
    """Palabras, uso y sonidos. Cada sonido es «signo» o «signo+acento» si lleva vocal."""
    W, F, S, raros = [], [], [], collections.Counter()
    DELETREADAS.clear(); CORREGIDAS.clear()
    buenas = homografos.buscar(idioma)[0]
    filas = [l.rstrip("\n").split("\t") for l in open(os.path.join(LECTURAS, idioma + ".tsv"), encoding="utf-8")]
    # Las corregidas por los usuarios (`comunidad.py`) mandan sobre las de la referencia.
    suyas = os.path.join(LECTURAS, idioma + ".comunidad.tsv")
    if COMUNIDAD and os.path.exists(suyas):
        U = {w: (f, x) for w, f, x in (l.rstrip("\n").split("\t") for l in open(suyas, encoding="utf-8"))}
        filas = [[w, *U.pop(w, (f, x))] for w, f, x in filas] + [[w, *r] for w, r in U.items()]
    for w, f, x in filas:
        if w in buenas:
            CORREGIDAS[w] = (homografos.limpia(x), buenas[w]); x = f"`[{buenas[w]}]"
        p = trocear(x)
        if not p:
            G = re.findall(r"`\[(.*?)\]", x)
            if len(G) == len(w): DELETREADAS[w] = int(f)
            continue
        for s, _ in p:
            if s not in mapa: raros[s] += 1
        if any(s not in mapa for s, _ in p): continue
        W.append(w); F.append(int(f)); S.append(tuple(s + str(a) if "'" in mapa[s] else s for s, a in p))
    if raros: print("signos sin fonema:", dict(raros.most_common(20)))
    return W, F, S


# ---------------------------------------------------------------- 1. Emparejar letras y sonidos
MAXIMO = 3


def _emparejar(w, s, P):
    """Reparto más probable de los sonidos `s` entre las letras `w`; None si no cabe."""
    n, m = len(w), len(s)
    if m > n * 2 + 1: return None
    INF = 1e9
    D = np.full((n + 1, m + 1), INF); V = np.zeros((n + 1, m + 1), int)
    D[0, 0] = 0
    for i in range(n):
        for j in range(m + 1):
            d = D[i, j]
            if d >= INF: continue
            for k in range(0, min(MAXIMO, m - j) + 1):
                if P is None:
                    c = 0.6 * k * k - 0.6 * k + (1.0 if k == 0 else 0) + 0.4 * abs((i + 0.5) / n - (j + k / 2) / max(1, m))
                else:
                    c = P.get((w[i], tuple(re.sub(r"\d$", "", x) for x in s[j:j + k])), 12.0)
                if d + c < D[i + 1, j + k]: D[i + 1, j + k] = d + c; V[i + 1, j + k] = k
    if D[n, m] >= INF: return None
    out, j = [], m
    for i in range(n, 0, -1):
        k = V[i, j]; out.append(tuple(s[j - k:j])); j -= k
    return out[::-1], D[n, m]


def _tanda(a):
    L, P = a
    return [_emparejar(w, s, P) for w, s in L]


def emparejar(W, S, ex, procesos):
    """Aprende el reparto con una muestra y lo aplica a todas las palabras."""
    def pasar(I, P):
        L = [(W[i], S[i]) for i in I]
        T = [L[k::procesos] for k in range(procesos)]
        R = list(ex.map(_tanda, [(t, P) for t in T]))
        return [R[k % procesos][k // procesos] for k in range(len(L))]
    r = np.random.default_rng(1)
    I = r.permutation(len(W))[:16000]
    P = None
    for vuelta in range(7):
        c, tot = collections.Counter(), collections.Counter()
        for i, x in zip(I, pasar(I, P)):
            if x is None: continue
            for l, ch in zip(W[i], x[0]):
                k = (l, tuple(re.sub(r"\d$", "", y) for y in ch)); c[k] += 1; tot[l] += 1
        P = {k: -math.log((v + 0.01) / (tot[k[0]] + 1)) + 0.15 * max(0, len(k[1]) - 1) for k, v in c.items()}
    return pasar(range(len(W)), P)


# ---------------------------------------------------------------- 2. Árboles
def rasgos(letras, i, der):
    """Lo que ve el árbol de la letra `i`. `der` = sonidos ya decididos a su derecha, del más próximo al más lejano:
    lista de (número de signo, acento o -1 si no es vocal)."""
    n = len(letras)
    L = lambda k: letras[k] if 0 <= k < n else 0
    r = [L(i - 5), L(i - 4), L(i - 3), L(i - 2), L(i - 1), L(i + 1), L(i + 2), L(i + 3), L(i + 4), L(i + 5)]
    r.append(der[0][0] if der else 0)
    r.append(der[1][0] if len(der) > 1 else 0)
    voc = [a for _, a in der if a >= 0]
    r.append(1 if 1 in voc else 0)
    r.append(min(7, len(voc)))
    izq = 0
    for k in range(i):
        if VOCAL_LETRA[letras[k]] and not (k and VOCAL_LETRA[letras[k - 1]]): izq += 1
    r.append(min(7, izq)); r.append(min(15, i)); r.append(min(15, n - 1 - i))
    r.append(voc[0] + 1 if voc else 0)
    return r


VOCAL_LETRA = []


def _entropia(c, ax=-1):
    """Suma de c·log2(n/c)."""
    c = c.astype(np.float64); n = c.sum(axis=ax, keepdims=True)
    with np.errstate(divide="ignore", invalid="ignore"):
        x = np.where(c > 0, c * np.log2(n / c), 0.0)
    return x.sum(axis=ax)


def arbol(a):
    """Árbol de una letra: listas (prueba, valor, derecha) y clase de cada hoja, en preorden."""
    X, y, minimo, mejora = a
    out = []
    pila = [(np.arange(len(y)), None)]
    while pila:
        I, padre = pila.pop()
        k = len(out)
        if padre is not None: out[padre][2] = k
        yi = y[I]
        clases, yk = np.unique(yi, return_inverse=True)
        cuenta = np.bincount(yk)
        mejor = None
        if len(clases) > 1 and len(I) >= 2 * minimo:
            base = _entropia(cuenta)
            K = len(clases)
            for f in range(X.shape[1]):
                x = X[I, f]
                vals, xk = np.unique(x, return_inverse=True)
                if len(vals) < 2: continue
                H = np.bincount(xk * K + yk, minlength=len(vals) * K).reshape(len(vals), K)
                if f in ES_ORDEN:
                    A = np.cumsum(H, axis=0)[:-1]
                else:
                    A = H
                B = cuenta - A
                na, nb = A.sum(axis=1), B.sum(axis=1)
                g = base - _entropia(A) - _entropia(B)
                g = np.where((na >= minimo) & (nb >= minimo), g, -1)
                j = int(np.argmax(g))
                if g[j] > mejora and (mejor is None or g[j] > mejor[0] + 1e-9):
                    mejor = (g[j], f, int(vals[j]), f in ES_ORDEN)
        if mejor is None:
            out.append([255, 0, int(clases[np.argmax(cuenta)])]); continue
        _, f, v, orden = mejor
        if orden: der = X[I, f] > v
        else: der = X[I, f] == v
        out.append([f if orden else 64 + f, v, 0])
        # Preorden: la izquierda va justo detrás; la derecha se apila antes.
        pila.append((I[der], k)); pila.append((I[~der], None))
    return out


ES_ORDEN = set(ORDEN)


def caer(T, r):
    i = 0
    while True:
        p, v, d = T[i]
        if p == 255: return d
        x = r[p & 63]
        i = d if ((x > v) if p < 64 else (x == v)) else i + 1


def _leer(a):
    """Lee palabras (letras codificadas) con los árboles, de atrás adelante."""
    L, arboles, trozos = a
    out = []
    for letras in L:
        der, res = [], []
        for i in range(len(letras) - 1, -1, -1):
            T = arboles.get(letras[i])
            if T is None: continue
            c = trozos[caer(T, rasgos(letras, i, der))]
            res.append(c)
            der = list(c) + der
        out.append(tuple(x for c in res[::-1] for x in c))
    return out


def main():
    global VOCAL_LETRA
    q = argparse.ArgumentParser()
    q.add_argument("idioma"); q.add_argument("--salida")
    q.add_argument("--minimo", type=int, default=1); q.add_argument("--mejora", type=float, default=2.0)
    q.add_argument("--uso", type=int, default=1, help="uso mínimo de una palabra para guardarla como excepción")
    q.add_argument("--procesos", type=int, default=16); q.add_argument("--fallos", type=int, default=0)
    q.add_argument("--excepciones", help="fichero donde escribir las palabras que los árboles no leen bien")
    a = q.parse_args()
    t0 = time.time()
    mapa = MAPA.get(a.idioma, MAPA.get(a.idioma[:2]))
    W, F, S = cargar(a.idioma, mapa)
    # Alfabeto (letras del idioma) y signos.
    alfabeto = [""] + sorted({c for w in W for c in w}, key=lambda c: -sum(c in w for w in W[:4000]))[:60]
    cod = {c: k for k, c in enumerate(alfabeto)}
    vale = [i for i, w in enumerate(W) if all(c in cod for c in w)]
    W, F, S = [W[i] for i in vale], [F[i] for i in vale], [S[i] for i in vale]
    VOCAL_LETRA = [False] + [unicodedata.normalize("NFD", c)[0] in "aeiouyæœ" for c in alfabeto[1:]]
    signos = [""] + sorted(mapa)
    ns = {s: k for k, s in enumerate(signos)}
    par = lambda x: (ns[x[:-1]], int(x[-1])) if x[-1].isdigit() and x[:-1] in ns else (ns[x], -1)
    with ProcessPoolExecutor(a.procesos, initializer=_prepara, initargs=(VOCAL_LETRA,)) as ex:
        R = emparejar(W, S, ex, a.procesos)
        t1 = time.time()
        bien = [i for i, x in enumerate(R) if x is not None and x[1] / len(W[i]) < 4.5]
        print(f"{a.idioma}: {len(W)} palabras; emparejadas {len(bien)} en {t1 - t0:.0f} s")
        apartada = np.array([hash_estable(W[i]) % 10 == 0 for i in range(len(W))])
        trozos, nt = [], {}
        filas, clases, prueba = collections.defaultdict(list), collections.defaultdict(list), collections.defaultdict(list)
        for i in bien:
            letras = [cod[c] for c in W[i]]; der = []
            for k in range(len(letras) - 1, -1, -1):
                ch = tuple(par(x) for x in R[i][0][k])
                if ch not in nt: nt[ch] = len(trozos); trozos.append(ch)
                filas[letras[k]].append(rasgos(letras, k, der)); clases[letras[k]].append(nt[ch]); prueba[letras[k]].append(apartada[i])
                der = list(ch) + der
        X = {l: np.array(v, np.uint8) for l, v in filas.items()}; Y = {l: np.array(v) for l, v in clases.items()}
        A = {l: np.array(v) for l, v in prueba.items()}
        orden = sorted(X, key=lambda l: -len(Y[l]))
        oro = [tuple(par(x) for x in s) for s in S]
        cods = [[cod[c] for c in w] for w in W]

        def leer(I, arboles):
            T = [I[k::a.procesos] for k in range(a.procesos)]
            R = list(ex.map(_leer, [([cods[i] for i in t], arboles, trozos) for t in T]))
            return [R[k % a.procesos][k // a.procesos] for k in range(len(I))]

        # Acierto con palabras no vistas.
        con = [l for l in orden if (~A[l]).any()]
        T = dict(zip(con, ex.map(arbol, [(X[l][~A[l]], Y[l][~A[l]], a.minimo, a.mejora) for l in con])))
        I = [i for i in range(len(W)) if apartada[i]]
        L = leer(I, T)
        ok = [x == oro[i] for i, x in zip(I, L)]
        sin = lambda s: tuple(x for x, _ in s)
        ok2 = [sin(x) == sin(oro[i]) for i, x in zip(I, L)]
        uso = [i for i in range(len(I)) if F[I[i]] > 0]
        print(f"  palabras no vistas: iguales {100 * np.mean(ok):.1f} %, mismos sonidos sin mirar el acento {100 * np.mean(ok2):.1f} %; "
              f"entre las usuales {100 * np.mean([ok[i] for i in uso]):.1f} %; nodos {sum(map(len, T.values()))}")
        if a.fallos:
            for i, x in [(i, x) for i, x, o in zip(I, L, ok) if not o][:a.fallos]:
                print("    ", W[i], decir(oro[i], signos), "|", decir(x, signos))
        # Definitivos, con todas.
        T = dict(zip(orden, ex.map(arbol, [(X[l], Y[l], a.minimo, a.mejora) for l in orden])))
        L = leer(range(len(W)), T)
    # Las listas de frecuencias parten las palabras con apóstrofo («hadn't»): su uso no se conoce.
    exc = [i for i, x in enumerate(L) if x != oro[i] and (F[i] >= a.uso or "'" in W[i])]
    print(f"  con todas: iguales {100 * np.mean([x == o for x, o in zip(L, oro)]):.1f} %; excepciones {len(exc)}; "
          f"nodos {sum(map(len, T.values()))}; trozos {len(trozos)}; {time.time() - t0:.0f} s")
    if a.excepciones: open(a.excepciones, "w", encoding="utf-8").write("\n".join(W[i] for i in exc))
    if a.salida:
        usos = sorted((f for w, f in zip(W, F) if 2 <= len(w) <= 5 and f < 1000000), reverse=True)
        MIN_CORTA[a.idioma] = usos[min(3500, len(usos) - 1)]
        cortas = palabras_cortas(a.idioma, W, F, S)
        print("  siglas:", " ".join(w for w, s in cortas if s)[:300])
        escribir(a.salida, mapa, signos, alfabeto, trozos, T, [(W[i], oro[i]) for i in exc], en_frase(a.idioma, mapa, par, cod), cortas,
                 con_dos(a.idioma, mapa, par, cod))


def decir(s, signos):
    return " ".join(signos[k] + ("" if x < 0 else str(x)) for k, x in s)


def hash_estable(w):
    h = 2166136261
    for b in w.encode("utf-8"): h = (h ^ b) * 16777619 & 0xFFFFFFFF
    return h


def _prepara(v):
    global VOCAL_LETRA
    VOCAL_LETRA = v


def escribir(ruta, mapa, signos, alfabeto, trozos, arboles, excepciones, frase, cortas, dos):
    """Formato: véase `nucleo/src/lectura.rs`."""
    fon = fonemas_rust()
    b = bytearray(b"TLEC\x02")
    def u16(x): b.extend(struct.pack("<H", x))
    def u32(x): b.extend(struct.pack("<I", x))
    # Alfabeto: letra (u32) y si es vocal.
    b.append(len(alfabeto) - 1)
    for c, v in zip(alfabeto[1:], VOCAL_LETRA[1:]): u32(ord(c)); b.append(int(v))
    # Signos: fonemas de cada uno con sus marcas.
    b.append(len(signos) - 1)
    for s in signos[1:]:
        n = s.encode("utf-8"); b.append(len(n)); b += n
        L = mapa[s].split(); b.append(len(L))
        for x in L:
            f, r = partir(x, fon)
            b.append(fon[f]); b.append((":" in r) | ("~" in r) << 1 | ("'" in r) << 2 | ("2" in r) << 3)
    cod_son = lambda k, x: k << 2 | (x + 1)  # signo y acento en un byte: hasta 63 signos
    # Trozos: sonidos de cada clase.
    u16(len(trozos))
    for t in trozos:
        b.append(len(t))
        for k, x in t: b.append(cod_son(k, x))
    # Árboles, uno por letra del alfabeto.
    for l in range(1, len(alfabeto)):
        T = arboles.get(l, []); u16(len(T))
        for p, v, d in T: b.append(p); b.append(v); u16(d)
    # Listas de palabras, en orden y en bloques de 16 con la palabra entera al empezar cada bloque.
    cod = {c: k for k, c in enumerate(alfabeto)}
    son = lambda s: bytes(cod_son(k, x) for k, x in s)
    largos = []
    for L in (((w, son(s)) for w, s in excepciones),
              ((w, bytes([n, len(x), len(y)]) + son(x) + son(y) + son(z)) for w, n, x, y, z in frase),
              ((w, b"\x01" if sigla else b"") for w, sigla in cortas),
              ((w, bytes([tipo]) + son(s)) for w, tipo, s in dos)):
        E = sorted((bytes(cod[c] for c in w), d) for w, d in L)
        cuerpo, indice, previa = bytearray(), [], b""
        for k, (w, d) in enumerate(E):
            if k % 16 == 0: indice.append(len(cuerpo)); previa = b""
            c = 0
            while c < min(len(w), len(previa)) and w[c] == previa[c]: c += 1
            cuerpo += bytes([c, len(w) - c]) + w[c:] + bytes([len(d)]) + d
            previa = w
        u32(len(E)); u32(len(cuerpo))
        for x in indice: u32(x)
        b += cuerpo; largos.append(f"{len(E)} palabras, {len(cuerpo) / 1024:.0f} KB")
    open(ruta, "wb").write(b)
    print(f"  {ruta}: {len(b) / 1024:.0f} KB (excepciones {largos[0]}; en frase {largos[1]}; cortas {largos[2]}; "
          f"con dos lecturas {largos[3]})")


# Palabras que la frase marco no deja ver.
EN_FRASE_MAS = {"fr-FR": [("à", "00", "0a", "00", "0a", "1a")], "fr-CA": [("à", "00", "0A", "00", "0A", "1A")]}


def en_frase(idioma, mapa, par, cod):
    """Palabras que cambian dentro de la frase: (palabra, nivel 0 átona, 1 baja o 2 normal, ante consonante, ante vocal, al final)."""
    ruta = os.path.join(LECTURAS, idioma + ".frase.tsv")
    if not os.path.exists(ruta): return []
    out = []
    filas = [l.rstrip("\n").split("\t") for l in open(ruta, encoding="utf-8")]
    filas += [[w, "", nc, c, nv, v, "2", fin, ""] for w, nc, c, nv, v, fin in EN_FRASE_MAS.get(idioma, []) if w not in {x[0] for x in filas}]
    for w, _, nc, c, nv, v, _, fin, na in filas:
        if not all(x in cod for x in w) or len(w) < 1: continue
        mala, buena = CORREGIDAS.get(w, ("", ""))
        s = [trocear(f"`[{buena if mala and homografos.limpia(x) == mala else x}]") for x in (c, v, fin)]
        if any(x not in mapa for t in s for x, _ in t): continue
        s = [tuple(par(x + str(a) if "'" in mapa[x] else x) for x, a in t) for t in s]
        if "00" in (nc, nv): out.append((w, 0, *s))
        elif na in ("0", "00"): out.append((w, 1, *s))
        elif v.endswith("_"): out.append((w, 2, *s))  # enlace: «petit ami»
    return out


def con_dos(idioma, mapa, par, cod):
    """Palabras con dos lecturas: (palabra, tipo, sonidos de la otra)."""
    out = {}
    for w, tipo, x in homografos.buscar(idioma)[1]:
        s = trocear(f"`[{x}]")
        if all(c in cod for c in w) and s and all(k in mapa for k, _ in s):
            out[w] = (w, tipo, tuple(par(k + str(a) if "'" in mapa[k] else k) for k, a in s))
    return list(out.values())


def palabras_cortas(idioma, W, F, S):
    """Palabras usuales de dos a cinco letras y si la referencia las deletrea."""
    import comparar_fonemas as cf
    sin = lambda s: tuple(re.sub(r"\d$", "", x) for x in s)
    abc = "abcdefghijklmnopqrstuvwxyz"
    nombre = {w: tuple(f) for w, (f, _) in zip(abc, cf.referencia(list(abc), CODIGOS[idioma]))}
    out = []
    for w, f in DELETREADAS.items():
        if f > MIN_CORTA.get(idioma, 0) and 2 <= len(w) <= 5 and w.isalpha(): out.append((w, True))
    for w, f, s in zip(W, F, S):
        if f > MIN_CORTA.get(idioma, 0) and 2 <= len(w) <= 5 and w.isalpha():
            out.append((w, all(c in nombre for c in w) and sin(s) == tuple(x for c in w for x in nombre[c])))
    return out


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
