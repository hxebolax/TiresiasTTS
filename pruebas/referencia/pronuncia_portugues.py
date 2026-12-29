"""Timbre de la «e» y la «o» tónicas del portugués europeo donde WikiPron no llega.

- Una lista hecha a mano con palabras corrientes, sobre todo de programas y teléfonos.
- Las formas de los verbos, por las reglas de la gramática: véase `verbal`.

Lo junta con WikiPron `entrenar_timbre.py`.
"""
import re, unicodedata

# `è ò` abiertas, `ê ô` cerradas.
MANO = """
    acêrca cêrca trêta trêtas nêrvo nêrvos secrèto secrèta secrètos secrètas discrèto discrèta concrèto concrèta quièto quièta quiètos quiètas
    crème crèmes cassète cassètes intèrnet caractère caractères caratère caratères requèr quèr quères quèrem quèro sequèr qualquèr mulhèr mulhères
    pòsso pòssa pòssas pòssam pòde pòdes pòdem pêrco pêrca pêrcas pêrcam pèço pèça pèças pèçam impèço impèça impèças impèçam mèço mèça mèçam despèço despèça expèça
    senhôra senhôras professôra professôras impressôra impressôras telefòne telefònes microfòne microfònes sete dezassète dezanòve dèz sète nòve
    objèto objètos projèto projètos corrèto corrèta corrètos corrètas incorrèto incorrèta dirèto dirèta dirètos dirètas complèto complèta complètos complètas
    fôste fôsse fôsses fôssem fôram fôrem fôr fòra agòra embòra hòra hòras êrro êrros têxto têxtos endêreço enderêço enderêços
    acèsso acèssos procèsso procèssos sucèsso sucèssos progrèsso regrèsso excèsso congrèsso imprèsso imprèssa exprèsso modêlo modêlos janèla janèlas
    tècla tèclas nòta nòtas mòdo mòdos blòco blòcos fôlha fôlhas ofèrta ofèrtas alèrta alèrtas cèrto cèrta cèrtos cèrtas pèrto abèrto abèrta abèrtos abèrtas
    descobèrto descobèrta cobèrto cobèrta incèrto incèrta desèrto desèrta nôvo nòvos nòva nòvas pôsto pòstos dispôsto dispòstos dispòsta compôsto compòstos compòsta
    propòsta propòstas respòsta respòstas tôdo tôdos tôda tôdas jôgo jògos ôlho òlhos ôvo òvos pôvo pòvos côrpo còrpos fôgo fògos esfôrço esfòrços refôrço refòrços
    pôrto pòrtos môrto mòrtos mòrta mòrtas grôsso gròssos gròssa zèro zèros mètro mètros têma têmas sistêma sistêmas problêma problêmas esquêma esquêmas
    êste êstes êsse êsses aquêle aquêles êle êles nêle nêles dêle dêles dêste dêstes dêsse dêsses nêste nêstes nêsse nêsses naquêle naquêles daquêle daquêles
    èla èlas èsta èstas èssa èssas aquèla aquèlas nèla nèlas dèla dèlas dèsta dèstas dèssa dèssas nèsta nèstas nèssa nèssas naquèla naquèlas daquèla daquèlas
    governo sêde rêde rêdes parêde parêdes vêrde vêrdes prêto prêta prêtos prêtas prèço trêze dôze catôrze sôbre hôje nôme nômes hòmem lògo sò
    mêsmo mêsma mêsmos mêsmas mêses mêsa mêsas vêz vêzes vôz vòz vòzes lètra lètras lêtra lêtras gèsto gèstos rèsto rèstos tèste tèstes tèrmo têrmo têrmos
    côr côres flôr flôres dôr dôres amôr calôr valôr valôres menôr maiòr menòr melhòr piòr maiòres menòres melhòres piòres redòr suòr arredòres
    escòla escòlas bòla bòlas vòlta vòltas pòrta pòrtas lòja lòjas mòda sòl espanhòl futebòl contrôlo contrôlos telemòvel automòvel ènter
    retôrno retôrnos inglêses francêses portuguêses japonêses chinêses holandêses irlandêses têve estêve obtêve mantêve detêve contêve lèste
    oèste nordèste sudèste sudoèste noroèste vèste vèstes mèta mètas pesadêlo pesadêlos sincèro sincèra sincèros sincèras sevèro sevèra austèro mèro mèra
    idiôma idiômas nòrma nòrmas fòrma fòrmas platafòrma platafòrmas refòrma sòma remòto remòta remòtos remòtas fòto fòtos
""".split()
# No valen las que tienen dos lecturas en la lista: se queda la última que se escribe aquí.
DECIDE = {"sete": 1, "sede": 1, "menor": 1, "letra": 0, "letras": 0, "termo": 0, "voz": 1, "soma": 0, "governo": 0, "preço": 0, "endereço": 0, "internet": 1}
# Perfectos fuertes: «fizeram», «tivesse» llevan abierta la vocal que en «comeram», «comesse» es cerrada.
FUERTES = "|".join("""tiv estiv mantiv contiv obtiv retiv detiv sustiv entretiv abstiv fiz desfiz refiz satisfiz perfiz diss prediss contradiss desdiss quis pud soub vi convi
    intervi sobrevi provi advi d troux pus compus propus dispus expus impus opus supus depus repus transpus houv coub""".split())
# Verbos de los programas, que en las listas de frecuencias salen poco.
VERBOS = """pressionar selecionar seleccionar adicionar posicionar redimensionar acionar accionar funcionar mencionar condicionar proporcionar
    relacionar solucionar remover mover promover inserir reverter converter desbloquear alternar descarregar carregar encerrar retroceder aceder
    exceder proceder conceder soletrar desligar reordenar ordenar configurar implementar completar conectar desconectar detetar detectar afetar
    injetar projetar desinstalar reconectar suportar importar exportar informar ignorar explorar restaurar melhorar demorar cortar colar copiar
    tocar trocar focar bloquear desfocar colocar deslocar invocar""".split()
# Acaban como un infinitivo y no lo son.
NO_INFINITIVOS = {"quer", "sequer", "qualquer", "requer", "mulher", "talher", "poster", "super", "hacker", "chofer", "alter", "per", "aluguer"}


def a_mano():
    d = {}
    for w in MANO:
        n = unicodedata.normalize("NFD", w)
        if re.search("[\u0300\u0302]", n): d[unicodedata.normalize("NFC", re.sub("[\u0300\u0302]", "", n))] = int("\u0300" in n)
    d.update(DECIDE)
    return d


def formas(v):
    """Formas de un verbo con el acento en la raíz."""
    r, a = v[:-2], v[-2]
    if not re.search("[eo][^aeiouáéíóúâêôãõ]*(?:qu|gu)?$", r): return []
    if a == "a":
        e = re.sub("c$", "qu", re.sub("g$", "gu", r)); e = re.sub("ç$", "c", e)
        return [r + "o", r + "as", r + "a", r + "am", e + "e", e + "es", e + "em"]
    if a == "e":
        o = re.sub("c$", "ç", re.sub("g$", "j", re.sub("gu$", "g", r)))
        return [o + "o", o + "as", o + "a", o + "am", r + "es", r + "e", r + "em"]
    return [r + "es", r + "e", r + "em"]


def verbal(w, infinitivos):
    """Timbre de una forma verbal según la gramática, o `None` si no lo parece.

    Son abiertas las formas con el acento en la raíz de la primera conjugación
    («leva», «jogo»), y «come», «comes», «comem» (pero «como», «coma») en las otras
    dos. Son cerradas ante palatal y vocal («deseja», «perdoa»), y la «e» también ante
    nasal («condena»; pero «funciona» es abierta). En las terminaciones solo es
    abierta la «e» de los perfectos fuertes («fizeram»)."""
    if w in ("era", "eras", "eram"): return 1
    m = re.fullmatch("(.+?)(emos|este|estes|eram|era|eras|esse|esses|essem|er|eres|ermos|erem)", w)
    if m:
        if re.fullmatch(FUERTES, m[1]): return 1
        if m[1] + "er" in infinitivos: return 0
    m = re.fullmatch("(.*[eo])([^aeiouáéíóúâêôãõ]*(?:[qg]u(?=e))?)(o|as?|am|es?|em)", w)
    if not m: return None
    raiz, cons, fin = m[1] + m[2], m[2], m[3]
    grafias = {raiz}
    if fin[0] == "e":
        grafias |= {re.sub("c$", "ç", raiz), re.sub("qu$", "c", re.sub("gu$", "g", raiz))}
    else: grafias |= {re.sub("ç$", "c", raiz), re.sub("j$", "g", raiz), re.sub("g$", "gu", raiz)}
    primera = any(g + "ar" in infinitivos for g in grafias)
    segunda = any(g + "er" in infinitivos for g in grafias)
    tercera = fin[0] == "e" and any(g + "ir" in infinitivos or re.sub("o([^o]*)$", r"u\1", g) + "ir" in infinitivos for g in grafias)
    if not (primera or segunda or tercera): return None
    v = m[1][-1]
    if not cons: return 0  # «voa», «perdoe»
    if re.match("[nm][^aeiouh]", cons): return None  # vocal nasal
    if (segunda or tercera) and not primera: return int(fin[0] == "e")
    if v == "e" and re.fullmatch("j|lh|ch|n|m", cons) or cons == "nh" or raiz.endswith(("cheg", "chegu")): return 0
    if cons == "x": return None
    return 1
