"""Inventa frases que cubren todas las combinaciones de sonidos de un idioma.

Uso: IDIOMA=0x20000,es-ES python corpus_cobertura.py salida.txt [n_frases de cada mitad]

En un texto corriente hay combinaciones que casi no salen («el grillo»,
«digna»), y sin ejemplos los árboles de `entrenar_plantillas.py` las resuelven
mal. Este programa reúne las palabras del idioma que hay en los textos de NVDA
(interfaz, manual y nombres de los emojis), las transcribe con Tiresias y arma
listas de palabras sin sentido en las que cada grupo de tres sonidos seguidos
aparece varias veces. Una mitad de las frases atiende a lo que hay dentro de
las palabras; la otra, a las uniones («el grillo», «los jóvenes»), que se
recorren alternando las palabras cortas más corrientes con las demás.

Como el vocabulario no llega a todo, inventa también palabras juntando trozos
de las reales («jugar» y «puede» dan «juede»).
"""
import collections, os, random, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import medir_corpus as C
import melodia as M

EMOJIS = [os.path.join(C.NVDA, "source", "locale"), r"C:\Program Files\NVDA\locale"]
CARPETA = {"en": "en", "pt": "pt_BR"}


def palabras(idi):
    """Palabras del idioma que aparecen en los textos disponibles."""
    lang = idi.split("-")[0]
    textos, emojis = list(C.frases_po(idi)) + list(C.frases_manual(idi)), []
    for raiz in EMOJIS:
        f = os.path.join(raiz, CARPETA.get(lang, lang), "cldr.dic")
        if os.path.exists(f):
            emojis += [l.split("\t")[1] for l in open(f, encoding="utf-8") if l.count("\t") >= 1 and l[0] != "#"]
    textos += emojis
    cuenta = collections.Counter()
    for t in textos:
        for w in re.findall(r"[^\W\d_]+(?:['’][^\W\d_]+)*", t):
            if len(w) > 1 and sum(c.isupper() for c in w) <= 1 and not re.search(r"[A-Z].*[a-z].*[A-Z]", w):
                cuenta[w if lang == "de" else w.lower()] += 1
    # Siglas y restos de código: palabras sin vocales.
    ws = {w for w in cuenta if re.search(r"[aeiouyáéíóúàèìòùâêîôûäöüãõœæ]", w.lower())}
    if lang != "en":
        # Términos en inglés sin traducir: solo valen si nombran un emoji del idioma.
        propias = {w.lower() for t in emojis for w in re.findall(r"[^\W\d_]+", t)}
        ajenas = {w.lower() for w in palabras("en-US")[0]}
        ws = {w for w in ws if w.lower() not in ajenas or w.lower() in propias}
    return sorted(ws), cuenta


def transcribe(ws):
    """Sonidos de cada palabra (lista vacía si no se pudo separar)."""
    def tanda(ws):
        r = subprocess.run([M.CLI, "-i", M.IDI, "--segmentos", ". ".join(ws) + "."], capture_output=True, check=True).stdout.decode("utf-8")
        cl, act = [], []
        for l in r.splitlines():
            c = l.split("\t")
            if len(c) < 5 or c[1] == "Pausa": cl.append(act); act = []
            elif c[1] not in ("Cola", "Silencio"): act.append(c[0])
        if act: cl.append(act)
        cl = [x for x in cl if x]
        if len(cl) == len(ws): return cl
        return [x for w in ws for x in tanda([w])] if len(ws) > 1 else [[]]
    trozos = [ws[i:i + 30] for i in range(0, len(ws), 30)]
    with ThreadPoolExecutor(12) as ex: return [x for r in ex.map(tanda, trozos) for x in r]


def grupos(p):
    return [(p[i - 1] if i else "#", p[i], p[i + 1] if i + 1 < len(p) else "#", i == 0) for i in range(len(p))]


VOCALES = "aeiouyáéíóúàèìòùâêîôûäöüãõœæïë"


def inventar(son, r, cuantas=24000):
    """Palabras inventadas con grupos de sonidos que no salen (o casi) en las reales."""
    cabezas, colas = {0: [], 1: []}, {0: [], 1: []}
    for w in son:
        l = w.lower()
        if not l.isalpha(): continue
        for i in range(1, len(l)):
            a, b = l[i - 1] in VOCALES, l[i] in VOCALES
            # Se corta entre consonante y vocal (0) o entre vocal y consonante (1).
            if a != b: cabezas[a].append(l[:i]); colas[a].append(l[i:])
    nuevas = set()
    while len(nuevas) < cuantas:
        k = r.random() < 0.35
        x, y = r.choice(cabezas[k]), r.choice(colas[k])
        if 3 <= len(x) + len(y) <= 10 and x + y not in son: nuevas.add(x + y)
    nuevas = sorted(nuevas); r.shuffle(nuevas)
    cuenta = collections.Counter(g for p in son.values() for g in set(grupos(p)))
    elegidas = {}
    for w, p in zip(nuevas, transcribe(nuevas)):
        gs = set(grupos(p))
        if 1 < len(p) <= 11 and any(cuenta[g] < 3 for g in gs):
            elegidas[w] = p; cuenta.update(gs)
    return elegidas


def frases(idi, n, semilla=11):
    r = random.Random(semilla)
    ws, cuenta_texto = palabras(idi)
    son = {w: p for w, p in zip(ws, transcribe(ws)) if 1 < len(p) <= 14}
    reales = len(son)
    son.update(inventar(son, r))
    # Los grupos que tocan el borde de la palabra dependen de la vecina: se cuentan al armar la frase.
    dentro = {w: [g for g in grupos(p) if g[0] != "#" and g[2] != "#"] for w, p in son.items()}
    de = collections.defaultdict(list)
    for w, gs in dentro.items():
        for g in set(gs): de[g].append(w)
    cuenta, usada = collections.Counter(), collections.Counter()
    lista = sorted(son)
    out = []
    pendientes = sorted(de)
    for k in range(n):
        largo = r.choices((1, 2, 3, 4, 5, 6), (4, 8, 20, 30, 26, 12))[0]
        fr = []
        for _ in range(largo):
            # El grupo menos visto de una muestra, en su palabra menos usada.
            g = min(r.sample(pendientes, min(60, len(pendientes))), key=lambda g: (cuenta[g], r.random()))
            fr.append(min(r.sample(de[g], min(12, len(de[g]))), key=lambda w: (usada[w], len(son[w]))))
        # De varios órdenes, el que junta sonidos menos vistos entre palabras.
        def cruces(f):
            p = [x for w in f for x in son[w]]; ini, q = set(), 0
            for w in f: ini.add(q); q += len(son[w])
            return [(p[i - 1] if i else "#", p[i], p[i + 1] if i + 1 < len(p) else "#", i in ini) for i in range(len(p))]
        ordenes = [r.sample(fr, len(fr)) for _ in range(12)]
        fr = max(ordenes, key=lambda f: sum(1 / (1 + cuenta[g]) for g in cruces(f)))
        for g in cruces(fr): cuenta[g] += 1
        for w in fr: usada[w] += 1
        s = " ".join(fr)
        out.append(s[0].upper() + s[1:] + r.choices((".", "?", "!"), (8, 1, 1))[0])
    # Uniones: tras el último sonido de una palabra, los dos primeros de la siguiente.
    veces = collections.Counter()
    for w, m in cuenta_texto.items(): veces[w if w in son else w.lower()] += m
    cortas = [w for w, _ in veces.most_common(400) if w in son and len(son[w]) <= 4][:45]
    def por_comienzo(lista):
        d = collections.defaultdict(list)
        for w in lista: d[tuple(son[w][:2])].append(w)
        return d
    grupos_c = {"corta": por_comienzo(cortas), "larga": por_comienzo(lista)}
    uniones, uniones2 = collections.Counter(), collections.Counter()
    for k in range(n):
        fr = [r.choice(cortas if r.random() < 0.6 else lista)]
        for j in range(r.choices((2, 3, 4, 5, 6), (1, 2, 3, 3, 2))[0]):
            # Tras una palabra corta va casi siempre una larga, y al revés la mitad de las veces.
            d = grupos_c["larga" if fr[-1] in cortas and r.random() < 0.85 or r.random() < 0.4 else "corta"]
            fin, pen = son[fr[-1]][-1], son[fr[-1]][-2]
            i = min(d, key=lambda i: (uniones[fin, i] + 0.7 * uniones2[pen, fin, i[0]] + 1.5 * r.random()))
            w = min(r.sample(d[i], min(10, len(d[i]))), key=lambda w: (usada[w], r.random()))
            uniones[fin, i] += 1; uniones2[pen, fin, i[0]] += 1; usada[w] += 1; fr.append(w)
        s = " ".join(fr)
        out.append(s[0].upper() + s[1:] + r.choices((".", "?", "!"), (8, 1, 1))[0])
    vistos = [cuenta[g] for g in pendientes]
    print(f"{idi}: palabras cortas: {' '.join(cortas)}")
    print(f"{idi}: {len(uniones)} uniones distintas, vistas una sola vez {sum(v == 1 for v in uniones.values())}")
    print(f"{idi}: {len(ws)} palabras, {reales} con sonidos y {len(son) - reales} inventadas, {len(pendientes)} grupos de tres sonidos dentro de palabra; vistos menos de 3 veces: {sum(v < 3 for v in vistos)}; "
          f"{len(out)} frases, {sum(len(son[w]) * c for w, c in usada.items())} sonidos, {len(cuenta)} grupos distintos contando los cruces", flush=True)
    return list(dict.fromkeys(out))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 2500
    open(sys.argv[1], "w", encoding="utf-8", newline="\n").write("\n".join(frases(M.IDI, n)) + "\n")
