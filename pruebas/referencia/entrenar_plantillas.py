"""Genera `nucleo/datos/plantillas_<idioma>.bin`: las plantillas acústicas y las duraciones de un idioma.

Uso: python entrenar_plantillas.py salida.bin medidas.json [más medidas.json ...] [--maximo hojas]
         [--solo-duracion "A E I"]

`medidas.json` sale de `medir_plantillas.py`. Los valores de la plantilla van
en cinco grupos (formantes y nasalidad, anchos, voz, ruido y voz quebrada) y
para cada fonema y grupo se ajusta un árbol de decisión que reparte sus
apariciones según el contexto de modo que las de cada hoja se parezcan entre
sí; los valores de una hoja son los de su aparición más central. El tamaño de
cada árbol se elige con una quinta parte de las frases, que no entran en ese
ajuste; después se ajusta con todas. Otro árbol predice lo que dura cada
sonido: el valor de una hoja es la duración media de sus apariciones.

Dos apariciones se comparan por las curvas que dibujan sus valores, no valor a
valor: así da igual que una curva esté descrita con dos trozos o con tres.

De los sonidos de `--solo-duracion` solo se aprende lo que duran: su forma la ponen las
reglas generales del motor (`acustica.rs`).

Escribe además el error medio, en unidades en que 1 es una diferencia que se
oye con claridad (60 Hz en F1, 120 en F2, 6 dB en la voz...), con las frases
apartadas y comparado con usar una sola plantilla por fonema.
"""
import argparse, collections, heapq, json, os, struct, sys
from concurrent.futures import ProcessPoolExecutor

# Cada proceso con un hilo: ya hay un proceso por núcleo.
os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")
import numpy as np  # noqa: E402
import medir_plantillas as P  # noqa: E402

N_CTX, N_VAL, N_FON = 58, P.N_VAL, 63
# Rasgo con lo que dura el sonido (ms entre 2). No vale para la duración.
R_DUR = 47
# Rasgos que son nombres (se comparan por igualdad) y rasgos con orden.
NOMBRES = [0, 1, 2, 3, 4, 5, 6, 7, 26, 27, 32, 34, 35, 39, 42, 43, 49, 50, 52, 53, 55, 56, 57]
ORDEN = [k for k in range(N_CTX) if k not in NOMBRES]
ENTERO = 999  # transición «hasta el final del sonido», o trozo que no se usa
# Mismos grupos que `GRUPOS` en plantillas.rs.
GRUPOS = [(P.TR, P.B), (P.B, P.AV), (P.AV, P.AF), (P.AF, P.OQ), (P.OQ, P.N_VAL)]
NOMBRE_GRUPO = ["formantes y nasalidad", "anchos", "voz", "ruido", "voz quebrada", "duración"]
DURACION = len(GRUPOS)
# Instantes (ms) en que se comparan las curvas, y lo mismo desde el final.
INSTANTES, DESDE_FINAL = (1, 4, 8, 14, 22, 32, 44, 54, 64, 76, 90, 110), (40, 22, 9, 1)


def escribir_bin(ruta, arboles, valores, anchos):
    """Escribe el fichero que lee `plantillas.rs` (el formato está en su cabecera).

    `arboles[g][fonema]` es la lista de nodos (prueba, valor, derecha) y
    `valores[g]` la lista de filas de cada grupo.
    """
    g = len(arboles)
    base = 8 + 12 * g
    indice, cuerpo, cab = [], bytearray(), []
    de = base + 4 * N_FON * g
    for A in arboles:
        ind = []
        for f in range(N_FON):
            nodos = A.get(f)
            ind.append(de + len(cuerpo) if nodos else 0)
            for q, v, d in nodos or []: cuerpo += struct.pack("<BBH", q, v, d)
        indice.append(ind)
    for k in range(g):
        cab.append((base + 4 * N_FON * k, de + len(cuerpo), anchos[k]))
        for fila in valores[k]: cuerpo += struct.pack(f"<{anchos[k]}h", *fila)
    with open(ruta, "wb") as h:
        h.write(b"TPLA\x03" + bytes([N_FON, N_CTX, g]))
        for x in cab: h.write(struct.pack("<3I", *x))
        for ind in indice: h.write(struct.pack(f"<{N_FON}I", *ind))
        h.write(cuerpo)
    return de + len(cuerpo)


def cargar(rutas):
    datos = [d for ruta in rutas for d in json.load(open(ruta, encoding="utf-8"))]
    filas, afi = collections.defaultdict(list), {}
    for g, (_, L) in enumerate(datos):
        for fon, simbolo, ctx, _, dur, o, *_ in L:
            afi[fon] = simbolo
            o, ctx = list(o), list(ctx); ctx[R_DUR] = min(249, int(dur / 2))
            # Lo que llega hasta el final del sonido no depende de los ms que dure.
            if o[0] >= dur - 1 and dur > 5: o[0] = ENTERO
            filas[fon].append((g, ctx, o + [dur]))
    out = {fon: (np.array([x[0] for x in L]), np.array([x[1] for x in L]), np.array([x[2] for x in L], float)) for fon, L in filas.items()}
    print(f"{len(datos)} frases, {sum(len(L) for L in filas.values())} sonidos")
    return out, afi


def ampliar(X, sin=()):
    """Matriz de pruebas de sí o no, y cuál es cada una.

    Los rasgos con orden dan pruebas «mayor que v» y los que son nombres dan
    pruebas «igual a v».
    """
    col, pruebas, vistas = [], [], set()
    def pon(c, p):
        # Dos pruebas que reparten igual los datos son la misma.
        k = c.tobytes()
        if k not in vistas: vistas.add(k); col.append(c); pruebas.append(p)
    for k in NOMBRES:
        v, n = np.unique(X[:, k], return_counts=True)
        if len(v) > 1:
            for a, m in zip(v, n):
                if m >= 2: pon(X[:, k] == a, (k, int(a), True))
    for k in ORDEN:
        if k in sin: continue
        for a in np.unique(X[:, k])[:-1]: pon(X[:, k] > a, (k, int(a), False))
    return (np.stack(col, axis=1).astype(np.float32) if col else np.zeros((len(X), 1), np.float32)), pruebas


def instantes(dur):
    return [np.minimum(x, np.maximum(dur - 0.5, 0)) for x in INSTANTES] + [np.maximum(dur - x, 0.0) for x in DESDE_FINAL]


def curva(L, dur):
    """Valores de una curva hecha de trozos (comienzo, principio, fin) en unos instantes fijos."""
    k = L.shape[1] // 3
    T, V0, V1 = L[:, 0::3], L[:, 1::3], L[:, 2::3]
    fin = np.concatenate([T[:, 1:], np.full((len(L), 1), 9999.0)], axis=1)
    fin = np.minimum(np.where(fin >= ENTERO, 9999.0, fin), dur[:, None])
    out, f = [], np.arange(len(L))
    for t in instantes(dur):
        i = np.clip(((T <= t[:, None]) & (T < ENTERO)).sum(axis=1) - 1, 0, k - 1)
        a, b = T[f, i], fin[f, i]
        out.append(V0[f, i] + (V1[f, i] - V0[f, i]) * np.clip((t - a) / np.maximum(b - a, 1.0), 0, 1))
    return np.stack(out, axis=1)


def curva_formantes(Y, dur):
    """Formantes y cero nasal en los mismos instantes: transición, puntos intermedios y final."""
    tr = np.minimum(Y[:, P.TR], dur)
    pts = [(tr, [P.FA, P.FA + 1, P.FA + 2, P.FA + 3, P.FNZ]), (P.T1, [P.F1M, P.F1M + 1, P.F1M + 2, P.F1M + 3, P.FNZ + 1]),
           (P.T2, [P.F2M, P.F2M + 1, P.F2M + 2, P.F2M + 3, P.FNZ + 2]), (dur, [P.FB, P.FB + 1, P.FB + 2, P.FB + 3, P.FNZ + 3])]
    esc = np.array([P.ESCALA[p] for p in ("f1", "f2", "f3", "f4", "fnz")], float)
    out = []
    for t in instantes(dur):
        # Punto anterior y siguiente de cada fila, saltando los que no se usan.
        ta, va = tr.copy(), Y[:, pts[0][1]].copy(); tb, vb = dur.copy(), Y[:, pts[3][1]].copy()
        for z, c in pts[1:3]:
            x = np.where(Y[:, z] > 0, dur - Y[:, z], -1.0); vale = x > tr
            antes = vale & (x <= t) & (x >= ta); ta = np.where(antes, x, ta); va = np.where(antes[:, None], Y[:, c], va)
            desp = vale & (x > t) & (x < tb); tb = np.where(desp, x, tb); vb = np.where(desp[:, None], Y[:, c], vb)
        u = np.clip((t - ta) / np.maximum(tb - ta, 0.5), 0, 1)[:, None]
        out.append((va + (vb - va) * u) / esc)
    return np.concatenate(out, axis=1)


def escalar(Y, g):
    """Los valores de un grupo en unidades comparables (1 = se oye con claridad)."""
    dur = Y[:, N_VAL]; ex = Y[:, P.EX]; te = dur - ex
    parte = lambda a, n: Y[:, a:a + 3 * n]
    if g == 0:
        # «Hasta el final» cuenta como una diferencia fija, no como 999 ms.
        tr = np.where(Y[:, P.TR] == ENTERO, 5.0, Y[:, P.TR] / 15)
        return np.concatenate([curva_formantes(Y, dur), np.repeat(tr[:, None], 4, axis=1), Y[:, P.F5:P.F5 + 1] / 600], axis=1)
    if g == 1: return Y[:, P.B:P.B + 5] / np.array([120, 150, 200, 300, 300.0])
    if g == 2:
        av = np.concatenate([curva(parte(P.AV, P.N_AV), te), curva(parte(P.AVX, P.N_AVX), ex)], axis=1)
        return np.concatenate([np.maximum(av, 15) / 6, curva(parte(P.AH, P.N_AH), te) / 12, curva(parte(P.TL, P.N_TL), te) / 12], axis=1)
    if g == 3:
        af = np.concatenate([curva(parte(P.AF, P.N_AF), te), curva(parte(P.AFX, P.N_AFX), ex)], axis=1)
        return np.concatenate([np.maximum(af, 20) / 8, np.repeat(ex[:, None] / 8, 6, axis=1), Y[:, P.GS:P.GS + 6] / 12, Y[:, P.GX:P.GX + 6] / 12], axis=1)
    return np.concatenate([curva(parte(P.OQ, P.N_OQ), dur) / P.ESCALA["oq"], curva(parte(P.DI, P.N_OQ), dur) / P.ESCALA["di"]], axis=1)


def central(Z):
    med = np.median(Z, axis=0)
    return int(np.argmin(np.abs(Z - med).sum(axis=1)))


class Arbol:
    """Árbol que crece partiendo cada vez la hoja que más mejora (mínimos cuadrados)."""
    def __init__(self, X, Z, hojas, minimo):
        self.izq, self.der, self.prueba = [-1], [-1], [-1]
        Z = (Z - Z.mean(axis=0)).astype(np.float32)
        cola = []
        def sumas(idx):
            B, Y = X[idx], Z[idx]
            return B.sum(axis=0), B.T @ Y, Y.sum(axis=0)
        def mirar(nodo, idx, s):
            n = len(idx); n1, S1, S = s
            if n < 2 * minimo: return
            n0 = n - n1; vale = (n1 >= minimo) & (n0 >= minimo)
            with np.errstate(divide="ignore", invalid="ignore"):
                gana = np.where(vale, (S1 ** 2).sum(axis=1) / n1 + ((S - S1) ** 2).sum(axis=1) / n0, -1.0)
            j = int(np.argmax(gana)); g = float(gana[j]) - float((S ** 2).sum()) / n
            if gana[j] >= 0 and g > 1e-3: heapq.heappush(cola, (-g, nodo, j, idx, s))
        mirar(0, np.arange(len(X)), sumas(np.arange(len(X))))
        n = 1
        while cola and n < hojas:
            _, nodo, j, idx, s = heapq.heappop(cola)
            si = X[idx, j] > 0.5
            i, d = len(self.izq), len(self.izq) + 1
            for l in (self.izq, self.der, self.prueba): l += [-1, -1]
            self.izq[nodo], self.der[nodo], self.prueba[nodo] = i, d, j
            # Se suma la rama menor y la otra sale por diferencia.
            no, si = idx[~si], idx[si]
            menor = sumas(no if len(no) < len(si) else si)
            otra = tuple(x - y for x, y in zip(s, menor))
            mirar(i, no, menor if len(no) < len(si) else otra); mirar(d, si, otra if len(no) < len(si) else menor)
            n += 1
        self.izq, self.der, self.prueba, self.hojas = np.array(self.izq), np.array(self.der), np.array(self.prueba), n

    def reparte(self, X, k=10 ** 9):
        """Hoja de cada fila en el árbol recortado a k hojas: los nodos se
        numeran según crece, así que son los 2k−1 primeros."""
        tope = 2 * k - 1
        nodo = np.zeros(len(X), int); f = np.arange(len(X))
        while True:
            i, d = self.izq[nodo], self.der[nodo]
            sigue = (i >= 0) & (d < tope)
            if not sigue.any(): return nodo
            si = X[f, np.maximum(self.prueba[nodo], 0)] > 0.5
            nodo = np.where(sigue, np.where(si, d, i), nodo)


def centrales(h, Z):
    return {k: (lambda m: m[central(Z[m])])(np.flatnonzero(h == k)) for k in np.unique(h)}


def arbol_duracion(fon, G, X0, y):
    """Árbol de las duraciones: valores en décimas de ms, error medio en ms."""
    X, pruebas = ampliar(X0, (R_DUR,))
    p = G % 5 == 0
    # Solo se recortan los dos o tres valores más apartados de cada sonido, que
    # son medidas malas. Recortar una parte fija, por pequeña que sea, borra lo
    # que la voz hace pocas veces: la vocal final ante una coma o en una pregunta
    # («No, gracias», 175 ms y no 126) es menos de una de cada mil.
    q = min(0.002, 2.5 / len(y))
    z = np.clip(y, *np.quantile(y, (q, 1 - q)))[:, None]
    unica, mejor = float(np.abs(y - y.mean()).mean()), (9e9, 1, 3)
    if (z != z[0]).any() and p.sum() >= 5 and (~p).sum() >= 20:
        for minimo in (3, 8, 15):
            t = Arbol(X[~p], z[~p], 1600, minimo)
            for k in (1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 90, 120, 160, 200, 250, 300, 400, 550, 700, 900, 1200, 1600):
                if k > t.hojas: break
                h, hp = t.reparte(X[~p], k), t.reparte(X[p], k)
                m = np.bincount(h, z[~p][:, 0], minlength=hp.max() + 1) / np.maximum(np.bincount(h, minlength=hp.max() + 1), 1)
                e = float(np.abs(y[p] - m[hp]).mean())
                if e < mejor[0] - 0.002 * mejor[0] * (k > mejor[1]): mejor = (e, k, minimo)
    if mejor[1] < 2: return fon, DURACION, [(255, 0, 0)], [(int(round(10 * z.mean())),)], len(X), unica, (min(mejor[0], unica), 1, 3)
    t = Arbol(X, z, mejor[1], mejor[2]); h = t.reparte(X)
    return fon, DURACION, *lista_nodos(t, pruebas, {k: (int(round(10 * z[h == k].mean())),) for k in np.unique(h)}), len(X), unica, mejor


def lista_nodos(t, pruebas, valor):
    """Los nodos de un árbol en el orden en que los recorre `plantillas.rs`, y sus filas de valores."""
    nodos, hojas = [], []
    def baja(i):
        k = len(nodos); nodos.append(None)
        if t.izq[i] < 0:
            hojas.append(valor[i]); nodos[k] = (255, 0, len(hojas) - 1); return
        rasgo, v, nombre = pruebas[t.prueba[i]]
        baja(t.izq[i]); d = len(nodos); baja(t.der[i])
        nodos[k] = (64 + rasgo if nombre else rasgo, v, d)
    baja(0)
    return nodos, hojas


def un_arbol(a):
    fon, g, (G, X0, Y), maximo = a
    if g == DURACION: return arbol_duracion(fon, G, X0, Y[:, N_VAL])
    # Los valores disparatados (medidas malas) no deben decidir los cortes.
    Z = escalar(Y, g); Y = Y[:, GRUPOS[g][0]:GRUPOS[g][1]]
    Zc = np.clip(Z, *np.quantile(Z, (0.005, 0.995), axis=0)) if len(Z) > 50 else Z
    X, pruebas = ampliar(X0)
    p = G % 5 == 0
    unica, mejor = 0.0, (0.0, 1, 2)
    if len(X) >= 8 and (Z != Z[0]).any():
        if p.sum() >= 3 and (~p).sum() >= 8:
            Zt, Zp = Z[~p], Z[p]
            unica = float(np.abs(Zp - Zt[central(Zt)]).mean()); mejor = (unica, 1, 2)
            for minimo in (2, 3, 5):
                Xt, Xp = X[~p], X[p]
                t = Arbol(Xt, Zc[~p], maximo, minimo)
                for k in (2, 3, 4, 6, 8, 11, 15, 20, 27, 36, 48, 64, 85, 110, 145, 190, 250, 330, 440):
                    if k > maximo or k > t.hojas: break
                    h, hp = t.reparte(Xt, k), t.reparte(Xp, k)
                    c = centrales(h, Zt)
                    e = float(np.abs(Zp - Zt[[c[q] for q in hp]]).mean())
                    # Un árbol mayor tiene que merecer lo que ocupa.
                    if e < mejor[0] - max(0.0004, 0.004 * mejor[0]) * (k > mejor[1]): mejor = (e, k, minimo)
        else:
            mejor = (0.0, 6 if len(X) >= 12 else 1, 3)
    if mejor[1] < 2:
        return fon, g, [(255, 0, 0)], [tuple(int(v) for v in Y[central(Z)])], len(X), unica, mejor
    t = Arbol(X, Zc, mejor[1], mejor[2])
    c = centrales(t.reparte(X), Z)
    nodos, hojas = lista_nodos(t, pruebas, {k: tuple(int(v) for v in Y[i]) for k, i in c.items()})
    return fon, g, nodos, hojas, len(X), unica, mejor


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(); p.add_argument("salida"); p.add_argument("medidas", nargs="+"); p.add_argument("--maximo", type=int, default=250)
    p.add_argument("--solo-duracion", default="")
    a = p.parse_args()
    datos, afi = cargar(a.medidas)
    datos = {f: d for f, d in datos.items() if len(d[0]) >= 4}
    solo = set()
    if a.solo_duracion:
        import entrenar_lectura as E
        F = E.fonemas_rust(); solo = {F[n] for n in a.solo_duracion.split()}
    tareas = sorted(((f, g, d, a.maximo) for f, d in datos.items() for g in range(DURACION + 1) if g == DURACION or f not in solo), key=lambda x: -len(x[2][0]))
    with ProcessPoolExecutor(int(os.environ.get("PROCESOS", "18"))) as ex:
        res = {(r[0], r[1]): r for r in ex.map(un_arbol, tareas)}
    todos = sorted(datos)
    arboles, valores = [], []
    for g in range(DURACION + 1):
        filas, indice, A = [], {}, {}
        fons = [f for f in todos if (f, g) in res]
        for f in fons:
            nodos, hojas = res[f, g][2:4]
            num = []
            for v in hojas:
                if v not in indice: indice[v] = len(filas); filas.append(v)
                num.append(indice[v])
            A[f] = [(255, 0, num[d]) if q == 255 else (q, v, d) for q, v, d in nodos]
        arboles.append(A); valores.append(filas)
        peso = sum(res[f, g][4] for f in fons)
        print(f"  {NOMBRE_GRUPO[g]:19s} {sum(len(a) for a in A.values()):6d} nodos, {len(filas):5d} filas; error {sum(res[f, g][6][0] * res[f, g][4] for f in fons) / peso:.4f} "
              f"(una por fonema {sum(res[f, g][5] * res[f, g][4] for f in fons) / peso:.4f}); peores: " + ", ".join(f"{afi[f]} {res[f, g][6][0]:.3f}/{len(res[f, g][3])}" for f in sorted(fons, key=lambda f: -res[f, g][6][0] * res[f, g][4])[:9]))
    ancho = [b - a for a, b in GRUPOS] + [1]
    print(f"{a.salida}: {len(todos)} fonemas ({' '.join(afi[f] for f in todos)}), {escribir_bin(a.salida, arboles, valores, ancho) // 1024} KB")


if __name__ == "__main__":
    main()
