"""Genera `nucleo/datos/tonos_<idioma>.bin`: la melodía aprendida de un idioma.

Uso: IDIOMA=0x10000,en-US python entrenar_tonos.py salida.bin medidas.json [más medidas.json ...]

Una cláusula con `"preguntas": 0` está medida con la entonación original de las
preguntas (EVV61_PREGUNTAS=1); las demás, con la que da Reloq-C sin tocar nada.

`medidas.json` sale de `medir_melodia.py`: por cada cláusula, qué palabras
destacan en la voz de referencia y los puntos de su tono ligados a los sonidos.
Los rasgos de palabras y zonas los da el propio motor (`tiresias-cli --tonos`),
así que el motor tiene que estar compilado con las clases de palabras del idioma
(`clases_palabras.py`). Se ajustan, con árboles de decisión:

1. cuánto destaca cada palabra (nada, a medias o del todo) y con qué tipo de
   tono, que es el que le da la referencia al analizar la frase (`analisis.py`);
2. qué figura hace el tono en cada zona: cuántos puntos tiene y si entre uno y
   otro sube, baja o sigue llano;
3. el nivel de cada punto y su sitio, contado en sonidos desde el ancla que
   menos lo dispersa.

Hay zonas para todas las palabras que destacan o solo para las que destacan del
todo, lo que mejor reproduzca la melodía de las frases apartadas.

Los acentos y las figuras los deciden por mayoría varios árboles (ARBOLES, 12 si
no se dice), cada uno ajustado con una muestra distinta de las medidas: se
equivocan bastante menos que uno solo. Si en las figuras uno solo es claramente mejor, queda uno.

El tamaño de cada árbol se elige con una quinta parte de las frases, que no
entran en ese ajuste; después se ajusta con todas. El formato del fichero está en
la cabecera de `nucleo/src/tonos.rs`. Variables: TIRESIAS_CLI, PROCESOS y HOJAS
(tamaño máximo de los árboles, 1100 si no se dice).
"""
import collections, json, math, os, struct, subprocess, sys, tempfile
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor

os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")
import numpy as np  # noqa: E402
from sklearn.ensemble import RandomForestClassifier  # noqa: E402
import analisis  # noqa: E402
import melodia as M  # noqa: E402
import quiebres as Q  # noqa: E402
from entrenar_plantillas import Arbol  # noqa: E402

N_PALABRA, N_ZONA, N_ANCLAS = 69, 86, 9
# Rasgos que son nombres (se comparan por igualdad); los demás tienen orden.
NOMBRES_P = [0, 1, 2, 3, 17, 18, 20, 30, 31, 32, 33, 34, 35, 42, 43, 44, 46, *range(50, 69)]
NOMBRES_Z = [15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 33, 34, 35, 41, 50, *range(60, 70), *range(77, 86)]
# Tono (Hz) e inflexión de la voz con que se mide, y ventana (véase `melodia.rs`).
# OpenEVV habla en francés en el tono 69; Reloq-C, en el 65 como en los demás idiomas.
TONO, INFLEXION = 134.9 if M.IDI.startswith("fr") and not Q.reloq(M.COD) else 118.9, 30
VENTANA = 0.9967 * TONO * INFLEXION / 100; BASE = TONO - 0.9 * VENTANA
PASO = int(2048 * math.log(BASE / (BASE - 3)) / 10)
LLANO = 15  # niveles que cambia el tono sin que cuente como subida o bajada
# Tamaños de árbol que se prueban; el mayor lo pone HOJAS (los idiomas con más
# figuras, como el francés, aprovechan árboles más grandes).
ARBOLES = int(os.environ.get("ARBOLES", "12"))
HOJAS = int(os.environ.get("HOJAS", "1100"))
TAMANOS = tuple(k for k in (1, 2, 3, 4, 6, 8, 11, 15, 20, 27, 36, 48, 64, 85, 110, 145, 190, 250, 330, 440, 600, 800, 1100, 1500, 2000, 2800, 4000, 5600, 8000) if k <= HOJAS)


def niveles(tonos, son):
    """Puntos (ms, nivel) de una cláusula: sin declinación y sin los que caen en mitad de una recta."""
    nuc = [s[1] for s in son if s[5]]
    L = []
    for t, h in tonos:
        k = max(0, sum(1 for x in nuc if x <= t) - 1)
        p = (t, (h / 10 - BASE * math.exp(-min(PASO * k, 127) / 2048)) / VENTANA * 100)
        while len(L) > 1 and L[-2][0] < L[-1][0] < p[0]:
            (a, x), (m, y) = L[-2], L[-1]
            if abs(x + (p[1] - x) * (m - a) / (p[0] - a) - y) < 1.2: L.pop()
            else: break
        L.append(p)
    return L


def en_sonidos(t, son):
    """Un instante contado en sonidos desde el principio de la cláusula."""
    fin = son[-1][2]
    if t >= fin: return len(son) + (t - fin) / 100
    k = max([i for i, s in enumerate(son) if s[1] <= t and s[2] > s[1]] or [0])
    return k + min(1.0, (t - son[k][1]) / max(1, son[k][2] - son[k][1]))


def pedir_rasgos(frases, modo=2):
    """Rasgos de palabras y zonas de cada frase, con los acentos dados. `modo`: el ajuste «preguntas»."""
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, "t.txt")
        open(f, "w", encoding="utf-8", newline="\n").write("".join(f"{t}\t{m}\n" for t, m in frases))
        r = subprocess.run([M.CLI, "-i", M.IDI, "-p", f"preguntas={modo}", "--tonos", "-f", f], capture_output=True, encoding="utf-8", check=True).stdout
    out = []
    for b in r.split("\n\n")[:len(frases)]:
        P, Z = collections.defaultdict(list), collections.defaultdict(list)
        for l in b.strip().split("\n"):
            c = l.split("\t")
            if c[0] == "P": P[int(c[1])].append((int(c[2]), [int(x) for x in c[3].split(",")]))
            elif c[0] in "12": Z[int(c[0]), int(c[1])].append(([int(x) for x in c[2].split(",")], [int(x) for x in c[3].split(",")]))
        out.append((P, Z))
    return out


def tipos_de_tono(F):
    """Por frase, el tipo de tono de cada palabra: 0 el más común del idioma, 1 el siguiente..."""
    # El catalán no lo habla la voz que da el análisis: un solo tipo de tono.
    if M.IDI[:2] == "ca": return [[0 for c in L for _ in c["palabras"]] for _, L in F]
    letras = lambda w: "".join(c for c in w.lower() if c.isalpha())
    K = [k for k, _ in analisis.campos(M.COD)]; ix = [K.index(k) for k in ("acc_valu", "second_acc") if k in K]
    por = []
    for (f, L), G in zip(F, analisis.pedir(M.COD, [f for f, _ in F])):
        R = [(letras(w), tuple(v[i] for i in ix)) for _, ws in G for w, v in ws if len(v) == len(K)]
        # Las frases con puntos suspensivos las analiza dos veces.
        if len(R) % 2 == 0 and R[:len(R) // 2] == R[len(R) // 2:] and "".join(w for w, _ in R) != letras(f): R = R[:len(R) // 2]
        out, i = [], 0
        for c in L:
            for w, *_ in c["palabras"]:
                # «l'option» son dos palabras para la referencia: cuenta la última.
                a, q = "", None
                while i < len(R) and len(a) < len(letras(w)): a += R[i][0]; q = R[i][1]; i += 1
                out.append(q if a == letras(w) else None)
        por.append(out if i == len(R) and None not in out else None)
    c = collections.Counter(x for q in por if q for x in q)
    tipo = {x: min(k, 31) for k, (x, _) in enumerate(c.most_common())}
    print("  tipos de tono: " + ", ".join(f"{'/'.join(map(str, x))} {n}" for x, n in c.most_common(12)) + f"; frases sin analizar {sum(q is None for q in por)}")
    return [q and [tipo[x] for x in q] for q in por]


# Parte de las palabras de una cláusula que las dos voces pueden leer distinto. En catalán las palabras se
# funden con la siguiente, y exigir que casen todas dejaba fuera casi todas las frases largas.
TOLERA = 0.4 if M.IDI.startswith("ca") else 0.0


def cargar(rutas):
    por = collections.OrderedDict()
    for ruta in rutas:
        for c in json.load(open(ruta, encoding="utf-8")): por.setdefault((c["frase"], c.get("preguntas", 2)), []).append(c)
    modos = [m for _, m in por]
    F = [(f, sorted({c["clausula"]: c for c in L}.values(), key=lambda c: c["clausula"])) for (f, _), L in por.items()]
    grado = lambda n: 0 if n < 0 else min(2, n + 1)
    T = tipos_de_tono(F); valen = [k for k, q in enumerate(T) if q]
    F = [F[k] for k in valen]; modos = [modos[k] for k in valen]; T = [iter(T[k]) for k in valen]
    # Por palabra: lo que destaca más cuatro veces su tipo de tono.
    for (_, L), q in zip(F, T):
        for c in L: c["acento"] = [grado(n) + 4 * next(q) for _, n, _ in c["palabras"]]
    texto = [(f, "|".join(",".join(map(str, c["acento"])) for c in L)) for f, L in F]
    with ThreadPoolExecutor(int(os.environ.get("PROCESOS", "18"))) as ex:
        R = [None] * len(texto)
        for modo in sorted(set(modos)):
            K = [k for k, m in enumerate(modos) if m == modo]
            for k, x in zip(K, (x for r in ex.map(pedir_rasgos, [[texto[k] for k in K[i:i + 200]] for i in range(0, len(K), 200)], [modo] * len(K)) for x in r)): R[k] = x
    # La misma frase medida con las dos entonaciones cuenta como una al apartar.
    grupo = {}
    palabras, zonas = [], {1: [], 2: []}
    for (f, L), (P, Z) in zip(F, R):
        g = grupo.setdefault(f, len(grupo))
        for c in L:
            k = c["clausula"]; W = c["palabras"]
            if len(P[k]) != len(W) or sum(not w[2] for w in W) > TOLERA * len(W): continue
            for (_, r), a in zip(P[k], c["acento"]): palabras.append((g, r, a))
            son = c["sonidos"]; pts = [(en_sonidos(t, son), n, t) for t, n in niveles(c["tonos"], son)]
            # Sin ningún acento de verdad no se sabe dónde cae la figura final.
            if not any(d & 3 == 2 for d, _ in P[k]) or not pts: continue
            for u in (1, 2):
                if len(Z[u, k]) == 1 + sum(d & 3 >= u for d, _ in P[k]) and max(z[1][6] for z in Z[u, k]) == len(son): zonas[u].append((g, Z[u, k], pts, son, f))
    print(f"{M.IDI}: {len(F)} frases, {len(palabras)} palabras, {len(zonas[2])} cláusulas")
    return palabras, zonas


def ampliar(X, nombres):
    """Matriz de pruebas de sí o no, y cuál es cada una (véase `entrenar_plantillas.py`)."""
    col, pruebas, vistas = [], [], set()
    def pon(c, p):
        k = c.tobytes()
        if k not in vistas: vistas.add(k); col.append(c); pruebas.append(p)
    for k in range(X.shape[1]):
        v, n = np.unique(X[:, k], return_counts=True)
        if len(v) < 2: continue
        if k in nombres:
            for a, m in zip(v, n):
                if m >= 2: pon(X[:, k] == a, (k, int(a), True))
        # Una clase con orden también puede compararse por tramos.
        u = v[:-1] if len(v) <= 32 else np.unique(np.quantile(X[:, k], np.linspace(0, 1, 33)[:-1]).astype(int))
        for a in u: pon(X[:, k] > a, (k, int(a), False))
    return (np.stack(col, axis=1).astype(np.float32) if col else np.zeros((len(X), 1), np.float32)), pruebas


def nodos(t, pruebas, valor):
    out = []
    def baja(i):
        k = len(out); out.append(None)
        if t.izq[i] < 0: out[k] = (255, 0, valor[i]); return
        rasgo, v, nombre = pruebas[t.prueba[i]]
        baja(t.izq[i]); d = len(out); baja(t.der[i]); out[k] = (128 + rasgo if nombre else rasgo, v, d)
    baja(0)
    return out


def aplicar(N, X):
    """Valor de la hoja de cada fila, con los nodos ya escritos."""
    Q = np.array([(q, v, d) for q, v, d in N]); i = np.zeros(len(X), int); f = np.arange(len(X))
    while True:
        q, v, d = Q[i].T; sigue = q != 255
        if not sigue.any(): return d
        x = X[f, np.where(sigue, q & 127, 0)]
        i = np.where(sigue, np.where(np.where(q < 128, x > v, x == v), d, i + 1), i)


def ajustar(a):
    """Un árbol. `modo` 0: `y` es una clase; 1: un número. Devuelve los nodos del
    ajustado con todo, los del ajustado sin las frases apartadas, el error de este
    en ellas y su tamaño."""
    X0, y, G, nombres, modo, maximo = a
    X, pruebas = ampliar(X0, nombres)
    if modo == 0:
        K = int(y.max()) + 1; Z = np.eye(K, dtype=np.float32)[y]
        hojas = lambda h, y: {k: int(np.bincount(y[h == k], minlength=K).argmax()) for k in np.unique(h)}
        fallo = lambda p, y: float((p != y).mean())
    else:
        esc = max(1.0, float(np.std(y))); Z = (np.clip(y, *np.quantile(y, (0.005, 0.995))) / esc)[:, None]
        hojas = lambda h, y: {k: int(round(float(np.median(y[h == k])))) for k in np.unique(h)}
        fallo = lambda p, y: float(np.abs(p - y).mean())
    p = G % 5 == 0; mejor = (9e9, 1, 2)
    if p.sum() >= 5 and (~p).sum() >= 10 and (Z != Z[0]).any():
        for minimo in (1, 2, 4, 8):
            t = Arbol(X[~p], Z[~p], maximo, minimo)
            for k in TAMANOS:
                if k > t.hojas and k > 1: break
                H = hojas(t.reparte(X[~p], k), y[~p]); e = fallo(np.array([H[q] for q in t.reparte(X[p], k)]), y[p])
                if e < mejor[0] - 0.004 * mejor[0] * (k > mejor[1]): mejor = (e, k, minimo)
    def hacer(I):
        t = Arbol(X[I], Z[I], mejor[1], mejor[2]); H = hojas(t.reparte(X[I]), y[I])
        return nodos(t, pruebas, H)
    todo = hacer(np.arange(len(X)))
    return todo, hacer(np.flatnonzero(~p)) if (~p).sum() >= 3 else todo, mejor


def bosque(X0, y, G, nombres):
    """Varios árboles que deciden una clase por mayoría. Devuelve los nodos de cada uno y el error en las frases apartadas."""
    col, que = [], []
    for k in range(X0.shape[1]):
        v, n = np.unique(X0[:, k], return_counts=True)
        if len(v) < 2: continue
        if k not in nombres: col.append(X0[:, k]); que.append((k, None)); continue
        for a in v[n >= 4]: col.append(X0[:, k] == a); que.append((k, int(a)))
    X = np.stack(col, axis=1).astype(np.float32)

    def hacer(I):
        r = RandomForestClassifier(ARBOLES, max_leaf_nodes=3000, max_features=0.2, n_jobs=int(os.environ.get("PROCESOS", "18")), random_state=1).fit(X[I], y[I])
        out = []
        for a in r.estimators_:
            t = a.tree_; clase = r.classes_[t.value[:, 0, :].argmax(axis=1)]; N = []
            def baja(i):
                k = len(N); N.append(None)
                if t.children_left[i] >= 0:
                    rasgo, v = que[t.feature[i]]; baja(t.children_left[i]); d = len(N); baja(t.children_right[i])
                    # Si las dos ramas dicen lo mismo, sobra la pregunta.
                    if not (d == k + 2 and len(N) == d + 1 and N[k + 1][0] == N[d][0] == 255 and N[k + 1][2] == N[d][2]):
                        N[k] = (rasgo, int(t.threshold[i]), d) if v is None else (128 + rasgo, v, d); return
                    del N[k + 1:]
                N[k] = (255, 0, int(clase[i]))
            baja(0); out.append(N)
        return out
    p = G % 5 == 0; votos = np.stack([aplicar(N, X0[p]) for N in hacer(np.flatnonzero(~p))])
    gana = np.array([np.bincount(c).argmax() for c in votos.T])
    return hacer(np.arange(len(X))), float((gana != y[p]).mean())


def firma(tipo, L):
    return tipo, "".join("s" if b > a + LLANO else "b" if b < a - LLANO else "l" for a, b in zip(L, L[1:])), len(L)


def repartir(zonas, corte):
    """Los puntos de cada zona: desde un poco antes o después de una vocal tónica hasta la siguiente."""
    out = []
    for c, (g, Z, pts, son, f) in enumerate(zonas):
        V = [z[1][0] + corte for z in Z[1:]]
        q = [[] for _ in Z]
        for p in pts: q[sum(1 for v in V if v <= p[0])].append(p)
        out += [(g, z[0], z[1], x, c) for z, x in zip(Z, q)]
    return out


def en_ms(u, son):
    fin = son[-1][2]
    if u >= len(son): return fin + (u - len(son)) * 100
    k = max(0, int(u)); return son[k][1] + (max(u, 0) - k) * (son[k][2] - son[k][1])


def ajustar_zonas(zonas, ex):
    """Figuras, niveles y sitios con unas zonas dadas, y el error (semitonos) de las curvas apartadas."""
    # Dónde cortar entre acento y acento: donde salen menos figuras distintas.
    def desorden(corte):
        c = collections.Counter(firma(r[0], [p[1] for p in q]) for _, r, _, q, _ in repartir(zonas, corte)); n = sum(c.values())
        return -sum(x / n * math.log2(x / n) for x in c.values())
    corte = min((-0.5, -0.25, -0.1, 0.0, 0.1, 0.25, 0.5, 0.75, 1.0, 1.5), key=desorden)
    D = repartir(zonas, corte)
    c = collections.Counter(firma(r[0], [p[1] for p in q]) for _, r, _, q, _ in D)
    # Una figura que sale muy poco es casi siempre una medida rara.
    figuras = [f for f, n in c.most_common() if n >= max(3, len(D) // 4000)]
    todas = D; num = {f: k for k, f in enumerate(figuras)}
    D = [d for d in D if firma(d[1][0], [p[1] for p in d[3]]) in num]
    G = np.array([d[0] for d in D]); X = np.array([d[1] for d in D], np.int32); Y = np.array([num[firma(d[1][0], [p[1] for p in d[3]])] for d in D])
    tareas = [(X, Y, G, NOMBRES_Z, 0, HOJAS)]; donde, anclas = [], {}
    for k, (_, _, n) in enumerate(figuras):
        I = np.flatnonzero(Y == k)
        for q in range(n):
            u = np.array([D[i][3][q][0] for i in I])
            d = np.array([[u[j] - D[i][2][a] for a in range(N_ANCLAS)] for j, i in enumerate(I)])
            a = int(np.argmin(np.abs(d - np.median(d, axis=0)).mean(axis=0))); anclas[k, q] = a
            for que, y in (("nivel", np.array([10 * D[i][3][q][1] for i in I])), ("sitio", 100 * d[:, a])):
                donde.append((k, q, que)); tareas.append((X[I], y, G[I], NOMBRES_Z, 1, 250))
    R = list(ex.map(ajustar, tareas))
    err = collections.defaultdict(lambda: [0.0, 0])
    for (k, q, que), (_, _, m), t in zip(donde, R[1:], tareas[1:]):
        if m[0] < 9e8: err[que][0] += m[0] * len(t[0]); err[que][1] += len(t[0])
    # Curvas de las frases apartadas, dibujadas con los árboles que no las han visto.
    prueba = [d for d in todas if d[0] % 5 == 0]; Xp = np.array([d[1] for d in prueba], np.int32)
    parte = {x: r[1] for x, r in zip(donde, R[1:])}; fig = aplicar(R[0][1], Xp); val = {x: aplicar(N, Xp) for x, N in parte.items()}
    curvas = collections.defaultdict(list)
    for i, d in enumerate(prueba):
        for q in range(figuras[fig[i]][2]): curvas[d[4]].append((d[2][anclas[fig[i], q]] + val[fig[i], q, "sitio"][i] / 100, val[fig[i], q, "nivel"][i] / 10))
    E = []
    for n, L in curvas.items():
        _, _, pts, son, f = zonas[n]; x = np.arange(0, son[-1][2], 5.0); nuc = np.array([s[1] for s in son if s[5]])
        if not len(x): continue
        b = BASE * np.exp(-np.minimum(PASO * np.maximum(0, (nuc[None] <= x[:, None]).sum(axis=1) - 1), 127) / 2048)
        L = sorted((en_ms(u, son), v) for u, v in L)
        h = [np.maximum(b + np.interp(x, [p[0] for p in Q], [p[1] for p in Q]) * VENTANA / 100, TONO / 2) for Q in ([(p[2], p[1]) for p in pts], L)]
        E.append((float(np.sqrt(((12 * np.log2(h[1] / h[0])) ** 2).mean())), f))
    e = np.array([x[0] for x in E]); peores = sorted(E, reverse=True)[:5]
    print(f"  corte {corte:+.2f}; {len(figuras)} figuras de {len(c)}: " + ", ".join(f"{t}{s}{n} {c[t, s, n]}" for t, s, n in figuras[:12]))
    print(f"  figuras mal {100 * R[0][2][0]:.2f} % ({len(R[0][0])} nodos); nivel ±{err['nivel'][0] / err['nivel'][1] / 10:.2f}; sitio ±{err['sitio'][0] / err['sitio'][1] / 100:.3f} sonidos; "
          f"curva: media {e.mean():.3f} semitonos, mediana {np.median(e):.3f}, p90 {np.quantile(e, 0.9):.3f}; peores: " + " / ".join(f"{a:.1f} {b[:40]}" for a, b in peores))
    return float(e.mean()), figuras, R, donde, anclas, (X, Y, G)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    salida, rutas = sys.argv[1], sys.argv[2:]
    palabras, zonas = cargar(rutas)
    with ProcessPoolExecutor(int(os.environ.get("PROCESOS", "18"))) as ex:
        # Una palabra átona no hace tono: su tipo da igual.
        valor, cual = np.unique([p[2] if p[2] & 3 else 0 for p in palabras], return_inverse=True)
        A, mal = bosque(np.array([p[1] for p in palabras], np.int32), cual, np.array([p[0] for p in palabras]), NOMBRES_P)
        print(f"  acentos: {100 * mal:.2f} % de palabras mal ({sum(map(len, A))} nodos)")
        A = [[(q, v, int(valor[d]) if q == 255 else d) for q, v, d in N] for N in A]
        U = {u: ajustar_zonas(zonas[u], ex) for u in (2, 1)}
    umbral = min(U, key=lambda u: U[u][0]); _, figuras, R, donde, anclas, datos = U[umbral]
    F, mal = bosque(*datos, NOMBRES_Z); print(f"  figuras por mayoría: {100 * mal:.2f} % mal ({sum(map(len, F))} nodos)")
    # Con pocas medidas (catalán) un árbol acierta más. El suyo es un error optimista, porque su tamaño
    # se eligió con esas mismas frases: solo gana si la diferencia es clara.
    if mal > 1.05 * R[0][2][0]: F = [R[0][0]]
    # Fichero.
    cuerpo, de = bytearray(), 28 + 4 * len(figuras)
    def pon(N):
        at = de + len(cuerpo)
        for q, v, d in N: cuerpo.extend(struct.pack("<BB", q, v) + (struct.pack("<h", max(-32768, min(32767, d))) if q == 255 else struct.pack("<H", d)))
        return at
    def pon_bosque(B):
        donde = [pon(N) for N in B]; at = de + len(cuerpo); cuerpo.extend(struct.pack(f"<{len(B) + 1}I", len(B), *donde)); return at
    a_acentos, a_figuras = pon_bosque(A), pon_bosque(F)
    arbol = {x: pon(r[0]) for x, r in zip(donde, R[1:])}
    indice = []
    for k, (_, _, n) in enumerate(figuras):
        indice.append(de + len(cuerpo)); cuerpo.extend(struct.pack("<I", n))
        for q in range(n): cuerpo.extend(struct.pack("<3I", arbol[k, q, "nivel"], anclas[k, q], arbol[k, q, "sitio"]))
    with open(salida, "wb") as h:
        h.write(b"TONO\x02" + bytes([N_PALABRA, N_ZONA, N_ANCLAS]) + struct.pack("<5I", a_acentos, a_figuras, 28, len(figuras), umbral))
        h.write(struct.pack(f"<{len(figuras)}I", *indice)); h.write(cuerpo)
    print(f"{salida}: hacen figura las palabras de grado {umbral} o más; {(de + len(cuerpo)) // 1024} KB")


if __name__ == "__main__":
    main()
