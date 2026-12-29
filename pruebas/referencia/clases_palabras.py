"""Genera `nucleo/datos/acentos_<idioma>.txt`: qué es cada palabra para la melodía.

Uso: IDIOMA=0x40000,de-DE python clases_palabras.py salida.txt lista_de_palabras.txt [más listas ...]

La melodía depende de la gramática: un adverbio, un auxiliar o un verbo pegado a
su complemento pierden el acento donde un nombre lo conserva, y un infinitivo
no sube como un nombre. Aquí cada palabra se pone en unas frases iguales para
todas y se mira cómo la analiza la voz de referencia (`analisis.py`): su categoría y
su grado de acento. Las que salen iguales en todas las frases forman una clase.

El número de una clase dice además qué es la palabra: el resto de dividirlo entre
8 es 0 en nombres y adjetivos, 1 en verbos, 2 en preposiciones, 3 en artículos y
determinantes, 4 en conjunciones, 5 en pronombres, 6 en adverbios y 7 si puede
ser varias cosas (`tonos::grupo`). Las desconocidas son de clase 0.

De cada lista se toma la primera columna de cada línea. Una terminación cuyas
palabras son casi todas de la misma clase se guarda como «-terminación», y las
palabras que ya la siguen no se escriben. Lo que va antes de un apóstrofo («l'»)
es una palabra aparte. El árbol que usa estas clases lo ajusta
`entrenar_tonos.py`. Variables: PROCESOS.
"""
import collections, os, re, sys
import analisis as A

# Entre dos nombres, al final tras un complemento, abriendo la frase y sola.
PORTADORAS = {
    "de": ["Häuser W Gärten.", "Die Kinder haben den Garten W.", "W Gärten."],
    "en": ["Houses W gardens.", "The children have the garden W.", "W gardens."],
    "es": ["Casa W jardín.", "Los niños tienen el jardín W.", "W jardín."],
    "fi": ["Talo W puutarha.", "Lapsilla on puutarha W.", "W puutarha."],
    "fr": ["Maison W jardin.", "Les enfants ont le jardin W.", "W jardin."],
    "it": ["Casa W giardino.", "I bambini hanno il giardino W.", "W giardino."],
    "pt": ["Casa W jardim.", "As crianças têm o jardim W.", "W jardim."],
}
POR_GRUPO = 30  # clases de cada grupo como mucho
# Con una clase para ellas: la pregunta que da a elegir acaba bajando (`tonos::DISYUNTIVA`).
DISYUNTIVAS = {"de": "oder", "en": "or", "es": "o u ó", "fi": "vai tai", "fr": "ou", "it": "o od oppure", "pt": "ou"}
DISYUNTIVA = 244
ELIDEN = ("fr", "it", "pt", "es")


def grupo(categoria):
    c = categoria
    if c in ("undef", "noun", "adj", "nounadj", "noun_adj", "adj_adv", "adjadv", "num"): return 0
    if c in ("verb", "aux", "modal", "inf", "coord_verb", "aux_verb", "part"): return 1
    if c in ("prep", "postpos", "noun_prep", "adj_prep"): return 2
    if c in ("det", "art", "dem", "daword", "quant", "pos", "det_pro", "pro_det", "bare"): return 3
    if c in ("conj", "coord", "subord", "comp"): return 4
    if c in ("pro", "pro2", "relpro", "wh", "there"): return 5
    if c in ("adv", "neg", "not", "interj", "noun_adv", "noun_adj_adv"): return 6
    return 7


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    cod, idi = os.environ["IDIOMA"].split(","); l = idi[:2]
    K = A.campos(cod); nombres = [k for k, _ in K]
    usan = [i for i, k in enumerate(nombres) if k in ("category", "cat2", "cat3", "subcat", "stress_level")]
    ver = lambda v: " ".join(K[i][1][v[i]] if K[i][1] and 0 <= v[i] < len(K[i][1]) else str(v[i]) for i in usan)
    P = PORTADORAS[l]
    vistas, prefijos = {}, collections.defaultdict(list)
    for f in sys.argv[2:]:
        for x in open(f, encoding="utf-8"):
            for w in re.findall(r"[^\W\d_]+(?:['’][^\W\d_]+)*", x.split("\t")[0]):
                w = w.lower().replace("’", "'")
                try: w.encode("cp1252")
                except UnicodeEncodeError: continue
                if "'" in w and l in ELIDEN:
                    a, _, w = w.partition("'")
                    if len(prefijos[a + "'"]) < 5 and len(w) > 3: prefijos[a + "'"].append(w)
                if len(w) > 1 or w in "aeiouyàéèó": vistas.setdefault(w, len(vistas))
    W = list(vistas)
    # El prefijo se prueba delante de las palabras con las que sale.
    X = [(w, w) for w in W] + [(a, a + w) for a, L in prefijos.items() if len(L) > 1 for w in L]
    r = A.pedir(cod, [p.replace("W", w[0].upper() + w[1:] if p[0] == "W" else w) for _, w in X for p in P])
    firmas = collections.defaultdict(collections.Counter)
    for i, (clave, w) in enumerate(X):
        f = []
        for p, G in zip(P, r[i * len(P):(i + 1) * len(P)]):
            V = [x for _, ws in G for x in ws]; k = p.split().index("W" if "W" in p.split() else "W.")
            # Una palabra que la referencia parte en dos (una abreviatura) no dice nada.
            if len(V) != len(p.split()) + (clave != w): break
            f.append(tuple(V[k][1][j] for j in usan))
        else: firmas[clave][tuple(f)] += 1
    firma = {w: c.most_common(1)[0][0] for w, c in firmas.items()}
    c = collections.Counter(firma.values())
    cat = usan.index(nombres.index("category")); nombre_cat = K[nombres.index("category")][1]
    def grupo_de(f):
        g = collections.Counter(grupo(nombre_cat[x[cat]]) for x in f); return g.most_common(1)[0][0] if len(g) < 3 else 7
    por_grupo = collections.defaultdict(list)
    for f, _ in c.most_common():
        if len(por_grupo[grupo_de(f)]) < POR_GRUPO: por_grupo[grupo_de(f)].append(f)
    # La categoría pesa más que los detalles, y estos más que el acento.
    peso = [4 if nombres[i] == "category" else 2 if nombres[i] != "stress_level" else 1 for i in usan]
    lejos = lambda a, b: sum(m for p, q in zip(a, b) for x, y, m in zip(p, q, peso) if x != y)
    clase_de = {}
    for f in c:
        g = grupo_de(f); L = por_grupo[g]; clase_de[f] = g + 8 * L.index(min(L, key=lambda q: (lejos(f, q), -c[q])))
    clase = {w: clase_de[f] for w, f in firma.items()}
    clase.update({w: DISYUNTIVA for w in DISYUNTIVAS[l].split()})
    for g in sorted(por_grupo):
        for k, f in enumerate(por_grupo[g]):
            ej = [w for w in firma if firma[w] == f][:8]
            if k < 12: print(f"{g + 8 * k:3d} {c[f]:6d}  {' | '.join(ver(dict(zip(usan, x))) for x in f)}  {' '.join(ej)}")
    # Terminaciones, de la más larga a la más corta: solo si aclaran algo.
    por = collections.defaultdict(collections.Counter)
    for w, k in clase.items():
        for n in range(1, 6):
            if len(w) > n + 1 and "'" not in w: por[w[-n:]][k] += 1
    regla = {}
    def segun_regla(w):
        for n in range(min(5, len(w) - 1), 0, -1):
            if w[-n:] in regla: return regla[w[-n:]]
        return 0
    for t in sorted(por, key=len):
        n = sum(por[t].values()); k, m = por[t].most_common(1)[0]
        if n >= 12 and m >= 0.75 * n and k != segun_regla("xx" + t): regla[t] = k
    lineas = collections.defaultdict(list)
    for t, k in regla.items(): lineas[k].append("-" + t)
    for w, k in clase.items():
        if k != segun_regla(w): lineas[k].append(w)
    with open(sys.argv[1], "w", encoding="utf-8", newline="\n") as h:
        h.write(f"# Clases de palabras de la melodía ({idi}). Lo genera pruebas/referencia/clases_palabras.py.\n")
        for k in sorted(lineas):
            h.write(f"{k} {' '.join(sorted(lineas[k]))}\n")
    print(f"{sys.argv[1]}: {len(clase)} palabras de {len(X)}, {len(c)} firmas, {sum(map(len, por_grupo.values()))} clases, {len(regla)} terminaciones, {sum(map(len, lineas.values()))} entradas, {os.path.getsize(sys.argv[1]) // 1024} KB")


if __name__ == "__main__":
    main()
