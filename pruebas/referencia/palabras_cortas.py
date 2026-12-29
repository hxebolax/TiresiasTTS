"""Genera `nucleo/datos/cortas.tsv`: palabras corrientes que en mayúsculas parecen siglas.

Uso: python palabras_cortas.py ../../adjuntos/diccionarios_libres salida.tsv [fi,es...]

Con una lista de idiomas solo se rehacen esos; los demás se copian de `nucleo/datos/cortas.tsv`.

«TREN» o «DANS» tienen forma de sigla (dos consonantes seguidas al empezar o al
acabar), pero son palabras y no se deletrean. Se toman las palabras cortas más
usadas de cada idioma (listas de FrequencyWords y de WikiPron) que el motor
deletrearía, y se guardan las que la voz de referencia lee escritas en
mayúsculas. En los idiomas que ella no habla se guardan las que están a la vez en
las dos listas, o que también se leen en español, portugués o catalán. Una línea por idioma: código, tabulador y palabras.
"""
import glob, os, re, subprocess, sys, tempfile
import comparar_fonemas as CF

COD = {"es": "0x20000", "fr": "0x30000", "de": "0x40000", "it": "0x50000", "pt": "0x70000", "fi": "0x90000", "ca": "0x140000"}
# La referencia nunca deletrea en catalán: estas de sus listas sí son siglas o abreviaturas.
FUERA = {"ca": "adn algy app bafs cnri ctor ctu dra ert fbi hacs ibm ksi nyu spa sra srta swat urc uss zaxx"}
# Palabras corrientes que la referencia deletrea, o de idiomas que no habla, y que no son siglas.
ANADIDAS = {
    "es": "fans golf rock show test", "fr": "film", "it": "band gang golf rock", "pt": "lhes rock",
    "ca": "by fry my", "gl": "cre cren cres golf lles rock test",
}
VOCALES = set("aeiouáéíóúàèìòùâêîôûäëïöüãõåæœø")


def parece_sigla(w, l):
    n = len(w)
    if not 2 <= n <= 5: return False
    # En finés las palabras no acaban en estas letras: «vip», «pop».
    if l == "fi" and n <= 4 and w[-1] in "bcdfghjkmpqvwxz": return True
    v = [c in VOCALES for c in w]
    if not any(v): return True
    return n <= 4 and (not v[0] and not v[1] or not v[-1] and not v[-2])


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    base, salida = sys.argv[1:3]; out = []
    antes = dict(l.rstrip("\n").split("\t") for l in open(os.path.join(CF.RAIZ, "nucleo", "datos", "cortas.tsv"), encoding="utf-8") if l[0] != "#")
    rehacer = sys.argv[3].split(",") if len(sys.argv) > 3 else None
    for l in ("es", "fr", "de", "it", "pt", "ca", "gl", "eu", "fi"):
        if rehacer and l not in rehacer: out.append((l, antes[l].split(" "))); continue
        F = [x.split()[0] for x in open(os.path.join(base, "frecuencias", f"{l}_50k.txt"), encoding="utf-8")][:40000]
        D = {x.split("\t")[0] for f in glob.glob(os.path.join(base, "wikipron", f"*{ {'es': 'spa', 'fr': 'fra', 'de': 'deu', 'it': 'ita', 'pt': 'por', 'ca': 'cat', 'gl': 'glg', 'eu': 'eus', 'fi': 'fin'}[l] }*")) for x in open(f, encoding="utf-8")}
        W = [w for w in dict.fromkeys(F) if re.fullmatch(r"[^\W\d_]+", w) and parece_sigla(w, l) and any(c in VOCALES or c == "y" for c in w)]
        W += [w for w in sorted(D) if w == w.lower() and re.fullmatch(r"[^\W\d_]+", w) and parece_sigla(w, l) and w not in set(W)] if l in COD else []
        # Las de sus vecinas valen si también se usan aquí.
        vecinas = {w for k, L in out if k in ("es", "pt", "ca") for w in L}
        if l not in COD: out.append((l, sorted(w for w in W if w in D or w in vecinas and w in F[:12000]))); continue
        W = [w for w in W if w.upper().lower() == w and w.upper().encode("cp1252", "ignore").decode("cp1252") == w.upper()]
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "p.txt"); open(f, "wb").write(b"\n".join(w.upper().encode("cp1252") for w in W) + b"\n")
            r = subprocess.run([__import__("quiebres").fonemas_exe(COD[l]), COD[l], f], capture_output=True).stdout.decode("cp1252", "replace").splitlines()
        # Leída es una sola palabra de la referencia, y que no se haya quedado con una letra.
        out.append((l, sorted(w for w, x in zip(W, r) if len(re.findall(r"\[", x)) == 1 and (w in D or w in F[:12000]))))
    with open(salida, "w", encoding="utf-8", newline="\n") as h:
        h.write("# Palabras cortas que se leen aunque vayan en mayúsculas. Lo genera pruebas/referencia/palabras_cortas.py.\n")
        for l, L in out:
            L = sorted(set(L) - set(FUERA.get(l, "").split()) | set(ANADIDAS.get(l, "").split()))
            h.write(f"{l}\t{' '.join(L)}\n"); print(l, len(L), " ".join(L[:400:4]))


if __name__ == "__main__":
    main()
