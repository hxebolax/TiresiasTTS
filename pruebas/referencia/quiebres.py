"""Resumen compacto de los puntos de quiebre de la voz de referencia (solo medición)."""
import os, subprocess, sys, tempfile
RAIZ = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
# Lenguas de la segunda compilación (`compilar_mas.sh`).
MAS = {"0x30001", "0x90000", "0x110000"}


# Qué voz se toma como referencia: «reloq» (la biblioteca 6.1 de Reloq-C, la principal: `compilar_evv61.sh`)
# u «openevv» (la anterior). Se elige con la variable REFERENCIA; un idioma que Reloq-C no tenga se pide a OpenEVV.
REFERENCIA = os.environ.get("REFERENCIA", "reloq").lower()
RELOQ = {"0x10000", "0x10001", "0x20000", "0x20001", "0x30000", "0x30001", "0x40000", "0x50000", "0x70000", "0x90000",
         "0x130000", "0x140000"}
BIN61 = os.path.join(RAIZ, "entorno", "referencia", "bin61")


def reloq(codigo):
    """Si ese idioma se mide en la biblioteca de Reloq-C."""
    return REFERENCIA != "openevv" and codigo.lower() in RELOQ and os.path.exists(os.path.join(BIN61, "evv61.exe"))


def evv(codigo):
    """Programa de referencia que da los cuadros y los tramos de ese idioma."""
    if reloq(codigo): return os.path.join(BIN61, "evv61.exe")
    return os.path.join(RAIZ, "entorno", "referencia", "bin_mas" if codigo in MAS else "bin", "evv.exe")


def evv_fon(codigo):
    """El mismo programa, compilado para que `EVV_ARRAY_TAP` diga además qué sonido es cada tramo."""
    if reloq(codigo): return os.path.join(BIN61, "evv61.exe")
    return os.path.join(RAIZ, "entorno", "referencia", "bin_fon_mas" if codigo in MAS else "bin_fon", "evv.exe")


def evv_audio(codigo):
    """Programa de la referencia anterior, el único de los dos que escribe el sonido en un fichero
    (el de Reloq-C se pide a su biblioteca completa, `reloq_audio.py`)."""
    return os.path.join(RAIZ, "entorno", "referencia", "bin_mas" if codigo in MAS else "bin", "evv.exe")


def fonemas_exe(codigo):
    """Programa que dice cómo lee la referencia cada línea de un fichero."""
    if reloq(codigo): return os.path.join(BIN61, "fonemas61.exe")
    return os.path.join(RAIZ, "entorno", "referencia", "bin_mas" if codigo in MAS else "bin", "fonemas.exe")


def medir(texto, idioma="0x20000", extra=()):
    with tempfile.TemporaryDirectory() as w:
        a = os.path.join(w, "a.txt"); k = os.path.join(w, "k.txt")
        env = dict(os.environ, EVV_ARRAY_TAP=a, EVV_KLATT_TAP=k)
        subprocess.run([evv(idioma), "-L", idioma, *extra, "-o", os.path.join(w, "x.wav"), texto.encode("cp1252", "replace").decode("cp1252")], env=env, capture_output=True)
        runs = []; gaps = {}
        for l in open(a, encoding="latin-1"):
            p = l.rstrip("\n").split("\t")
            if l.startswith("run "):
                q = l.split(); runs.append((int(q[2]), int(q[4])))
            elif p[0].startswith("at "):
                at = int(p[0][3:]); par = p[1]; span = int(p[2].split()[1]); v0, v1 = p[3].split("..")
                g = (at, span, int(v0), int(v1))
                L = gaps.setdefault(par, [])
                if not L or L[-1] != g: L.append(g)
        frames = [l.rstrip("\n").split("\t") for l in open(k)][1:]
        return runs, gaps, frames
if __name__ == "__main__":
    args = sys.argv[1:]; extra = []
    idioma = "0x20000"
    while args and args[0].startswith("-"):
        if args[0] == "-L": idioma = args[1]; args = args[2:]
        else: extra += args[:2]; args = args[2:]
    for t in args:
        runs, gaps, frames = medir(t, idioma, extra)
        print("==", t, "| segmentos:", " ".join(f"{a}-{b}" for a, b in runs if b > a))
        for par, L in gaps.items():
            L2 = [g for g in L if g[1] > 0 or True]
            vals = {v for g in L for v in g[2:]}
            if len(vals) <= 1 and par not in ("av",): 
                print(f"  {par}: = {L[0][2]}"); continue
            s = []
            for at, span, v0, v1 in L:
                s.append(f"{at}+{span}:{v0}" + (f">{v1}" if v1 != v0 else ""))
            print(f"  {par}: " + " ".join(s))
