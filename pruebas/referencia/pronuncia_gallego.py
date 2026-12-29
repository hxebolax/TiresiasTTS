"""Timbre de la «e» y la «o» tónicas del gallego, de varias fuentes.

- El Galizionario (Wikcionario en gallego): cada palabra lleva su transcripción en la
  plantilla `pronuncia`. Se leen esos datos del volcado
  (https://dumps.wikimedia.org/glwiktionary/), en `adjuntos/diccionarios_libres/wikcionario_gl/`:

      python -I pronuncia_gallego.py volcado.xml.bz2 pronuncia.tsv

- El «Dicionario de pronuncia da lingua galega» del ILG (https://ilg.usc.gal/pronuncia/),
  consultado palabra a palabra para las más usadas (`ilg_pronuncia/consultas.tsv`).
- Una lista hecha a mano, para lo que no está en ninguna.
- Las formas de los verbos, que ningún diccionario recoge, por las reglas de la
  gramática: véase `verbal`.

Todo esto y WikiPron lo junta `entrenar_timbre.py`.
"""
import bz2, collections, html, os, re, sys, unicodedata

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
LIBRES = os.path.join(RAIZ, "adjuntos", "diccionarios_libres")
FICHERO = os.path.join(LIBRES, "wikcionario_gl", "pronuncia.tsv")
CONSULTAS = os.path.join(LIBRES, "ilg_pronuncia", "consultas.tsv")
# `è ò` abiertas, `ê ô` cerradas.
MANO = """
    abèrta abèrto accèso acòlle agòra agôsto aldêa alguèn amôr antèna aparèce aquêl aquèla aquèlas arêa arredòr arrôz aspècto atlèta atè avôa
    avò bèbe bèn bêsta bibliotèca biciclèta bò bôa bôca bôda bòla bòta brève cabêlo cabêza cadèrno cafè cafès calôr carpêta catôrce cêa
    cebôla cêdo cèga cègo cèn cènto cêra cêrca cèro cèrto cervêxa cêsta chaquêta chêa chêga chêgan chêo chòve cincuènta côche colèga còlo
    còme complèta complèto concêllo concrèta concrèto consêllo cônta côntas contròl côr corènta côrpo còrpos còrre corrècto corrêo còsta
    coñèce còdigo còmodo decêmbro dêdo dèla dènte dêntro dèsa dèsta dêste dêstes dèz dezanòve dezasète dirècto discotèca dôbre dôce documênto
    dòna dôr efècto êl èla èlas electrònico elemênto emprêgo emprêsa enfêrmo entrèga èra èran êrro èsa èsas escèna escòla escòlle españòl
    espêllo espèra esquêrda esquêrdo èsta èstas êste êstes estrêla etiquêta europèa europèo exêmplo fèbre fêcha ferramênta fèrro fèsta
    fièstra flôr fòco fôgo fôlla fònte fôrma frècha fòra galêga galêgo gobèrno gôrra gôsto gôta grêgo guèrra hòme hòra hotèl hòxe idèa igrêxa
    invèrno lèbre lêi lèste lêtra lèva lèvan lève lôbo lògo lòxa maiòr malêta mêdo mèl mellòr menòr mês mêsa mêsma mêsmo mèta mètro mòda
    modèrno mòdo moèda momênto mòrre mòrtos môsca mòve mullèr musèo mèrcores mètodo nèga nêgra nêgro nèla nèsa nèsta nêste nêstes nèta nèto
    nève ninguèn nivèl nôme nòrma nòsa nòso nòta nòve novêmbro novènta nòvos nòz nòs obxècto oèste oitènta òla òllos ônda ònte ordèna orêlla
    outôno ôvo òvos papèl parèce pêcha pèdra pêlo pelòta peòr pequêna pequêno pêra pèrde pèrden perfècto persôa pèrto pèza pilôto planêta
    pôbo pòde pòden pòdes poèta pònte pòrca pôrco pòrtos pôsto pòstos prèto primavèra pròba pròbas problèma procèso proxècto pè pès quên
    quènte quère quèren recòlle rêde redòr règra rêi relòxo respècto respòsta retrocèso ròda ròsa rôto rôxo secrèta secrèto sêde sêi sêlo
    sèmpre sèrra sèrve sesènta sèsta sète setêmbro setènta sêxa señôra sistèma sôa sòbe sôbre sòl sòlo sôpa sôño suòr sò tamèn tarxêta tècla
    telèfono tèma tèmpo tèn têrmo tèrra tès têñen tôda tôdas tôrre trêce trèn três tècnico vèlla vèllo vènres vêrde vermêllo vês vêxo vêz
    vòsa vòso vòz vès vòs wífi xanèla xênte xôgo xògos xôve xòves xènero è època
    dêse dêses nêse nêses nòsas vòsas nòsos vòsos quên quêns mêu têu sêu dêus êu
""".split()
# Perfectos fuertes: «fixeron», «tivese» llevan abierta la vocal que en «comeron», «comese» es cerrada.
FUERTES = "fix|dix|tiv|puid|quix|soub|troux|viñ|estiv|houb|pux|coub|prougu|interviñ|mantiv|contiv|obtiv|propux|compux|desfix|supux|expux|d"


def extraer(volcado, salida):
    titulo, n = "", 0
    with open(salida, "w", encoding="utf-8", newline="\n") as f:
        for l in bz2.open(volcado, "rt", encoding="utf-8", errors="replace"):
            m = re.search(r"<title>(.*?)</title>", l)
            if m: titulo = m[1]; continue
            if ":" in titulo or "<comment>" in l: continue
            for p in re.findall(r"\{\{pronuncia\|([^{}|]+)\|gl\}\}", html.unescape(l)):
                f.write(f"{titulo}\t{p.strip()}\n"); n += 1
    print(n, "transcripciones en", salida)


def leer(ruta=FICHERO):
    d = collections.defaultdict(list)
    for l in open(ruta, encoding="utf-8"):
        w, p = l.rstrip("\n").split("\t", 1)
        d[w].append(p)
    return dict(d)


def tonica(p):
    """Clases (0 cerrada, 1 abierta) de la «e» u «o» tónica en una celda de transcripciones."""
    r = []
    for x in re.split(r"[/\]]\s*,?\s*[/\[]?|,", p):
        x = unicodedata.normalize("NFD", x)
        m = re.search("[ˈ'][^aeiouɛɔ]*([aeiouɛɔ])", x)
        if m and m[1] in "eoɛɔ": r.append(int(m[1] in "ɛɔ"))
    return r


# Dos palabras que se escriben igual: la más corriente es el pronombre «ese», el
# saludo «ola» y la «sede» de una institución.
HOMOGRAFAS = {"ese": 0, "ola": 1, "sede": 1}


def ilg():
    """Palabra → clases, de las consultas al diccionario del ILG. Si da varias, la
    primera es la preferida."""
    d = {}
    if not os.path.exists(CONSULTAS): return d
    for l in open(CONSULTAS, encoding="utf-8"):
        w, _, resto = l.rstrip("\n").partition("\t")
        for ficha in resto.split(" ;; "):
            c = [x.strip() for x in ficha.split("|")]
            # Solo la ficha de esa misma palabra («antena 1»), no las locuciones.
            if len(c) >= 3 and re.sub(r"\s*\d+$", "", c[0]) == w:
                k = tonica(c[2])
                if not k:
                    v = [q for q in unicodedata.normalize("NFD", c[2]) if q in "aeiouɛɔ"]
                    if len(v) == 1 and v[0] in "eoɛɔ": k = [int(v[0] in "ɛɔ")]
                d.setdefault(w, []).extend(k)
    return {w: [HOMOGRAFAS[w]] if w in HOMOGRAFAS else k for w, k in d.items() if k}


def a_mano():
    return {unicodedata.normalize("NFC", re.sub("[\u0300\u0302]", "", unicodedata.normalize("NFD", w))): int(bool(re.search("[èò]", w))) for w in MANO}


def verbal(w, infinitivos, palabras=()):
    """Timbre de una forma verbal según la gramática, o `None` si no lo parece.

    Son abiertas las formas con el acento en la raíz de la primera conjugación
    («leva», «xogo»), y «come», «comes», «comen» (pero «como», «coma») en las otras
    dos; ante nasal, palatal o vocal, y en diptongo, son cerradas o dudosas. En las
    terminaciones solo es abierta la «e» de los perfectos fuertes («fixeron»)."""
    if w in ("era", "eras", "eran"): return 1
    if re.fullmatch("fo(ron|ra|ras|ran|se|ses|sen|ches|mos)|temos|tedes|sodes|demos|fomos", w): return int(w == "demos")
    if len(w) > 4 and w.endswith("eis") and w[:-2] + "l" in palabras: return 1  # «papeis», «niveis»
    if re.search("(ou|eu)$", w) or re.search("[^l]eis?$", w): return 0
    m = re.fullmatch("(.+?)(emos|edes|eron|era|eras|eran|ese|eses|esen|eches|estes|endo)", w)
    if m:
        if re.fullmatch(FUERTES, m[1]) and m[2] not in ("edes", "endo"): return 1
        if m[1] + "er" in infinitivos or m[1] + "ar" in infinitivos and m[2] in ("emos", "edes"): return 0
    m = re.fullmatch("(.*[eo])([^aeiouáéíóú]*)(o|as?|an|es?|en)", w)
    if not m: return None
    raiz, cons, fin = m[1] + m[2], m[2], m[3]
    grafias = {raiz}
    if fin[0] == "e":
        grafias |= {re.sub("qu$", "c", raiz), re.sub("gu$", "g", raiz), re.sub("c$", "z", raiz)}
        q = re.fullmatch("(.*[eo])([^aeiouáéíóú]*(?:qu|gu))(es?|en)", w)
        if q: grafias |= {q[1] + re.sub("qu$", "c", re.sub("gu$", "g", q[2]))}
    else: grafias |= {re.sub("z$", "c", raiz), re.sub("g$", "gu", raiz)}
    primera = any(g + "ar" in infinitivos for g in grafias)
    segunda = any(g + "er" in infinitivos for g in grafias)
    tercera = fin in ("es", "e", "en") and any(g + "ir" in infinitivos or re.sub("e([^e]*)$", r"i\1", g) + "ir" in infinitivos or re.sub("o([^o]*)$", r"u\1", g) + "ir" in infinitivos for g in grafias)
    if not (primera or segunda or tercera): return None
    v = m[1][-1]
    if not cons: return int(v == "o" and segunda and fin[0] == "e")  # «doe», «moe»; «soa», «pasea», «le»
    if re.match("[nm]([^aeiou]|$)|ñ", cons): return 0 if re.match("ñ", cons) else None
    if (segunda or tercera) and not primera: return int(fin[0] == "e")
    if v == "o" and cons in "nm": return 0  # «toma», «soan»
    if v == "e" and re.match("x|ll|ch|gu?$", cons) and (cons[0] != "g" or raiz.endswith("cheg")): return 0  # «desexa», «semella», «chega»
    if v == "e" and cons in "nm": return None
    return 1


if __name__ == "__main__":
    extraer(sys.argv[1], sys.argv[2])
