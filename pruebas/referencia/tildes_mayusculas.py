"""Palabras a las que se les devuelve la tilde que se omite al escribir con mayúscula: «Angel», «ULTIMO», «Etude».

Uso: python tildes_mayusculas.py            (escribe nucleo/datos/tildes.txt)

Mucha gente no pone tilde a las mayúsculas. La voz de referencia lo sabe en español («Ultimo» →
«último») y, en francés, también en parte. De las listas de palabras más usadas
(`adjuntos/diccionarios_libres/frecuencias`) se toman las que empiezan por vocal con tilde y cuya
forma sin ella no es otra palabra: tiene que usarse bastante menos (`VECES`). Los nombres de persona y de
lugar, que se escriben mucho sin tilde («Martinez», «Jose Maria»), van a mano. En minúscula solo se
corrigen las de `MINUSCULA`, que la referencia lee bien o que no pueden ser otra cosa.
"""
import os, sys, unicodedata

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FREC = os.path.join(RAIZ, "adjuntos", "diccionarios_libres", "frecuencias")
SALIDA = os.path.join(RAIZ, "nucleo", "datos", "tildes.txt")
# En francés, portugués y catalán la forma sin tilde solo sale en los subtítulos por descuido.
VECES, MINIMO = {"fr": 1, "ca": 1, "pt": 2}, 30

# Las que la referencia corrige en español aunque la forma sin tilde también exista o salga mucho en
# los subtítulos, y otras que no pueden ser más que una palabra.
ANADIDAS = {
    "es": """ángel ángeles ángela áfrica ánimo área órdenes éramos íbamos ópera águila álbum óscar úrsula ídem ósea álvarez álvaro éxito
        último última árbol época útil ídolo ángulo ácido órgano órbita única único ámbito índice íntimo ártico álgebra ámbar álamo
        ómnibus ébola ítem ítaca ébano ícaro íñigo íñiguez ágata ánfora échale échame échate úsalo úsala únete únase ábrelo ábrela óyeme
        ándale órale ábrete ábreme écija ávila álava úbeda águeda""",
    "gl": "ángel ánxel ánxela ánxeles área áreas áfrica ánimo época épocas árbore árbores álbum álbums último última últimos últimas único única únicos "
          "únicas éxito éxitos órgano órganos índice ámbito ámbitos útil útiles ángulo ángulos ácido ácidos ídolo órbita íntimo ópera árabe árabes "
          "óscar íñigo álvaro érika ética ético óptimo óptima ártico águia aínda",
    "ca": "àngel àngels àngela àrea àrees àfrica ànim ànims època èpoques àlbum àlbums òrgan òrgans òpera índex àmbit àmbits òscar àlex",
    "pt": "ângela ângelo ângulo água águas área áreas áfrica ânimo época épocas álbum árvore árvores último última últimos últimas único única "
          "únicos únicas êxito órgão órgãos índice índia âmbito útil úteis ácido ídolo órbita íntimo ópera árabe árabes óscar álvaro ética ótimo ótima óculos évora",
}
# Formas que sin tilde son otra palabra y las listas no lo cuentan bien.
FUERA = {"es": "índico ánimas ánima ánimes ábrigo índicos élla óla ésta éste ése ésa éso ésto éstos éstas ésos ésas áun íos óigame édgar éver ío ánime árbitra",
         "fr": "été étés épris épée édit éros échos écho", "pt": "é és às à álvaroej índico íntegra", "ca": "és ús ós èxit ándale éponine úitim úitima", "gl": "é és ás ó ós ósos ímolo"}
NOMBRES = {
    "es": """martínez gonzález hernández fernández rodríguez sánchez ramírez pérez lópez gómez jiménez gutiérrez vásquez vázquez domínguez
        méndez núñez velázquez velásquez benítez ibáñez suárez juárez chávez garcía díaz maría josé jesús ramón héctor
        raúl sofía andrés mónica césar verónica rocío joaquín rubén nicolás sebastián martín adrián víctor julián fabián agustín
        germán simón iván félix inés belén lucía noemí bárbara débora míriam rosalía estefanía matías elías moisés jerónimo hernán
        román efraín valentín benjamín méxico bogotá perú panamá málaga córdoba cádiz almería medellín cancún yucatán michoacán
        querétaro potosí aragón gijón japón parís américa bélgica turquía hungría""",
}
QUITAR = "marquéz cataluña asunción"
MINUSCULA = {"es": "ángel ángeles ángela", "gl": "ángel ánxel",
             "fr": "élève élèves écouté écoulé évoluer équipé écoutée écarté évacué éventualité équipés éjecter éjecté équipée élèvent écolo éditions équiper "
                   "écœurant équité écorché écartés écartée écoutés économe érosion émanant éraflé épanouissement éreinté émotions étude éléments événements "
                   "élément éléphant élégant évènement évènements éléphants élue élégante épices épingle évites élégance élus étui épique élémentaire épines "
                   "échéance épingles éphémère écume évitent étain élèvera élégants élévation élémentaires élégantes élévateur éphémères écervelée élites "
                   "écervelé élégamment éméché épiques étuis"}


def pelada(w):
    """Sin tildes, pero con la eñe y la ce cedilla."""
    out = ""
    for c in w:
        d = unicodedata.normalize("NFD", c)
        out += c if len(d) > 1 and d[1] in "\u0303\u0327" and d[0] in "nc" else d[0]
    return out


def frecuencias(l):
    F = {}
    for x in open(os.path.join(FREC, {"pt": "pt_br"}.get(l, l) + "_50k.txt"), encoding="utf-8"):
        w, n = x.split()[:2]
        w = unicodedata.normalize("NFC", w).lower()
        if w.isalpha(): F[w] = F.get(w, 0) + int(n)
    return F


def main():
    lineas = []
    for l in ("es", "gl", "ca", "pt", "fr"):
        F, fuera = frecuencias(l), set(FUERA.get(l, "").split())
        minimo = 5 if l == "ca" else MINIMO
        E = {w: n for w, n in F.items() if len(w) > 3 and w[0] in "áéíóúàèìòùâêîôû" and n >= minimo and n >= VECES.get(l, 10) * F.get(pelada(w), 0) and len(w) <= 18}
        for w in ANADIDAS.get(l, "").split(): E.setdefault(w, 10 ** 6)
        for w in NOMBRES.get({"gl": "es"}.get(l, l), "").split():
            E.setdefault(w, 1)
        claves = {}
        for w, n in E.items():
            if w not in fuera and pelada(w) != w and (pelada(w) not in claves or n > E[claves[pelada(w)]]): claves[pelada(w)] = w
        lineas.append(f"{l}\t" + " ".join(sorted(claves.values())))
        if l in MINUSCULA: lineas.append(f"{l}-min\t" + " ".join(sorted(MINUSCULA[l].split())))
        print(l, len(claves), file=sys.stderr)
    open(SALIDA, "w", encoding="utf-8", newline="\n").write("\n".join(lineas) + "\n")


if __name__ == "__main__": main()
