"""Compara con qué fonemas leen las mismas palabras Tiresias y la voz de referencia.

Uso: IDIOMA=0x10000,en-US python comparar_fonemas.py [-n 20000] [--lista "X>ə"] [--salida f.tsv]

Las palabras son las más usadas del idioma (`adjuntos/diccionarios_libres/
frecuencias`) o las de `--palabras fichero`. La referencia dice sus fonemas con
`fonemas.exe` (véase `compilar_fonemas.sh`), en su propia notación; qué signo
suyo corresponde a cuál nuestro no se escribe a mano: se aprende alineando
todas las palabras, y lo que se aparta de la correspondencia habitual es lo
que las dos voces leen distinto.

Escribe qué parte de las palabras coincide (contando cada una lo que se usa) y
los cambios más frecuentes con ejemplos; `--lista` saca las palabras de un
cambio, `--tabla` la correspondencia aprendida y `--salida` todas las palabras
que no coinciden, de más a menos usada.
"""
import argparse, collections, math, os, re, subprocess, sys, tempfile, unicodedata
from concurrent.futures import ThreadPoolExecutor

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(os.path.dirname(AQUI))
CLI = os.environ.get("TIRESIAS_CLI", os.path.join(RAIZ, "target", "release", "tiresias-cli.exe"))
BASE = os.path.join(RAIZ, "entorno", "referencia")
FREC = os.path.join(RAIZ, "adjuntos", "diccionarios_libres", "frecuencias")
MAS = {"0x30001", "0x90000", "0x110000"}  # idiomas de la compilación aparte
PROCESOS = int(os.environ.get("PROCESOS", 20))
# Corte de fonemas de Tiresias: africadas y vocales nasales son una pieza.
PIEZA = re.compile(r"tʃ|dʒ|ts|dz|.[\u0303\u0327]?")
VOCAL_T = set("aeiouəɛɔɐɨæɑøœyɪʊʌɒɝ")


def referencia(palabras, codigo):
    """Lista de (fonemas, acentos) de cada palabra según la referencia."""
    import quiebres as Q
    exe = Q.fonemas_exe(codigo)
    lote = 400
    def uno(k):
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "p.txt")
            open(f, "wb").write(b"\n".join((p + ".").encode("cp1252") for p in palabras[k:k + lote]) + b"\n")
            r = subprocess.run([exe, codigo, f], capture_output=True)
        L = r.stdout.decode("cp1252", "replace").splitlines()
        n = len(palabras[k:k + lote])
        if len(L) != n: L = (L + [""] * n)[:n]
        return L
    with ThreadPoolExecutor(PROCESOS) as ex:
        L = [x for t in ex.map(uno, range(0, len(palabras), lote)) for x in t]
    return [trocear_ref(x) for x in L]


def trocear_ref(x):
    """`[.1ro.0zXz]` → (['r','o','z','X','z'], [None,1,None,0,None]); la cifra va con la vocal que sigue."""
    fon, ac, cifra = [], [], None
    for t in re.findall(r"`\[(.*?)\]", x):
        for m in re.finditer(r"'([^']*)'|(\d)|(.)", t):
            a, d, c = m.groups()
            if d is not None: cifra = int(d)
            elif a is not None: fon.append(a); ac.append(cifra)
            elif c not in ". ": fon.append(c); ac.append(cifra)
    return fon, ac


def tiresias(palabras, idioma):
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, "p.txt")
        open(f, "w", encoding="utf-8", newline="\n").write("\n".join(p + "." for p in palabras) + "\n")
        r = subprocess.run([CLI, "-i", idioma, "--fonemas", "-f", f], capture_output=True)
    L = r.stdout.decode("utf-8").splitlines()
    if len(L) != len(palabras): raise SystemExit(f"{len(L)} líneas para {len(palabras)} palabras: {r.stderr.decode('utf-8')[:300]}")
    out = []
    for x in L:
        fon, ac, marca = [], [], 0
        for m in PIEZA.finditer(unicodedata.normalize("NFD", x.split("  [")[0])):
            c = unicodedata.normalize("NFC", m.group())
            if c == "ˈ": marca = 1
            elif c == "ˌ": marca = 2
            elif c in " .ː|": continue
            else:
                fon.append(c)
                if unicodedata.normalize("NFD", c)[0] in VOCAL_T: ac.append(marca); marca = 0
                else: ac.append(None)
        out.append((fon, ac))
    return out


class Correspondencia:
    """Probabilidad de que un signo de la referencia sea uno o dos nuestros."""
    def __init__(self):
        self.p = None

    def coste(self, r, t):
        if self.p is None:  # primera vuelta: vocales con vocales, a bulto
            return 1.0 if t and r else 2.0
        return self.p.get((r, t), 9.0)

    def alinear(self, R, T):
        n, m = len(R), len(T)
        INF = 1e9
        D = [[INF] * (m + 1) for _ in range(n + 1)]
        V = [[None] * (m + 1) for _ in range(n + 1)]
        D[0][0] = 0
        for i in range(n + 1):
            for j in range(m + 1):
                if D[i][j] >= INF: continue
                for a, b in ((1, 1), (1, 0), (0, 1), (1, 2), (2, 1)):
                    if i + a > n or j + b > m: continue
                    r = " ".join(R[i:i + a]); t = " ".join(T[j:j + b])
                    c = D[i][j] + self.coste(r, t) + (1.0 if a + b == 3 else 0.0)
                    if self.p is None and a == b == 1: c += 0.3 * abs(i / max(1, n) - j / max(1, m))
                    if c < D[i + a][j + b]: D[i + a][j + b] = c; V[i + a][j + b] = (i, j, r, t)
        out, i, j = [], n, m
        while i or j:
            i, j, r, t = V[i][j]; out.append((r, t))
        return out[::-1]

    def aprender(self, pares, vueltas=5):
        for _ in range(vueltas):
            c = collections.Counter(x for R, T in pares for x in self.alinear(R, T))
            tot = collections.Counter()
            for (r, t), k in c.items(): tot[r] += k
            suma = sum(c.values())
            self.p = {}
            for (r, t), k in c.items():
                base = tot[r] if r else suma
                self.p[(r, t)] = min(9.0, -math.log(k / base)) + (1.0 if not r or not t else 0.0)
        self.c, self.tot = c, tot


def main():
    q = argparse.ArgumentParser()
    q.add_argument("-n", type=int, default=20000); q.add_argument("--palabras")
    q.add_argument("--lista"); q.add_argument("--cuantas", type=int, default=30); q.add_argument("--tabla", action="store_true")
    q.add_argument("--salida"); q.add_argument("--acepta", type=float, default=0.3, help="parte mínima para dar por buena una correspondencia")
    a = q.parse_args()
    codigo, idioma = os.environ.get("IDIOMA", "0x20000,es-ES").split(",")
    fich = a.palabras or os.path.join(FREC, {"pt-BR": "pt_br"}.get(idioma, idioma[:2]) + "_50k.txt")
    W, F = [], []
    for l in open(fich, encoding="utf-8"):
        c = l.split()
        if not c: continue
        w = unicodedata.normalize("NFC", c[0])
        if len(w) < 2 or not all(x.isalpha() for x in w): continue
        try: w.encode("cp1252")
        except UnicodeEncodeError: continue
        W.append(w); F.append(int(c[1]) if len(c) > 1 and c[1].isdigit() else 1)
        if len(W) >= a.n: break
    R, T = referencia(W, codigo), tiresias(W, idioma)
    ok = [k for k in range(len(W)) if R[k][0] and T[k][0]]
    C = Correspondencia()
    C.aprender([(R[k][0], T[k][0]) for k in ok[:6000]])
    buenas = {(r, t) for (r, t), k in C.c.items() if r and k / C.tot[r] >= a.acepta}
    if a.tabla:
        for r, k in C.tot.most_common(80):
            if r: print(f"  {r}: " + ", ".join(f"{t or '–'} {100 * v / k:.0f}%" for (q2, t), v in C.c.most_common() if q2 == r and v / k > 0.03) + f"  ({k})")
    igual = acento = peso = pi = pa = 0
    cambios, ej, malas = collections.Counter(), collections.defaultdict(list), []
    for k in ok:
        A = C.alinear(R[k][0], T[k][0])
        D = [(r, t) for r, t in A if (r, t) not in buenas]
        # Acento: qué vocal lo lleva, contando vocales por la alineación.
        i = j = 0; pr = pt = None
        ult = max((i2 for i2, x in enumerate(R[k][1]) if x == 1), default=None)
        nt = max((j2 for j2, x in enumerate(T[k][1]) if x == 1), default=None)
        for paso, (r, t) in enumerate(A):
            a1, b1 = len(r.split()) if r else 0, len(t.split()) if t else 0
            if ult is not None and i <= ult < i + a1: pr = paso
            if nt is not None and j <= nt < j + b1: pt = paso
            i += a1; j += b1
        mal_ac = pr is not None and pt is not None and abs(pr - pt) > 1
        peso += F[k]; igual += not D; acento += not mal_ac
        if not D and not mal_ac: pi += F[k]; pa += 1
        for r, t in D:
            c = f"{r or '–'}>{t or '–'}"; cambios[c] += F[k]; ej[c].append(k)
        if mal_ac: cambios["ACENTO"] += F[k]; ej["ACENTO"].append(k)
        if D or mal_ac: malas.append((k, D, mal_ac))
    n = len(ok)
    print(f"{idioma}: {n} palabras; iguales {100 * pa / n:.1f} % de las palabras, {100 * pi / peso:.1f} % de lo que se lee; mismos sonidos {100 * igual / n:.1f} %, mismo acento {100 * acento / n:.1f} %")
    ver = lambda k: f"{W[k]} [{' '.join(R[k][0])} | {''.join(('ˈ' if x == 1 else 'ˌ' if x == 2 else '') + s for s, x in zip(*T[k]))}]"
    if a.salida:
        with open(a.salida, "w", encoding="utf-8", newline="\n") as f:
            for k, D, m in malas: f.write(f"{W[k]}\t{F[k]}\t{ver(k)}\t{' '.join((r or '–') + '>' + (t or '–') for r, t in D)}{' ACENTO' if m else ''}\n")
    if a.lista:
        for k in ej[a.lista][:a.cuantas]: print("  " + ver(k))
        return
    for c, v in cambios.most_common(a.cuantas):
        print(f"  {c}  {len(ej[c])} palabras, {100 * v / peso:.2f} %: " + "; ".join(ver(k) for k in ej[c][:4]))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
