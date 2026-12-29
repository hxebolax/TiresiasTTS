"""Mide cómo mueve la voz de referencia cada parámetro durante cada sonido.

Uso: IDIOMA=0x20000,es-ES python medir_plantillas.py salida.json [n_frases] [fichero_de_frases ...]

Para cada frase (las de `medir_corpus.py`, más las de los ficheros que se den)
empareja los sonidos de Tiresias con los tramos de la referencia y resume lo
que hace en ellos cada parámetro con los valores que usa
`nucleo/src/plantillas.rs` (véase su módulo `val`): a dónde llegan los
formantes tras la transición, cuándo cambia la voz, cuánto dura la explosión...
Solo cuentan las palabras que las dos voces leen igual (`fonemas.exe`).

El emparejamiento es exacto: el programa de referencia está compilado para que
diga qué sonido es cada tramo (`quiebres.evv_fon`), y `NOMBRES` y `sucesiones`
dicen con qué nombres y en cuántos tramos hace cada sonido de Tiresias (dos las
africadas y las consonantes dobles, ninguno la «h», que va dentro de la vocal
siguiente...). Un sonido cuyo nombre no casa no se mide, ni sus vecinos.

Guarda por frase [frase, sonidos], y por sonido [fonema, símbolo, contexto,
tramos, ms en la referencia, valores, lo que se aparta de la curva medida la
que dibujan esos valores, en unidades de `ESCALA`, y en qué parámetro].

Son medidas de la salida; no se lee ningún fichero de reglas ni de datos de la
referencia. Con ellas trabaja `entrenar_plantillas.py`. Variables: PROCESOS,
TIRESIAS_CLI y LOTE, cuántas frases se piden a la referencia en cada llamada
(10 si no se dice). Con `LOTE=1` cada frase se mide sola; hace falta en francés
de Canadá, donde la referencia alarga la primera vocal de una frase que va
detrás de otra en el mismo texto.
"""
import bisect, collections, json, os, subprocess, sys, tempfile
from concurrent.futures import ProcessPoolExecutor
import numpy as np
import medir_corpus as C
import melodia as M
import quiebres as Q

PARS = "f1 f2 f3 f4 f5 b1 b2 b3 b4 b5 av ah af tl oq di a1f a2f a3f a4f a5f ab fnz".split()


class Pista:
    """Curva de un parámetro: tramos rectos (inicio, duración, valor inicial, valor final)."""
    def __init__(self):
        self.t, self.g = [], []

    def pon(self, at, span, v0, v1):
        if self.g and self.g[-1] == (at, span, v0, v1): return
        k = bisect.bisect_right(self.t, at)
        self.t.insert(k, at); self.g.insert(k, (at, span, v0, v1))

    def en(self, ms):
        k = bisect.bisect_right(self.t, ms) - 1
        if k < 0: return float(self.g[0][2]) if self.g else 0.0
        at, span, v0, v1 = self.g[k]
        if span <= 0 or ms >= at + span: return float(v1)
        return v0 + (v1 - v0) * (ms - at) / span

    def desde(self, x, y):
        """Tramos que empiezan en [x, y)."""
        a, b = bisect.bisect_left(self.t, x - 0.01), bisect.bisect_left(self.t, y - 0.01)
        return self.g[a:b]


def referencias(textos):
    """Fronteras (ms), curvas, cuadros y nombres de los tramos de la referencia para cada oración.

    Se piden todas en una sola llamada (arrancar el programa es lo que más
    tarda). Si no salen tantos grupos como oraciones devuelve `None`.
    """
    with tempfile.TemporaryDirectory() as w:
        a, k = os.path.join(w, "a.txt"), os.path.join(w, "k.txt")
        env = dict(os.environ, EVV_ARRAY_TAP=a, EVV_KLATT_TAP=k)
        t = " ".join(textos)
        subprocess.run([Q.evv_fon(M.COD), "-L", M.COD, "-s", "50", "-o", os.path.join(w, "x.wav"), t.encode("cp1252", "replace").decode("cp1252")], env=env, capture_output=True)
        grupos, ult, nombre = [], None, []
        for l in open(a, encoding="latin-1"):
            if l.startswith("fon "): nombre.append(l[4:].split("\t")[0])
            elif l.startswith("run "):
                q = l.split(); x, y = int(q[2]), int(q[4])
                if x == 0 and ult != 0:
                    # Los tiempos empiezan de cero en cada oración.
                    grupos.append([[0], {p: Pista() for p in PARS}, [], 0, []]); ult = 0
                if y > x: grupos[-1][0].append(y); grupos[-1][3] = ult = y; grupos[-1][4].append("+".join(nombre)); nombre = []
            elif l.startswith("at "):
                p = l.rstrip("\n").split("\t")
                if p[1] in PARS:
                    v0, v1 = p[3].split("..")
                    grupos[-1][1][p[1]].pon(int(p[0][3:]), int(p[2].split()[1]), int(v0), int(v1))
        if len(textos) == 1 and len(grupos) > 1:
            # Un solo texto con varias oraciones: se pegan una tras otra.
            todo, base = [[0], {p: Pista() for p in PARS}, [], 0, []], 0
            for fr, P, _, largo, nombres in grupos:
                todo[0] += [base + x for x in fr[1:]]; todo[4] += nombres
                for p in PARS:
                    for at, span, v0, v1 in P[p].g: todo[1][p].pon(base + at, span, v0, v1)
                base += largo
            todo[3] = base; grupos = [todo]
        if len(grupos) != len(textos): return None
        ms, g = 0.0, 0
        with open(k) as f:
            next(f)
            for l in f:
                r = l.rstrip("\n").split("\t")
                while g + 1 < len(grupos) and ms >= grupos[g][3] - 0.5: ms -= grupos[g][3]; g += 1
                grupos[g][2].append(r); ms += float(r[0])
    return [g[:3] + g[4:] for g in grupos]


NADA = 999
# Trozos rectos con que se describe cada curva: voz, aspiración, voz durante la
# explosión, inclinación espectral, roce, roce de la explosión, apertura de la
# glotis y voz quebrada.
N_AV, N_AH, N_AVX, N_TL, N_AF, N_AFX, N_OQ = 5, 4, 3, 3, 4, 4, 4
# Comienzo de cada parte de la plantilla, como en el módulo `val` de plantillas.rs.
TR, FA, FB, F5, T1, F1M, T2, F2M, FNZ, B = 0, 1, 5, 9, 10, 11, 15, 16, 20, 24
AV = 29; AH = AV + 3 * N_AV; AVX = AH + 3 * N_AH; TL = AVX + 3 * N_AVX
AF = TL + 3 * N_TL; GS = AF + 3 * N_AF; EX = GS + 6; AFX = EX + 1; GX = AFX + 3 * N_AFX
OQ = GX + 6; DI = OQ + 3 * N_OQ; N_VAL = DI + 3 * N_OQ
RAMAS = ("a1f", "a2f", "a3f", "a4f", "a5f", "ab")
# Diferencia que se oye con claridad en cada parámetro.
ESCALA = dict(f1=60, f2=120, f3=200, f4=400, av=6, ah=12, af=8, tl=12, oq=12, di=20, fnz=90)


def trozos(P, x, tb, cuantos):
    """La curva entre x y tb en trozos rectos: (comienzo, valor al empezar, valor al acabar)."""
    e, dur = 0.02, tb - x
    cortes = {0.0}
    for at, span, v0, v1 in P.g:
        if x <= at < tb: cortes.add(float(at - x))
        if x < at + span < tb: cortes.add(float(at + span - x))
    T = sorted(cortes) + [dur]
    L = []
    for a, b in zip(T[:-1], T[1:]):
        if b - a <= 1.5 and dur > 3: continue  # rampas de 1 ms: son saltos
        L.append([a, P.en(x + a + e), P.en(x + b - e), b])
    if not L: L = [[0.0, P.en(x + e), P.en(tb - e), dur]]
    L[0][0] = 0.0
    for q, r in zip(L[:-1], L[1:]): r[0] = q[3] if r[0] - q[3] <= 2 else r[0]
    def junta(q, r):
        """Lo que se aparta de una sola recta el punto en que se unen."""
        m = q[1] + (r[2] - q[1]) * (r[0] - q[0]) / max(1e-6, r[3] - q[0])
        return max(abs(q[2] - m), abs(r[1] - m))
    while len(L) > 1:
        k = min(range(len(L) - 1), key=lambda k: junta(L[k], L[k + 1]))
        if junta(L[k], L[k + 1]) > 0.8 and len(L) <= cuantos: break
        L[k:k + 2] = [[L[k][0], L[k][1], L[k + 1][2], L[k + 1][3]]]
    out = [z for q in L for z in (q[0], q[1], q[2])]
    return out + [NADA, L[-1][2], L[-1][2]] * (cuantos - len(L))


def valores(P, x, y, inicial):
    """Los valores de la plantilla de un sonido que ocupa [x, y] en la referencia."""
    e = 0.02
    dur = y - x
    FOR = ("f1", "f2", "f3", "f4")
    # Transición de los formantes: el tramo más corto con que empiezan F1, F2 o F3.
    tr = dur
    if inicial:
        tr = 1
    else:
        for p in ("f1", "f2", "f3"):
            g = [z for z in P[p].desde(x, min(y, x + 3)) if z[2] != z[3]]
            if g: tr = min(tr, g[0][0] - x + g[0][1])
        # Tras una «s» o parecida, la consonante cambia de sitio de golpe.
        if any(abs(z[2] - P[p].en(z[0] - e)) > 5 or (z[1] <= 1 and abs(z[3] - z[2]) > 5) for p in ("f1", "f2", "f3", "f4", "af") for z in P[p].desde(x, x + 2)): tr = 1
        if tr >= dur:
            # Nadie llega a su sitio dentro del sonido: ¿hay algún quiebre a mitad?
            q = [z[0] - x for p in ("f1", "f2", "f3") for z in P[p].desde(x + 3, y - 2) if z[0] - x >= 8]
            tr = min(q) if q else dur
            # Si nada se mueve no hay transición: ya está en su sitio.
            if all(max(P[p].en(x + e + k * (dur - 2 * e) / 6) for k in range(7)) - min(P[p].en(x + e + k * (dur - 2 * e) / 6) for k in range(7)) < 5 for p in FOR): tr = 1
    ta = x + tr if not inicial else x + 1
    # Explosión: la fuente de roce salta hacia arriba y sigue hasta el final.
    # Si salta nada más empezar no es una explosión, es que el roce entra un
    # poco tarde (la «s» tras «n»).
    ex, tb = 0, y
    for at, span, v0, v1 in P["af"].desde(x + 1, y):
        antes = P["af"].en(at - e)
        if max(v0, v1) - antes >= 12 and (v0 - antes >= 12 or span <= 6) and at - x >= 2 and P["af"].en(y - 1) > 5:
            if at - x < 8 and y - at > 25: continue
            ex, tb = y - at, at
            break
    te = tb - e
    tm = (min(ta, te) + te) / 2
    o = [tr]
    o += [P[p].en(ta) for p in FOR]
    # Hasta dos puntos intermedios: donde los formantes más se apartan de la
    # recta que va del final de la transición al final del sonido (las vocales
    # nasales se quedan quietas y cambian de golpe al acabar; la «dʒ» salta al
    # abrirse). En ms antes del final; 0 = no se usa.
    CUR = FOR + ("fnz",)
    curva = [(ta + e if inicial else min(ta, y - e), [P[p].en(min(ta + e, y - e)) for p in CUR]), (y - e, [P[p].en(y - e) for p in CUR])]
    cand = sorted({z + s for p in CUR for g in P[p].desde(ta, y) for z in (g[0], g[0] + g[1]) for s in (-e, e) if ta + 3 < z < y - 3})
    cand = [(z, [P[p].en(z) for p in CUR]) for z in cand]
    for _ in range(2):
        mejor = None
        for z, v in cand:
            k = next(k for k in range(1, len(curva)) if z <= curva[k][0])
            (a, va), (b, vb) = curva[k - 1], curva[k]
            u = (z - a) / max(1e-6, b - a)
            d = sum(abs(r - q - u * (w - q)) / ESCALA[p] for p, r, q, w in zip(CUR, v, va, vb))
            if d > (mejor[0] if mejor else 0.12): mejor = (d, k, (z, v))
        if not mejor: break
        curva.insert(mejor[1], mejor[2])
    med = [(max(1, round(y - z)), v) for z, v in curva[1:-1]]
    # Un salto son dos puntos en el mismo instante: se separan 1 ms.
    if len(med) == 2 and med[0][0] <= med[1][0]: med[0] = (med[1][0] + 1, med[0][1])
    med += [(0, curva[-1][1])] * (2 - len(med))
    o += curva[-1][1][:4] + [P["f5"].en((ta + y) / 2)]
    for z, v in med: o += [z] + v[:4]
    o += [curva[0][1][4], med[0][1][4], med[1][1][4], curva[-1][1][4]]
    o += [P[f"b{k}"].en((max(ta, x + 1) + y) / 2) for k in (1, 2, 3, 4, 5)]
    quieto = [0, 0, 0] + [NADA, 0, 0] * 9
    o += trozos(P["av"], x, tb, N_AV) + trozos(P["ah"], x, tb, N_AH)
    o += trozos(P["av"], tb, y, N_AVX) if ex else quieto[:3 * N_AVX]
    o += trozos(P["tl"], x, tb, N_TL)
    o += trozos(P["af"], x, tb, N_AF) + [P[r].en(tm) for r in RAMAS]
    o += [ex] + (trozos(P["af"], tb, y, N_AFX) if ex else quieto[:3 * N_AFX])
    o += [P[r].en(tb + ex / 2) for r in RAMAS] if ex else [0] * 6
    o += trozos(P["oq"], x, y, N_OQ) + trozos(P["di"], x, y, N_OQ)
    return [int(round(v)) for v in o]


def rehecha(o, P, x, y, inicial):
    """Cuánto se aparta de la referencia la curva que el motor dibuja con los
    valores `o` (mayor diferencia de cada parámetro, en unidades de `ESCALA`).

    Imita `por_plantilla` de acustica.rs; las transiciones salen del valor que
    llevaba la referencia al empezar."""
    dur, e = y - x, 0.02
    tr, ex = min(o[TR], dur), o[EX]
    te = dur - ex
    def recta(puntos, t): return float(np.interp(t, [a for a, _ in puntos], [b for _, b in puntos]))
    def de_trozos(de, n, fin, t):
        L = [o[de + 3 * k:de + 3 * k + 3] for k in range(n) if k == 0 or o[de + 3 * k] < NADA]
        for k in range(len(L) - 1, -1, -1):
            if t >= L[k][0]:
                b = L[k + 1][0] if k + 1 < len(L) else fin
                return L[k][1] + (L[k][2] - L[k][1]) * min(1.0, (t - L[k][0]) / max(1e-6, b - L[k][0]))
        return L[0][1]
    out = {}
    def forma(ini, q, a, b, m1, m2):
        """Los formantes y el cero nasal: transición, hasta dos puntos intermedios y final."""
        L = [(0, ini), (max(tr, 0.01), a)]
        for z, w in ((o[T1], m1), (o[T2], m2)):
            if z and dur - z > L[-1][0] + 0.3: L.append((dur - z, w))
        return recta(L + [(dur + 0.02, b)], q)
    for t in np.arange(1.5, dur - 0.5, max(1.0, dur / 40)):
        v = {f"f{k + 1}": forma(P[f"f{k + 1}"].en(x - e if x else 0), t, o[FA + k], o[FB + k], o[F1M + k], o[F2M + k]) for k in range(4)}
        v["fnz"] = forma(P["fnz"].en(x), t, o[FNZ], o[FNZ + 3], o[FNZ + 1], o[FNZ + 2])
        if t < te:
            v["av"], v["ah"], v["tl"], v["af"] = (de_trozos(a, n, te, t) for a, n in ((AV, N_AV), (AH, N_AH), (TL, N_TL), (AF, N_AF)))
        else:
            v["av"], v["ah"], v["tl"], v["af"] = de_trozos(AVX, N_AVX, ex, t - te), 0, 0, de_trozos(AFX, N_AFX, ex, t - te)
        v["oq"], v["di"] = de_trozos(OQ, N_OQ, dur, t), de_trozos(DI, N_OQ, dur, t)
        if inicial and t < 3: continue
        for p, z in v.items():
            # Los saltos de la referencia duran 1 o 2 ms: se perdona ese desfase.
            d = min(abs(z - P[p].en(x + t + h)) for h in (-1.6, 0, 1.6)) / ESCALA[p]
            if d > out.get(p, 0): out[p] = d
    return out


def iguales(textos):
    """Para cada texto, si cada palabra suena igual en las dos voces (`None` si no casan).

    Un sonido solo sirve de medida si la referencia dice de verdad ese sonido:
    una «a» leída como «æ» estropearía la plantilla de las dos.
    """
    import comparar_frases as CF
    # `comparar_frases` reparte entre hilos; aquí ya hay un proceso por núcleo.
    CF.cf.PROCESOS = 1; CF.cf.CLI = M.CLI
    try: R = CF.leer([t.encode("cp1252", "replace").decode("cp1252") for t in textos], M.COD, M.IDI)
    except Exception: return [None] * len(textos)
    es = CF.se_iguala(M.IDI); out = []
    for _, _, S, N in R:
        if CF.CATALAN: out.append(CF.iguales_unidas([r for r in CF.sin_nivel(S, M.IDI) if r], N)); continue
        S = [CF.igualar_es(r) if es else r for r in CF.sin_nivel(S, M.IDI)]; N = [CF.igualar_es(x) for x in N] if es else N
        out.append([a == b for a, b in zip(S, N)] if len(S) == len(N) else None)
    return out + [None] * (len(textos) - len(out))


def mudo(s): return s[1] in ("Pausa", "Cola", "Silencio")


def sirven(segs, bien):
    """Qué sonidos de `--segmentos` valen: los de palabras iguales, con vecinos iguales en los bordes."""
    pal, k, callado = [], -1, True
    for s in segs:
        if not mudo(s) and (callado or s[8].split(",")[9] == "1"): k += 1
        pal.append(None if mudo(s) else k); callado = mudo(s)
    if bien is None or k + 1 != len(bien): return None
    vale = lambda j: not (0 <= j < len(pal)) or pal[j] is None or bien[pal[j]]
    return [pal[j] is not None and vale(j) and vale(j - 1) and vale(j + 1) for j in range(len(pal))]


# Nombre que da la referencia a cada sonido nuestro; varios si lo reparte entre
# dos. Lo que no está aquí se llama igual en las dos voces.
_ES = {"j": "y", "b": "b B", "d": "d D", "g": "g G", "β": "B b", "ð": "D d", "ɣ": "G g", "θ": "T", "z": "s z", "x": "j", "ʝ": "Y L y", "n": "n ng m",
       "ŋ": "ng n", "ɲ": "N", "ɾ": "r", "r": "R"}
_EN = {"j": "y", "h": "", "n̩": "n", "æ": "A", "ð": "D", "θ": "T", "ŋ": "G", "ɑ": "a", "ɔ": "c @", "ə": "x", "ɛ": "E", "ɝ": "R", "ɨ": "X", "ɪ": "I",
       "ɹ": "r", "ɾ": "F", "ʃ": "S", "ʒ": "Z", "ʊ": "U", "ʌ": "H", "ʔ": "?"}
_FR = {"ø": "eu", "œ": "oe", "ɑ": "a A", "ɔ": "c", "ə": "x @E oe", "ɛ": "E", "ɥ": "H", "ɲ": "nj", "ʁ": "r", "ʃ": "S", "ʒ": "Z", "ɨ": "Y", "ɪ": "I", "ʊ": "U"}
# El catalán de Reloq-C (0x140000) nombra las vocales sin su timbre: «a» también es la neutra.
_CA = {**_ES, "ʌ": "a", "ə": "a", "ɔ": "o", "ɛ": "e", "ʃ": "S", "ʒ": "Z", "ʎ": "L", "z": "s z", "s": "s z", "k": "k g G", "ɣ": "G g", "ɲ": "N n"}
NOMBRES = {
    "ca": _CA,
    "es": _ES, "en": _EN, "fr": _FR,
    "de": {"a": "A", "h": "", "æ": "E:", "ç": "X", "ø": "oe", "œ": "OE", "ŋ": "G", "ɑ": "a", "ɔ": "O", "ə": "@", "ɛ": "E", "ɨ": "Y", "ɪ": "I", "ʁ": "R r",
           "ʃ": "S", "ʊ": "U", "ʌ": "R"},
    "it": {"j": "y", "n": "n G", "ŋ": "G", "ɔ": "c", "ɛ": "E", "ɲ": "N", "ɾ": "r", "r": "R", "ʃ": "S", "ʎ": "L"},
    "pt": {"h": "R", "j": "y Y", "w": "w W", "ɑ": "a", "ɔ": "c o", "ɛ": "E e", "ɲ": "N", "ɾ": "r", "ʃ": "S", "ʒ": "Z", "ʎ": "ly", "ŋ": "G"},
    "fi": {"h": "", "j": "I j", "w": "U w", "ɥ": "Y", "æ": "A", "ø": "O", "ŋ": "G", "ɑ": "a", "r": "R", "ɾ": "r", "ʃ": "S"},
}
AFRICADAS = {"tʃ": ("t", "S"), "dʒ": ("d", "Z"), "ts": ("t", "s"), "dz": ("d", "z")}


def sucesiones(segs, ctx, k):
    """Nombres de los tramos, en orden, con que puede salir el sonido k en la referencia."""
    s, c, tabla = segs[k][0], ctx[k], NOMBRES[M.IDI[:2]]
    if mudo(segs[k]): return [("#",)]
    if s in AFRICADAS:
        a, b = AFRICADAS[s]
        return [(a, a, b)] if c[21] else [(a, b)]
    if s == "ɫ" and M.IDI == "en-GB": return [(), ("L",)]
    unos = tabla.get(s, s).split(" ") if s in tabla else [s]
    if unos == [""]: return [()]
    if c[22]:
        # En francés, la nasal de «bon» se llama «o~».
        if s == "ɔ" and "o" not in unos: unos = unos + ["o"]
        out = []
        for x in unos: out += [(x + "~",), (x + "~", "N"), (x + "~", "M")]
        return out
    if c[21] and segs[k][1] != "Vocal" and s != "ʝ":
        return [(x, y) for x in unos for y in unos]
    out = [(x,) for x in unos]
    if M.IDI == "en-GB":
        # «label»: la vocal y la «l» son un solo tramo; «tree», «dry»: africadas.
        if s == "ə" and k + 1 < len(segs) and segs[k + 1][0] == "ɫ": out.append(("L",))
        if s in "td": out.append((s, "S" if s == "t" else "Z"))
    return out


def emparejar(F, nombres, segs, ctx):
    """Tramo de la referencia en que empieza cada sonido, y cuáles casan por el nombre."""
    n, m = len(segs), len(nombres)
    # Un tramo puede llevar delante los nombres de lo que no ocupa tiempo.
    N = [x.split("+") for x in nombres]
    casa = lambda j, suc: j + len(suc) <= m and all(a in N[j + i] for i, a in enumerate(suc))
    INF = 1e9
    D = np.full((n + 1, m + 1), INF); V = np.zeros((n + 1, m + 1), int); B = np.zeros((n + 1, m + 1), bool); D[0, 0] = 0
    for k in range(n):
        S = sucesiones(segs, ctx, k); dur = float(segs[k][4])
        normal = len(S[0])
        for j in np.flatnonzero(D[k] < INF):
            def pon(r, c, bien):
                # La duración solo desempata; las pausas no se comparan.
                if not mudo(segs[k]) and r: c += min(20.0, 0.15 * abs(F[j + r] - F[j] - dur))
                x = D[k, j] + c
                if x < D[k + 1, j + r]: D[k + 1, j + r] = x; V[k + 1, j + r] = r; B[k + 1, j + r] = bien
            for suc in S:
                if casa(j, suc): pon(len(suc), 0, True)
            # La cola y la pausa que la sigue son un solo tramo de silencio.
            if mudo(segs[k]) and k and mudo(segs[k - 1]): pon(0, 0, True)
            for r in range(4):
                if j + r <= m: pon(r, 60 + 30 * abs(r - normal), False)
    if D[n, m] >= INF: return None
    j, out, bien = m, [m], []
    for k in range(n, 0, -1): bien.append(bool(B[k, j])); j -= int(V[k, j]); out.append(j)
    return out[::-1], bien[::-1]


def medir(t, dado=None, bien=None, revisar=True):
    try:
        fr, P, _, nombres = dado or referencias([t])[0]
        segs = C.cli("--segmentos", t)
        ctx = [[int(z) for z in s[8].split(",")] if len(s) > 8 else None for s in segs]
        valen = sirven(segs, bien)
        if valen is None: return "no casan las palabras"
        r = emparejar(fr, nombres, segs, ctx)
        if r is None or sum(r[1]) < 0.5 * len(segs): return "no casan los tramos"
        J, casan = r
        valen = [v and all(casan[max(0, k - 1):k + 2]) for k, v in enumerate(valen)]
        F = [float(x) for x in fr]
        lim = [(F[a], F[b]) for a, b in zip(J[:-1], J[1:])]
        for k, s in enumerate(segs):
            # Un sonido sin tramo propio comparte el de su vecino.
            if mudo(s) or lim[k][1] > lim[k][0]: continue
            if not valen[k]: continue
            if s[0] == "ɫ":  # «label»: la vocal neutra es solo la transición
                x, y = lim[k - 1]; c = min(x + 30, (x + y) / 2); lim[k - 1], lim[k] = (x, c), (c, y)
            elif k + 1 < len(segs) and not mudo(segs[k + 1]):  # «h»: hasta que arranca la voz
                x, y = lim[k + 1]
                v = next((a for a, span, v0, v1 in P["av"].desde(x, y) if v0 > 5 and a > x + 8), None)
                if v is None or y - v < 8: valen[k] = valen[k + 1] = False
                else:
                    # Los saltos de la referencia duran 1 ms.
                    lim[k], lim[k + 1] = (x, v - 1.0), (v - 1.0, y)
        out = []
        for k, s in enumerate(segs):
            x, y = lim[k]
            if not valen[k] or y - x < 4: continue
            inicial = k == 0 or mudo(segs[k - 1])
            o = valores(P, x, y, inicial)
            d = rehecha(o, P, x, y, inicial) if revisar else {}
            peor = max(d, key=d.get) if d else "f1"
            out.append([int(s[7]), s[0], ctx[k], J[k + 1] - J[k], int(round(y - x)), o, round(float(d.get(peor, 0)), 2), peor])
        return [t, out]
    except Exception as e:
        return f"{type(e).__name__}: {e}"


def medir_lote(a):
    textos, revisar = a
    try: r = referencias(textos)
    except Exception: r = None
    bien = iguales(textos)
    R = [medir(t, r[k] if r else None, bien[k], revisar) for k, t in enumerate(textos)]
    # Si una oración se parte en dos y otra se une a la siguiente, el reparto se
    # corre aunque cuadre la cuenta: esas se piden otra vez, solas.
    return [medir(t, None, b, revisar) if r and x == "no casan los tramos" else x for t, b, x in zip(textos, bien, R)]


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 1000
    frases = C.corpus(M.IDI, n) if n else []
    for f in sys.argv[3:]:
        frases += [l.split("|")[0].strip() for l in open(f, encoding="utf-8") if l.strip() and l[0] != "#"]
    frases = list(dict.fromkeys(frases))
    with ProcessPoolExecutor(int(os.environ.get("PROCESOS", "8"))) as ex:
        lote = max(1, int(os.environ.get("LOTE", "10")))
        res = [r for l in ex.map(medir_lote, [(frases[i:i + lote], i % (8 * lote) == 0) for i in range(0, len(frases), lote)]) for r in l]
    err = collections.Counter(r for r in res if isinstance(r, str))
    ok = [r for r in res if isinstance(r, list) and r[1]]
    json.dump(ok, open(sys.argv[1], "w", encoding="utf-8"), ensure_ascii=False)
    # Revisar cada curva lleva su tiempo: se hace con una de cada ocho tandas.
    S = [s for r in ok for s in r[1]]; vistas = {t for i in range(0, len(frases), 8 * lote) for t in frases[i:i + lote]}
    V = [s for r in ok if r[0] in vistas for s in r[1]]
    mal = collections.Counter((s[1], s[7]) for s in V if s[6] > 1); tot = collections.Counter(s[1] for s in V)
    print(f"{M.IDI}: {len(frases)} frases, {len(ok)} medidas, sin medir {dict(err.most_common(4))}; {len(S)} sonidos; la plantilla los dibuja mal en {100 * sum(mal.values()) / max(1, len(V)):.1f} %: "
          + ", ".join(f"{f} {p} {c} de {tot[f]}" for (f, p), c in mal.most_common(12)))


if __name__ == "__main__":
    main()
