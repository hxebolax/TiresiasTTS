"""Escribe frases cortas de uso diario con cada signo, para reforzar las duraciones.

Uso: python corpus_cortas.py idioma salida [frases_que_no_deben_salir.txt ...]

Parte de `pruebas/frases/cortas_<lengua>.txt`: unas ciento cuarenta frases de
dos a cuatro palabras de las que se dicen a diario («ven aquí», «no lo sé»,
«qué hora es», «guardar como»). Con cada una escribe, en `salida.txt`:

- sola con cada signo: «Ven aquí.», «¿Ven aquí?», «¡Ven aquí!», «Ven aquí...»;
- seguida de otra tras una coma, un punto y coma y dos puntos: «Ven aquí, no
  lo sé.», «Ven aquí; no lo sé.», «Ven aquí: no lo sé.».

Hacen falta porque en una frase corta lo que dura cada sonido depende de qué
clase de palabras la forman (verbo y pronombre, pregunta y verbo), y eso no se
aprende con pares de palabras al azar como los de `corpus_signos.py`: «Geht
es?» no dura como «Nicht es?».

Las frases que estén en los ficheros que se dan al final no se escriben: son
las de comprobación, que no deben entrar en el aprendizaje. Después se miden
con `medir_plantillas.py`.
"""
import os, random, sys

D = os.path.dirname(os.path.abspath(__file__))


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    idioma, salida = sys.argv[1:3]
    lengua = idioma.split("-")[0]
    fuera = set()
    for f in sys.argv[3:]:
        fuera |= {l.split("|")[0].strip() for l in open(f, encoding="utf-8") if l.strip()}
    ruta = os.path.join(D, "..", "frases", f"cortas_{lengua}.txt")
    frases = [l.strip() for l in open(ruta, encoding="utf-8") if l.strip() and l[0] != "#"]
    mayus = lambda s: s[:1].upper() + s[1:]
    if lengua == "es": pregunta, exclama, antes = "¿%s?", "¡%s!", ""
    elif lengua == "fr": pregunta, exclama, antes = "%s ?", "%s !", " "
    else: pregunta, exclama, antes = "%s?", "%s!", ""
    r = random.Random(23)
    out = []
    for p in frases:
        q = r.choice([x for x in frases if x != p])
        out += [f"{mayus(p)}.", pregunta % mayus(p), exclama % mayus(p), f"{mayus(p)}...",
                f"{mayus(p)}, {q}.", f"{mayus(p)}{antes}; {q}.", f"{mayus(p)}{antes}: {q}."]
    out = [x for x in dict.fromkeys(out) if x not in fuera]
    open(f"{salida}.txt", "w", encoding="utf-8").write("\n".join(out) + "\n")
    print(f"{salida}.txt: {len(out)} frases de {len(frases)} frases cortas")


if __name__ == "__main__":
    main()
