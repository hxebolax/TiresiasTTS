"""Escribe frases con siglas deletreadas y con letras y números, para reforzar las duraciones.

Uso: python corpus_siglas.py idioma salida [n_frases]

Quien usa un lector de pantalla oye siglas y códigos a todas horas: «el PDF»,
«la A3», «un USB». Cada letra es una palabra de una sílaba con acento, y en un
texto corriente casi no hay varias seguidas. La voz de referencia las dice como
cualquier otra palabra corta con acento («la D3» como «que me dé tres»), así
que lo que se aprende con ellas vale también para esas palabras.

Escribe `salida.txt` y `salida_prueba.txt` (una de cada cinco frases, que se
aparta para comprobar con `comparar_medidas.py`). Las siglas son letras al
azar, sin vocales para que las dos voces las deletreen; las frases no tienen
sentido, ni falta que hace. Después se miden con `medir_plantillas.py`.
"""
import random, sys

# Por idioma: frases con una sigla (%s), con dos, y con una letra suelta y otra.
MOLDES = {
    "es": (["El %s es nuevo.", "Usa el %s.", "Abre %s ahora.", "%s.", "¿%s?", "El %s...", "¿Tienes el %s?", "No hay %s."],
           ["La %s y la %s.", "%s, %s.", "Tengo un %s y un %s.", "Del %s al %s."],
           "La letra %s y la letra %s."),
    "en": (["The %s is new.", "Use the %s.", "Open %s now.", "%s.", "%s?", "The %s...", "Do you have the %s?", "There is no %s."],
           ["The %s and the %s.", "%s, %s.", "I have a %s and a %s.", "From %s to %s."],
           "The letter %s and the letter %s."),
    "de": (["Die %s ist neu.", "Nimm die %s.", "Öffne %s jetzt.", "%s.", "%s?", "Die %s...", "Hast du die %s?", "Es gibt keine %s."],
           ["Die %s und die %s.", "%s, %s.", "Ich habe eine %s und eine %s.", "Von %s bis %s."],
           "Der Buchstabe %s und der Buchstabe %s."),
    "fr": (["La %s est neuve.", "Prends la %s.", "Ouvre %s maintenant.", "%s.", "%s ?", "La %s...", "As-tu la %s ?", "Il n'y a pas de %s."],
           ["La %s et la %s.", "%s, %s.", "J'ai une %s et une %s.", "De %s à %s."],
           "La lettre %s et la lettre %s."),
    "it": (["La %s è nuova.", "Usa la %s.", "Apri %s adesso.", "%s.", "%s?", "La %s...", "Hai la %s?", "Non c'è %s."],
           ["La %s e la %s.", "%s, %s.", "Ho una %s e una %s.", "Da %s a %s."],
           "La lettera %s e la lettera %s."),
    "pt": (["A %s é nova.", "Usa a %s.", "Abre %s agora.", "%s.", "%s?", "A %s...", "Tens a %s?", "Não há %s."],
           ["A %s e a %s.", "%s, %s.", "Tenho uma %s e uma %s.", "De %s a %s."],
           "A letra %s e a letra %s."),
    "fi": (["%s on uusi.", "Käytä %s.", "Avaa %s nyt.", "%s.", "%s?", "%s...", "Onko sinulla %s?", "Ei ole %s."],
           ["%s ja %s.", "%s, %s.", "Minulla on %s ja %s.", "%s tai %s."],
           "Kirjain %s ja kirjain %s."),
}
CONSONANTES = "BCDFGHJKLMNPQRSTVWXZ"
LETRAS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    idioma, salida = sys.argv[1:3]
    n = int(sys.argv[3]) if len(sys.argv) > 3 else 900
    una, dos, letras = MOLDES[idioma.split("-")[0]]
    r = random.Random(17)
    def sigla():
        t = r.random()
        if t < 0.35: return r.choice(LETRAS) + str(r.choice([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 20]))
        if t < 0.45: return r.choice("AEIOU") + r.choice("AEIOU")
        return "".join(r.choice(CONSONANTES) for _ in range(r.choice([2, 2, 3, 3, 4])))
    frases = []
    while len(frases) < n:
        t = r.random()
        if t < 0.55: f = r.choice(una) % sigla()
        elif t < 0.9: f = r.choice(dos) % (sigla(), sigla())
        else: f = letras % (r.choice(LETRAS).lower(), r.choice(LETRAS).lower())
        if f not in frases: frases.append(f)
    for sufijo, parte in (("", [f for i, f in enumerate(frases) if i % 5 != 4]), ("_prueba", frases[4::5])):
        open(f"{salida}{sufijo}.txt", "w", encoding="utf-8").write("\n".join(parte) + "\n")
        print(f"{salida}{sufijo}.txt: {len(parte)} frases")


if __name__ == "__main__":
    main()
