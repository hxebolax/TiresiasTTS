"""Escribe frases muy cortas con cada signo, para reforzar el aprendizaje de las duraciones.

Uso: python corpus_signos.py idioma frecuencias.txt salida [n_palabras]

En los textos corrientes casi no hay frases de una o dos palabras, y son las
que más oye quien usa un lector de pantalla: «No.», «¿Y tú?», «Sí, claro».
En ellas la voz de referencia alarga mucho la última vocal ante una coma, en
una pregunta o ante unos puntos suspensivos, y con las frases largas eso no se
aprende. Este programa toma las palabras más frecuentes del idioma (un fichero
con una palabra por línea, seguida o no de su cuenta, como los de
`adjuntos/diccionarios_libres/frecuencias`) y escribe cuatro ficheros:

- `salida_sueltas.txt`: cada palabra sola con cada signo: «De.», «De, lo.»,
  «¿De?», «¡De!», «De...», «De; lo.», «De: lo.».
- `salida_dos.txt`: cada palabra tras otra, con cada signo y con las palabras
  interrogativas: «Que que.», «Me que, una.», «¿Quién que?», «¿Para que?»,
  «Bien que...», «Me que; una.», «Me que: una.». No tienen sentido, ni falta
  que hace: se mide el sonido.
- `salida_sueltas_prueba.txt` y `salida_dos_prueba.txt`: lo mismo con una de
  cada cinco palabras, que se aparta y no entra en el aprendizaje. Sirven para
  comprobar con `comparar_medidas.py` que lo aprendido vale para palabras no
  vistas.

El punto y coma y los dos puntos hacen falta porque ante ellos la referencia
no alarga la vocal final como ante la coma («No, gracias» y «No; gracias»), y
sin ejemplos no se aprende la diferencia. De las frases de dos palabras
conviene usar solo lo medido en la última palabra de cada cláusula (el rasgo
40 del contexto vale 0): la primera no se comporta como en una frase real.

Después se miden con `medir_plantillas.py` y se añaden a las medidas de
siempre al llamar a `entrenar_plantillas.py`.
"""
import random, sys

# Palabras con que se pregunta en cada idioma.
PREGUNTAN = {
    "es": ["Qué", "Quién", "Dónde", "Cuándo", "Cuál", "Por qué", "Cómo", "Con quién", "Para qué", "Cuánto"],
    "en": ["Who", "What", "Where", "When", "How", "Which", "Why", "Whose"],
    "de": ["Wer", "Was", "Wo", "Wann", "Wie", "Warum", "Welche", "Wohin"],
    "fr": ["Qui", "Que", "Où", "Quand", "Comment", "Pourquoi", "Quel", "Avec qui", "Pour qui"],
    "it": ["Chi", "Che", "Dove", "Quando", "Come", "Perché", "Quale", "Con chi"],
    "pt": ["Quem", "O que", "Onde", "Quando", "Como", "Por que", "Qual", "Com quem"],
    "ca": ["Què", "Qui", "On", "Quan", "Quin", "Per què", "Com", "Amb qui", "Quant"],
    "fi": ["Kuka", "Mikä", "Missä", "Milloin", "Miten", "Miksi", "Kumpi", "Mihin"],
}


def signos(lengua):
    """Cómo se escriben la pregunta, la exclamación, el punto y coma y los dos
    puntos: «¿…?» solo en español, y con un espacio delante en francés."""
    if lengua == "es": return "¿%s?", "¡%s!", ";", ":"
    if lengua == "fr": return "%s ?", "%s !", " ;", " :"
    return "%s?", "%s!", ";", ":"


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    idioma, frecuencias, salida = sys.argv[1:4]
    n = int(sys.argv[4]) if len(sys.argv) > 4 else 1000
    lengua = idioma.split("-")[0]
    pregunta, exclama, pyc, dosp = signos(lengua)
    palabras = []
    for l in open(frecuencias, encoding="utf-8"):
        w = l.split()[0] if l.split() else ""
        if w.isalpha() and w not in palabras: palabras.append(w)
        if len(palabras) == n: break
    r = random.Random(14)
    comunes = palabras[:60]
    mayus = lambda s: s[:1].upper() + s[1:]
    sueltas, dos = ([], []), ([], [])
    for i, w in enumerate(palabras):
        aparte = i % 5 == 4
        otra, antes, luego = (r.choice(comunes) for _ in range(3))
        sueltas[aparte].extend([f"{mayus(w)}.", f"{mayus(w)}, {otra}.", pregunta % mayus(w), exclama % mayus(w), f"{mayus(w)}...", f"{mayus(w)}{pyc} {otra}.", f"{mayus(w)}{dosp} {otra}."])
        cual = PREGUNTAN[lengua][i % len(PREGUNTAN[lengua])]
        ultima = exclama % f"{mayus(antes)} {w}" if i % 2 == 0 else f"{mayus(antes)} {w}..."
        primera = mayus(r.choice(comunes))
        dos[aparte].extend([f"{mayus(w)} {w}.", f"{primera} {w}, {luego}.", pregunta % f"{cual} {w}", pregunta % f"{mayus(r.choice(comunes))} {w}", ultima,
                            f"{primera} {w}{pyc} {luego}.", f"{primera} {w}{dosp} {luego}."])
    for nombre, (dentro, fuera) in (("sueltas", sueltas), ("dos", dos)):
        for sufijo, frases in (("", dentro), ("_prueba", fuera)):
            ruta = f"{salida}_{nombre}{sufijo}.txt"
            open(ruta, "w", encoding="utf-8").write("\n".join(dict.fromkeys(frases)) + "\n")
            print(f"{ruta}: {len(set(frases))} frases")


if __name__ == "__main__":
    main()
