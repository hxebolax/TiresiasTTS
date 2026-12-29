"""Pone lado a lado los cuadros de la referencia y los de Tiresias para un texto."""
import sys, os, subprocess, tempfile
import quiebres as Q
D = os.path.dirname(os.path.abspath(__file__)); CLI = os.path.abspath(os.path.join(D, "..", "..", "target", "release", "tiresias-cli.exe"))
CLI = os.environ.get("TIRESIAS_CLI", CLI)
H = "step f0 av oq tl fl di ah af f1 b1 df1 db1 f2 b2 f3 b3 f4 b4 f5 b5 f6 b6 f7 b7 f8 b8 fnp bnp fnz bnz ftp btp ftz btz a1f a2f a3f a4f a5f a6f a7f a8f ab".split()
COLS = "f0 av ah af f1 f2 f3 f4 tl fnz a1f a2f a3f a4f a5f ab".split()
paso = 2
args = sys.argv[1:]
COD, IDI = os.environ.get("IDIOMA", "0x20000,es-ES").split(",")
if args[0] == "-1": paso = 1; args = args[1:]
for t in args:
    runs, gaps, fr = Q.medir(t, COD)
    ref = [dict(zip(H, r)) for r in fr]
    with tempfile.TemporaryDirectory() as w:
        f = os.path.join(w, "c.txt")
        subprocess.run([CLI, "-i", IDI, "--cuadros", f, t], check=True)
        rows = [l.rstrip("\n").split("\t") for l in open(f)]
    mio = [dict(zip(rows[0], r)) for r in rows[1:]]
    print("==", t, "| segmentos ref:", " ".join(str(b - a) for a, b in runs if b > a))
    print("  ms | " + " ".join(f"{c:>9}" for c in COLS))
    for i in range(0, max(len(ref), len(mio)), paso):
        a = ref[i] if i < len(ref) else {}; b = mio[i] if i < len(mio) else {}
        print(f"{i*5:4d} | " + " ".join(f"{a.get(c,'-'):>4}/{b.get(c,'-'):<4}" for c in COLS))
