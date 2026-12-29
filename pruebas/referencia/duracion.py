"""Compara la duración total (ms de voz en el WAV) de frases entre la referencia y Tiresias.

Uso: duracion.py velocidad texto...
La velocidad es la de la escala clásica (50 = normal, hasta 250) y se pasa tal
cual a los dos motores. Mide sobre el sonido, no sobre los parámetros: para el
detalle por segmento y por clase de sonido, véase ritmo.py.
"""
import sys, os, subprocess, tempfile, wave
D = os.path.dirname(os.path.abspath(__file__)); RAIZ = os.path.abspath(os.path.join(D, "..", "..")); CLI = os.path.join(RAIZ, "target", "release", "tiresias-cli.exe")
CLI = os.environ.get("TIRESIAS_CLI", CLI)
COD, IDI = os.environ.get("IDIOMA", "0x20000,es-ES").split(",")
import quiebres as Q  # noqa: E402
def dur(p):
    import numpy as np
    w = wave.open(p); x = np.abs(np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").astype(float)); fm = w.getframerate()
    i = np.nonzero(x > 150)[0]
    return 0 if len(i) == 0 else (i[-1] - i[0]) * 1000 / fm
vel = sys.argv[1]
for t in sys.argv[2:]:
    with tempfile.TemporaryDirectory() as w:
        r = os.path.join(w, "r.wav"); m = os.path.join(w, "m.wav")
        if Q.reloq(COD):
            import reloq_audio as RA
            RA.escribir(r, RA.reloq(COD, 11025, t, voz={6: int(vel)}), 11025)
        else:
            subprocess.run([Q.evv_audio(COD), "-L", COD, "-s", vel, "-o", r, t.encode("cp1252", "replace").decode("cp1252")], capture_output=True)
        subprocess.run([CLI, "-i", IDI, "-p", f"velocidad={vel}", "-p", "frecuencia_muestreo=11025", "-o", m, t], capture_output=True)
        a, b = dur(r), dur(m)
        print(f"v={vel} ref {a:6.0f} ms  mio {b:6.0f} ms  x{b/max(a,1):.2f}  {t}")
