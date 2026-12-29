"""Muestra los tonos con que la referencia construye la melodía de un texto.

Uso: tonos.py [-s velocidad] [-p tono] [-P inflexion] texto...

La referencia inserta la melodía como una lista de puntos (instante, f0).
Cada punto es un nivel entero, en tantos por ciento de la «ventana» de la voz:

    f0 = B' + nivel · V / 100      V = P · inflexión / 100      B = P − 0,9 · V

donde P es el tono de la voz en décimas de hercio y B' es la base B con la
declinación de la sílaba en que cae el punto (unas tres décimas por sílaba).
Esta herramienta deshace esa cuenta y escribe, para cada punto, el segmento
en que cae y su nivel:

    == La casa es bonita.
      _l°:50 a°:36 _k:120 A:78 s:100 a:41 ...        segmentos y su duración (ms)
      _l°+0/50=50  _k+28/120=100  A+0/78=80  a+33/41=180  ...

«A+0/78=80» es un punto de nivel 80 a 0 ms del comienzo de un segmento «A» que
dura 78 ms. Los segmentos son los de Tiresias (hace falta que ambos motores
dividan el texto en los mismos sonidos; si no, se numeran s0, s1...): en
mayúscula la vocal tónica, «_» delante del primer sonido de cada palabra, «°»
tras los de las palabras átonas y «#Punto», «#Coma»... al acabar cada cláusula.
Un nivel con «~» delante es aproximado: no se pudo deshacer la declinación.

Variables: TIRESIAS_CLI (ruta de tiresias-cli.exe) e IDIOMA (p. ej. 0x10000,en-US).
"""
import math, os, subprocess, sys, tempfile
import quiebres as Q

D = os.path.dirname(os.path.abspath(__file__))
CLI = os.environ.get("TIRESIAS_CLI", os.path.abspath(os.path.join(D, "..", "..", "target", "release", "tiresias-cli.exe")))
COD, IDI = os.environ.get("IDIOMA", "0x20000,es-ES").split(",")
VOCALES = set("A E I O U Ea Oa Ae Aa Ah Schwa Ih Uh Er Iu Y Oe Oeo An On En".split())


def referencia(texto, extra=()):
    """Segmentos [(inicio, fin)] y puntos de f0 [(ms, décimas de Hz)] de la referencia."""
    with tempfile.TemporaryDirectory() as w:
        a = os.path.join(w, "a.txt")
        env = dict(os.environ, EVV_ARRAY_TAP=a)
        subprocess.run([Q.evv(COD), "-L", COD, *extra, "-o", os.path.join(w, "x.wav"), texto.encode("cp1252", "replace").decode("cp1252")], env=env, capture_output=True)
        segs, pts, off, fin = [], [], 0, 0
        for l in open(a, encoding="latin-1"):
            if l.startswith("run "):
                q = l.split(); x, y = int(q[2]), int(q[4])
                if x + off < fin - 2: off = fin
                if y > x: segs.append((x + off, y + off))
                fin = max(fin, y + off)
            elif l.startswith("at ") and "\tf0\t" in l:
                p = l.strip().split("\t")
                at = int(p[0][3:]) + off; span = int(p[2].split()[1]); v0, v1 = map(int, p[3].split(".."))
                for punto in ((at, v0), (at + span, v1)):
                    if not pts or pts[-1] != punto: pts.append(punto)
    return segs, pts


def segmentos_tiresias(texto):
    """Etiquetas de los segmentos de Tiresias y si cada uno es vocal."""
    env = dict(os.environ, TIRESIAS_DEPURA_F0="1")
    with tempfile.TemporaryDirectory() as w:
        p = subprocess.run([CLI, "-i", IDI, "--cuadros", os.path.join(w, "c.txt"), texto], env=env, capture_output=True)
    et, voc = [], []
    for l in p.stderr.decode("utf-8", "replace").splitlines():
        if not l.startswith("SEGS "): continue
        w = l.split()
        for s in w[4:]:
            fon, marcas, _ = s.split("/")
            e = fon.upper() if marcas[0] == "1" else fon.lower()
            if "i" in marcas: e = "_" + e
            if "f" in marcas[1:]: e += "°"
            et.append(e); voc.append(fon in VOCALES)
        et.append("#" + w[1]); voc.append(False)
    return et, voc


def tonos(texto, tono=65, infl=30, extra=()):
    segs, pts = referencia(texto, ["-p", str(tono), "-P", str(infl), *extra])
    p0 = referencia("a", ["-p", str(tono), "-P", "0"])[1][0][1]
    v = infl * p0 // 100
    b = p0 - v * 9 // 10
    paso = int(2048 * math.log(b / (b - 30)) / 10) if b > 60 else 0
    et, voc = segmentos_tiresias(texto)
    if len(et) + 1 == len(segs) and segs[0][1] - segs[0][0] < 10:
        et, voc = ["^"] + et, [False] + voc
    ok = len(et) == len(segs)
    print("==", texto)
    if ok:
        print("  " + " ".join(f"{e}:{y - x}" for e, (x, y) in zip(et, segs)))
        # Sílaba de cada segmento dentro de su cláusula: la de la vocal siguiente.
        sil, c = [], 0
        for i, es_vocal in enumerate(voc):
            sil.append(c + 1)
            if es_vocal: c += 1
            if et[i].startswith("#"):
                j = i
                while j >= 0 and sil[j] == c + 1 and not et[j].startswith("#"):
                    sil[j] = c; j -= 1
                sil[i] = max(c, 1); c = 0
    else:
        print(f"  (la referencia tiene {len(segs)} segmentos y Tiresias {len(et)}: " + " ".join(et) + ")")
        print("  " + " ".join(f"s{i}:{y - x}" for i, (x, y) in enumerate(segs)))
    out = []
    for t, f in pts:
        k = next((i for i, (x, y) in enumerate(segs) if x <= t < y), len(segs) - 1)
        x, y = segs[k]
        nivel = None
        if ok and v:
            for s in (sil[k], sil[k] - 1, sil[k] + 1):
                if s < 1: continue
                bs = int(b * math.exp(-min(127, paso * (s - 1)) / 2048))
                cand = [n for n in range(-60, 260) if abs(bs + int(n * v / 100) - f) <= 1]
                redondos = [n for n in cand if n % 5 == 0]
                if redondos:
                    nivel = str(redondos[0]); break
        if nivel is None:
            nivel = f"~{(f - b) * 100 / v:.0f}" if v else "0"
        out.append(f"{et[k] if ok else 's' + str(k)}+{t - x}/{y - x}={nivel}")
    print("  " + "  ".join(out))


if __name__ == "__main__":
    a = sys.argv[1:]
    tono, infl, extra = 65, 30, []
    while a and a[0].startswith("-"):
        if a[0] == "-p": tono = int(a[1])
        elif a[0] == "-P": infl = int(a[1])
        else: extra += a[:2]
        a = a[2:]
    for t in a:
        tonos(t, tono, infl, extra)
