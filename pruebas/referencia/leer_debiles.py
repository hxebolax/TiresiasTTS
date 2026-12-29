"""Guarda cómo cambia cada palabra usual dentro de una frase en la voz de referencia.

Uso: IDIOMA=0x10000,en-US python leer_debiles.py [-n 8000]

Una palabra suelta lleva siempre acento; dentro de una frase, «to» o «the» lo
pierden y cambian de vocal, «go» baja de nivel y «les» enlaza con la vocal
siguiente. Para verlo, cada palabra se pone en tres frases marco: ante
consonante, ante vocal y al final. Escribe
`entorno/referencia/lecturas/<idioma>.frase.tsv` con líneas «palabra, uso,
nivel y fonemas ante consonante, nivel y fonemas ante vocal, nivel y fonemas
al final, y nivel ante una palabra átona». Los niveles son los de la referencia: 00 átona, 0 baja, 1 normal y
2 acento principal de la frase.
"""
import argparse, os, re, subprocess, sys, tempfile, time, unicodedata
from concurrent.futures import ThreadPoolExecutor

import comparar_fonemas as cf

MARCOS = {
    "en": ("Peter {} books today.", "Peter {} apples today.", "Books and {}."),
    "de": ("Peter {} Bücher heute.", "Peter {} Äpfel heute.", "Bücher und {}."),
    "fr": ("Pierre {} livres demain.", "Pierre {} amis demain.", "Livres et {}."),
    "it": ("Pietro {} libri domani.", "Pietro {} amici domani.", "Libri e {}."),
    "pt": ("Pedro {} livros amanhã.", "Pedro {} amigos amanhã.", "Livros e {}."),
    "es": ("Pedro {} libros mañana.", "Pedro {} amigos mañana.", "Libros y {}."),
    "fi": ("Pekka {} kirjat huomenna.", "Pekka {} omenat huomenna.", "Kirjat ja {}."),
}
# Con una palabra átona detrás: aquí solo bajan las palabras que bajan siempre,
# no las que lo hacen por ir pegadas a la siguiente («liste bleue»).
ANTE_ATONA = {"en": "Peter {} the books.", "de": "Peter {} das Buch.", "fr": "Pierre {} le livre.", "it": "Pietro {} il libro.",
              "pt": "Pedro {} o livro.", "es": "Pedro {} el libro.", "fi": "Pekka {} ja kirja."}
GRUPO = re.compile(r"(?:`(\d+) ?)?`\[(.*?)\]")


def main():
    q = argparse.ArgumentParser(); q.add_argument("-n", type=int, default=8000); a = q.parse_args()
    codigo, idioma = os.environ.get("IDIOMA", "0x10000,en-US").split(",")
    marcos = MARCOS[idioma[:2]]
    W = []
    fich = os.path.join(cf.FREC, {"pt-BR": "pt_br"}.get(idioma, idioma[:2]) + "_50k.txt")
    for l in open(fich, encoding="utf-8"):
        c = l.split()
        if len(c) < 2: continue
        w = unicodedata.normalize("NFC", c[0])
        if not re.fullmatch(r"[^\W\d_]+(?:'[^\W\d_]+)?'?", w): continue
        try: w.encode("cp1252")
        except UnicodeEncodeError: continue
        W.append((w, c[1]))
        if len(W) >= a.n: break
    import quiebres as Q
    exe = Q.fonemas_exe(codigo)
    L = [m.format(w[0].upper() + w[1:] if idioma[:2] == "de" and w[:1].isupper() else w) for w, _ in W for m in marcos]
    t0 = time.time()

    def leer(L):
        def uno(k):
            with tempfile.TemporaryDirectory() as d:
                f = os.path.join(d, "p.txt")
                open(f, "wb").write(b"\n".join(x.encode("cp1252") for x in L[k:k + 90]) + b"\n")
                return subprocess.run([exe, codigo, f], capture_output=True).stdout.decode("cp1252", "replace").splitlines()
        with ThreadPoolExecutor(cf.PROCESOS) as ex: R = [x for t in ex.map(uno, range(0, len(L), 90)) for x in t]
        if len(R) != len(L): raise SystemExit(f"{len(R)} lecturas para {len(L)} frases")
        return R
    R = leer(L)
    n, filas = 0, []
    for k, (w, f) in enumerate(W):
        campos = []
        for j, m in enumerate(marcos):
            G = GRUPO.findall(R[3 * k + j]); total = len(m.format("x").split())
            if len(G) != total: break
            campos += list(G[m.split().index("{}" + ("." if j == 2 else ""))])
        if len(campos) == 6: filas.append([w, f] + [c or "1" if i % 2 == 0 else c for i, c in enumerate(campos)] + [""])
    bajas = [x for x in filas if x[2] == "0" and x[4] == "0"]
    m = ANTE_ATONA[idioma[:2]]
    for x, r in zip(bajas, leer([m.format(x[0]) for x in bajas])):
        G = GRUPO.findall(r)
        x[-1] = (G[1][0] or "1") if len(G) == 4 else ""
    with open(os.path.join(cf.BASE, "lecturas", idioma + ".frase.tsv"), "w", encoding="utf-8", newline="\n") as h:
        for x in filas: h.write("\t".join(x) + "\n")
    n = len(filas)
    print(f"{idioma}: {n} de {len(W)} palabras en {time.time() - t0:.0f} s; átonas {sum(x[2] == '00' for x in filas)}, "
          f"bajas {sum(x[-1] in ('0', '00') for x in filas)} de {len(bajas)}", flush=True)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
