"""Compara cómo dicen las mismas frases Tiresias y la voz de referencia.

Uso: IDIOMA=0x10000,en-US python comparar_frases.py frases.txt [--cuantas 60] [--palabra to] [--salida f.tsv]
         [--guardar lecturas.tsv] [--lecturas a.tsv,b.tsv]

`comparar_fonemas.py` mira palabras sueltas; aquí se ve lo que cambia dentro
de una frase: formas débiles («to», «and»), enlaces («les enfants») y uniones.
Cada signo de la referencia se pasa a fonema de Tiresias con las tablas de
`entrenar_lectura.py`, así que las dos lecturas se comparan signo a signo. Solo
se usan frases sin cifras ni abreviaturas, para que las palabras casen.

`--guardar` escribe cada frase y, tras un tabulador, los signos con que la lee
la referencia: es lo que pide `entrenar_fuerza.py`. Con `--lecturas` se comparan
las frases de esos ficheros sin volver a preguntar a la referencia, que es lo
más lento: sirve para repetir la comparación tras cada cambio del motor.

En español y en finés la referencia deja marcada una sílaba en las palabras que
dice sin acento de frase («para», «desde», «tämä»). Suenan como las nuestras,
que no la llevan, y aquí cuentan como iguales.
"""
import argparse, collections, os, re, sys, unicodedata

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import comparar_fonemas as cf  # noqa: E402
import entrenar_lectura as el  # noqa: E402

RAIZ = os.path.dirname(os.path.dirname(AQUI))


def tabla_afi():
    t = open(os.path.join(RAIZ, "nucleo", "src", "fonemas.rs"), encoding="utf-8").read()
    t = t[t.index("pub fn afi"):]; t = t[:t.index("    }\n")]
    return {a: re.sub(r"\\u\{([0-9a-f]+)\}", lambda m: chr(int(m[1], 16)), b) for a, b in re.findall(r'Fon::(\w+) => "([^"]*)"', t)}


def escribir(signos, mapa, afi, fon):
    """Signos de la referencia [(signo, acento)] como los escribe el programa de Tiresias."""
    out, previo = "", None
    for s, a in signos:
        if s == previo and "'" not in mapa[s] and s != "N":  # doble («notte»): un solo sonido largo
            out += "ː"; previo = None
            continue
        previo = s
        for x in mapa[s].split():
            n, m = el.partir(x, fon)
            ac = a if "'" in m else 2 if "2" in m else 0
            out += {1: "ˈ", 2: "ˌ"}.get(ac, "") + afi[n] + ("\u0303" if "~" in m else "") + ("ː" if ":" in m else "")
    return unicodedata.normalize("NFC", out)


def referencia(frases, codigo):
    """Los signos con que la voz de referencia lee cada frase."""
    import subprocess, tempfile
    from concurrent.futures import ThreadPoolExecutor
    import quiebres as Q
    exe = Q.fonemas_exe(codigo)
    def pedir(L):
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "p.txt")
            open(f, "wb").write(b"\n".join(x.encode("cp1252") for x in L) + b"\n")
            r = subprocess.run([exe, codigo, f], capture_output=True)
        return r.stdout.decode("cp1252", "replace").splitlines()
    def uno(k):
        L = frases[k:k + 60]; r = pedir(L)
        # Si alguna frase no contesta, las demás quedarían corridas: se piden sueltas.
        return r if len(r) == len(L) else [" ".join(pedir([x])) for x in L]
    with ThreadPoolExecutor(cf.PROCESOS) as ex: return [x for t in ex.map(uno, range(0, len(frases), 60)) for x in t]


def leer(frases, codigo, idioma, signos=None):
    """Por frase: palabras escritas, las de la referencia (con su nivel de acento) y las nuestras.
    `signos`: lo que dijo la referencia, si ya se sabe."""
    mapa = el.MAPA.get(idioma, el.MAPA.get(idioma[:2])); afi, fon = tabla_afi(), el.fonemas_rust()
    import subprocess, tempfile
    R = signos or referencia(frases, codigo)
    out = []
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, "p.txt")
        open(f, "w", encoding="utf-8", newline="\n").write("\n".join(frases) + "\n")
        r = subprocess.run([cf.CLI, "-i", idioma, "--fonemas", "--por-linea", "-f", f], capture_output=True)
    T = r.stdout.decode("utf-8").splitlines()
    for f, r, t in zip(frases, R, T):
        W = re.findall(r"[^\W\d_]+(?:['’\-][^\W\d_]+)*'?", f)
        G = [(int(m[1]) if m[1] and m[1] != "00" else -1 if m[1] else 1, m[2]) for m in re.finditer(r"(?:`(\d+) ?)?`\[(.*?)\]", r)]
        S = []
        for n, g in G:
            s = el.trocear("`[" + g + "]")
            S.append((n, escribir(s, mapa, afi, fon) if all(x in mapa for x, _ in s) else "?"))
        N = [unicodedata.normalize("NFC", x) for x in t.replace("|", " ").split()]
        out.append((f, W, S, N))
    return out


def sin_nivel(S, idioma):
    """Lecturas de la referencia tal como suenan. En español y en finés apunta el acento de las palabras de
    nivel 00 («para» [1pa0ra], «on» [1on]), que dice sin él, como nosotros."""
    debil = idioma[:2] in ("es", "ca", "fi")
    return [r.replace("ˈ", "") if debil and n == -1 else r for n, r in S]


IDIOMA = os.environ.get("IDIOMA", "").split(",")[-1]
CATALAN = IDIOMA[:2] == "ca"


def se_iguala(idioma):
    """Si las lecturas de ese idioma se pasan por `igualar_es` antes de compararlas."""
    return idioma[:2] in ("es", "ca") or idioma == "fr-CA"


def igualar_es(x):
    """La referencia no apunta los alófonos del español ni del catalán («lado» con d suave, «un vaso» con eme); se quitan para comparar."""
    x = x.translate(str.maketrans({"β": "b", "ð": "d", "ɣ": "g", "z": "s", "ŋ": "n"}))
    # Reloq-C no apunta en el francés de Canadá las vocales largas ni la neutra («de» [dœ]).
    if IDIOMA == "fr-CA": return x.replace("ː", "").replace("œ", "ə")
    if CATALAN: x = re.sub(r"[mnɲ](?=[ʎʃʒ])", "n", x)
    return re.sub(r"[mn](?=[pbmfvtdkgsθxlrʝdnɲ]|$)", "n", x if CATALAN else x.replace("dʒ", "ʝ"))


def iguales_unidas(S, N, grupo=False):
    """Qué palabras nuestras (N) suenan como en la referencia cuando ella junta las pequeñas con la siguiente
    («la casa» [lA.1ka.zA]): se casan los sonidos de la frase entera y vale la palabra que casa sin dejarse ninguno.
    Con `grupo`, además, en qué grupo de la referencia cae su sílaba tónica (`None` si no lleva)."""
    import difflib
    def trozos(L):
        T, d = [], []
        for k, w in enumerate(L):
            for s in re.findall("[ˈˌ]*.", w): T.append(s); d.append(k)
        # Las marcas van en su sitio: se iguala la frase entera sin ellas y se vuelven a poner.
        limpia = igualar_es("".join(s[-1] for s in T))
        return ([s[:-1] + c for s, c in zip(T, limpia)] if len(limpia) == len(T) else T), d
    (a, g), (b, d) = trozos(S), trozos(N)
    casa = [None] * len(b)
    for m in difflib.SequenceMatcher(None, a, b, autojunk=False).get_matching_blocks():
        for k in range(m.size): casa[m.b + k] = m.a + k
    out, donde = [], []
    for w in range(len(N)):
        K = [k for k in range(len(b)) if d[k] == w]; J = [casa[k] for k in K]
        out.append(bool(J) and None not in J and J[-1] - J[0] == len(J) - 1)
        donde.append(next((g[casa[k]] for k in K if b[k][0] == "ˈ" and casa[k] is not None), None))
    return (out, donde) if grupo else out


def main():
    q = argparse.ArgumentParser()
    q.add_argument("frases", nargs="?"); q.add_argument("--cuantas", type=int, default=50)
    q.add_argument("--palabra"); q.add_argument("--salida"); q.add_argument("-n", type=int, default=6000)
    q.add_argument("--guardar", help="escribe «frase, tabulador, signos de la referencia»")
    q.add_argument("--lecturas", help="ficheros guardados con --guardar, separados por comas, en lugar de preguntar a la referencia")
    a = q.parse_args()
    codigo, idioma = os.environ.get("IDIOMA", "0x10000,en-US").split(",")
    F, dichas = [], {}
    lineas = (l for f in (a.lecturas.split(",") if a.lecturas else [a.frases]) for l in open(f, encoding="utf-8"))
    for l in lineas:
        l, _, signos = l.rstrip("\n").partition("\t")
        l = unicodedata.normalize("NFC", l.strip())
        if not l or l in dichas or re.search(r"[\d/@#&%$€=+*_<>\[\]{}|\\]", l) or re.search(r"\b\w{1,4}\.(?!$)", l): continue
        try: l.encode("cp1252")
        except UnicodeEncodeError: continue
        F.append(l); dichas[l] = signos
        if len(F) >= a.n and not a.lecturas: break
    signos = [dichas[f] for f in F] if a.lecturas else referencia(F, codigo)
    if a.guardar:
        with open(a.guardar, "w", encoding="utf-8", newline="\n") as h:
            for f, s in zip(F, signos): h.write(f + "\t" + s + "\n")
    R = leer(F, codigo, idioma, signos)
    tot = ig = casan = frases_ig = 0
    dif, ej = collections.Counter(), {}
    formas = collections.defaultdict(collections.Counter)
    for f, W, S, N in R:
        if len(S) != len(N) or len(W) != len(S): continue
        casan += 1; bien = True
        if se_iguala(idioma): S = [(n, igualar_es(r)) for n, r in S]; N = [igualar_es(x) for x in N]
        # Sin acento de frase, la sílaba marcada no suena distinta.
        if idioma[:2] in ("es", "ca", "fi"): S = [(n, r.replace("ˈ", "") if n == -1 else r) for n, r in S]
        for k, (w, (n, r), t) in enumerate(zip(W, S, N)):
            tot += 1; w = w.lower()
            sig = S[k + 1][1].strip("ˈˌ")[:1] if k + 1 < len(S) else "."
            formas[w][(r, t, sig)] += 1
            if r == t: ig += 1
            else: dif[(w, r, t)] += 1; ej.setdefault((w, r, t), f); bien = False
        frases_ig += bien
    print(f"{idioma}: {len(R)} frases, {casan} con las mismas palabras; iguales {100 * ig / max(1, tot):.1f} % de las palabras y {100 * frases_ig / max(1, casan):.1f} % de las frases")
    if a.palabra:
        c = collections.defaultdict(collections.Counter)
        for (r, t, s), n in formas[a.palabra].items(): c[(r, t)][s] += n
        for (r, t), s in sorted(c.items(), key=lambda x: -sum(x[1].values())): print(f"  {r} | {t}: {sum(s.values())}  ante {' '.join(f'{x}:{n}' for x, n in s.most_common(25))}")
        return
    for (w, r, t), n in dif.most_common(a.cuantas): print(f"  {w}: {r} | {t}  ×{n}  {ej[(w, r, t)][:70]}")
    if a.salida:
        with open(a.salida, "w", encoding="utf-8", newline="\n") as h:
            for f, W, S, N in R: h.write(f + "\t" + " ".join(r for _, r in S) + "\t" + " ".join(N) + "\n")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
