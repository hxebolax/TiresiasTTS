"""Guarda cómo lee la voz de referencia todo el vocabulario de un idioma.

Uso: IDIOMA=0x10000,en-US python leer_referencia.py [palabras_más.txt ...]

Reúne las palabras más usadas del idioma, las del diccionario libre WikiPron y
las de los textos de NVDA, los emojis y `extranjerismos.txt`, y escribe `entorno/referencia/lecturas/<idioma>.tsv`
con una línea por palabra: palabra, veces que se usa y fonemas en la notación
de la referencia. Si el fichero ya existe, solo pide las palabras que falten.
De ahí aprende a leer Tiresias (`entrenar_lectura.py`).
"""
import collections, glob, os, re, subprocess, sys, tempfile, time, unicodedata
from concurrent.futures import ThreadPoolExecutor
import comparar_fonemas as F

SALIDA = os.path.join(F.BASE, "lecturas")
DICC = os.path.join(F.RAIZ, "adjuntos", "diccionarios_libres", "wikipron")
WIKI = {"en-US": ["eng_latn_us_broad_filtered"], "en-GB": ["eng_latn_uk_broad_filtered"], "de-DE": ["deu_latn_broad_filtered"],
        "fr-FR": ["fra_latn_broad_filtered"], "fr-CA": ["fra_latn_broad_filtered"], "it-IT": ["ita_latn_broad_filtered"],
        "pt-BR": ["por_latn_bz_broad_filtered"], "es-MX": ["spa_latn_ca_broad_filtered"], "es-ES": ["spa_latn_ca_broad_filtered"],
        "fi-FI": ["fin_latn_broad"], "pl-PL": ["pol_latn_broad"]}
LOTE, PROCESOS = 50, int(os.environ.get("PROCESOS", 20))


def vocabulario(idioma):
    """Palabras en minúscula con las veces que se usan (0 si no se sabe)."""
    V = collections.Counter()
    apos = "'" if idioma[:2] in ("en", "it", "fr") else ""
    def vale(w):
        return len(w) > 1 and all(c.isalpha() or c in apos for c in w) and w[0] != "'" and w[-1] != "'" and cabe(w)
    def cabe(w):
        try: w.encode("cp1252"); return True
        except UnicodeEncodeError: return False
    f = os.path.join(F.FREC, {"pt-BR": "pt_br"}.get(idioma, idioma[:2]) + "_50k.txt")
    for l in open(f, encoding="utf-8"):
        c = l.split()
        if len(c) == 2:
            w = unicodedata.normalize("NFC", c[0]).lower()
            if vale(w): V[w] += int(c[1])
    for x in WIKI.get(idioma, []):
        for l in open(os.path.join(DICC, x + ".tsv"), encoding="utf-8"):
            w = unicodedata.normalize("NFC", l.split("\t")[0]).lower()
            if vale(w): V[w] += 0
    try:
        import corpus_cobertura as K
        # Con las que también son inglesas («desktop», «diagonal»): en un lector
        # de pantalla salen a todas horas y los diccionarios no las traen.
        for w in K.palabras("en-US" if idioma[:2] == "en" else idioma)[1]:
            w = unicodedata.normalize("NFC", w).lower().replace("’", "'")
            if vale(w) and re.search(r"[aeiouyáéíóúàèìòùâêîôûäöüãõœæ]", w): V[w] += 1000
    except Exception as e: print("sin vocabulario de NVDA:", e, file=sys.stderr)
    # Nombres de emojis y símbolos que dice el propio Tiresias.
    for f in glob.glob(os.path.join(F.RAIZ, "nucleo", "datos", f"emojis_{idioma[:2]}*.tsv")):
        for w in re.findall(r"[^\W\d_]+(?:['’][^\W\d_]+)*", open(f, encoding="utf-8").read()):
            w = unicodedata.normalize("NFC", w).lower().replace("’", "'")
            if vale(w): V[w] += 1
    f = os.path.join(os.path.dirname(os.path.abspath(__file__)), "extranjerismos.txt")
    for w in open(f, encoding="utf-8").read().split():
        if vale(w): V[w] += 1000
    for ruta in sys.argv[1:]:
        for l in open(ruta, encoding="utf-8"):
            w = l.split("\t")[0].strip().lower()
            if vale(w): V[w] += 1000
    return V


def pedir(palabras, codigo):
    import quiebres as Q
    exe = Q.fonemas_exe(codigo)
    def uno(k):
        P = palabras[k:k + LOTE]
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "p.txt")
            open(f, "wb").write(b"\n".join((p + ".").encode("cp1252") for p in P) + b"\n")
            r = subprocess.run([exe, codigo, f], capture_output=True)
        L = r.stdout.decode("cp1252", "replace").splitlines()
        return L if len(L) == len(P) else None
    with ThreadPoolExecutor(PROCESOS) as ex:
        for k, L in zip(range(0, len(palabras), LOTE), ex.map(uno, range(0, len(palabras), LOTE))):
            yield palabras[k:k + LOTE], L


def main():
    codigo, idioma = os.environ["IDIOMA"].split(",")
    os.makedirs(SALIDA, exist_ok=True)
    ruta = os.path.join(SALIDA, idioma + ".tsv")
    V = vocabulario(idioma)
    ya = {l.split("\t")[0] for l in open(ruta, encoding="utf-8")} if os.path.exists(ruta) else set()
    faltan = sorted((w for w in V if w not in ya), key=lambda w: (-V[w], w))
    t0, malos = time.time(), []
    with open(ruta, "a", encoding="utf-8", newline="\n") as f:
        for P, L in pedir(faltan, codigo):
            if L is None: malos += P; continue
            for w, x in zip(P, L): f.write(f"{w}\t{V[w]}\t{x.strip()}\n")
    print(f"{idioma}: {len(V)} palabras, {len(faltan)} nuevas en {time.time() - t0:.0f} s, {len(malos)} sin leer")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
