"""Compara la pronunciación de Tiresias con la de un diccionario libre.

Uso: python pruebas/pronunciacion.py ca-ES [--lista a>ɛ] [-n 25] [--palabras fichero]

El diccionario es WikiPron (pronunciaciones del Wikcionario), en
`adjuntos/diccionarios_libres/wikipron`. No forma parte del proyecto: solo
sirve para encontrar palabras que las reglas leen mal.

Para cada palabra se elige la transcripción más parecida de las que da el
diccionario (recoge varios dialectos y grados de detalle) y se cuentan los
cambios que se repiten: «ɛ>e 120» quiere decir que 120 veces el diccionario
dice «ɛ» donde Tiresias dice «e». Con `--lista ɛ>e` se ven esas palabras.

Las dos transcripciones se reducen antes a los mismos símbolos, porque hay
detalles que uno escribe y el otro no (dentales, nasalidad leve, alargamiento).
"""
import argparse, collections, os, subprocess, sys, tempfile, unicodedata

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)
DICC = os.path.join(RAIZ, "adjuntos", "diccionarios_libres", "wikipron")
CLI = os.environ.get("TIRESIAS_CLI", os.path.join(RAIZ, "target", "release", "tiresias-cli.exe"))

FICHEROS = {
    "ca": ["cat_latn_narrow", "cat_latn_broad"], "gl": ["glg_latn_narrow", "glg_latn_broad"],
    "eu": ["eus_latn_broad", "eus_latn_narrow"], "pt-PT": ["por_latn_po_broad_filtered"],
    "pt-BR": ["por_latn_bz_broad_filtered"], "fr": ["fra_latn_broad_filtered"], "it": ["ita_latn_broad_filtered"],
    "de": ["deu_latn_broad_filtered"], "en-US": ["eng_latn_us_broad_filtered"], "en-GB": ["eng_latn_uk_broad_filtered"],
    "es": ["spa_latn_ca_broad_filtered"], "fi": ["fin_latn_broad"],
}

# Símbolos que se consideran el mismo en todos los idiomas.
COMUN = {"g": "ɡ", "ɫ": "l", "ʀ": "ʁ", "ɱ": "m", "ʔ": "", "‿": "", ".": "", "ˈ": "", "ˌ": "", "ɑ̃": "ɑ̃", "ɐ̯": "ɐ",
         "ʲ": "", "(": "", ")": "", "‑": "", "-": ""}
POR_IDIOMA = {
    "ca": {"ʌ": "ə", "ɐ": "ə", "β": "b", "ð": "d", "ɣ": "ɡ", "a̝": "a", "ʋ": "v", "ʉ": "u", "ʝ": "j", "ɕ": "ʃ", "ʑ": "ʒ"},
    "gl": {"ʌ": "a", "ɐ": "a", "ʊ": "o", "ɪ": "e", "β": "b", "ð": "d", "ɣ": "ɡ", "a̝": "a", "ʝ": "ʎ", "ʒ": "ʃ"},
    "eu": {"β": "b", "ð": "d", "ɣ": "ɡ", "s̻": "s", "s̺": "s", "ʝ": "j", "ɟ": "j", "ɕ": "ʃ", "ʂ": "ʃ"},
    "es": {"β": "b", "ð": "d", "ɣ": "ɡ", "ʝ": "ʝ", "ʎ": "ʝ"},
    "pt-PT": {"ʌ": "ɐ", "ə": "ɨ", "β": "b", "ð": "d", "ɣ": "ɡ", "r": "ʁ"},
    "pt-BR": {"ʌ": "ɐ", "β": "b", "ð": "d", "ɣ": "ɡ", "x": "ʁ", "h": "ʁ", "χ": "ʁ", "ɦ": "ʁ", "ɹ": "ɾ"},
    "it": {"ɾ": "r"},
    "de": {"ʌ": "a", "r": "ʁ", "ɐ": "ɐ", "ɾ": "ʁ"},
    "fr": {"r": "ʁ", "œ̃": "ɛ̃", "ɑ": "a"},
    "en-US": {"ʌ": "ə", "ɝ": "əɹ", "ɚ": "əɹ", "ɜ": "ə", "r": "ɹ", "ɾ": "t", "ɒ": "ɑ", "ɔ": "ɑ"},
    "en-GB": {"ʌ": "ə", "ɝ": "ə", "ɚ": "ə", "ɜ": "ə", "r": "ɹ", "ɾ": "t", "ɑ": "ɑ", "ɹ": "ɹ"},
}
# Diacríticos que no cambian de fonema: dental, laminal, nasalidad leve, semivocal, sorda...
QUITAR = set("\u032a\u033a\u033b\u031e\u031f\u0320\u0324\u0325\u0329\u032f\u0330\u031d\u0339\u031c\u0306\u02d1\u02de\u0361\u035c\u02bc\u0318\u0319\u032c\u0308\u033d\u02b0\u02b7\u02e0\u02e4")


def reducir(t, idioma, nasal):
    """Transcripción → lista de símbolos comparables."""
    t = unicodedata.normalize("NFD", t)
    out = []
    propio = {**COMUN, **POR_IDIOMA.get(idioma, POR_IDIOMA.get(idioma[:2], {}))}
    for c in t:
        if c == "\u0303":  # nasalidad: solo cuenta donde distingue palabras
            if nasal and out: out[-1] += c
            continue
        if c in QUITAR or c.isspace(): continue
        if c in ("ː", ":"):
            if out and idioma[:2] == "fi": out.append(out[-1])
            continue
        if unicodedata.combining(c): continue
        out.append(c)
    # Semivocales escritas como vocales y al revés.
    res = []
    for c in out:
        c = propio.get(c, c)
        for x in ([c] if "\u0303" in c else list(c)):
            res.append({"i̯": "j", "u̯": "w"}.get(x, x))
    return res


def distancia(a, b):
    """Distancia de edición con su camino: lista de cambios (de, a)."""
    n, m = len(a), len(b)
    D = [[0] * (m + 1) for _ in range(n + 1)]
    for i in range(1, n + 1): D[i][0] = i
    for j in range(1, m + 1): D[0][j] = j
    VOC = set("aeiouəɛɔɐɨæɑøœyɪʊʌɒ")
    def coste(x, y):
        if x == y: return 0
        # Vocal con vocal o consonante con consonante antes que mezclarlas.
        return 1 if (x[0] in VOC) == (y[0] in VOC) or {x, y} in ({"i", "j"}, {"u", "w"}, {"o", "w"}, {"e", "j"}) else 1.6
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            D[i][j] = min(D[i - 1][j - 1] + coste(a[i - 1], b[j - 1]), D[i - 1][j] + 1, D[i][j - 1] + 1)
    i, j, C = n, m, []
    while i or j:
        if i and j and D[i][j] == D[i - 1][j - 1] + coste(a[i - 1], b[j - 1]):
            if a[i - 1] != b[j - 1]: C.append((a[i - 1], b[j - 1]))
            i -= 1; j -= 1
        elif i and D[i][j] == D[i - 1][j] + 1: C.append((a[i - 1], "–")); i -= 1
        else: C.append(("–", b[j - 1])); j -= 1
    return len(C), C[::-1]


def leer_tiresias(palabras, idioma):
    """Fonemas de Tiresias para cada palabra."""
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, "p.txt")
        open(f, "w", encoding="utf-8", newline="\n").write("\n".join(p + "." for p in palabras) + "\n")
        r = subprocess.run([CLI, "-i", idioma, "--fonemas", "-f", f], capture_output=True)
    L = r.stdout.decode("utf-8").splitlines()
    if len(L) != len(palabras): raise SystemExit(f"{len(L)} líneas para {len(palabras)} palabras: {r.stderr.decode('utf-8')[:300]}")
    return [x.split("  [")[0] for x in L]


def diccionario(idioma):
    D = collections.defaultdict(list)
    for clave in (idioma, idioma[:5], idioma[:2]):
        if clave in FICHEROS: break
    for f in FICHEROS[clave]:
        for l in open(os.path.join(DICC, f + ".tsv"), encoding="utf-8"):
            p, _, t = l.rstrip("\n").partition("\t")
            p = unicodedata.normalize("NFC", p)
            if t and all(c.isalpha() or c in "·'’-" for c in p) and len(p) > 1 and not p[-1] in "-'’" and not p[0] in "-'’":
                if t not in D[p]: D[p].append(t)
    return D


def variantes(idioma, L):
    """Pronunciaciones del dialecto que toca, de las varias que da el diccionario."""
    if not idioma.startswith("ca"): return L
    if idioma.endswith("valencia"): return [t for t in L if "ə" not in t.split()] or L
    # Las palabras sin vocales átonas que se reduzcan son iguales en todas partes.
    return [t for t in L if "ə" in t.split()] or L


def main():
    q = argparse.ArgumentParser()
    q.add_argument("idioma"); q.add_argument("--lista"); q.add_argument("-n", type=int, default=28)
    q.add_argument("--minusculas", action="store_true", help="deja fuera los nombres propios")
    q.add_argument("--palabras", help="solo las palabras de este fichero (frecuentes, por ejemplo)")
    a = q.parse_args()
    D = diccionario(a.idioma)
    P = [p for p in D if not (a.minusculas and p[:1].isupper())]
    if a.palabras:
        S = {w.strip().lower() for w in open(a.palabras, encoding="utf-8")}
        P = [p for p in P if p.lower() in S]
    T = leer_tiresias(P, a.idioma)
    nasal = a.idioma[:2] in ("pt", "fr")
    cuenta, ej = collections.Counter(), collections.defaultdict(list)
    bien = sonidos = fallos = 0
    for p, t in zip(P, T):
        x = reducir(t, a.idioma, nasal)
        mejor = None
        for r in variantes(a.idioma, D[p]):
            y = reducir(r, a.idioma, nasal)
            if not mejor or mejor[0]:
                d = distancia(y, x)
                if mejor is None or d[0] < mejor[0]: mejor = (d[0], d[1], r, len(y))
        bien += mejor[0] == 0; sonidos += mejor[3]; fallos += mejor[0]
        for c in mejor[1]:
            k = f"{c[0]}>{c[1]}"
            cuenta[k] += 1; ej[k].append((p, t, mejor[2]))
    print(f"{a.idioma}: {len(P)} palabras, iguales {100 * bien / len(P):.1f} %, sonidos distintos {100 * fallos / max(1, sonidos):.2f} %")
    if a.lista:
        import random
        L = ej[a.lista]; random.Random(1).shuffle(L)
        for p, t, r in L[:a.n]: print(f"  {p}: Tiresias {t}  ·  diccionario {r}")
        return
    for k, n in cuenta.most_common(a.n):
        print(f"  {k}  {n}: " + ", ".join(p for p, _, _ in ej[k][:: max(1, len(ej[k]) // 6)][:6]))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
