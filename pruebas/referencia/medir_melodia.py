"""Mide la melodía de la voz de referencia: sus tonos, ligados a sonidos y palabras.

Uso: IDIOMA=0x10000,en-US python medir_melodia.py salida.json [n_frases] [fichero_de_frases ...]

La melodía de la referencia son puntos unidos por rectas. Para cada frase (las
de `medir_corpus.py`, más las de los ficheros que se den) empareja los sonidos
de las dos voces, como `medir_plantillas.py`, y guarda cada cláusula: 

- «frase» y «clausula» (número de orden);
- «palabras»: [escrita, nivel de acento que le da la referencia (−1 átona,
  0 rebajado, 1 normal, 2 principal), si las dos voces la leen igual];
- «sonidos»: [símbolo, comienzo, final, palabra, acento, si es núcleo,
  contexto de `--segmentos`];
- «tonos»: [instante, décimas de Hz].

Los instantes son ms de la referencia desde el comienzo de la cláusula. Son
medidas de la salida; no se lee ningún fichero de reglas. Con ellas trabaja
`entrenar_tonos.py`. Variables: PROCESOS, TIRESIAS_CLI.
"""
import itertools, json, os, re, sys
from concurrent.futures import ProcessPoolExecutor
import comparar_frases as CF
import medir_corpus as C
import medir_plantillas as P
import melodia as M


def repartir(W, n):
    """Las palabras escritas, contadas como suenan: «fais-tu» son dos, «est-ce» una, y «je ne» se dice de una vez."""
    if len(W) == n: return W
    guion = [k for k, w in enumerate(W) if "-" in w][:6]
    for m in itertools.product((1, 0), repeat=len(guion)):
        parte = {k for k, x in zip(guion, m) if x}
        L = [x for k, w in enumerate(W) for x in (w.split("-") if k in parte else [w])]
        while len(L) > n:
            k = next((k for k in range(len(L) - 1) if L[k].lower() == "je" and L[k + 1].lower() == "ne"), None)
            if k is None: break
            L[k:k + 2] = [L[k] + L[k + 1]]
        if len(L) == n: return L
    return W


def leer(textos):
    """Palabras con su nivel de acento y si las dos voces las leen igual; `None` si no casan."""
    CF.cf.PROCESOS = 1; CF.cf.CLI = M.CLI
    try: R = CF.leer([t.encode("cp1252", "replace").decode("cp1252") for t in textos], M.COD, M.IDI)
    except Exception: return [None] * len(textos)
    es = CF.se_iguala(M.IDI); out = []
    for _, W, S, N in R:
        if CF.CATALAN:
            # Junta las palabras pequeñas con la siguiente: la fuerte es la que lleva el acento del grupo.
            G = [(n, r) for (n, _), r in zip(S, CF.sin_nivel(S, M.IDI)) if r]
            if len(W) != len(N) or any(r == "?" for _, r in G): out.append(None); continue
            # Para la melodía da igual el timbre de la vocal y si la «i» de «nació» hace sílaba.
            laxo = lambda x: re.sub(r"[iu](?=ˈ?[aeouʌ])", "j", x.translate(str.maketrans("ɛɔ", "eo")))
            bien, g = CF.iguales_unidas([laxo(r) for _, r in G], [laxo(x) for x in N], True)
            out.append([[w.lower(), -1 if q is None else G[q][0], b] for w, b, q in zip(W, bien, g)]); continue
        W = repartir(W, len(N))
        if not len(W) == len(S) == len(N): out.append(None); continue
        out.append([[w.lower(), n, (CF.igualar_es(r) == CF.igualar_es(x)) if es else r == x] for w, (n, _), r, x in zip(W, S, CF.sin_nivel(S, M.IDI), N)])
    return out + [None] * (len(textos) - len(out))


def medir(t, dado, pal):
    try:
        if pal is None: return "no casan las palabras"
        fr, curvas, _, nombres = dado or P.referencias([t])[0]
        segs = C.cli("--segmentos", t)
        ctx = [[int(z) for z in s[8].split(",")] if len(s) > 8 else None for s in segs]
        valen = P.sirven(segs, [p[2] for p in pal])
        if valen is None: return "no casan las palabras"
        r = P.emparejar(fr, nombres, segs, ctx)
        if r is None or sum(r[1]) < 0.5 * len(segs): return "no casan los tramos"
        J, _ = r
        x = [(fr[a], fr[b]) for a, b in zip(J[:-1], J[1:])]
        # La «h» va dentro de la vocal que la sigue: acaba cuando arranca la voz.
        for k, s in enumerate(segs):
            if P.mudo(s) or x[k][1] > x[k][0]: continue
            j = k - 1 if s[0] == "ɫ" else k + 1
            if not 0 <= j < len(segs) or P.mudo(segs[j]): continue
            a, b = x[j]
            if j < k: c = min(a + 30, (a + b) // 2); x[j], x[k] = (a, c), (c, b)
            else:
                c = next((q for q, _, v0, v1 in curvas["av"].desde(a, b) if v0 > 5 and q > a + 8), a + (b - a) // 2)
                x[k], x[j] = (a, c), (c, b)
        pts = []
        for at, span, a, b in curvas["f0"].g:
            for q in ((at, a), (at + span, b)):
                if not pts or pts[-1] != q: pts.append(q)
        out, k, w, n = [], 0, -1, len(segs)
        while k < n:
            if P.mudo(segs[k]): k += 1; continue
            j = k
            while j < n and not P.mudo(segs[j]): j += 1
            ini, fin = x[k][0], x[j][1] if j < n else x[j - 1][1]
            son, w0 = [], w + 1
            for i in range(k, j):
                if i == k or ctx[i][9]: w += 1
                son.append([segs[i][0], x[i][0] - ini, x[i][1] - ini, w - w0, ctx[i][8], int(segs[i][1] in ("Vocal",) or segs[i][0].endswith("\u0329")), ctx[i]])
            out.append({"frase": t, "clausula": len(out), "palabras": pal[w0:w + 1], "sonidos": son,
                        "tonos": [[a - ini, f] for a, f in pts if ini <= a <= fin]})
            k = j
        return out if len(out) == sum(s[1] == "Cola" for s in segs) else "no casan las cláusulas"
    except Exception as e:
        return f"{type(e).__name__}: {e}"


def lote(textos):
    P.PARS[:] = ["f0", "av"]
    try: r = P.referencias(textos)
    except Exception: r = None
    pal = leer(textos)
    R = [medir(t, r[k] if r else None, pal[k]) for k, t in enumerate(textos)]
    # Como en `medir_plantillas`: las que se han corrido se piden otra vez, solas.
    return [medir(t, None, p) if r and x == "no casan los tramos" else x for t, p, x in zip(textos, pal, R)]


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    import collections
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 1000
    frases = C.corpus(M.IDI, n) if n else []
    for f in sys.argv[3:]:
        frases += [l.split("|")[0].strip() for l in open(f, encoding="utf-8") if l.strip() and l[0] != "#"]
    # Con cifras y abreviaturas las palabras no casan una a una.
    frases = [f for f in dict.fromkeys(frases) if not re.search(r"[\d/@#&%$€=+*_<>\[\]{}|\\]", f)]
    with ProcessPoolExecutor(int(os.environ.get("PROCESOS", "8"))) as ex:
        res = [r for l in ex.map(lote, [frases[i:i + 10] for i in range(0, len(frases), 10)]) for r in l]
    err = collections.Counter(r for r in res if isinstance(r, str))
    ok = [c for r in res if isinstance(r, list) for c in r]
    json.dump(ok, open(sys.argv[1], "w", encoding="utf-8"), ensure_ascii=False)
    print(f"{M.IDI}: {len(frases)} frases, {len(ok)} cláusulas; sin medir {dict(err.most_common(5))}")


if __name__ == "__main__":
    main()
