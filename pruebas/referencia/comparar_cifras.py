"""Compara cómo se leen números, fechas, horas, dinero y medidas en Tiresias y en la voz de referencia.

Uso: IDIOMA=0x10000,en-US TIRESIAS_CLI=… python comparar_cifras.py [--todas] [--grupo años] [--mas fichero.txt]

`comparar_frases.py` se salta las frases con cifras porque sus palabras no casan. Aquí se
comparan enteras, sin contar acentos ni separación de palabras, y se enseña lo que cambia
con la lectura de Tiresias escrita en letras. Una diferencia no es siempre un fallo: la
referencia junta los teléfonos en millones y deletrea «10 000» en inglés.
"""
import argparse, os, re, subprocess, sys, tempfile, unicodedata

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import comparar_fonemas as cf  # noqa: E402
import comparar_frases as fr  # noqa: E402

# Palabra que se cuenta y separadores de millares y decimales.
MARCO = {
    "es-ES": ("Hay {} archivos.", ".", ","), "es-MX": ("Hay {} archivos.", ",", "."), "en-US": ("There are {} files.", ",", "."),
    "en-GB": ("There are {} files.", ",", "."), "fr-FR": ("Voici {} fichiers.", " ", ","), "fr-CA": ("Voici {} fichiers.", " ", ","),
    "de-DE": ("Es gibt {} Dateien.", ".", ","), "it-IT": ("Ci sono {} libri.", ".", ","), "pt-BR": ("Temos {} pastas.", ".", ","),
    "fi-FI": ("Nyt {} on tässä.", " ", ","),
}
SOLO = {"es": "Dice {}.", "en": "It says {}.", "fr": "Il dit {}.", "de": "Da steht {}.", "it": "Dice {}.", "pt": "Diz {}.", "fi": "Siinä lukee {}."}


def expresiones(idioma):
    marco, mil, dec = MARCO[idioma]; solo = SOLO[idioma[:2]]; l = idioma[:2]
    miles = lambda n: f"{n:,}".replace(",", mil)
    G = {}
    G["pequeños"] = [marco.format(n) for n in [*range(0, 32), 40, 41, 50, 60, 61, 70, 71, 72, 77, 80, 81, 88, 90, 91, 92, 99]]
    G["cientos"] = [marco.format(n) for n in (100, 101, 110, 112, 121, 131, 180, 191, 200, 201, 215, 300, 333, 400, 500, 555, 600, 700, 777, 800, 900, 999)]
    G["años"] = [solo.format(n) for n in (1000, 1001, 1010, 1024, 1066, 1100, 1204, 1492, 1500, 1603, 1776, 1899, 1900, 1901, 1910, 1984, 1995, 1999, 2000, 2001, 2005, 2010, 2024, 2100, 2500, 3000, 4096, 5280, 6001, 8080, 9999)]
    G["miles"] = [marco.format(miles(n)) for n in (1000, 1234, 2000, 2500, 10000, 12345, 21000, 65535, 100000, 123456, 999999, 1000000, 1234567, 2000000, 21000000, 1000000000)]
    G["seguidos"] = [marco.format(n) for n in (10000, 12345, 65535, 100000, 123456, 1000000, 1234567)]
    G["ceros"] = [solo.format(x) for x in ("007", "05", "01", "0123", "00")]
    G["decimales"] = [solo.format(x.replace(".", dec)) for x in ("0.5", "3.14", "2.05", "10.25", "1.5", "0.001", "99.9", "3.14159", "100.0")]
    G["por ciento"] = [solo.format(x.replace(".", dec)) for x in ("1%", "50%", "12.5%", "100%", "50 %")]
    G["negativos"] = [solo.format(x) for x in ("-5", "-20", "+3")]
    G["horas"] = [solo.format(x) for x in ("10:30", "9:05", "12:00", "0:15", "23:59", "10:30:15", "1:00", "13:01")]
    G["fechas"] = [solo.format(x) for x in ("12/11/2026", "2026-11-12", "5/3/1999", "1/1/2000", "31/12/2024", "25.12.2024")]
    G["medidas"] = [solo.format(x) for x in ("5 km", "1 km", "10 kg", "3 GB", "100 MB", "60 Hz", "20 °C", "15 cm", "2 l", "90 km/h", "5 m", "30 min", "12 h", "4 GHz", "500 g", "16 bits")]
    G["dinero"] = [solo.format(x) for x in ("5 €", "1 €", "€20", "$5", "$1", "£3", "5,99 €" if dec == "," else "$5.99", "$0.99" if dec == "." else "0,99 €", "1.000.000 €" if mil == "." else "$1,000,000")]
    G["fracciones"] = [solo.format(x) for x in ("1/2", "3/4", "1/3", "2/3", "½", "24/7")]
    G["tramos"] = [solo.format(x) for x in ("10-20", "5-10", "2020-2024", "3-1", "1-2-3", "10–20")]
    G["signos"] = [solo.format(x) for x in ("2 + 2 = 4", "3 x 4", "10 / 2", "5 > 3", "a = 5", "100 & 5", "#1", "~5")]
    O = {"es": ("1.º", "2.ª", "3.er", "10.º", "21.º"), "en": ("1st", "2nd", "3rd", "4th", "12th", "20th", "21st", "100th", "1990s", "80s"), "fr": ("1er", "1re", "2e", "3ème", "10e", "21e"),
         "de": ("1. Januar", "3. Mai", "24. Dezember 2024", "der 2. Weltkrieg"), "it": ("1º", "2ª", "3°", "10º", "21º"), "pt": ("1º", "2ª", "3º", "10º", "21º"), "fi": ("1. tammikuuta", "24. joulukuuta 2024")}
    G["ordinales"] = [solo.format(x) for x in O[l]]
    F = {"es": ("5 de mayo de 1999", "1 de enero de 2024"), "en": ("May 5, 1999", "May 5", "December 23, 2024", "5 May 1999", "the 5th of May"), "fr": ("le 1er mai 1999", "le 14 juillet 1789"),
         "de": ("im Jahr 1999", "5. Mai 1999"), "it": ("5 maggio 1999", "1 gennaio 2024"), "pt": ("5 de maio de 1999", "1 de janeiro de 2024"), "fi": ("vuonna 1999",)}
    G["fechas en letra"] = [solo.format(x) for x in F[l]]
    return G


def llano(x):
    x = re.sub(r"[ˈˌʔ|\s·.]", "", unicodedata.normalize("NFC", x))
    return re.sub(r"(.)\1+", r"\1", x.replace("ː", ""))


def main():
    q = argparse.ArgumentParser(); q.add_argument("--todas", action="store_true"); q.add_argument("--grupo"); q.add_argument("--mas")
    a = q.parse_args()
    codigo, idioma = os.environ.get("IDIOMA", "0x10000,en-US").split(",")
    G = expresiones(idioma)
    if a.mas: G = {"fichero": [x.strip() for x in open(a.mas, encoding="utf-8") if x.strip()]}
    F, D = [], []
    for g, L in G.items():
        if a.grupo and a.grupo != g: continue
        for x in L:
            try: x.encode("cp1252")
            except UnicodeEncodeError: continue
            F.append(x); D.append(g)
    R = fr.leer(F, codigo, idioma)
    with tempfile.TemporaryDirectory() as d:
        E = []
        for k, x in enumerate(F):
            f = os.path.join(d, f"{k}.txt"); open(f, "w", encoding="utf-8").write(x); E.append(f)
        N = [subprocess.run([cf.CLI, "-i", idioma, "--normalizar", "-f", f], capture_output=True).stdout.decode("utf-8").strip() for f in E]
    previo, bien = None, 0
    for g, (f, W, S, T), n in zip(D, R, N):
        r, t = [x for _, x in S], T
        if idioma[:2] == "es": r, t = [fr.igualar_es(x) for x in r], [fr.igualar_es(x) for x in t]
        igual = llano("".join(r)) == llano("".join(t)); bien += igual
        if igual and not a.todas: continue
        if g != previo: print(f"[{g}]"); previo = g
        print(f"  {chr(61) if igual else chr(8800)} {f} → {n}\n        ref {chr(32).join(r)}\n        mía {chr(32).join(t)}")
    print(f"{idioma}: iguales {bien} de {len(F)}")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
