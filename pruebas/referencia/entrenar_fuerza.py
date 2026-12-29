"""Aprende cuándo van fuertes y cuándo débiles las palabras pequeñas de la frase.

    python entrenar_fuerza.py en-US lecturas.tsv salida.bin [--probar otras.tsv]

`lecturas.tsv` lleva una frase por línea y, tras un tabulador, cómo la lee la
voz de referencia (signos de su programa de fonemas). Una palabra es fuerte si
alguna de sus sílabas lleva acento. Para cada palabra que cambia («what», «is»,
«è», «da»…) se ajusta un árbol pequeño que mira las palabras vecinas, su clase,
el sitio en la cláusula y con qué signo acaba. Con `--comun` hay un solo árbol
para todas, que además mira qué palabra es, cuántas débiles lleva seguidas y
dónde están las palabras con acento propio: acierta más donde la fuerza depende
de la frase y no de la palabra, como en alemán. Con `--nivel` cuenta el acento
de frase y no el de la sílaba: es lo que hace falta en español, donde la
referencia escribe «para» con su sílaba marcada aunque la diga sin acento.

El resultado lo lee `nucleo/src/fuerza.rs`:

- `TFUE` y un 1.
- Palabras: cuántas (u16) y, de cada una, su largo en bytes (u8), el texto en
  UTF-8 y el nodo donde empieza su árbol (u16; 65535 si solo es vecina).
  Están ordenadas por sus bytes; el número de una palabra es su puesto + 2.
- Nodos: cuántos (u16) y, de cada uno, prueba (u8), valor (u16) y nodo de la
  derecha (u16): se va a la derecha si el rasgo es igual que el valor. Prueba
  255: hoja, y el valor dice cómo va: 0 débil, 1 fuerte y 2 fuerte con la vocal
  entera (solo las palabras de PLENAS: «it's for him» frente a «call him»; en
  francés de Canadá, «pas encore» con sus vocales largas frente a «il est
  encore là»).
"""
import argparse, collections, os, re, subprocess
os.environ.setdefault("OPENBLAS_NUM_THREADS", "4")
import numpy as np
from scipy import sparse
from sklearn.tree import DecisionTreeClassifier

import corpus_conversacion

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CLI = os.environ.get("TIRESIAS_CLI", os.path.join(RAIZ, "target", "release", "tiresias-cli.exe"))
REBAJADO = {"00"}          # marcas de acento rebajado; en francés de Canadá, también «0»
NADA, BORDE = 0, 1          # número de palabra: desconocida y fuera de la cláusula
SIN = 255                   # clase de lo que está fuera de la cláusula
SIGNOS = {".": 0, ",": 1, "?": 2, "!": 3, ":": 4, ";": 4, "…": 5}
RASGOS = ["previa", "clase_previa", "grupo_previa", "siguiente", "clase_siguiente", "grupo_siguiente", "previa2", "grupo_previa2",
          "siguiente2", "grupo_siguiente2", "desde_inicio", "hasta_final", "palabras", "signo", "sigue", "fuerte_previa", "primera", "ultima",
          # Estos, solo para el árbol común. «Fija» es la que lleva acento y no cambia nunca.
          "ella", "clase", "grupo", "fijas_detras", "fijas_delante", "hasta_fija", "clase_fija_detras", "debiles_seguidas", "clase_fija_delante",
          "cambian_detras",
          # Cómo empieza la siguiente: 0 consonante, 1 vocal, 2 hache, 3 no hay. En francés
          # «être» se acentúa ante consonante y casi nunca ante un participio con vocal.
          "inicio_siguiente",
          # Guiones: 1 si la une a la anterior, 2 si la une a la siguiente y 3 si las dos. Sin esto,
          # el «la» de «prends-la», que se acentúa, arrastra al de «prends la clé».
          "guion"]
# Los que mira el árbol propio de cada palabra; con `--inicio`, además los dos últimos.
PROPIOS = set(range(18))
INICIO, GUION = 28, 29
VOCALES = "aeiouàáâãäåæèéêëìíîïòóôõöøùúûüœ"
# Al final de la frase estas pueden ir acentuadas sin dejar de ser débiles.
PLENAS = {
    "en-US": {"it", "him", "them", "her", "he"},
    "en-GB": {"it", "him", "them", "were"},
    # En Canadá, sin acento de frase pierden la vocal larga: «il est encore là».
    # Es la lista `SE_ACORTAN` de `nucleo/src/idiomas/fr.rs`.
    "fr-CA": {
        "encore", "toujours", "seulement", "aussi", "beaucoup", "correctement", "également", "automatiquement", "directement",
        "allons", "avons", "l'avons", "devons", "voyons", "pouvons", "faisons", "voulons", "savons", "seront", "devront", "viendrai", "verrai",
    },
}
DE_PALABRA = {0, 3, 6, 8, 16, 17, 18}
DE_SITIO = {10: 0, 11: 0, 12: 1}    # rasgos que cuentan palabras, y cuánto más admite cada uno con `--lejos`
LEJOS = None
NIVEL = False               # `--nivel`: es fuerte la palabra con acento de frase, no la que tiene una sílaba marcada


def clases(idioma):
    t = {}
    for l in open(os.path.join(RAIZ, "nucleo", "datos", f"acentos_{idioma.replace('-', '_')}.txt"), encoding="utf-8"):
        w = l.split()
        if w and w[0].isdigit():
            t.update((x, int(w[0])) for x in w[1:])
    return t


def clausulas(frase):
    """[(palabras, signo, sigue a una coma)]. Llevan «^» delante las que tienen mayúscula
    sin abrir la cláusula, «=» el «ce» de «est-ce», que suena dentro de la anterior,
    y «~», antes que esas, las que van unidas con guion a la anterior."""
    out, act, sigue = [], [], 0
    for t in frase.replace("’", "'").split():
        for i, w in enumerate(t.strip(".,;:!?¿¡«»\"()…-").split("-")):   # el motor parte por los guiones
            if w:
                pegada = w == "ce" and act and act[-1].endswith("est") and "est-ce" in t.lower()
                act.append(("~" if i and act else "") + ("=" if pegada else "^" if w[0].isupper() and act else "") + w.lower())
        m = re.search(r"(\.\.\.|[.,;:!?…])[»\")]*$", t)
        if m and act:
            s = "…" if m[1] == "..." else m[1][-1]
            out.append((act, SIGNOS[s], sigue)); act, sigue = [], int(s == ",")
    if act:
        out.append((act, 0, sigue))
    return out


def fuerzas(signos):
    # El acento rebajado de una palabra llena es «00» en OpenEVV y «0» en Reloq-C.
    return [0 if not re.search(r"[12]", m) else 1 if n in REBAJADO else 2 for n, m in re.findall(r"(?:`(\d+) ?)?`\[(.*?)\]", signos)]


def pegada(w):
    return w.lstrip("~")[0] == "="


def limpia(w):
    return w.lstrip("~^=")


def encajar(C, L):
    """`L`, un valor por palabra que suena, con un hueco para cada «ce» pegado."""
    W = [w for c in C for w in c[0]]
    if len(L) == len(W) - sum(pegada(w) for w in W):
        it = iter(L)
        return [not pegada(w) and next(it) for w in W]


def leer(ruta, plenas=()):
    for l in open(ruta, encoding="utf-8"):
        a, _, b = l.rstrip("\n").partition("\t")
        if re.search(r"[()\[\]«»“”\"–—]| - ", a):
            continue
        C = clausulas(a)
        F = encajar(C, fuerzas(b))
        if F:
            W = (limpia(w) for c in C for w in c[0])
            yield a, C, [int(f == 2) if NIVEL else int(f) if w in plenas else min(int(f), 1) for w, f in zip(W, F)]


def nuestras(idioma, D, tmp):
    """Qué palabras acentúa Tiresias en cada frase; `None` si no casan."""
    f = os.path.join(tmp, f"_ef_{idioma}_{os.getpid()}.txt")
    open(f, "w", encoding="utf-8", newline="\n").write("".join(x[0] + "\n" for x in D))
    r = subprocess.run([CLI, "-i", idioma, "--fonemas", "--por-linea", "-f", f], capture_output=True, text=True, encoding="utf-8").stdout.splitlines()
    os.remove(f)
    return [encajar(x[1], ["ˈ" in w for w in l.replace(" | ", " ").split()]) for x, l in zip(D, r)]


class Rasgos:
    def __init__(self, idioma, palabras):
        self.t = clases(idioma); self.elide = idioma[:2] not in ("en", "de"); self.nombres = idioma[:2] == "de"
        self.num = {w: k + 2 for k, w in enumerate(palabras)}

    def clase(self, w):
        if w.lstrip("~")[0] == "^":
            if self.nombres: return 0      # en alemán, con mayúscula, un nombre
        w = limpia(w)
        if self.elide and "'" in w[:-1]:
            w = w[w.index("'") + 1:]
        # Como `tonos::mirar`: la palabra o su terminación más larga.
        return next((self.t[x] for x in [w] + ["-" + w[i:] for i in range(1, len(w))] if x in self.t), 0)

    def de(self, W, k, signo, sigue, cambia, fuerte):
        """Rasgos de la palabra `k`. `cambia` dice cuáles se deciden con esto y
        `fuerte`, si van fuertes las que no cambian y las que ya se han decidido."""
        n = len(W)
        previa_fuerte = 2 if k == 0 else int(fuerte[k - 1])
        num = lambda i: self.num.get(limpia(W[i]), NADA) if 0 <= i < n else BORDE
        cl = lambda i: self.clase(W[i]) if 0 <= i < n else SIN
        gr = lambda i: self.clase(W[i]) % 8 if 0 <= i < n else 8
        detras = [i for i in range(k + 1, n) if fuerte[i] and not cambia[i]]
        delante = [i for i in range(k) if fuerte[i] and not cambia[i]]
        debiles = next((k - 1 - i for i in range(k - 1, -1, -1) if fuerte[i]), k)
        return [num(k - 1), cl(k - 1), gr(k - 1), num(k + 1), cl(k + 1), gr(k + 1), num(k - 2), gr(k - 2), num(k + 2), gr(k + 2),
                min(k, 5), min(n - 1 - k, 5), min(n, 7), signo, sigue, previa_fuerte, num(0), num(n - 1),
                num(k), cl(k), gr(k), min(len(detras), 3), min(len(delante), 3), min(detras[0] - k, 6) if detras else 0,
                cl(detras[0]) if detras else SIN, min(debiles, 6), cl(delante[-1]) if delante else SIN, min(sum(cambia[k + 1:]), 5),
                inicio(W[k + 1]) if k + 1 < n else 3, (W[k][0] == "~") + 2 * (k + 1 < n and W[k + 1][0] == "~")]


def inicio(w):
    c = limpia(w)[:1].lower()
    return 2 if c == "h" else int(c in VOCALES)


def ajustar(X, y, hojas, minimo, rasgos=None):
    """Árbol de pruebas «rasgo igual a valor»: [(rasgo, valor, derecha) | (255, fuerza, 0)].
    `rasgos`: los que puede mirar (todos si no se dice)."""
    # No se pregunta por «palabra desconocida»: al final solo van en el fichero
    # las palabras que alguna prueba mira, y las demás pasarían a serlo.
    pares = [(f, v) for f in range(X.shape[1]) for v, n in zip(*np.unique(X[:, f], return_counts=True))
             if minimo <= n <= len(X) - minimo and not (f in DE_PALABRA and v == NADA) and (rasgos is None or f in rasgos)
             and not (LEJOS is not None and f in DE_SITIO and v > LEJOS + DE_SITIO[f])]
    v, n = np.unique(y, return_counts=True)
    if len(v) == 1 or not pares:
        return [(255, int(v[n.argmax()]), 0)]
    M = sparse.hstack([sparse.csc_matrix((X[:, f] == v).astype(np.float32)[:, None]) for f, v in pares], format="csc")
    a = DecisionTreeClassifier(max_leaf_nodes=hojas, min_samples_leaf=minimo, criterion="entropy", random_state=0).fit(M, y).tree_
    out = []

    def bajar(i):
        k = len(out); out.append(None)
        iz, de = a.children_left[i], a.children_right[i]
        gana = lambda j: int(v[a.value[j][0].argmax()])
        def igual(j):   # ¿todas las hojas dicen lo mismo?
            return {gana(j)} if a.children_left[j] < 0 else igual(a.children_left[j]) | igual(a.children_right[j])
        s = igual(i)
        if len(s) == 1:
            out[k] = (255, int(s.pop()), 0)
            return
        bajar(iz); d = len(out); bajar(de)
        f, x = pares[a.feature[i]]; out[k] = (f, int(x), d)
    bajar(0)
    return out


def caer(a, x):
    i = 0
    while a[i][0] != 255:
        i = a[i][2] if x[a[i][0]] == a[i][1] else i + 1
    return a[i][1]


def main():
    p = argparse.ArgumentParser()
    p.add_argument("idioma"); p.add_argument("lecturas"); p.add_argument("salida")
    p.add_argument("--probar"); p.add_argument("--hojas", type=int, help="200 por palabra; 1500 en el común"); p.add_argument("--minimo", type=int, default=2)
    p.add_argument("--excluir", default="", help="palabras que se quedan como están")
    p.add_argument("--comun", action="store_true", help="un solo árbol para todas las palabras")
    p.add_argument("--inicio", action="store_true", help="mirar también si la palabra siguiente empieza por vocal y si hay guion (ayuda en francés)")
    p.add_argument("--lejos", type=int, help="no distinguir sitios a más de tantas palabras del principio o del final: así lo aprendido en frases cortas vale en las largas")
    p.add_argument("--nivel", action="store_true", help="fuerte es la palabra con acento de frase: en español la referencia marca una sílaba de «para» o «desde» aunque las diga sin acento")
    a = p.parse_args()
    a.hojas = a.hojas or (1500 if a.comun else 200)
    global LEJOS, NIVEL
    LEJOS, NIVEL = a.lejos, a.nivel
    if a.idioma == "fr-CA": REBAJADO.add("0")
    plenas = PLENAS.get(a.idioma, ())
    D = list(leer(a.lecturas, plenas)); N = nuestras(a.idioma, D, os.path.dirname(os.path.abspath(a.salida)))
    cuenta, mal, fuerte = collections.Counter(), collections.Counter(), collections.Counter()
    casan = 0
    for (f, C, F), q in zip(D, N):
        W = [limpia(w) for c in C for w in c[0]]
        if not q: continue
        casan += 1
        for w, r, s in zip(W, F, q):
            cuenta[w] += 1; mal[w] += bool(r) != s; fuerte[w] += bool(r)
    fuera = set(a.excluir.split(","))
    # Las de vocal entera se deciden siempre, aunque ya las acentuemos bien.
    decide = sorted(w for w in cuenta if (mal[w] >= 4 and mal[w] >= 0.004 * cuenta[w] or w in plenas) and w not in fuera)
    print(f"{a.idioma}: {len(D)} frases, {casan} comparables; palabras {sum(cuenta.values())}, mal {100 * sum(mal.values()) / sum(cuenta.values()):.2f} %; deciden {len(decide)}")
    # Las palabras con contenido se miran por su clase, no una a una.
    listas = corpus_conversacion.LISTAS[a.idioma[:2]]
    contenido = {w.lower() for k in corpus_conversacion.CONTENIDO[a.idioma[:2]] for w in listas[k].split()}
    grupo = clases(a.idioma)
    vecinas = {w for w, n in cuenta.items() if n >= 25 and w not in contenido and (n >= 100 or grupo.get(w, 0) % 8 > 1)}
    R = Rasgos(a.idioma, sorted(vecinas | set(decide), key=lambda w: w.encode()))
    X, Y, G = collections.defaultdict(list), collections.defaultdict(list), collections.defaultdict(list)
    dec = set(decide)
    for g, ((f, C, F), q) in enumerate(zip(D, N)):
        if not q: continue
        i = 0
        for W, signo, sigue in C:
            cambia = [limpia(x) in dec for x in W]
            fuerte = [F[i + k] if c else q[i + k] for k, c in enumerate(cambia)]
            for k in (k for k, c in enumerate(cambia) if c):
                w = "" if a.comun else limpia(W[k])
                # Las de vocal entera dependen de si hay otra palabra fuerte en la frase.
                X[w].append(R.de(W, k, signo, sigue, cambia, fuerte)); Y[w].append(F[i + k]); G[w].append(g)
            i += len(W)
    arboles, m1, m2, total = {}, 0, 0, 0
    for w in sorted(X):
        x, y, g = np.array(X[w], np.int32), np.array(Y[w], np.int32), np.array(G[w])
        t = g % 5 == 0
        mira = set(range(len(RASGOS))) if a.comun or w in plenas else set(PROPIOS)
        mira = mira | {INICIO, GUION} if a.inicio else mira - {INICIO, GUION}
        if t.sum() and (~t).sum():
            b = ajustar(x[~t], y[~t], a.hojas, a.minimo, mira); e = sum(caer(b, r) != v for r, v in zip(x[t], y[t]))
            m1 += e; total += t.sum(); m2 += t.sum() - np.bincount(y[t]).max()
        arboles[w] = ajustar(x, y, a.hojas, a.minimo, mira)
    print(f"  apartadas: {100 * m1 / max(1, total):.2f} % mal de {total} (siempre igual: {100 * m2 / max(1, total):.2f} %)")
    # Solo hacen falta los números de las palabras que alguna prueba mira.
    pal = [None, None] + sorted(R.num, key=R.num.get)
    usadas = {pal[v] for b in arboles.values() for f, v, _ in b if f in DE_PALABRA and v > 1}
    orden = sorted(usadas | dec, key=lambda w: w.encode()); nuevo = {w: k + 2 for k, w in enumerate(orden)}
    nodos, raiz = [], {}
    for w in arboles:
        base = len(nodos)
        raiz.update((x, base) for x in ([w] if w else decide))
        for f, v, d in arboles[w]:
            nodos.append((f, nuevo[pal[v]] if f in DE_PALABRA and v > 1 else v, base + d if f != 255 else 0))
    assert len(nodos) < 65535
    b = bytearray(b"TFUE\x01") + len(orden).to_bytes(2, "little")
    for w in orden:
        t = w.encode(); b += bytes([len(t)]) + t + raiz.get(w, 65535).to_bytes(2, "little")
    b += len(nodos).to_bytes(2, "little")
    for f, v, d in nodos: b += bytes([f]) + int(v).to_bytes(2, "little") + int(d).to_bytes(2, "little")
    open(a.salida, "wb").write(b)
    print(f"  {len(orden)} palabras, {len(nodos)} nodos, {len(b)} bytes -> {a.salida}")
    if a.probar:
        for f in a.probar.split(","): probar(a.idioma, f, arboles, dec, R, os.path.dirname(os.path.abspath(a.salida)))


def probar(idioma, ruta, arboles, decide, R, tmp):
    D = list(leer(ruta, PLENAS.get(idioma, ()))); N = nuestras(idioma, D, tmp); antes = despues = tot = fa = fd = n = 0
    peor = collections.Counter()
    for (f, C, F), q in zip(D, N):
        if not q: continue
        n += 1; i = 0; sal = []
        for W, signo, sigue in C:
            cambia = [limpia(x) in decide for x in W]
            fuerte = [q[i + k] and not c for k, c in enumerate(cambia)]
            for k in (k for k, c in enumerate(cambia) if c):
                b = arboles.get(limpia(W[k])) or arboles[""]
                fuerte[k] = caer(b, R.de(W, k, signo, sigue, cambia, fuerte))
            sal += fuerte; i += len(W)
        W = [w for c in C for w in c[0]]
        tot += len(F); antes += sum(x != bool(y) for x, y in zip(q, F)); despues += sum(x != y for x, y in zip(sal, F))
        fa += q != [bool(y) for y in F]; fd += sal != F
        for w, x, y in zip(W, sal, F):
            if x != y: peor[(w, "falta" if y > x else "sobra")] += 1
    print(f"  prueba {os.path.basename(ruta)}: palabras mal {100 * antes / tot:.2f} -> {100 * despues / tot:.2f} %; frases {100 * fa / n:.1f} -> {100 * fd / n:.1f} %; quedan " + ", ".join(f"{w} {t} {k}" for (w, t), k in peor.most_common(25)))


if __name__ == "__main__":
    main()
