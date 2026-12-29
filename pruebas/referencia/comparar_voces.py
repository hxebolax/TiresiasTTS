"""Compara, banda a banda, el sonido de las ocho voces con las de Reloq-C.

Uso: python comparar_voces.py es-ES [frecuencia] [tiresias-cli.exe]

Dice la misma frase con cada voz en los dos motores y escribe la diferencia de
nivel (la nuestra menos la suya, en dB) en cada banda de frecuencias. Nuestra voz
va unos 2 dB por debajo a propósito; lo que importa es que la fila sea pareja.
La ley de cada voz está en `tracto_pequeno` y `soplar`, en `nucleo/src/acustica.rs`:
sus cifras salen de comparar los cuadros de `sonda61.exe` cambiando un rasgo de
la voz cada vez (género, cabeza y soplo).
"""
import os, subprocess, sys, tempfile, wave
import numpy as np
import reloq_audio as R

# género, cabeza, tono, inflexión, aspereza y soplo, como en `nucleo/src/voces.rs`
VOCES = {"tiresias": (0, 50, 65, 30, 0, 0), "manto": (1, 50, 81, 30, 0, 50), "icaro": (1, 22, 93, 35, 0, 0),
         "atlas": (0, 86, 56, 47, 0, 0), "orfeo": (0, 50, 69, 34, 0, 0), "dafne": (1, 56, 89, 35, 0, 40),
         "hecuba": (1, 45, 68, 30, 3, 40), "nestor": (0, 30, 61, 44, 18, 20)}
FRASES = {
    "es-ES": (0x20000, "El fichero se ha guardado en la carpeta de documentos. Hace buen tiempo esta mañana, y mis amigas salen a pasear."),
    "es-MX": (0x20001, "El archivo se ha guardado en la carpeta de documentos. Hace buen tiempo esta mañana."),
    "en-US": (0x10000, "The file has been saved in the documents folder. It is a nice morning, and my friends are going out for a walk."),
    "en-GB": (0x10001, "The file has been saved in the documents folder. It is a nice morning, and my friends are going out for a walk."),
    "fr-FR": (0x30000, "Le fichier a été enregistré dans le dossier des documents. Il fait beau ce matin, et mes amies sortent se promener."),
    "de-DE": (0x40000, "Die Datei wurde im Ordner Dokumente gespeichert. Heute Morgen ist schönes Wetter, und meine Freundinnen gehen spazieren."),
    "it-IT": (0x50000, "Il file è stato salvato nella cartella dei documenti. Stamattina fa bel tempo, e le mie amiche escono a passeggiare."),
    "pt-BR": (0x70000, "O arquivo foi salvo na pasta de documentos. Hoje faz sol, e as minhas amigas saem para passear."),
    "fi-FI": (0x90000, "Tiedosto on tallennettu asiakirjojen kansioon. Tänä aamuna on kaunis sää, ja ystäväni lähtevät kävelylle."),
    "ca-ES": (0x140000, "El fitxer s'ha desat a la carpeta de documents. Fa bon temps aquest matí, i les meves amigues surten a passejar."),
}
BANDAS = [0, 300, 800, 1500, 2500, 3500, 4500, 5500, 7000, 9000, 11000]


def niveles(x, fm):
    n = 512 * max(1, round(fm / 11025)); v = np.hanning(n); x = x.astype(float)
    m = np.mean([np.abs(np.fft.rfft(v * x[i:i + n])) ** 2 for i in range(0, len(x) - n, n // 2)], 0); f = np.fft.rfftfreq(n, 1 / fm)
    return np.array([10 * np.log10(m[(f >= a) & (f < b)].sum() + 1) for a, b in zip(BANDAS, BANDAS[1:]) if b <= fm / 2 + 20])


if __name__ == "__main__":
    idioma = sys.argv[1]; fm = int(sys.argv[2]) if len(sys.argv) > 2 else 11025
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
    cli = sys.argv[3] if len(sys.argv) > 3 else os.path.join(raiz, "target", "release", "tiresias-cli.exe")
    codigo, texto = FRASES[idioma]; print("bandas (Hz):", BANDAS)
    with tempfile.TemporaryDirectory() as w:
        for v, rasgos in VOCES.items():
            suya = R.reloq(codigo, fm, texto, voz=dict(enumerate(rasgos))); f = os.path.join(w, "v.wav")
            subprocess.run([cli, "-i", idioma, "-v", v, "-p", f"frecuencia_muestreo={fm}", "-o", f, texto], check=True, capture_output=True)
            with wave.open(f) as h: nuestra = np.frombuffer(h.readframes(h.getnframes()), "<i2")
            print(f"{v:9}", " ".join(f"{d:+5.1f}" for d in niveles(nuestra, fm) - niveles(suya, fm)))
