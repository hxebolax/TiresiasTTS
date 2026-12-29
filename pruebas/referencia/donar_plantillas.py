"""Compone las plantillas de un idioma que la voz de referencia no habla con sonidos de los que sí.

Uso: python donar_plantillas.py ca-ES[,variante...] salida.bin textos.txt [más.txt ...] [--maximo hojas]
     python donar_plantillas.py ca-ES --ver «frase»
     python donar_plantillas.py ca-ES,ca-ES-valencia,ca-ES-balear salida.bin textos.txt --medidas a.json,b.json

Con varias variantes («ca-ES,ca-ES-valencia,ca-ES-balear») hace una sola tabla para todas.

El catalán central sí se puede medir, porque lo habla Reloq-C (0x140000, `medir_plantillas.py`):
con `--medidas` manda lo medido, y de otras lenguas solo sale lo que falte para las demás
variantes (la «v» y las vocales átonas sin reducir de Valencia y Baleares).

Catalán, gallego, euskera y portugués de Portugal no tienen referencia que medir, pero casi
todos sus sonidos están en otras lenguas que sí la tienen. Este programa pasa textos del idioma
por el motor, mira en qué contexto sale cada sonido y pide su plantilla y su duración a la
lengua que mejor lo tiene (`recetas`): casi todo al español de España, para que la voz sea la
misma, y lo que él no tiene al italiano, al francés o al portugués de Brasil. Las vocales
llevan además un desplazamiento en F1 y F2 que las pone en su sitio («e» cerrada y abierta del
catalán y del gallego, vocal neutra). Con todo eso escribe unas medidas como las de
`medir_plantillas.py` y llama a `entrenar_plantillas.py`.

A quien da el sonido se le pregunta en su idioma: un vecino que no conoce («una "e" abierta») se
cambia por el suyo más parecido (`PARECIDOS`), con lo que mide y el tipo que tiene allí. El
idioma nuevo tiene que tener ya su melodía: de ella depende qué palabras destacan.

Los sitios de las vocales y las duraciones salen de grabaciones de hablantes (`nativas.py`).
Variables: TIRESIAS_CLI, PROCESOS.
"""
import collections, functools, json, os, struct, subprocess, sys, tempfile
from concurrent.futures import ProcessPoolExecutor
import medir_plantillas as P

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(os.path.dirname(AQUI))
DATOS = os.path.join(RAIZ, "nucleo", "datos")
CLI = os.environ.get("TIRESIAS_CLI", os.path.join(RAIZ, "target", "release", "tiresias-cli.exe"))
GRUPOS = [(P.TR, P.B), (P.B, P.AV), (P.AV, P.AF), (P.AF, P.OQ), (P.OQ, P.N_VAL)]
R_DUR, FRONTERA = 47, 250
# Lo que dura como poco una vocal, en ms.
MINIMO = 28.0
# Lenguas con consonantes largas propias.
CON_LARGAS = ("it-IT", "fi-FI")
# Por quién se cambia un vecino que la lengua que da el sonido no tiene, por orden.
PARECIDOS = {k: v.split() for k, v in {
    "Ah": "Schwa A", "Schwa": "Ah E", "Ea": "E", "Oa": "O", "Iu": "I", "Ih": "I", "Uh": "U", "An": "A", "En": "E", "On": "O",
    "V": "Bv B", "Bv": "B", "Dh": "D", "Gh": "G", "Sh": "S", "Zh": "Jj J", "Jh": "Jj Ch", "Ts": "Ch", "Dz": "Ch", "Ch": "Sh",
    "Ly": "L", "Lv": "L", "Ny": "N", "Ng": "N", "Th": "S", "Rr": "R Ru", "R": "Rr L", "Ru": "Rr X", "X": "H K", "H": "X", "Jj": "J",
    "Hw": "W", "Glo": "T"}.items()}
# Signos que en un idioma no son el sonido que dice su nombre: en euskera, la «z» y la «tz».
OTROS = {"eu-ES": {"Th": "S", "Dz": "Ts"}}
# Las vocales nasales de Portugal, con los nombres de las de Brasil.
NASALES = {"Ah": "An", "A": "An", "E": "En", "O": "On"}


@functools.lru_cache(None)
def fonemas():
    import entrenar_lectura as E
    return E.fonemas_rust()


@functools.lru_cache(None)
def nombres(): return {v: k for k, v in fonemas().items()}


def segmentos(idioma, t):
    """Sonidos de un texto: (nombre o None si es silencio, contexto, símbolo, duración)."""
    r = subprocess.run([CLI, "-i", idioma, "--segmentos", t], capture_output=True).stdout.decode("utf-8", "replace")
    out = []
    for x in r.splitlines():
        s = x.split("\t")
        if len(s) < 9 or P.mudo(s): out.append((None, None, "", 0.0)); continue
        out.append((nombres()[int(s[7])], [int(v) for v in s[8].split(",")], s[0], float(s[4])))
    return out


def vocal(L, i, paso):
    """La vocal más cercana en una dirección, como en `plantillas::contextos`."""
    j = i
    for _ in range(5):
        j += paso
        if not 0 <= j < len(L) or L[j][0] is None: return None
        if L[j][0] in VOCALES: return j
    return None


VOCALES = set("A E I O U Ea Oa Ae Aa Ah Schwa Ih Uh Er Iu Y Oe Oeo An En On".split())
LUGAR = {f: k + 1 for k, l in enumerate(("P B Bv F V M", "T D Dh Th", "S Z Ts Dz N Nn L Lv R Rr Ra", "Sh Zh Ch Jh Ny Ly Jj Ch2 J Hw", "K G Gh X Ng W", "Ru H Glo Tg")) for f in l.split()}


class Donante:
    """Las plantillas de una lengua (lector de `plantillas_*.bin`, como `Juego` en plantillas.rs) y lo que sabe de sus sonidos."""
    def __init__(self, idioma):
        self.idioma = idioma
        self.b = open(os.path.join(DATOS, f"plantillas_{idioma.replace('-', '_')}.bin"), "rb").read()
        self.g = [struct.unpack_from("<3I", self.b, 8 + 12 * k) for k in range(self.b[7])]
        self.tiene = {n for n, k in fonemas().items() if struct.unpack_from("<I", self.b, self.g[5][0] + 4 * k)[0]}
        # Tipo de cada sonido y lo que miden sus vocales, vistos en frases suyas.
        self.tipo, self.mide = {}, {}
        for t in open(os.path.join(RAIZ, "pruebas", "frases", idioma[:2] + ".txt"), encoding="utf-8"):
            t = t.split("|")[0].strip()
            if not t or t[0] == "#": continue
            L = segmentos(idioma, t)
            for i, (n, c, _, _) in enumerate(L):
                if n is None: continue
                if i + 1 < len(L) and L[i + 1][0]: self.tipo.setdefault(L[i + 1][0], c[5])
                for paso, r in ((-1, (13, 15)), (1, (14, 16))):
                    j = vocal(L, i, paso)
                    if j is not None: self.mide.setdefault((L[j][0], L[j][1][8] >= 1), (c[r[0]], c[r[1]]))

    @functools.lru_cache(None)
    def suyo(self, n):
        """El sonido de la lengua que más se parece a otro, o None."""
        cola = [n]
        for x in cola:
            if x in self.tiene: return x
            cola += [y for y in PARECIDOS.get(x, ()) if y not in cola]
        return None

    def fila(self, g, fon, r):
        ind, val, ancho = self.g[g]
        arbol, = struct.unpack_from("<I", self.b, ind + 4 * fonemas()[fon])
        if not arbol: return None
        i = 0
        while True:
            q, v, d = struct.unpack_from("<BBH", self.b, arbol + 4 * i)
            if q == 255: return struct.unpack_from(f"<{ancho}h", self.b, val + 2 * ancho * d)
            i = d if (r[q] > v if q < 64 else r[q & 63] == v) else i + 1

    def duracion(self, fon, r):
        f = self.fila(5, fon, r)
        return None if f is None else f[0] / 10

    def elegir(self, fon, r, dur):
        r = list(r); r[R_DUR] = min(249, int(dur / 2)); out = []
        for g in range(5):
            f = self.fila(g, fon, r)
            if f is None: return None
            out += f
        return out


@functools.lru_cache(None)
def donante(l): return Donante(l)


def traducir(idioma, d, L, i):
    """El contexto de un sonido, dicho con los sonidos de la lengua `d`."""
    c = list(L[i][1]); otros = OTROS.get(idioma, {})
    def su(j):
        n, x = L[j][0], L[j][1]
        n = otros.get(n, n)
        if x[22] and "An" in d.tiene: n = NASALES.get(n, n)
        return d.suyo(n)
    for k, j in enumerate((i - 1, i + 1, i - 2, i + 2)):
        if c[k] == FRONTERA: continue
        n = su(j)
        if n is None or n == L[j][0]: continue
        c[k] = fonemas()[n]; c[4 + k] = d.tipo.get(n, c[4 + k])
        if k < 2: c[26 + k] = LUGAR.get(n, 0)
    for paso, r in ((-1, (13, 15)), (1, (14, 16))):
        j = vocal(L, i, paso)
        m = j is not None and d.mide.get((su(j), L[j][1][8] >= 1))
        if m: c[r[0]], c[r[1]] = m
    if "An" not in d.tiene: c[22] = c[23] = c[24] = 0
    return c


class Receta:
    """De dónde sale un sonido.

    `forma`: lengua y fonema que dan la plantilla. `dura`: lengua, fonema y factor de la duración.
    `mueve`: Hz que se suman a cada formante. `roce`: lengua y fonema cuyo reparto del ruido se
    usa en lugar del suyo, y dB que se le suman.
    """
    def __init__(self, lengua, fon, dura=None, mueve=None, roce=None):
        self.forma, self.dura, self.mueve, self.roce = (lengua, fon), dura or (lengua, fon, 1.0), mueve or {}, roce


def comun(n, c):
    """Lo que no tiene el español de España, para todos los idiomas."""
    R = {"Sh": Receta("en-US", "Sh", ("en-US", "Sh", 0.95)), "Zh": Receta("fr-FR", "Zh", ("fr-FR", "Zh", 0.9)),
         "Z": Receta("fr-FR", "Z", ("fr-FR", "Z", 0.95), roce=("es-ES", "Z", -5)), "V": Receta("it-IT", "V", ("it-IT", "V", 0.9)),
         "Jh": Receta("it-IT", "Jh", ("es-ES", "Ch", 0.95)), "Dz": Receta("it-IT", "Dz", ("es-ES", "Ch", 0.95), roce=("es-ES", "Z", -5)),
         "Ts": Receta("it-IT", "Ts", ("es-ES", "Ch", 1.05), roce=("es-ES", "S", 0)), "Ly": Receta("it-IT", "Ly", ("es-ES", "Ny", 0.85)),
         "H": Receta("pt-BR", "H"), "Ru": Receta("fr-FR", "Ru")}
    # El español solo tiene la ene velar ante «k», «g» y «j»; la de «non» o «sang», del alemán.
    if n == "Ng" and c[1] not in [fonemas()[x] for x in ("K", "G", "Gh", "X")]: return Receta("de-DE", "Ng", ("es-ES", "N", 1.0))
    return R.get(n) or Receta("es-ES", n)


def catalan(n, c):
    # Las «e» y «o» átonas solo existen en valenciano (y la «o» en Baleares) y son intermedias.
    tonica = c[8] >= 1
    if n == "E" and tonica: return Receta("es-ES", "E", mueve={1: -55, 2: 70})
    if n == "O" and tonica: return Receta("es-ES", "O", mueve={1: -45, 2: -20})
    if n == "Ea": return Receta("es-ES", "E", mueve={1: 80, 2: -40})
    if n == "Oa": return Receta("es-ES", "O", mueve={1: 95, 2: 50})
    if n == "Ah": return Receta("es-ES", "A", mueve={1: -160, 2: -80})
    if n == "L": return Receta("es-ES", "L", mueve={1: 30, 2: -220})
    if n == "Z" and c[5] in SONORAS and c[1] != FRONTERA: return Receta("es-ES", "Z")
    return comun(n, c)


# Tipos de sonido (`ritmo::tipo`) de las consonantes sonoras.
SONORAS = (2, 3, 5, 6, 8, 10, 12)


def gallego(n, c):
    tonica = c[8] >= 1
    if n == "E" and tonica: return Receta("es-ES", "E", mueve={1: -45, 2: 50})
    if n == "O" and tonica: return Receta("es-ES", "O", mueve={1: -40, 2: -10})
    if n == "Ea": return Receta("es-ES", "E", mueve={1: 70, 2: -30})
    if n == "Oa": return Receta("es-ES", "O", mueve={1: 85, 2: 60})
    return comun(n, c)


def euskera(n, c):
    # La «z» es la «s» de México, más aguda; la «tz», la «ts» italiana tal cual.
    if n == "Th": return Receta("es-MX", "S", ("es-ES", "S", 1.0))
    if n == "Dz": return Receta("it-IT", "Ts", ("es-ES", "Ch", 1.05))
    if n in "AEIOU" and c[8] == 0: return Receta("es-ES", n, ("es-ES", n, 1.15))
    return comun(n, c)


def portugues(n, c):
    nasal, tonica = c[22] == 1, c[8] >= 1
    if nasal and n in NASALES: return Receta("pt-BR", NASALES[n])
    # «Branco», «mundo»: la nasal breve entre la vocal nasal y la oclusiva.
    if n in ("M", "N", "Ng") and c[23]: return Receta("es-ES", n, ("es-ES", n, 0.6))
    if n == "Ah": return Receta("pt-BR", "A", ("pt-BR", "A", 1.0 if tonica else 0.7), {1: -60})
    if n == "Iu": return Receta("en-GB", "Iu", ("en-GB", "Iu", 0.65), {1: -60})
    if n in ("U", "I") and not tonica: return Receta("pt-BR", n, ("pt-BR", n, 0.75 if n == "U" else 0.85))
    if n in VOCALES or n in ("J", "W"): return Receta("pt-BR", n)
    if n == "Lv": return Receta("en-GB", "Lv", ("pt-BR", "L", 1.0))
    if n == "L": return Receta("pt-BR", "L", ("pt-BR", "L", 0.9), {2: -150})
    if n in ("Rr", "Bv", "Dh", "Gh"): return Receta("es-ES", n)
    if n == "Ru": return Receta("fr-FR", "Ru")
    # En Brasil la «t» y la «d» ante «i» son [tʃ] y [dʒ].
    if n in "TD" and c[1] in (fonemas()["I"], fonemas()["J"], fonemas()["Iu"]): return Receta("it-IT", n, ("it-IT", n, 0.85))
    # «Os», «mesmo»: la ese que cierra sílaba.
    if n in ("Sh", "Zh") and c[5] not in (0, 1): return Receta("fr-FR", n, ("pt-BR", "S" if n == "Sh" else "Z", 0.9))
    if n in donante("pt-BR").tiene: return Receta("pt-BR", n, ("pt-BR", n, 0.9))
    return comun(n, c)


RECETAS = {"ca-ES": catalan, "ca-ES-balear": catalan, "ca-ES-valencia": catalan,
           "gl-ES": gallego, "eu-ES": euskera, "pt-PT": portugues}
# Sonidos de los que solo se toma la duración: con la forma que les dan las reglas del motor se
# entienden mejor. En catalán, a velocidad 50, la prueba de comprensión pasa de +14 a −21.
SOLO_DURACION = {"ca-ES": "A E I O U Ea Oa Ah Iu"}


def trozos(o, de, n, factor=1.0, mas=0):
    """Estira los tiempos de una curva de `n` trozos y le sube el nivel."""
    for k in range(de, de + 3 * n, 3):
        if o[k] == P.NADA: continue
        o[k] = round(o[k] * factor)
        for q in (k + 1, k + 2):
            if o[q] > 0: o[q] += mas


def plantilla(idioma, L, i):
    """Duración y plantilla de un sonido, o None si nadie lo tiene."""
    n = L[i][0]; c = L[i][1]; x = RECETAS[idioma](n, c)
    (lf, f), (ld, fd, k) = x.forma, x.dura
    def pedir(l, g):
        """Contexto para una lengua, y lo que hay que alargar porque ella no tiene consonantes largas."""
        r = traducir(idioma, donante(l), L, i)
        if r[21] and g not in VOCALES and l not in CON_LARGAS and (l, g) != ("es-ES", "Jj"): r[21] = 0; return r, 1.5
        return r, 1.0
    r, mas = pedir(ld, fd); ms = donante(ld).duracion(fd, r)
    if ms is None: return None
    ms = max(MINIMO if n in VOCALES else 5.0, ms * k * mas)
    r, _ = pedir(lf, f); suya = donante(lf).duracion(f, r); o = donante(lf).elegir(f, r, ms) if suya else None
    if o is None: return None
    if o[P.EX] > 0:
        # La explosión se encoge con el sonido.
        q = min(1.2, max(0.6, ms / suya)); o[P.EX] = round(o[P.EX] * q)
        trozos(o, P.AFX, P.N_AFX, q); trozos(o, P.AVX, P.N_AVX, q)
    if x.roce:
        l, g, mas = x.roce; r, _ = pedir(l, g); z = donante(l).elegir(g, r, ms)
        if z:
            if o[P.EX] > 0: o[P.GX:P.GX + 6] = z[P.GS:P.GS + 6]; trozos(o, P.AFX, P.N_AFX, 1.0, mas)
            else: o[P.AF:P.EX] = z[P.AF:P.EX]; trozos(o, P.AF, P.N_AF, 1.0, mas)
    for f, hz in x.mueve.items():
        for z, base in ((None, P.FA), (None, P.FB), (P.T1, P.F1M), (P.T2, P.F2M)):
            if z is None or o[z] > 0: o[base + f - 1] = max(180, o[base + f - 1] + hz)
    return ms, o


def frase(a):
    """Sonidos de unas frases con la plantilla y la duración que les tocan."""
    idioma, textos = a; out = []
    for t in textos:
        L = segmentos(idioma, t); x = []
        for i, (n, c, s, _) in enumerate(L):
            if n is None: continue
            p = plantilla(idioma, L, i)
            x.append((n, p and [fonemas()[n], s, c, 1, round(p[0]), p[1], 0.0, "f1"]))
        out.append((t, x))
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    a = sys.argv[1:]; maximo = []
    if "--maximo" in a: k = a.index("--maximo"); maximo = a[k:k + 2]; del a[k:k + 2]
    medidas = []
    if "--medidas" in a: k = a.index("--medidas"); medidas = a[k + 1].split(","); del a[k:k + 2]
    if a[1] == "--ver":
        for t, x in frase((a[0], a[2:])):
            for n, p in x: print(n, p and (p[4], "F", p[5][P.FA:P.FA + 3], p[5][P.FB:P.FB + 3], "AF", p[5][P.AF:P.EX], "EX", p[5][P.EX:P.OQ]))
        return
    idioma, salida, textos = a[0], a[1], a[2:]
    T = list(dict.fromkeys(l.split("|")[0].strip() for f in textos for l in open(f, encoding="utf-8") if l.strip() and l[0] != "#"))
    with ProcessPoolExecutor(int(os.environ.get("PROCESOS", "18"))) as ex:
        R = [x for r in ex.map(frase, [(i, T[k:k + 100]) for i in idioma.split(",")[bool(medidas):] for k in range(0, len(T), 100)]) for x in r]
    sin = collections.Counter(n for _, L in R for n, x in L if x is None)
    if sin: print("sonidos sin plantilla (seguirán las reglas generales):", dict(sin))
    # De lo medido, cuántas veces sale cada sonido tónico y átono.
    c = collections.Counter((x[0], x[2][8] >= 1) for f in medidas for r in json.load(open(f, encoding="utf-8")) for x in r[1])
    tiene = {k for k, n in c.items() if n >= 20}
    if medidas: print("de otras lenguas:", dict(collections.Counter(n + ("'" if x[2][8] >= 1 else "") for _, L in R for n, x in L if x and (x[0], x[2][8] >= 1) not in tiene)))
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, "m.json"); json.dump([[t, [x for _, x in L if x and (x[0], x[2][8] >= 1) not in tiene]] for t, L in R], open(f, "w", encoding="utf-8"), ensure_ascii=False)
        solo = None if medidas else SOLO_DURACION.get(idioma.split(",")[0]); solo = ["--solo-duracion", solo] if solo else []
        subprocess.run([sys.executable, os.path.join(AQUI, "entrenar_plantillas.py"), salida, *medidas, f, *maximo, *solo], check=True)


if __name__ == "__main__":
    main()
