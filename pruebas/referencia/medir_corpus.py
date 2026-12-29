"""Frases para medir la voz de referencia, y la llamada a `tiresias-cli`.

Reúne frases del idioma (textos de la interfaz y del manual de NVDA, si está
su código en `adjuntos/nvda`). Lo usan `medir_plantillas.py`,
`medir_melodia.py` y las herramientas que comparan las dos voces. Las frases
de `pruebas/frases/<idioma>.txt` no se usan: son las de comprobación.
"""
import html, os, random, re, subprocess
import melodia as M

NVDA = os.path.join(M.D, "..", "..", "adjuntos", "nvda")
PO = {"en": "es", "fi": "fi", "de": "de", "fr": "fr", "it": "it", "pt": "pt_BR", "es": "es"}


def frases_po(idi):
    lang = idi.split("-")[0]
    texto = open(os.path.join(NVDA, "source", "locale", PO[lang], "LC_MESSAGES", "nvda.po"), encoding="utf-8").read()
    clave = "msgid" if lang == "en" else "msgstr"
    for m in re.finditer(clave + r' ((?:"(?:[^"\\]|\\.)*"\s*)+)', texto):
        s = "".join(re.findall(r'"((?:[^"\\]|\\.)*)"', m.group(1)))
        yield s.replace("&", "").replace('\\"', '"').replace("\\n", " ")


def frases_manual(idi):
    lang = idi.split("-")[0]
    ruta = os.path.join(NVDA, "user_docs", PO[lang] if lang != "en" else "en", "userGuide.xliff")
    texto = open(ruta, encoding="utf-8").read()
    for s in re.findall(r"<source>(.*?)</source>" if lang == "en" else r"<target>(.*?)</target>", texto, re.S):
        s = html.unescape(re.sub(r"<[^>]+>", "", s))
        yield from re.split(r"(?<=[.!?])\s+", s)


def corpus(idi, n):
    letras = r"[^\W\d_]"
    def valen(gen, a, b):
        out = []
        for s in gen:
            s = re.sub(r"\s+", " ", s).strip()
            # Solo texto corriente: ni marcas, ni cifras, ni siglas, ni rutas.
            if a <= len(s) <= b and re.fullmatch(r"[^\W\d_](?:%s|[ ,.;:!?'’-])*" % letras, s) and not re.search(r"[A-ZÁÉÍÓÚÀÈÇÄÖÜ]{2}|\.\w|NVDA", s):
                out.append(s)
        return sorted(set(out))
    r = random.Random(7)
    cortas, medias = valen(frases_po(idi), 3, 28), valen(frases_po(idi), 29, 75)
    largas = valen(frases_manual(idi), 40, 120)
    for l in (cortas, medias, largas): r.shuffle(l)
    fr = cortas[:n * 20 // 100] + medias[:n * 25 // 100] + largas[:n * 25 // 100]
    # Las mismas palabras con otros finales: la melodía depende del signo.
    base = [s.rstrip(".!?:;, ") for s in cortas[n * 20 // 100:] + medias[n * 25 // 100:] if "." not in s.rstrip(".")]
    r.shuffle(base)
    base = (base * 3)[:n * 30 // 100]
    for k, s in enumerate(base):
        otra = base[(k * 7 + 3) % len(base)]
        fr.append([s + "?", s + "!", f"{s}, {otra}.", s + ".", f"{s}, {otra}, {s}.", s + ": " + otra + "."][k % 6])
    return list(dict.fromkeys(fr))


def cli(op, t):
    r = subprocess.run([M.CLI, "-i", M.IDI, op, t], capture_output=True, check=True)
    return [l.split("\t") for l in r.stdout.decode("utf-8").splitlines() if l.strip()]
