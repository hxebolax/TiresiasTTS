"""Palabras que se escriben igual y no suenan igual.

Uso (para revisarlas): python homografos.py pt-BR [n]

«O jogo» lleva la o cerrada y «eu jogo» la lleva abierta; «the record» se
acentúa al principio y «to record» al final; «der Weg» tiene la e larga y
«weg» no. La voz de referencia lo decide por la palabra de delante, aunque a
veces de forma mecánica («o importa» con o cerrada) o con la lectura menos
corriente si la palabra va sola («Überschrift», «capito»).

Este programa mira las lecturas que guardó `leer_contextos.py` y decide, con
reglas nuestras y con las transcripciones libres de WikiPron, cuál es la buena
en cada caso. `entrenar_lectura.py` lo usa para dos cosas:

- `corregir`: palabras con una sola lectura buena que no es la que da la
  referencia a la palabra suelta.
- `otras`: palabras con dos lecturas. Tipo 0: la corriente es la del nombre y
  la otra es la del verbo. Tipo 1: al revés. Tipo 2: la otra es la que toma
  cuando no abre la frase. Cuál toca lo decide `nucleo/src/idiomas`.
"""
import collections, os, re, sys

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(os.path.dirname(AQUI))
LECTURAS = os.path.join(RAIZ, "entorno", "referencia", "lecturas")
LIBRES = os.path.join(RAIZ, "adjuntos", "diccionarios_libres")


def limpia(x):
    return re.sub(r"`\d* ?|[\[\]]", "", x).strip(" .")


def leidas(idioma):
    """Palabra → (uso, lectura suelta, tras artículo, tras pronombre)."""
    iso = {}
    for l in open(os.path.join(LECTURAS, idioma + ".tsv"), encoding="utf-8"):
        w, f, r = l.rstrip("\n").split("\t"); iso[w] = (int(f), limpia(r))
    out = {}
    ruta = os.path.join(LECTURAS, idioma + ".ctx.tsv")
    if os.path.exists(ruta):
        for l in open(ruta, encoding="utf-8"):
            w, a, b = l.rstrip("\n").split("\t"); a, b = limpia(a), limpia(b)
            if w in iso and a: out[w] = (*iso[w], a, b or a)
    return iso, out


def wikipron(fichero):
    W = collections.defaultdict(list)
    for l in open(os.path.join(LIBRES, "wikipron", fichero), encoding="utf-8"):
        w, p = l.rstrip("\n").split("\t"); W[w].append(p)
    return W


# ---------------------------------------------------------------- Portugués del Brasil
PT_FIJAS = {
    # una sola lectura: abierta (a) o cerrada (c)
    "percebe": "a", "percebem": "a", "surpreso": "c", "esse": "c", "esses": "c", "este": "c", "estes": "c", "pelo": "c", "pela": "c",
    "pelos": "c", "pelas": "c", "medo": "c", "boca": "c", "perca": "c", "fresco": "c", "fresca": "c", "frescas": "c", "ovo": "c", "lobo": "c",
    "peça": "a", "peças": "a", "impeça": "a", "meça": "a", "começa": "a", "impeço": "a", "peço": "a", "inveja": "a", "gera": "a",
    "enche": "c", "chega": "c", "chego": "c", "chegue": "c", "chegam": "c", "chegas": "c", "fecha": "c", "fecho": "c", "feche": "c", "fecham": "c",
    "aconselho": "c", "aconselha": "c", "melhore": "a", "piore": "a", "incomodo": "a", "deixa": "c",
    "mexa": "c", "mexo": "c", "mexe": "a", "mexem": "a", "vera": "a", "nicole": "a", "charlotte": "a", "lola": "a", "simone": "c", "ramona": "c",
    "fezes": "a", "feras": "a", "metas": "a", "esferas": "a", "marionetes": "a", "tapetes": "c", "bilhetes": "c", "foguetes": "c", "sorvetes": "c",
    "bochechas": "c", "cebolas": "c", "cervejas": "c", "boxeador": "c", "omega": "c", "ômega": "c", "sera": "c", "podre": "c", "podres": "c",
    "sofre": "a", "sofrem": "a", "corre": "a", "correm": "a", "obteve": "c", "esteve": "c", "teve": "c", "manteve": "c", "conteve": "c", "deteve": "c",
    "transtorno": "c", "morto": "c", "mortos": "a", "posto": "c", "postos": "a", "tortas": "a", "moscas": "c", "gotas": "c", "bolhas": "c",
    "telefone": "c", "telefones": "c", "controles": "c", "controlo": "c", "suporte": "a", "suportes": "a", "esquerda": "c", "esquerdas": "c",
    "portuguese": "c", "terças": "c", "poltrona": "c", "coxas": "c", "secas": "c", "gordas": "c", "bocas": "c", "moças": "c", "fofa": "c",
    "tola": "c", "tolas": "c", "doces": "c", "doce": "c", "fones": "c", "zonas": "c", "sintomas": "c", "idiomas": "c", "idioma": "c",
    "arredores": "a", "maiores": "a", "menores": "a", "melhores": "a", "piores": "a", "suores": "a",
    "acerca": "c", "cercas": "c", "zebra": "c", "zebras": "c", "travessa": "a", "descontrole": "c", "seda": "c", "sedas": "c", "contrapeso": "c",
    "severa": "a", "severas": "a", "sincera": "a", "sinceras": "a", "exploda": "a", "eureka": "a", "terço": "c",
    # dos lecturas; la corriente es la del verbo
    "gosto": "v", "aposto": "v", "sossego": "n", "rogo": "v",
}
# Verbos en -ar que cierran la vocal tónica.
PT_CERRADOS = re.compile(r"(eja|ejo|eje|ejam|ejem|ejas|elha|elho|elhe|elham|elhem|enha|enho|oa|oo|oe|oam|eia|eio)$")
PT_NASAL = re.compile(r"[eo](m|n|nh)[aeo]s?m?$")
PT_FORTES = re.compile(r"(tiv|estiv|fiz|quis|pud|soub|diss|houv|troux|vi|coub|pus|puse|quise|fize|der)esse")


def pt_calidad(w, B, P, voc):
    """'a' abierta, 'c' cerrada, 'n' nombre cerrado y verbo abierto, 'v' lo mismo con el verbo de costumbre."""
    if w in PT_FIJAS: return PT_FIJAS[w]
    if PT_NASAL.search(w): return "c"
    for v in (w, w[:-1] if w.endswith("s") else w, w[:-2] if w.endswith("es") else w):
        p = B.get(v) or P.get(v)
        if not p: continue
        ab, ce = any(re.search("[ɛɔ]", q) for q in p), any(not re.search("[ɛɔ]", q) for q in p)
        if ab and ce:
            if v == w: return "n"
            continue
        return "a" if ab else "c"
    if re.search(r"(or|es)es$", w) or w.endswith("ês"): return "c"
    if re.search(r"[eo]ss[e]s?m?$|[e]sse(mos)?$", w) and not PT_FORTES.search(w) and (w[:-4] + "er" in voc or w[:-3] + "r" in voc): return "c"
    if re.search(r"eç(a|as|am|o)$", w): return "c"
    if PT_CERRADOS.search(w): return "c"
    raiz = re.sub(r"(am|em|as|es|os|a|e|o)$", "", w)
    inf = lambda t: any(x + t in voc for x in {raiz, re.sub("qu$", "c", raiz), re.sub("gu$", "g", raiz), re.sub("c$", "ç", raiz), re.sub("g$", "gu", raiz),
                                              re.sub("j$", "g", raiz), re.sub("ç$", "c", raiz)})
    fin = w[len(raiz):][:1]
    if inf("er"): return "a" if fin == "e" else "c"
    if inf("ir"): return "a" if fin == "e" else "c"
    if inf("ar"): return "a"
    return "c"


def pt():
    iso, ctx = leidas("pt-BR")
    B = collections.defaultdict(list); P = collections.defaultdict(list)
    for D, f in ((B, "por_latn_bz_broad_filtered.tsv"), (P, "por_latn_po_broad_filtered.tsv")):
        for w, p in wikipron(f).items(): D[w.lower()] += p
    voc = {l.split()[0] for l in open(os.path.join(LIBRES, "frecuencias", "pt_br_50k.txt"), encoding="utf-8")} | set(iso)
    corregir, otras, clase = {}, [], {}
    abiertas = lambda x: len(re.findall(r"1[^.]*?[Ec]", x))
    for w, (f, r, a, b) in ctx.items():
        if a == b == r: continue
        F = sorted({a, b, r}, key=abiertas)
        c, o = F[0], F[-1]
        if abiertas(c) == abiertas(o): continue
        k = pt_calidad(w, B, P, voc); clase[w] = k
        buena = o if k in "av" else c
        if buena != r: corregir[w] = buena
        if k == "n": otras.append((w, 0, o))
        elif k == "v": otras.append((w, 1, c))
    return corregir, otras, clase, ctx


# ---------------------------------------------------------------- Alemán
DE_SUELTA = set("""cia heroin älteste ältester ältesten überlebens überlieferung überlieferungen überfordern unterbinden hinterlegen vollbringen
 überlisten überlaufen umzingeln überprüfen unterrichten übersetzer übersetzers übersetzern übersetzerin unterstützer unterstützern vollstrecker
 überträger überwältiger übertrager übertragbarkeit de james iv vi ii forrest überreagieren""".split())
DE_NOMBRE = {"missbrauch", "überfall", "legende", "legenden", "kaserne", "laterne", "untertitelung", "untertiteln"}
DE_DOS = {"weg", "sucht", "misstrauen", "missfallen", "unterschieden"}
# Nombres sacados de un verbo de prefijo átono («der Übersetzer»): se acentúan como él, salvo estos.
DE_AGENTE = re.compile(r"^(über|unter|hinter|um|voll)\w*(er|ers|ern|erin|erinnen|erung|ungen|elung|schaft|theit)$")
DE_PREFIJO = re.compile(r"^(überläufer|überflieger|überdauer|übervater|überzieher|unterkörper|unterkleider|unterkiefer|unterhändler|untermieter|"
                        r"unterordner|unterfenster|unterlager|hinterzimmer|hinterlader|umsteiger|untertitelung|unterseeboot|unterhund)")
DE_SIGUE = set("""davon darüber daran darauf darin davor daraus dadurch dahinter daneben darunter dazwischen""".split())


def de():
    iso, ctx = leidas("de-DE")
    M, m = set(), set()
    for w in wikipron("deu_latn_broad_filtered.tsv"): (M if w[0].isupper() else m).add(w.lower())
    corregir, otras, clase = {}, [], {}
    for w, (f, r, a, b) in ctx.items():
        if a == r: continue
        if w in DE_SIGUE: otras.append((w, 2, a)); clase[w] = "s"
        elif w in DE_DOS: otras.append((w, 1, a)); clase[w] = "v"
        elif w in DE_SUELTA or w in ("widerstanden", "überblicken", "überlebensdauer", "überblendregler", "überblendeffekt", "xi", "dpa"): continue
        elif DE_AGENTE.match(w) and not DE_PREFIJO.match(w): continue
        elif w in DE_NOMBRE or (w in M and w not in m and not re.search(r"(en|ern|eln)$", w)) or \
                (w in M and w not in m and re.search(r"(sichten|titeln|suchten|hosen|schriften|künften|gründen)$", w)) or \
                re.match(r"(untertitel|unterschied|unterricht$|widerst[aä]nd|unterschrift|übersicht|überschrift|überblick|unterkunft|unterkünft|"
                         r"unterordner|untermenü|überlauf$|widerspr[uü]ch|unterseite|unterpunkt|unterkategorie|unterfenster|unterelement|"
                         r"umweg|ausweg|haustier|wegbeschreib)", w):
            corregir[w] = a; clase[w] = "n"
    return corregir, otras, clase, ctx


# ---------------------------------------------------------------- Inglés
# Cambios de la referencia que no hacen falta o no son buenos.
EN_FUERA = set("""content windshield windscreen windmill windfall windbreaker windbag windermere windward whirlwind omnipresent crooked dogged ragged
 bowden teardrop usable unusable putting inside upstairs downstairs mobile lead invalid whoops insider insiders presenter recap converse analyses
 dover upset compact allied does process crossbow separatist read reread misread confederate""".split())
# Solo tienen una lectura corriente, la del nombre.
EN_NOMBRE = {"console", "consoles", "convict", "convicts", "attribute", "attributes", "dove", "moped", "unread"}
# La corriente es la del nombre, o la del verbo, y no la que da la referencia a la palabra suelta.
EN_ANTES_NOMBRE = {"alternate", "transport", "transports", "abuse", "abuses", "misuse", "protest", "protests"}
EN_ANTES_VERBO = {"use", "import"}


def en(idioma):
    iso, ctx = leidas(idioma)
    corregir, otras, clase = {}, [], {}
    def dos(w, nombre, verbo, tipo):
        otras.append((w, tipo, verbo if tipo == 0 else nombre)); clase[w] = "nv"[tipo]
        buena = nombre if tipo == 0 else verbo
        if iso[w][1] != buena: corregir[w] = buena
    for w, (f, r, a, b) in ctx.items():
        if a == b == r or w in EN_FUERA: continue
        if w in EN_NOMBRE:
            corregir[w] = a; clase[w] = "f"; continue
        if a == b: b = r  # la lectura suelta es la del verbo
        tipo = 0 if r == a else 1
        if w in EN_ANTES_NOMBRE: tipo = 0
        if w in EN_ANTES_VERBO: tipo = 1
        dos(w, a, b, tipo)
        # «NVDA presents the…»: la tercera persona de los que se acentúan distinto.
        p = w + "s"
        if tipo == 0 and p in iso and p not in ctx or p in ctx and len(set(ctx[p][1:])) == 1:
            s = iso[p][1][len(a):]
            if iso[p][1].startswith(a) and s: dos(p, iso[p][1], b + s, 0)
    otras.append(("read", 1, "1rEd")); clase["read"] = "v"
    return corregir, otras, clase, ctx


# ---------------------------------------------------------------- Italiano
IT = {"rosa": ("1rc.0za",), "affetto": ("0af.1fEt.0to",), "tema": ("1tE.0ma",), "pose": ("1pc.0ze",), "capito": ("0ka.1pi.0to",),
      "capita": ("1ka.0pi.0ta",), "collega": ("0kol.1le.0ga", 1, "0kol.1lE.0ga"), "legge": ("1lEJ.0Je", 1, "1leJ.0Je"),
      "seguito": ("1se.0gwi.0to", 0, "0se.1gwi.0to"), "perdono": ("0per.1do.0no", 0, "1pEr.0do.0no")}


def it():
    iso, ctx = leidas("it-IT")
    corregir = {w: x[0] for w, x in IT.items() if iso.get(w, (0, ""))[1] != x[0]}
    return corregir, [(w, x[1], x[2]) for w, x in IT.items() if len(x) > 1], {w: "f" for w in IT}, ctx


# ---------------------------------------------------------------- Francés
FR = {"fier": (".fj1Er", 1, ".fj1e")}


def fr():
    iso, ctx = leidas("fr-FR")
    return {"fier": "fj1Er"}, [("fier", 0, "fj1e")], {"fier": "n"}, ctx


def buscar(idioma):
    if idioma == "pt-BR": return pt()
    if idioma == "de-DE": return de()
    if idioma in ("en-US", "en-GB"): return en(idioma)
    if idioma == "it-IT": return it()
    if idioma == "fr-FR": return fr()
    return {}, [], {}, {}


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    C, O, K, X = buscar(sys.argv[1])
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 60
    print(f"corregidas {len(C)}, con dos lecturas {len(O)}, sin cambio {len(X) - len(C) - len(O)}")
    for k in sorted(set(K.values())):
        L = sorted(((X[w][0], w) for w in K if K[w] == k and w in X), reverse=True)
        print(f"[{k}] {len(L)}:", " ".join(w for _, w in L[:n]))
