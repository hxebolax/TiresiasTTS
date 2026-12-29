"""Mide la cola con que la voz de referencia apaga la voz al final de cada frase.

Uso: IDIOMA=0x30000,fr-FR python medir_colas.py frases.txt [más.txt ...] [-n 600] [--apuntar ../../nucleo/datos/colas.txt]

La cola es lo que tarda en callar la voz desde que acaba el último sonido. En
la referencia depende del idioma, de ese sonido y del signo que cierra: en
francés dura unos 100 ms tras «r» o «s», y tras «i» 150 ante punto y 60 ante coma
o en una pregunta; en finés, 30 tras una vocal corta y 75 tras una larga. Aquí
se mide con frases cortas de una cláusula y con las mismas acabadas en cada
signo («A, b.», «A: b.», «A; b.», «A... b.», «A?», «A!»), y se da, para cada
sonido final y cada signo, cuántas hay, la mediana, entre qué valores cae la
mitad de ellas, lo que dura la cola de Tiresias y, tras los signos de dentro de
la frase, la pausa que sigue en una voz y en la otra. Con `--apuntar` se escribe
la parte de este idioma en la tabla que lee `nucleo/src/colas.rs`: idioma,
número del fonema, si es largo, signo (el número de `SIGNOS`), ms y, para quien
la lea, su símbolo. Solo entran los sonidos con cuatro casos o más, o con dos
que coincidan, y solo las frases que las dos voces leen igual palabra por
palabra: en francés la referencia dice «bug» sin la «g» y «Android» sin la «d»,
y su cola sería la de la vocal.

Variables: IDIOMA, TIRESIAS_CLI y PROCESOS, como en `ritmo.py`.
"""
import argparse, collections, json, os, re, statistics, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

import quiebres as Q
import ritmo

PROCESOS = int(os.environ.get("PROCESOS", "4"))
# Los signos, con el número que llevan en la tabla; el orden es el de `colas.rs`.
SIGNOS = ["Punto", "Coma", "Interrogacion", "Exclamacion", "DosPuntos", "Suspensivos", "PuntoYComa"]
NOMBRE = ["punto", "coma", "pregunta", "exclamación", "dos puntos", "suspensivos", "punto y coma"]


def a_mano(linea):
    """Una línea de la tabla que no ha escrito este programa: con «~» por fonema o con contexto tras el símbolo."""
    c = linea.split("\t")
    return len(c) > 6 or len(c) > 1 and c[1] == "~"


def signo_de(tonema, texto=""):
    tonema = tonema.replace("Parcial", "")
    # Las medidas guardadas con un motor anterior llaman igual a los dos puntos y al punto y coma.
    if tonema == "DosPuntos" and "; " in texto: tonema = "PuntoYComa"
    return SIGNOS.index(tonema) if tonema in SIGNOS else 0


def nuestra(texto):
    """Las cláusulas de Tiresias: de cada una, (número del último sonido, largo, símbolo, ms de cola, signo, ms de pausa);
    y la lista de tramos con que casar los de la referencia: `True` si es una africada, que allí son dos."""
    r = subprocess.run([ritmo.CLI, "-i", ritmo.IDI, "--segmentos", texto], capture_output=True, check=True)
    filas = [l.split("\t") for l in r.stdout.decode("utf-8").splitlines() if l.strip()]
    colas, tramos = [], []
    for i, f in enumerate(filas):
        if f[1] == "Pausa":
            continue
        if f[1] == "Cola":
            u = filas[i - 1] if i else None
            if u is None or u[1] in ("Pausa", "Silencio", "Cola"):
                return None
            pausa = float(filas[i + 1][4]) if i + 1 < len(filas) and filas[i + 1][1] == "Pausa" else 0.0
            colas.append((len(tramos), int(u[7]), u[6] == "L", u[0], float(f[4]), f[5], pausa))
        tramos.append(f[1] == "Africada")
    return colas, tramos


def medir(texto):
    """Por cláusula: (signo, número, largo, símbolo, cola nuestra, cola de la referencia, texto, pausa nuestra, pausa de la referencia).
    Las pausas, solo de las cláusulas que no son la última."""
    try:
        n = nuestra(texto)
        if not n or not 1 <= len(n[0]) <= 2:
            return []
        runs, _, cuadros = Q.medir(texto, ritmo.COD, ["-s", "50"])
    except Exception:
        return []
    colas, tramos = n
    R = [(a, b) for a, b in runs if b > a]
    if len(R) != len(tramos) + sum(tramos):
        return []          # no dicen los mismos sonidos: la cola no sería de este
    suyos, k = [], 0
    for africada in tramos:
        suyos.append((R[k][0], R[k + 1 if africada else k][1])); k += 2 if africada else 1
    out = []
    for sitio, num, largo, simbolo, mia, signo, pausa in colas:
        desde, hasta = suyos[sitio]
        # La cola acaba cuando ya no hay voz, soplo ni roce. No se mira dónde
        # acaba el tramo: tras una vocal nasal la referencia lo corta antes. Un
        # cuadro mudo suelto no es el final: tras una nasal o una «p» la
        # referencia calla un instante y luego suelta el soplo.
        t, fin, calla, hueco = 0.0, desde, sitio == len(suyos) - 1, 0.0
        for c in cuadros:
            t += float(c[0])
            if t <= desde:
                continue
            if not (float(c[2]) > 0 or float(c[7]) > 0 or float(c[8]) > 0):
                hueco += float(c[0])
                if hueco > 12:
                    calla = True
                    break
                continue
            hueco, fin = 0.0, t
        # Sin silencio detrás no hay cola que medir.
        if calla and fin - desde < 400:
            ultima = sitio == len(suyos) - 1
            out.append((signo, num, largo, simbolo, mia, fin - desde, texto, None if ultima else pausa, None if ultima else hasta - fin))
    return out


def elegir(ficheros, cuantas):
    """Frases cortas de una cláusula, repartidas entre todas las terminaciones, y
    las mismas acabadas en cada signo: dos cláusulas con coma, dos puntos, punto y
    coma o puntos suspensivos en medio, y la frase vuelta pregunta y exclamación."""
    por_final, vistas = collections.defaultdict(list), set()
    for f in ficheros:
        for l in open(f, encoding="utf-8"):
            l = l.split("\t")[0].strip()
            if l in vistas or not re.fullmatch(r"[^\W\d_][^\d,;:()\[\]«»\"“”–—/_]*[.?!]", l) or not 1 <= len(l.split()) <= 6:
                continue
            try:
                l.encode("cp1252")
            except UnicodeEncodeError:
                continue
            vistas.add(l)
            por_final[l[-4:].lower()].append(l)
    sueltas, k = [], 0
    while len(sueltas) < cuantas and any(len(v) > k for v in por_final.values()):
        sueltas += [v[k] for v in por_final.values() if len(v) > k]
        k += 1
    cortas = [l for l in sueltas if l.endswith(".") and len(l.split()) <= 4]
    pares = list(zip(cortas, cortas[1:] + cortas[:1]))
    es = ritmo.IDI.startswith("es")
    out = sueltas[:cuantas // 3]
    out += [a[:-1] + ", " + b[0].lower() + b[1:] for a, b in pares[:cuantas // 6]]
    n = cuantas // 10
    for sep in (": ", "; ", "... "):
        out += [a[:-1] + sep + b[0].lower() + b[1:] for a, b in pares[:n]]
    out += [("¿" if es else "") + a[:-1] + "?" for a in cortas[:n]]
    out += [("¡" if es else "") + a[:-1] + "!" for a in cortas[:n]]
    return list(dict.fromkeys(out))


def iguales(textos):
    """Los textos que las dos voces leen igual, palabra por palabra."""
    import comparar_frases as CF
    CF.cf.PROCESOS = PROCESOS; CF.cf.CLI = ritmo.CLI
    es, out = CF.se_iguala(ritmo.IDI), set()
    for i in range(0, len(textos), 400):
        T = textos[i:i + 400]
        try: R = CF.leer([t.encode("cp1252", "replace").decode("cp1252") for t in T], ritmo.COD, ritmo.IDI)
        except Exception: continue
        for t, (_, _, S, N) in zip(T, R):
            S = [CF.igualar_es(r) if es else r for r in CF.sin_nivel(S, ritmo.IDI)]; N = [CF.igualar_es(x) for x in N] if es else N
            # El catalán de la referencia junta las palabras pequeñas con la siguiente.
            if all(CF.iguales_unidas([r for r in S if r], N)) if CF.CATALAN else len(S) == len(N) and all(a == b for a, b in zip(S, N)): out.add(t)
    return out


def main():
    p = argparse.ArgumentParser()
    p.add_argument("frases", nargs="+"); p.add_argument("-n", type=int, default=600); p.add_argument("--apuntar")
    p.add_argument("--medidas", help="guarda aquí cada medida, o las lee de aquí si el fichero existe, sin volver a preguntar a la referencia")
    p.add_argument("--ver", help="muestra las frases que acaban en este símbolo")
    a = p.parse_args()
    F = elegir(a.frases, a.n)
    if a.medidas and os.path.exists(a.medidas):
        R = [tuple(x) for x in json.load(open(a.medidas, encoding="utf-8"))]
    else:
        with ThreadPoolExecutor(PROCESOS) as ex:
            R = [x for r in ex.map(medir, F) for x in r]
        if a.medidas:
            json.dump(R, open(a.medidas, "w", encoding="utf-8"), ensure_ascii=False)
    cuantas = len(R)
    if a.medidas:
        f = a.medidas + ".iguales"
        if os.path.exists(f): bien = set(json.load(open(f, encoding="utf-8")))
        else:
            bien = iguales(sorted({r[6] for r in R}))
            json.dump(sorted(bien), open(f, "w", encoding="utf-8"), ensure_ascii=False)
    else:
        bien = iguales(sorted({r[6] for r in R}))
    R = [r for r in R if r[6] in bien]
    print(f"  {len(R)} cláusulas de {cuantas} en frases que las dos voces leen igual")
    G, P = collections.defaultdict(list), collections.defaultdict(list)
    for signo, num, largo, simbolo, mia, suya, texto, pausa_mia, pausa_suya in R:
        # Una pausa de menos de 100 ms no es pausa: los sonidos no casaban y la cola no es de este.
        if pausa_suya is not None and pausa_suya < 100: continue
        # Tras dos puntos o punto y coma la referencia apunta cuadros de más y
        # la cola de la última cláusula saldría alargada: ya se mide en «A, b.».
        if pausa_suya is None and (": " in texto or "; " in texto): continue
        G[(signo_de(signo, texto), num, largo, simbolo)].append((suya, mia, texto))
        if pausa_suya is not None: P[signo_de(signo, texto)].append((pausa_suya, pausa_mia))
    print(f"{ritmo.IDI}: {len(F)} frases, {len(R)} cláusulas con los mismos sonidos")
    for k in sorted(P):
        s = sorted(x[0] for x in P[k]); n = len(s)
        print(f"  pausa tras {NOMBRE[k]}: {n} casos, mediana {statistics.median(s):.0f} ms, la mitad entre {s[n // 4]:.0f} y {s[(3 * n) // 4]:.0f}; Tiresias {statistics.median(x[1] for x in P[k]):.0f}")
    print("  signo        sonido  frases  mediana   mitad entre   Tiresias")
    tabla = []
    for (signo, num, largo, simbolo), L in sorted(G.items(), key=lambda x: (x[0][0], -len(x[1]))):
        s = sorted(x[0] for x in L); n = len(s)
        med = statistics.median(s)
        print(f"  {NOMBRE[signo]:12s} {simbolo + ('ː' if largo else ''):6s} {n:6d} {med:8.0f}   {s[n // 4]:5.0f}-{s[(3 * n) // 4]:<5.0f}  {statistics.median(x[1] for x in L):8.0f}   (fonema {num})")
        if a.ver == simbolo:
            for suya, mia, texto in L[:12]: print(f"      {suya:5.0f} {mia:5.0f}  {texto}")
        # Con valores repartidos en dos montones la mediana no dice nada.
        if n >= 4 and s[(3 * n) // 4] - s[n // 4] <= 15 or 2 <= n < 4 and s[-1] - s[0] <= 4:
            tabla.append((num, int(largo), signo, round(med), simbolo))
    if a.apuntar:
        lineas = open(a.apuntar, encoding="utf-8").read().splitlines() if os.path.exists(a.apuntar) else []
        cab = [l for l in lineas if l.startswith("#")] or ["# Cola con que se apaga la voz según el último sonido y el signo: idioma, fonema, largo, signo (0 punto, 1 coma, 2 pregunta, 3 exclamación, 4 dos puntos, 5 suspensivos, 6 punto y coma), ms y símbolo. La escribe pruebas/referencia/medir_colas.py."]
        datos = [l for l in lineas if l and not l.startswith("#")]
        # Las medidas hechas a mano (vocales nasales, «ld», «átona») no las sabe hacer este
        # programa: se quedan como están, al final y en su orden, también las de este idioma.
        mano = [l for l in datos if a_mano(l)]
        cuerpo = [l for l in datos if not a_mano(l) and not l.startswith(ritmo.IDI + "\t")]
        cuerpo += [f"{ritmo.IDI}\t{n}\t{l}\t{c}\t{ms}\t{s}" for n, l, c, ms, s in sorted(tabla)]
        orden = lambda l: (l.split("\t")[0], int(l.split("\t")[3]), int(l.split("\t")[1]), l.split("\t")[2])
        open(a.apuntar, "w", encoding="utf-8", newline="\n").write("\n".join(cab + sorted(cuerpo, key=orden) + mano) + "\n")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
