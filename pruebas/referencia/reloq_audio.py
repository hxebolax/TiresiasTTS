"""El sonido de la voz de referencia principal: la biblioteca completa de Reloq-C (`eci61.dll`, que
compila `entorno/referencia/compilar_eci61.sh`), a cualquiera de sus frecuencias de muestreo.

Uso: python reloq_audio.py codigo_idioma frecuencia salida.wav "texto" [parámetro=valor ...]
     (frecuencias: 8000, 11025, 16000, 22050, 32000, 44100 y 48000; los parámetros son los de eciSetParam)
También se usa como módulo: reloq(codigo, fm, texto, voz={}, extra={}) devuelve las muestras (int16, numpy);
`voz` son los parámetros de voz (1 cabeza, 2 tono, 3 inflexión, 4 aspereza, 5 soplo, 6 velocidad, 7 volumen).
Solo mide la salida: no lee ningún fichero de reglas ni de datos de esa voz.
"""
import ctypes, os, sys, wave
import numpy as np
DLL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "entorno", "referencia", "bin61", "eci61.dll")
CODIGO = {8000: 0, 11025: 1, 22050: 2, 16000: 3, 32000: 4, 44100: 5, 48000: 6}
_d = None
def _dll():
    global _d
    if _d is None:
        d = ctypes.WinDLL(os.path.abspath(DLL))
        d.eciNewEx.restype = ctypes.c_void_p; d.eciNewEx.argtypes = [ctypes.c_int]
        d.eciDelete.restype = ctypes.c_void_p; d.eciDelete.argtypes = [ctypes.c_void_p]
        d.eciSetOutputBuffer.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_void_p]
        d.eciRegisterCallback.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p]; d.eciRegisterCallback.restype = None
        for n in ("eciSetParam", "eciGetParam"): getattr(d, n).argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int][:3 if n == "eciSetParam" else 2]
        d.eciSetVoiceParam.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int, ctypes.c_int]
        d.eciGetVoiceParam.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int]
        d.eciAddText.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
        for n in ("eciSynthesize", "eciSynchronize"): getattr(d, n).argtypes = [ctypes.c_void_p]
        _d = d
    return _d
CB = ctypes.WINFUNCTYPE(ctypes.c_int, ctypes.c_void_p, ctypes.c_int, ctypes.c_int, ctypes.c_void_p)
def reloq(codigo, fm, texto, voz=None, extra=None):
    d = _dll(); h = d.eciNewEx(int(codigo, 0) if isinstance(codigo, str) else codigo)
    if not h: raise RuntimeError("el motor no arranca con ese idioma")
    n = 4096; buf = (ctypes.c_short * n)(); out = []
    def cb(hh, msg, lparam, data):
        if msg == 0 and lparam > 0: out.append(np.ctypeslib.as_array(buf)[:lparam].copy())
        return 1
    cbf = CB(cb)
    try:
        d.eciRegisterCallback(h, ctypes.cast(cbf, ctypes.c_void_p), None)
        d.eciSetOutputBuffer(h, n, ctypes.cast(buf, ctypes.c_void_p))
        d.eciSetParam(h, 5, CODIGO[fm])
        # Como su complemento de NVDA recién instalado: el reloj acústico original (cuadros de 5 ms) en
        # castellano, griego, aragonés y catalán, y el fino (1 ms) en los demás idiomas. Es el valor 2 del
        # parámetro 0x101b; con 0 todos van con el fino y con 1 todos con el original.
        d.eciSetParam(h, 0x101b, 2)
        for k, v in (extra or {}).items(): d.eciSetParam(h, int(k), int(v))
        for k, v in (voz or {}).items(): d.eciSetVoiceParam(h, 0, int(k), int(v))
        d.eciAddText(h, texto.encode("cp1252", "replace"))
        d.eciSynthesize(h); d.eciSynchronize(h)
    finally:
        d.eciDelete(h)
    return np.concatenate(out) if out else np.zeros(0, dtype=np.int16)
def escribir(salida, x, fm):
    w = wave.open(salida, "wb"); w.setnchannels(1); w.setsampwidth(2); w.setframerate(fm); w.writeframes(x.astype(np.int16).tobytes()); w.close()


if __name__ == "__main__":
    cod, fm, sal, texto = sys.argv[1:5]; fm = int(fm)
    extra = {int(a.split("=")[0], 0): int(a.split("=")[1]) for a in sys.argv[5:]}
    x = reloq(cod, fm, texto, extra=extra)
    escribir(sal, x, fm)
    print(f"{len(x)} muestras, {1000*len(x)/fm:.0f} ms, pico {int(np.abs(x).max()) if len(x) else 0}")
