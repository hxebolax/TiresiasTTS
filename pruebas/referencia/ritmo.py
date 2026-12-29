"""Compara duraciones y ritmo, segmento a segmento, entre la referencia y Tiresias.

Uso: ritmo.py [-s 50,104] [-v] [-c] [fichero_de_frases.txt | "frase" ...]

  -s  velocidades de la escala clásica (50 = normal), separadas por comas.
  -v  muestra la alineación segmento a segmento de cada frase.
  -c  muestra solo el cuadro por clases (sin la línea de cada frase).

Sin argumentos usa pruebas/frases/ritmo_es.txt. Para cada velocidad imprime la
duración total de cada frase (ms de habla, pausas interiores incluidas) en la
referencia y en Tiresias, y un cuadro por clase de segmento: cuántos hay,
duración media en una y otra, diferencia media (con signo) y error absoluto
medio. La referencia entrega sus segmentos con `EVV_ARRAY_TAP` (cada tramo
«run» es un fonema, contado desde que empieza la transición hacia él) y
Tiresias con `tiresias-cli --segmentos`, que usa el mismo criterio. La cola
con que se apaga la voz y la pausa que la sigue se cuentan juntas («pausa»).
Variables: TIRESIAS_CLI (ruta del ejecutable) e IDIOMA (p. ej. 0x10000,en-US).
"""
import os, subprocess, sys
import quiebres as Q

D = os.path.dirname(os.path.abspath(__file__))
CLI = os.environ.get("TIRESIAS_CLI", os.path.abspath(os.path.join(D, "..", "..", "target", "release", "tiresias-cli.exe")))
COD, IDI = os.environ.get("IDIOMA", "0x20000,es-ES").split(",")
SORDAS = set("ptkfsθxʃh") | {"tʃ", "ts"}


def referencia(texto, vel):
    """Duraciones de los tramos de la referencia y ms de habla total."""
    runs, _, fr = Q.medir(texto, COD, ["-s", str(vel)])
    durs = [b - a for a, b in runs if b > a]
    # Fin del habla: último cuadro con alguna amplitud. Columnas: step f0 av oq tl fl di ah af.
    t, fin = 0.0, 0.0
    for r in fr:
        t += float(r[0])
        if float(r[2]) > 0 or float(r[7]) > 0 or float(r[8]) > 0:
            fin = t
    if durs:
        durs[-1] = max(fin - sum(durs[:-1]), 0.0)
    return durs, fin


def tiresias(texto, vel):
    """Lista de (fonema, clase, duración) de Tiresias, con cola y pausa unidas."""
    r = subprocess.run([CLI, "-i", IDI, "-p", f"velocidad={vel}", "--segmentos", texto], capture_output=True, check=True)
    filas = [l.split("\t") for l in r.stdout.decode("utf-8").splitlines() if l.strip()]
    out = []
    for i, f in enumerate(filas):
        fon, clase, acento, dur = f[0], f[1], int(f[2]), float(f[4])
        if clase == "Cola":
            out.append(["cola", "pausa " + f[5].lower() if i + 1 < len(filas) else "cola final", dur])
        elif clase == "Pausa":
            out[-1][2] += dur
        elif clase == "Silencio":
            out.append([fon, "silencio", dur])
        else:
            if clase == "Vocal":
                c = "vocal tónica" if acento == 1 else "vocal átona"
            elif clase in ("Oclusiva", "Fricativa", "Africada"):
                c = clase.lower() + (" sorda" if fon in SORDAS else " sonora")
            else:
                c = clase.lower()
            out.append([fon, c, dur])
            # Consonante doble («tässä», «notte»): en la referencia son dos tramos.
            if len(f) > 6 and f[6] == "L" and clase != "Vocal":
                out[-1].append("doble")
    # Vocal ante pausa (o ante la consonante que cierra la frase).
    for i, u in enumerate(out):
        if u[0] == "cola":
            for j in range(i - 1, max(i - 3, -1), -1):
                if out[j][1].startswith("vocal"):
                    out[j][1] += " final"
                    break
                if j == i - 1 and not out[j][1].startswith(("vocal", "pausa", "cola")):
                    out[j][1] += " final"
    return out


def unir_africadas(ref, africada):
    """La referencia entrega las africadas («ch») en dos tramos, cierre y roce:
    los une. `africada[i]` dice si el segmento i de Tiresias es una africada."""
    if len(ref) != len(africada) + sum(africada):
        return ref
    out, k = [], 0
    for a in africada:
        if a:
            out.append(ref[k] + ref[k + 1]); k += 2
        else:
            out.append(ref[k]); k += 1
    return out


def medir(frases, vel, detalle=False, frases_visibles=True):
    clases, tot_err, n_mal, seg_abs, seg_n = {}, [], 0, 0.0, 0
    for t in frases:
        ref, fin_ref = referencia(t, vel)
        mio = tiresias(t, vel)
        africadas = [u[1].startswith("africada") for u in mio]
        dobles = [a or len(u) > 3 for a, u in zip(africadas, mio)]
        mio = [u[:3] for u in mio]
        # Primero como si las dobles fueran un tramo; si no casa, como dos.
        una = unir_africadas(ref, africadas)
        ref = una if len(una) == len(mio) else unir_africadas(ref, dobles)
        fin_mio = sum(u[2] for u in mio)
        pct = 100.0 * (fin_mio - fin_ref) / max(fin_ref, 1.0)
        tot_err.append(pct)
        alin = len(ref) == len(mio)
        if frases_visibles:
            print(f"  ref {fin_ref:6.0f}  mío {fin_mio:6.0f}  {pct:+5.1f} %  {'' if alin else '[sin alinear: %d/%d] ' % (len(ref), len(mio))}{t}")
        if not alin:
            n_mal += 1
            if detalle:
                print("     ref:", " ".join(f"{d:.0f}" for d in ref))
                print("     mío:", " ".join(f"{u[0]}:{u[2]:.0f}" for u in mio))
            continue
        for d, (fon, c, m) in zip(ref, mio):
            clases.setdefault(c, []).append((d, m))
            seg_abs += abs(m - d); seg_n += 1
        if detalle:
            print("     " + " ".join(f"{u[0]}:{d:.0f}/{u[2]:.0f}" for d, u in zip(ref, mio)))
    print(f"-- velocidad {vel}: {len(frases)} frases; error de duración total: medio {sum(tot_err)/len(tot_err):+.1f} %, "
          f"absoluto medio {sum(abs(x) for x in tot_err)/len(tot_err):.1f} %, máximo {max(abs(x) for x in tot_err):.1f} %; "
          f"error absoluto medio por segmento {seg_abs/max(seg_n,1):.1f} ms ({seg_n} segmentos; {n_mal} frases sin alinear)")
    print(f"   {'clase':28s} {'n':>4s} {'ref':>7s} {'mío':>7s} {'dif':>7s} {'|dif|':>7s}")
    for c in sorted(clases):
        L = clases[c]; n = len(L)
        r = sum(a for a, _ in L) / n; m = sum(b for _, b in L) / n
        e = sum(abs(a - b) for a, b in L) / n
        print(f"   {c:28s} {n:4d} {r:7.1f} {m:7.1f} {m-r:+7.1f} {e:7.1f}")


if __name__ == "__main__":
    a = sys.argv[1:]
    vels, detalle, visibles = [50, 104], False, True
    while a and a[0].startswith("-"):
        if a[0] == "-s": vels = [int(x) for x in a[1].split(",")]; a = a[2:]
        elif a[0] == "-v": detalle = True; a = a[1:]
        elif a[0] == "-c": visibles = False; a = a[1:]
        else: raise SystemExit("opción desconocida " + a[0])
    if not a:
        a = [os.path.join(D, "..", "frases", "ritmo_es.txt")]
    if len(a) == 1 and os.path.isfile(a[0]):
        frases = [l.split("|")[0].strip() for l in open(a[0], encoding="utf-8") if l.strip() and not l.startswith("#")]
    else:
        frases = a
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except Exception:
        pass
    for v in vels:
        medir(frases, v, detalle, visibles)
