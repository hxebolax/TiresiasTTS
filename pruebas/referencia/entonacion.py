"""Compara la melodía (f0) y la duración de la referencia y de Tiresias.

Uso: entonacion.py [-s velocidad] [-p tono] [-P inflexion] texto...
Los valores son los de la escala clásica (velocidad 50 = normal). Imprime, cada
10 ms, el f0 de cada una (0 = sin voz) y un resumen: duración, f0 medio,
mínimo, máximo y pendiente.
"""
import os, subprocess, sys, tempfile
import quiebres as Q

D = os.path.dirname(os.path.abspath(__file__))
CLI = os.environ.get("TIRESIAS_CLI", os.path.abspath(os.path.join(D, "..", "..", "target", "release", "tiresias-cli.exe")))
H = "step f0 av oq tl fl di ah af f1 b1 df1 db1 f2 b2 f3 b3 f4 b4 f5 b5 f6 b6 f7 b7 f8 b8 fnp bnp fnz bnz ftp btp ftz btz a1f a2f a3f a4f a5f a6f a7f a8f ab".split()
COD, IDI = os.environ.get("IDIOMA", "0x20000,es-ES").split(",")


def serie(filas, cab, paso=10.0):
    """f0 (Hz) cada `paso` ms; 0 donde no hay voz."""
    out, t, sig = [], 0.0, 0.0
    for r in filas:
        d = dict(zip(cab, r))
        st = float(d.get("step", 5))
        if t >= sig:
            f0 = float(d["f0"]) / 10.0
            out.append(f0 if float(d["av"]) > 0 else 0.0)
            sig += paso
        t += st
    while out and out[-1] == 0:
        out.pop()
    return out


def medir(texto, vel, tono, infl):
    extra = ["-s", str(vel), "-p", str(tono), "-P", str(infl)]
    _, _, fr = Q.medir(texto, COD, extra)
    ref = serie(fr, H)
    with tempfile.TemporaryDirectory() as w:
        f = os.path.join(w, "c.txt")
        subprocess.run([CLI, "-i", IDI, "-p", f"velocidad={vel}", "-p", f"tono={50 + tono - 65}", "-p", f"entonacion={50 + infl - 30}", "--cuadros", f, texto], check=True, capture_output=True)
        rows = [l.rstrip("\n").split("\t") for l in open(f)]
    mio = serie(rows[1:], rows[0])
    return ref, mio


def resumen(x):
    v = [a for a in x if a > 0]
    if not v:
        return "sin voz"
    return f"{len(x)*10:5d} ms  f0 medio {sum(v)/len(v):5.1f}  min {min(v):5.1f}  max {max(v):5.1f}  ini {v[0]:5.1f}  fin {v[-1]:5.1f}"


if __name__ == "__main__":
    a = sys.argv[1:]
    vel, tono, infl, breve = 50, 65, 30, False
    while a and a[0].startswith("-"):
        if a[0] == "-s": vel = int(a[1]); a = a[2:]
        elif a[0] == "-p": tono = int(a[1]); a = a[2:]
        elif a[0] == "-P": infl = int(a[1]); a = a[2:]
        elif a[0] == "-b": breve = True; a = a[1:]
        else: raise SystemExit("opción desconocida " + a[0])
    for t in a:
        ref, mio = medir(t, vel, tono, infl)
        print("==", t)
        print("  ref:", resumen(ref))
        print("  mío:", resumen(mio))
        if not breve:
            for nombre, x in (("ref", ref), ("mío", mio)):
                print(f"  {nombre}: " + " ".join(f"{v:3.0f}" if v else "  ." for v in x))
