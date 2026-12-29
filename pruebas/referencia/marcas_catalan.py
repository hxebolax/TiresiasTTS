"""Timbre de la vocal tónica de las palabras catalanas según el Viccionari.

El Viccionari (https://ca.wiktionary.org) anota cada palabra con la plantilla
`ca-pron`: una marca dice cómo es la «e» o la «o» tónica en los tres grandes
dialectos. Aquí solo se leen esos datos, nada de su código:

    é ó  cerrada en todas partes          è ò  abierta en todas partes
    ê    abierta en central, neutra en balear, cerrada en valenciano
    ë    abierta en central y en balear, cerrada en valenciano
    ô    abierta en central y en balear, cerrada en valenciano

El volcado se baja de https://dumps.wikimedia.org/cawiktionary/ y va en
`adjuntos/diccionarios_libres/wikcionario_ca/`. Uso:

    python -I marcas_catalan.py volcado.xml.bz2 marcas.tsv

Después, `leer()` da un diccionario palabra → anotaciones y `clase()` el timbre.
"""
import bz2, collections, html, os, re, sys, unicodedata

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MARCAS = os.path.join(RAIZ, "adjuntos", "diccionarios_libres", "wikcionario_ca", "marcas.tsv")
CERRADA, ABIERTA, NEUTRA = 0, 1, 2
CLASE = {
    "ca-ES": dict(zip("éèêëóòô", (0, 1, 1, 1, 0, 1, 1))),
    "ca-ES-balear": dict(zip("éèêëóòô", (0, 1, 2, 1, 0, 1, 1))),
    "ca-ES-valencia": dict(zip("éèêëóòô", (0, 1, 0, 0, 0, 1, 0))),
}
# De lo particular a lo general: qué parámetros de la plantilla valen para cada variante.
PARAMETROS = {"ca-ES": ("centr", "or"), "ca-ES-balear": ("bal", "or"), "ca-ES-valencia": ("val", "occ")}
TILDES = "àèéêëíòóôú"
# Palabras que se escriben igual y tienen dos timbres: el del sentido más usado.
# Las que no están aquí llevan el de la primera anotación.
PREFERIDAS = dict(x.split() for x in """
    com ô|tot ó|molt ó|molta ó|molts ó|moltes ó|meu é|seu é|seus é|res ê|ets é|tens é|dos ó|sobre ó|sobres ó|millor ó|pitjor ó
    llavors ò|dona ò|dones ò|fora ò|cop ò|cops ò|deu è|poden ò|fos ó|mes é|mesos é|veu ê|sou ó|fem ê|ve é|fes é|cos ò|cossos ò
    set è|son ò|joc ò|posa ò|poses ò|feu ê|dolent é|honor ó|pena ë|penes ë|coll ò|deus ê|soc ó|fe ê|ves é|olor ó|color ó|valor ó
    net ê|neta ê|nets ê|netes ê|valent é|mor ò|tele è|so ò|pes ê|venen é|vens é|os ò|corb ò|corbs ò|premi è|segle é|segles é|cors ò|acer é
    do ò|dons ò|rossa ó|segui è|venda ê|ou ò|botes ò|bec é|cova ò|re ë|termes é|repte é|sec ê|revenja ë|coca ó|mons ó|pega ê
    penis è|test ë|golf ó|pobles ò|eh é""".replace("\n", "|").split("|") if x.strip())


def llana(s):
    """Sin tildes en las vocales; la cedilla y la diéresis se quedan."""
    d = unicodedata.normalize("NFD", s)
    return unicodedata.normalize("NFC", re.sub("(?<=[aeiou])[\u0300\u0301\u0302]", "", d)).replace("ë", "e")


def extraer(volcado, salida):
    titulo, texto, n = None, [], 0
    with open(salida, "w", encoding="utf-8", newline="\n") as f:
        for l in bz2.open(volcado, "rt", encoding="utf-8", errors="replace"):
            m = re.search(r"<title>(.*?)</title>", l)
            if m: titulo, texto = m[1], []; continue
            if ":" in (titulo or ":"): continue
            texto.append(l)
            if "</page>" not in l: continue
            for p in re.findall(r"\{\{ca-pron\b([^{}]*)\}\}", html.unescape("".join(texto))):
                f.write(f"{titulo}\t{re.sub(r'<!--.*?-->|[\s]+', ' ', p)}\n"); n += 1
    print(n, "anotaciones en", salida)


def leer(ruta=MARCAS):
    d = collections.defaultdict(list)
    for l in open(ruta, encoding="utf-8"):
        w, p = l.rstrip("\n").split("\t", 1)
        nombres, sueltos = {}, []
        for x in p.split("|")[1:]:
            m = re.match(r"\s*([\w-]+)\s*=(.*)$", x)
            if m: nombres[m[1]] = m[2].strip()
            else: sueltos.append(x.strip())
        d[w].append((sueltos, nombres))
    # Plurales que el Viccionari anota distinto que su singular, por descuido.
    for a, b in (("projectes", "projecte"), ("correctes", "correcte"), ("favors", "favor"), ("interiors", "interior")): d[a] = d[b]
    # Los nombres propios, también en minúsculas si no hay otra palabra igual.
    for w in [w for w in d if w[:1].isupper() and w.lower() not in d]: d[w.lower()] = d[w]
    return dict(d)


def por_escritura(w, pos):
    """Lo que vale cuando la anotación no dice nada: la tilde o la terminación."""
    c = w[pos]
    if c in "éèóò": return "ê" if c == "è" and re.fullmatch("s?", w[pos + 1:]) else c
    r = w[pos + 1:]
    if c == "e":
        if re.match("[^aeiouàèéíòóú]*[iu]", r) and not re.match("[iu]", r): return "è"
        if re.match("(l[^l]|l·l|l$|ls$)", r): return "è"
        if re.fullmatch("nts?|r[ae]?s?", r): return "é"
        if re.match("r[dfjlnrstxyz]", r): return "è"
        if re.fullmatch("sos|sa|ses|t[ae]?s?", r): return "ê"
    if c == "o":
        if re.match("i(?!x)|u|[^aeiouàèéíòóú]+[iu]|r[ft]s?$", r): return "ò"
        if re.fullmatch("ma|mes|r[ae]?s?|rmes?", r): return "ó"
    return None


def clases(anotaciones, w, pos, variante):
    """Timbres posibles de la vocal tónica `w[pos]`, por orden de anotación."""
    r = []
    if not 0 <= pos < len(w): return r
    if w in PREFERIDAS: return [CLASE[variante][PREFERIDAS[w]]]
    for sueltos, nombres in anotaciones:
        v = next((nombres[k] for k in PARAMETROS[variante] if nombres.get(k)), None)
        if v is None: v = sueltos[0] if sueltos else ""
        if v == "-": continue
        if v.startswith("/"):
            m = re.search("ˈ[^aeiouəɛɔ]*([aeiouəɛɔ])", v)
            k = {"e": 0, "o": 0, "ɛ": 1, "ɔ": 1, "ə": 2}.get(m[1]) if m else None
            if k is not None and (m[1] in "eɛə") == (w[pos] in "eèé"): r.append(k)
            continue
        partes = [x.strip() for x in v.split(",")]
        marca = next((x for x in partes if re.fullmatch("[éèêëóòô]", x)), None)
        if marca is None:
            # La palabra reescrita: vale la última tilde.
            t = w
            for x in partes:
                if ":" in x or not re.search(f"[{TILDES}]", x): continue
                limpio = x.rstrip("+-")
                if len(x) >= len(w) / 2 and not x.endswith(("+", "-")): t = x
                else: t = t.replace(llana(limpio), limpio, 1)
            k = max((t.rfind(q) for q in TILDES), default=-1)
            if t != w and k >= 0 and len(t) - k == len(w) - pos and not any(x.endswith("+") for x in partes): marca = t[k]
            else: marca = por_escritura(w, pos)
        if marca in CLASE[variante] and (marca in "éèêë") == (w[pos] in "eèé"): r.append(CLASE[variante][marca])
    return list(dict.fromkeys(r))


def verbos(D):
    """Formas en -em, -eu, -arem, -areu… de los infinitivos: el Viccionari no las anota y siguen todas la misma regla (ê)."""
    r = set()
    for w, an in D.items():
        if not re.fullmatch("[a-zç·ïü]+(ar|re|er|ir)", w) or not any(n.get("tipus") == "inf" for _, n in an): continue
        b = w[:-2]
        if w.endswith("ar"):
            c = re.sub("c$", "qu", b); c = re.sub("g$", "gu", c); c = re.sub("ç$", "c", c); c = re.sub("j$", "g", c); c = re.sub("qu?u$", "qü", c) if w.endswith("quar") else c
            r |= {c + "em", c + "eu", w + "em", w + "eu"}
        elif w.endswith("ir"): r |= {w + "em", w + "eu"}
        elif w.endswith("re"): r |= {b + "em", b + "eu", b + "rem", b + "reu"} if b[-1] not in "u" else {b + "rem", b + "reu"}
    return {w for w in r if w not in D and not re.search("[^c]qu?u[^ei]|(.)\\1em", w)}


if __name__ == "__main__":
    extraer(sys.argv[1], sys.argv[2])
