"""Frases con las palabras más usadas de un idioma, para que ningún contexto corriente falte en las medidas.

Uso: python corpus_frecuencias.py de-DE lista_50k.txt salida.txt [palabras]

`lista_50k.txt` lleva en cada línea una palabra y las veces que aparece
(proyecto FrequencyWords). Cada una de las `palabras` primeras (20 000 si no se
dice) sale una vez, rodeada de las palabrillas más frecuentes del idioma con la
proporción en que aparecen de verdad: así cada sonido se mide en las sílabas,
los acentos y los lugares de la frase en que se va a oír. Las frases no
significan nada. Siempre salen las mismas.
"""
import random, re, sys

LETRAS = {
    "es": "a-záéíóúüñ", "en": "a-z'", "fr": "a-zàâæçéèêëîïôœùûüÿ'-", "de": "a-zäöüß", "it": "a-zàèéìíòóù'", "pt": "a-záâãàçéêíóôõúü-", "fi": "a-zäöå",
}


def frases(idioma, ruta, cuantas=20000, semilla=11):
    rng = random.Random(semilla)
    sirve = re.compile(f"[{LETRAS[idioma[:2]]}]+")
    L = []
    for l in open(ruta, encoding="utf-8"):
        p = l.split()
        if len(p) == 2 and sirve.fullmatch(p[0]) and p[0][0] not in "'-" and p[0][-1] != "-": L.append((p[0], int(p[1])))
    # Palabrillas: las cortas entre las cien primeras.
    menudas = [(w, n) for w, n in L[:110] if len(w) <= 5]
    pesos = [n for _, n in menudas]
    resto = [w for w, _ in L[:cuantas]]
    rng.shuffle(resto)
    out = []
    while resto:
        n = rng.choice((1, 2, 2, 3, 3, 3, 4, 4, 5, 6)); P = []
        for w in resto[-n:]:
            for _ in range(rng.choice((0, 0, 1, 1, 1, 2))): P.append(rng.choices(menudas, pesos)[0][0])
            P.append(w)
            if rng.random() < 0.10: P[-1] += ","
        del resto[-n:]
        if rng.random() < 0.08: P.append(rng.choices(menudas, pesos)[0][0])
        t = " ".join(P).strip(",")
        t = t[0].upper() + t[1:]
        x = rng.random(); fin = "?" if x < 0.12 else "!" if x < 0.18 else "."
        if idioma[:2] == "es" and fin in "?!": t = ("¿" if fin == "?" else "¡") + t
        out.append(t + fin)
    return out


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    F = frases(sys.argv[1], sys.argv[2], int(sys.argv[4]) if len(sys.argv) > 4 else 20000)
    open(sys.argv[3], "w", encoding="utf-8", newline="\n").write("\n".join(F) + "\n")
    print(f"{sys.argv[1]}: {len(F)} frases")
