"""Frases naturales de un idioma sacadas de textos traducidos que ya están en el equipo.

Uso: python corpus_textos.py de-DE salida.txt [máximo]

Junta los textos de Android (del SDK con que se compila la aplicación, en
`entorno/android-sdk`) y la documentación del NVDA instalado: son frases escritas
por personas y dicen lo que de verdad lee un lector de pantalla. Deja las frases
de 2 a 22 palabras sin cifras, siglas ni símbolos, para que las palabras de las
dos voces casen una a una. Solo sirven para medir; no se incluyen en el programa.
Variables: NVDA (carpeta de NVDA).
"""
import glob, html, os, random, re, sys

AQUI = os.path.dirname(os.path.abspath(__file__))
SDK = os.path.join(AQUI, "..", "..", "entorno", "android-sdk", "platforms")
NVDA = os.environ.get("NVDA", r"C:\Program Files\NVDA")
# Carpetas de Android y de NVDA de cada idioma.
SITIOS = {
    "de-DE": ("values-de", "de"), "en-US": ("values", "en"), "en-GB": ("values-en-rGB", "en"), "es-ES": ("values-es", "es"), "es-MX": ("values-es-rUS", "es"),
    "fr-FR": ("values-fr", "fr"), "fr-CA": ("values-fr-rCA", "fr"), "it-IT": ("values-it", "it"), "pt-BR": ("values-pt", "pt_BR"), "pt-PT": ("values-pt-rPT", "pt_PT"),
    "ca-ES": ("values-ca", "ca"), "gl-ES": ("values-gl", "gl"), "eu-ES": ("values-eu", "eu"), "fi-FI": ("values-fi", "fi"),
}


def frases(idi):
    android, nvda = SITIOS[idi]
    for f in glob.glob(os.path.join(SDK, "*", "data", "res", android, "strings.xml")):
        for x in re.findall(r"<string [^>]*>(.*?)</string>", open(f, encoding="utf-8").read(), re.S):
            x = html.unescape(re.sub(r"<xliff:g[^>]*?(?:/>|>.*?</xliff:g>)|%\d?\$?[sd]", "\0", x))
            x = re.sub(r"\\u([0-9a-fA-F]{4})", lambda m: chr(int(m[1], 16)), x).replace("\\n", "\n").replace("\\", "")
            yield from x.strip('" ').split("\n")
    for n in ("userGuide", "changes"):
        f = os.path.join(NVDA, "documentation", nvda, n + ".html")
        if not os.path.exists(f): continue
        t = re.sub(r"<(script|style|kbd|code|pre)\b.*?</\1>", "\0", open(f, encoding="utf-8").read(), flags=re.S)
        for x in re.findall(r"<(?:p|li|h\d|td)\b[^>]*>(.*?)(?=</?(?:p|li|h\d|td|ul|ol)\b)", t, re.S):
            yield html.unescape(re.sub(r"<[^>]+>", "", x))


# Lo que NVDA no tiene traducido sigue en inglés dentro de los demás idiomas.
INGLES = set("the of and is are was were to for with when now no longer will be been has have this that it its from which you your can not by on an as at".split())


def limpias(idi):
    vistas = set()
    for x in frases(idi):
        for f in re.split(r"(?<=[.!?…])\s+(?=[^\W\d_a-z¿¡]|[¿¡])", re.sub(r"\s+", " ", x)):
            f = f.strip().replace("’", "'").replace("\u00a0", " ")
            f = re.sub(r"\s*\([^()]*\)", "", f); f = re.sub(r"[«»“”„\"]", "", f)
            p = re.findall(r"[^\W\d_]+(?:['\-·][^\W\d_]+)*'?", f)
            if not 2 <= len(p) <= 22 or "\0" in f or re.search(r"[^\w\s,.;:!?…¿¡'\-·]|\d|_|\.\S|:\S| [.,;:]", f): continue
            if not idi.startswith("en") and sum(w.lower() in INGLES for w in p) >= max(2, len(p) // 5): continue
            if any(len(w) > 1 and w.isupper() or re.search(r"[a-zß-ÿ][A-Z]", w) for w in p): continue
            try: f.encode("cp1252")
            except UnicodeEncodeError: continue
            if f[-1] not in ".!?…:": f += "."
            if f not in vistas: vistas.add(f); yield f


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    F = sorted(limpias(sys.argv[1])); random.Random(1).shuffle(F)
    if len(sys.argv) > 3: F = F[:int(sys.argv[3])]
    open(sys.argv[2], "w", encoding="utf-8", newline="\n").write("\n".join(F) + "\n")
    print(f"{sys.argv[1]}: {len(F)} frases, {sum(len(f.split()) for f in F)} palabras. " + " / ".join(F[:4]))


if __name__ == "__main__":
    main()
