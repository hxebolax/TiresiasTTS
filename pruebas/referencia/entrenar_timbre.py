"""Genera `nucleo/datos/timbre_<idioma>.bin`: si la «e» y la «o» tónicas son abiertas o cerradas.

Uso: python entrenar_timbre.py ca-ES|ca-ES-valencia|ca-ES-balear|gl-ES|pt-PT [salida.bin]

En catalán el timbre lo dan las anotaciones del Viccionari (`marcas_catalan.py`); en
gallego, varias fuentes (`pronuncia_gallego.py`), y en portugués, WikiPron (Wikcionario;
véase `pruebas/pronunciacion.py`), una lista a mano y los verbos (`pronuncia_portugues.py`). Solo entran las palabras cuya escritura no dice el
timbre. Primero se pregunta al motor dónde lleva cada una el acento, luego se mira
qué vocal pone ahí el diccionario y con eso se ajusta un árbol de decisión sobre las
letras vecinas y lo que dicen las reglas del idioma. Las palabras que el árbol falla
van en una lista; en catalán también las que llevan «è» y no suenan como se espera.
Formato: cabecera de `nucleo/src/timbre.rs`.

El motor (TIRESIAS_CLI) tiene que estar compilado con los `timbre_*.bin` vacíos,
para que conteste lo que dicen sus reglas y no lo aprendido antes.
"""
import collections, os, re, struct, sys, unicodedata

os.environ.setdefault("IDIOMA", "0x20000,es-ES")
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [AQUI, os.path.dirname(AQUI)]
ARG = sys.argv[1:]; sys.argv = sys.argv[:1]
import numpy as np  # noqa: E402
import marcas_catalan as M  # noqa: E402
import pronuncia_gallego as G  # noqa: E402
import pronuncia_portugues as U  # noqa: E402
import pronunciacion as W  # noqa: E402
from entrenar_tonos import ajustar, aplicar  # noqa: E402

N = 15
CLASE = {"e": 0, "o": 0, "ɛ": 1, "ɔ": 1, "ə": 2}
LETRAS = "eo"
RARAS = set()


def letra(w, k):
    if not 0 <= k < len(w): return 0
    c = w[k]
    return ord(c) - 96 if "a" <= c <= "z" else {"ç": 27, "ñ": 28, "·": 29, "ï": 30, "ü": 31, "é": 33, "ó": 34}.get(c, 32)


def rasgos(w, pos, nsil, regla):
    return [letra(w, pos)] + [letra(w, pos + 1 + k) for k in range(6)] + [letra(w, pos - 1 - k) for k in range(4)] + [min(nsil, 9), min(len(w) - pos - 1, 15), min(pos, 15), regla]


def tonica(t):
    """Vocal tónica de la transcripción del motor y cuántas sílabas hay detrás y en total."""
    voc = "aeiouəɛɔɐɨʌ"; t = unicodedata.normalize("NFD", t)
    if t.count("ˈ") != 1 or " " in t: return None
    a, b = t.split("ˈ"); v = b[:1]
    return v, sum(c in voc for c in b[1:]), sum(c in voc for c in a + b), sum(c in voc for c in a)


def nucleos(w):
    """Letras que son centro de sílaba en una palabra catalana (como `ca.rs`)."""
    r, tras = [], False
    for i, c in enumerate(w):
        sig, prev = w[i + 1:i + 2], w[i - 1:i]
        if c in "aeoàèéòó" or c in "íúïü" and not (c == "ü" and prev and prev in "gq"): r.append(i); tras = True
        elif c in "iuü":
            if prev and prev in "gq" and c in "uü" and sig and sig in "aeioàèéíòóïü":
                tras = c == "u" and sig in "eièéíï" and tras
                continue
            if c == "i" and tras and (sig == "x" or re.fullmatch("gs?", w[i + 1:])): continue
            hiato = c == "i" and tras and re.fullmatch("r|nt|smes?|st[ae]s?", w[i + 1:])
            if not hiato and (tras or i == 0 and c == "i" and sig and sig in "aeiouàèéíòóú"): tras = False
            else: r.append(i); tras = True
        else: tras = False
    return r


def catalanas(idioma, D):
    """Palabra → (posición, sílabas, clase, regla) según las anotaciones; las que llevan
    tilde y no suenan como dice; y las formas verbales añadidas."""
    llana = lambda p: re.fullmatch("[a-zç·ïü]+", p) and re.search("[eo]", p)
    P = [p for p in D if llana(p)]; V = M.verbos(D)
    # Plurales y formas verbales frecuentes sin anotar: como la palabra anotada de su familia.
    F = {}
    for l in open(os.path.join(W.RAIZ, "adjuntos", "diccionarios_libres", "frecuencias", "ca_50k.txt"), encoding="utf-8"):
        p = l.split()[0]
        if not llana(p) or p in D or p in V: continue
        base = [p[:-1], p[:-2], p[:-2] + "a"] if p[-1] == "s" else []
        fin = re.search("(o|es|e|en|i|is|in|a)$", p)
        if fin: base += [p[:fin.start()] + x for x in ("a", "en", "es", "o", "e")]
        q = next((q for q in base if q in D and llana(q)), None)
        if q: F[p] = q
    L = P + sorted(V) + list(F); sitio, datos = {}, {}
    for p, t in zip(L, W.leer_tiresias(L, idioma)):
        x = tonica(t); N = nucleos(p)
        if not x or x[0] not in "eɛoɔəʌ" or x[1] >= len(N): continue
        pos = N[-1 - x[1]]
        if p[pos] in LETRAS and (p[pos] == "e") == (x[0] in "eɛəʌ"): sitio[p] = (pos, x[2], int(x[0] in "ɛɔ"))
    for p, (pos, nsil, regla) in sitio.items():
        q = F.get(p, p)
        if q in D: k = M.clases(D[q], q, pos, idioma) if q == p or q in sitio and sitio[q][0] == pos else []
        else: k = [M.CLASE[idioma]["ê"]]
        if k: datos[p] = (pos, nsil, k[0], regla)
    # Con tilde solo hay que apuntar las que no suenan como dice la tilde (`ca.rs::escrita`).
    lista = {}
    for p in D:
        m = re.fullmatch("[a-zç·ïü]*([èéòó])[a-zç·ïü]*", p)
        if not m: continue
        k = M.clases(D[p], p, m.start(1), idioma); normal = int(m[1] in "èò")
        if m[1] == "è" and re.fullmatch("[sn]?", p[m.end(1):]): normal = {"ca-ES": 1, "ca-ES-valencia": 0, "ca-ES-balear": 2}[idioma]
        if k and k[0] != normal: lista[p] = k[0]
    return datos, lista, V


def nucleos_gl(w):
    """Letras que son centro de sílaba en una palabra gallega (como `gl.rs`)."""
    r, tras = [], False
    for i, c in enumerate(w):
        sig, prev = w[i + 1:i + 2], w[i - 1:i]
        if c in "aeoáéóíúï": r.append(i); tras = True
        elif c in "iu" and not (c == "u" and prev and prev in "gq" and sig and sig in "eiéí") and not (c == "u" and prev == "q"):
            if tras or sig and sig in "aeoáéíóúï": tras = False
            else: r.append(i); tras = True
        elif c == "ü" and not (sig and sig in "aeiouáéíóú"): r.append(i); tras = True
        else: tras = c in "uh" and tras
    return r


def gallegas(idioma):
    """Palabra → (posición, sílabas, clase, regla): ILG, Galizionario y WikiPron, lista a mano y verbos, por ese orden."""
    A, B, I, H = G.leer(), W.diccionario(idioma), G.ilg(), G.a_mano()
    # En gallego el plural lleva el timbre del singular («ovo», «ovos»).
    H = {p: k for p, k in H.items() if not (len(p) > 4 and p[-1] == "s" and any(q in d for q in (p[:-1], p[:-2]) for d in (A, B, I)))}
    fr = [l.split()[0] for l in open(os.path.join(W.RAIZ, "adjuntos", "diccionarios_libres", "frecuencias", "gl_50k.txt"), encoding="utf-8")]
    vale = lambda p: re.fullmatch("[a-zñéóïü]+", p) and re.search("[eoéó]", p)
    inf = {p for p in [*A, *B, *fr] if re.fullmatch("[a-zñïü]+[aei]r", p)}
    todas = {*A, *B, *I, *H}
    # Plurales sin anotar: como su singular.
    S = {p: q for p in fr if vale(p) and p[-1] == "s" and p not in todas
         for q in [next((q for q in (p[:-1], p[:-2]) if q in todas), None)] if q}
    V = {p: k for p in fr if vale(p) and p not in todas and p not in S for k in [G.verbal(p, inf, todas)] if k is not None}
    L = list(dict.fromkeys(p for p in [*A, *B, *I, *H, *V, *S] if vale(p)))
    T = dict(zip(L, W.leer_tiresias(L, idioma))); datos, fuentes, dudosas = {}, collections.Counter(), []
    for p in L:
        x = tonica(T[p]); N = nucleos_gl(p)
        if not x or x[0] not in "eɛoɔ" or x[1] >= len(N): continue
        v, detras, nsil, delante = x; pos = N[-1 - detras]
        if p[pos] not in "eoéó" or (p[pos] in "eé") != (v in "eɛ"): continue
        q = S.get(p, p); votos = []
        for t in A.get(q, []): votos += G.tonica(t)[:1]
        # Las dos transcripciones de WikiPron, la ancha y la estrecha, son una sola fuente.
        otra = set()
        for t in B.get(q, []):
            y = [c for c in W.reducir(t, idioma, False) if c in "aeiouəɛɔɐɨ"]
            if len(y) == nsil - (q != p and p.endswith("es") and q == p[:-2]) and delante < len(y) and y[delante] in CLASE: otra.add(CLASE[y[delante]])
        votos += otra
        c = collections.Counter(votos).most_common()
        if q in I: k, de = I[q][0], "ILG"
        elif c and (len(c) == 1 or c[0][1] > c[1][1]): k, de = c[0][0], "wikcionarios"
        elif q in H: k, de = H[q], "a mano"
        elif c: k, de = int(v in "ɛɔ"), "dudosas"
        elif q in V: k, de = V[q], "verbos"
        else: continue
        fuentes[de] += 1; datos[p] = (pos, nsil, k, int(v in "ɛɔ"))
        if de == "dudosas": dudosas.append(p)
    print(f"  fuentes: {dict(fuentes)}")
    # Para consultarlas una a una en el diccionario del ILG.
    if os.environ.get("DUDOSAS"): open(os.environ["DUDOSAS"], "w", encoding="utf-8").write("\n".join(dudosas))
    return datos


def portuguesas(idioma):
    """Palabra → (posición, sílabas, clase, regla): WikiPron, lista a mano, plurales y verbos, por ese orden."""
    D, H = W.diccionario(idioma), U.a_mano()
    # Sin nombres propios ni palabras con tilde: la tilde ya dice el timbre.
    llana = lambda p: re.fullmatch("[a-zçü]+", p) and re.search("[eo]", p)
    P = [p for p in D if llana(p)]
    fr = [l.split()[0] for f in ("pt_50k.txt", "pt_br_50k.txt") for l in open(os.path.join(W.RAIZ, "adjuntos", "diccionarios_libres", "frecuencias", f), encoding="utf-8")]
    fr = [p for p in dict.fromkeys(fr) if llana(p) and p not in D and p not in H]
    inf = {p for p in [*D, *fr, *U.VERBOS] if re.fullmatch("[a-zçáéíóúâêôãõ]+[aei]r", p)} - U.NO_INFINITIVOS
    # Las formas que no salen en las listas de frecuencias no enseñan al árbol: solo se apuntan las que falla.
    RARAS.update({p for v in inf for p in U.formas(v) if llana(p) and p not in D and p not in H} - set(fr))
    fr += sorted(RARAS)
    F = {p: k for p in fr for k in [U.verbal(p, inf)] if k is not None}
    # El plural lleva el timbre del singular, menos «ovo», «ovos» y los que son como él.
    S = {p: q for p in fr if p not in F and p[-1] == "s" for q in [next((q for q in (p[:-1], p[:-2]) if q in D or q in H), None)]
         if q and llana(q) and not re.search("o[^aeiou]+os$", p)}
    P = list(dict.fromkeys([*P, *H, *F, *S]))
    T = W.leer_tiresias(P, idioma); fuentes, chocan = collections.Counter(), []
    datos = {}
    for p, t in zip(P, T):
        x = tonica(t)
        if not x or x[0] not in "eɛoɔəʌ": continue
        v, detras, nsil, delante = x
        # Letra de la tónica: la «e» u «o» que deja detrás las vocales que toca.
        c = [(abs(sum(q in "aeiouïü" for q in p[k + 1:]) - detras), k) for k, q in enumerate(p) if q in LETRAS]
        pos = min(c)[1]
        if (p[pos] == "e") != (v in "eɛəʌ"): continue
        # Vocal del diccionario en ese mismo lugar.
        votos = collections.Counter()
        for r in W.variantes(idioma, D[p]) if p in D else ():
            y = [q for q in W.reducir(r, idioma, False) if q in "aeiouəɛɔɐɨ"]
            z = [q for q in W.reducir(t, idioma, False) if q in "aeiouəɛɔɐɨ"]
            if len(y) != len(z): continue
            q = y[delante] if delante < len(y) else ""
            if q in CLASE and (q in "eɛə") == (p[pos] == "e"): votos[CLASE[q]] += 1
        # Con dos timbres posibles vale el de la lista a mano o el de la regla.
        if votos:
            k, de = (H[p] if H.get(p) in votos else CLASE[v] if CLASE.get(v, 9) in votos else votos.most_common(1)[0][0]), "WikiPron"
            if p in H and H[p] != k: chocan.append(f"{p}{k}"); k = H[p]
        elif p in H: k, de = H[p], "a mano"
        elif p in F: k, de = F[p], "verbos"
        elif p in S: k, de = S[p], "plurales"
        else: continue
        datos[p] = (pos, nsil, k, int(v in "ɛɔ")); fuentes[de] += 1
    # El plural se mira cuando ya está el singular.
    for p in S:
        if p in datos:
            if S[p] in datos and datos[S[p]][0] == datos[p][0]: datos[p] = (*datos[p][:2], datos[S[p]][2], datos[p][3])
            else: del datos[p]
    print(f"  fuentes: {dict(fuentes)}; vale la lista a mano y no WikiPron en: {' '.join(chocan)}")
    return datos


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    idioma = ARG[0]; salida = ARG[1] if len(ARG) > 1 else os.path.join(W.RAIZ, "nucleo", "datos", f"timbre_{idioma.replace('-', '_')}.bin")
    catalan = idioma.startswith("ca"); D = M.leer() if catalan else {}
    datos, lista, V = catalanas(idioma, D) if catalan else (gallegas(idioma) if idioma == "gl-ES" else portuguesas(idioma), {}, ())
    L = sorted(datos)
    X = np.array([rasgos(p, datos[p][0], datos[p][1], datos[p][3]) for p in L], np.int32); y = np.array([datos[p][2] for p in L])
    # Los grupos llevan juntas las palabras de una familia, para no engañarse al medir.
    G = np.array([sum(map(ord, p[:4])) for p in L])
    entra = np.array([p not in RARAS for p in L])
    todo, _, mejor = ajustar((X[entra], y[entra], G[entra], list(range(11)), 0, 2500 if catalan else 600))
    h = aplicar(todo, X); mal = [(p, k) for p, k, q in zip(L, y, h) if k != q]
    print(f"{idioma}: {len(L)} palabras; las reglas solas, {100 * (y == X[:, 14]).mean():.1f} % bien ({dict(collections.Counter(y.tolist()))})")
    print(f"  palabras no vistas: {100 - 100 * mejor[0]:.1f} % bien; árbol de {mejor[1]} hojas; en la lista {len(mal)}")
    cuerpo = b"".join(struct.pack("<BBH", q, v, d) for q, v, d in todo)
    lista.update((p, k) for p, k in mal if not (catalan and p in V))
    lista = "".join(f"{p}{k}\n" for p, k in sorted(lista.items(), key=lambda x: x[0].encode("utf-8"))).encode("utf-8")
    with open(salida, "wb") as f:
        f.write(b"TIMB\x01" + bytes([N, 0, 0]) + struct.pack("<I", 12 + len(cuerpo)) + cuerpo + lista)
    print(f"  {salida}: {(12 + len(cuerpo) + len(lista)) // 1024} KB")


if __name__ == "__main__":
    main()
