# C interface

Reference for the C interface of the Tiresias TTS engine, version 1.3.9. With it you can use the engine from C, C++, Python, C#, Kotlin or any language that can call a dynamic library. It is the interface used by the NVDA add-on.

Versión en español: [docs/es/api_c.md](../es/api_c.md).

- Header: `nucleo/include/tiresias.h`.
- Implementation: `nucleo/src/capi.rs`.
- Libraries: `tiresias.dll` on Windows, with its import library `tiresias.lib`. On other systems, `libtiresias.so` and the static library `libtiresias.a`.

On Windows, `compilar.bat windows` leaves the DLL, the import library, the header and the command line tool in `dist\windows`.

## General rules

- All strings are zero-terminated UTF-8.
- The strings returned by the library belong to it and remain valid until the process ends. You do not have to free them.
- No function propagates an internal failure: if something goes wrong, it returns an error code.
- `trs_detener` and the configuration functions can be called from any thread, also while another thread is inside `trs_sintetizar`.
- Configuration changes apply to the next call to `trs_sintetizar`, not to the one in progress.
- There can be only one call to `trs_sintetizar` in progress per engine. To synthesize two texts at the same time, create two engines.
- Passing a null engine pointer does not cause a crash: the function returns its error value.

## Types

### TrsMotor

Opaque handle of an engine. It is created with `trs_crear` and destroyed with `trs_destruir`.

### TrsRetorno

Callback that receives the sound and the notifications.

```c
typedef int (*TrsRetorno)(void *usuario, int tipo, const int16_t *muestras, int cantidad, int marca);
```

- `usuario`: the pointer that was passed to `trs_sintetizar`, untouched.
- `tipo`: `TRS_AUDIO`, `TRS_MARCA` or `TRS_FIN`.
- `muestras` and `cantidad`: in a `TRS_AUDIO` notification, the samples and how many there are. In the others, null and zero.
- `marca`: in a `TRS_MARCA` notification, the number of the mark. In the others, zero.
- Return value: 0 to continue. Any other value interrupts the synthesis.

The sample pointer is only valid during the call. If you need the sound afterwards, copy it.

The callback is called on the same thread that called `trs_sintetizar`.

## Constants

### Notification types

- `TRS_AUDIO`, value 0: a block of sound arrives. It is signed 16-bit PCM, mono, at the sample rate returned by `trs_frecuencia`.
- `TRS_MARCA`, value 1: an index mark has been reached.
- `TRS_FIN`, value 2: the synthesis has finished without being canceled. If it is canceled, this notification does not arrive.

### Parameter identifiers

- `TRS_VELOCIDAD`, 1: from 0 to 250. The normal pace is 50.
- `TRS_TONO`, 2: from 0 to 100.
- `TRS_ENTONACION`, 3: from 0 to 100. With 0, a monotone voice.
- `TRS_VOLUMEN`, 4: from 0 to 100.
- `TRS_CABEZA`, 5: from 0 to 100. Head size. 50 is that of the voice.
- `TRS_ASPEREZA`, 6: from 0 to 100.
- `TRS_SOPLO`, 7: from 0 to 100. 100 is a whisper.
- `TRS_BRILLO`, 8: from 0 to 100.
- `TRS_PAUSAS`, 9: from 0 to 100. Scale of all the pauses.
- `TRS_CLARIDAD`, 10: from 0 to 100. Reinforcement of the consonants.
- `TRS_TEMBLOR`, 11: from 0 to 100.
- `TRS_ACELERAR`, 12: 0 or 1. Adds 60 points to the rate.
- `TRS_PUNTUACION`, 13: 0 none, 1 some, 2 most, 3 all.
- `TRS_EMOJIS`, 14: 0 or 1. Say the emojis.
- `TRS_NUMEROS`, 15: 0 quantities, 1 digit by digit, 2 in pairs.
- `TRS_MAYUSCULAS_TONO`, 16: from 0 to 100. Pitch rise when spelling capital letters.
- `TRS_FRECUENCIA_MUESTREO`, 17: in hertz, from 8000 to 48000.
- `TRS_ABREVIATURAS`, 18: 0 exactly as written, 1 (initial) like the classic voice, 2 everything in full.
- `TRS_DELETREO_FONETICO`, 19: 0 or 1. "Alfa, bravo" when spelling.
- `TRS_TONOS_PIEL`, 20: 0 or 1. Say the skin tone of the emojis.
- `TRS_PAUSA_FRASE`, 21: from 0 to 300. Pause after a full stop, question mark and exclamation mark. 50 is the natural one.
- `TRS_PAUSA_COMA`, 22: from 0 to 300. Pause after a comma, ellipsis, semicolon and colon. 50 is the natural one.
- `TRS_REPETICIONES`, 23: 0 or 1. "Guion 5 veces" (hyphen 5 times) instead of repeating.
- `TRS_ENFASIS`, 24: from 0 to 100. Emphasis of the stressed syllables.
- `TRS_DECIR_MAYUSCULA`, 26: 0 or 1. Say "mayúscula" (capital) when spelling.
- `TRS_SIGLAS`, 27: 0 or 1. Spell the acronyms.
- `TRS_TENSION`, 28: from 0 to 100. Tension of the voice.
- `TRS_AGUDOS_CLASICOS`, 29: 0 or 1. "Vintage" oversampling, with more brightness.
- `TRS_EXTRANJERISMOS`, 30: 0 or 1. Read English words and brands as people say them in each language.
- `TRS_AGUDOS_EXTENDIDOS`, 31: from 0 to 100. High frequencies that the classic voice does not have.
- `TRS_GRAVES`, 32: from 0 to 100. Bass; 50 is neutral.
- `TRS_PREGUNTAS`, 33: 0 the original intonation of each language, 1 the end of every question goes up, 2 (initial) they all go up in American English and German and elsewhere the same as 0.
- `TRS_CIFRAS_DESDE`, 34: from 0 to 20. Read digit by digit the numbers with this many digits or more; 0, never.
- `TRS_TRANSICIONES`, 35: transitions; 0 in steps, like the classic voices; 1 smooth.
- `TRS_VELOCIDAD_DELETREO`, 36: from 25 to 200. Rate of single letters and of spelling, as a percentage of the reading rate.

Identifier 25 does not exist. The effect of each parameter and its initial value are in [Parameters and voices](parametros.md).

## Functions

### Engine lifetime

#### trs_crear

```c
TrsMotor *trs_crear(void);
```

Creates an engine with the default configuration: voice `tiresias`, language `es-ES` and all the parameters at their initial value. Returns null if it could not be created.

#### trs_destruir

```c
void trs_destruir(TrsMotor *motor);
```

Destroys an engine. There must be no synthesis in progress, and the pointer must not be used afterwards. With a null pointer it does nothing.

#### trs_version

```c
const char *trs_version(void);
```

Returns the version of the engine, for example "1.3.9".

### Parameters

#### trs_fijar_parametro

```c
int trs_fijar_parametro(TrsMotor *motor, int id, int valor);
```

Sets a numeric parameter. A value out of range is clamped to the nearest one. Returns 1 if the parameter exists and 0 if it does not.

#### trs_leer_parametro

```c
int trs_leer_parametro(TrsMotor *motor, int id);
```

Returns the current value of a parameter, or −1 if it does not exist.

#### trs_num_parametros

```c
int trs_num_parametros(void);
```

Returns the number of configurable parameters. In version 1.3.9 there are 35.

#### trs_info_parametro

```c
int trs_info_parametro(int indice, int *id, int *minimo, int *maximo, int *defecto, const char **clave);
```

Gives the data of the parameter at position `indice`, from 0 to `trs_num_parametros()` minus 1: its identifier, its range, its initial value and its text key. Any of the output pointers can be null. Returns 1 if the index exists and 0 if it does not.

It is useful for building a settings screen without writing the list by hand. Note: the index is the position in the list, not the identifier of the parameter.

### Voices

#### trs_num_voces

```c
int trs_num_voces(void);
```

Returns the number of voices. In version 1.3.9 there are 10.

#### trs_voz_id, trs_voz_nombre, trs_voz_descripcion

```c
const char *trs_voz_id(int indice);
const char *trs_voz_nombre(int indice);
const char *trs_voz_descripcion(int indice, int ingles);
```

They return the identifier, the visible name and the description of the voice at position `indice`. The description is given in Spanish if `ingles` is 0 and in English if it is any other value. They return null if the index does not exist.

#### trs_voz_rasgo

```c
int trs_voz_rasgo(int indice, int rasgo);
```

Returns a numeric trait of the voice at position `indice`, on the same 0 to 100 scale as the parameters. It returns −1 if the voice or the trait does not exist.

Values of `rasgo`:

- 0: gender of the vocal tract. 0 man, 1 woman, 2 child.
- 1: head size.
- 2: pitch.
- 3: inflection.
- 4: roughness.
- 5: breathiness.

It is used to offer absolute values to the user. The parameters `TRS_TONO`, `TRS_ENTONACION` and `TRS_CABEZA` are 50 to leave the trait of the voice itself, and they are added to it: effective pitch = pitch of the voice + (parameter − 50). `TRS_ASPEREZA` and `TRS_SOPLO` are added from 0. So, for the voice to sound with an absolute pitch T, set `TRS_TONO` to 50 + T − `trs_voz_rasgo(indice, 2)`.

#### trs_fijar_voz

```c
int trs_fijar_voz(TrsMotor *motor, const char *id);
```

Chooses the voice by its identifier. It is not case-sensitive. Returns 1 if the voice exists and 0 if it does not.

#### trs_voz_actual

```c
const char *trs_voz_actual(TrsMotor *motor);
```

Returns the identifier of the current voice.

### Languages

#### trs_num_idiomas

```c
int trs_num_idiomas(void);
```

Returns the number of languages and variants.

#### trs_idioma_codigo, trs_idioma_nombre

```c
const char *trs_idioma_codigo(int indice);
const char *trs_idioma_nombre(int indice, int ingles);
```

They return the BCP 47 code of the language, for example "es-ES", and its name in Spanish or in English. They return null if the index does not exist.

New languages are added at the end of the list, so the indexes of the earlier ones do not change from one version to another.

#### trs_fijar_idioma

```c
int trs_fijar_idioma(TrsMotor *motor, const char *codigo);
```

Chooses the language. It accepts codes with a hyphen or with an underscore, in upper case or in lower case: "es", "es_MX", "en-GB". If there is no exact match, it looks for the closest variant. For example, "es-VE" chooses Caribbean Spanish and "en-AU" chooses United Kingdom English. Returns 1 if the language is recognized and 0 if it is not.

#### trs_idioma_actual

```c
const char *trs_idioma_actual(TrsMotor *motor);
```

Returns the code of the current language.

#### trs_idioma_disponible

```c
int trs_idioma_disponible(const char *codigo);
```

Returns 1 if `trs_fijar_idioma` would accept that code and 0 if it would not.

#### trs_muestra

```c
const char *trs_muestra(TrsMotor *motor);
```

Returns a sample text in the current language, intended for the test buttons of settings screens.

### Synthesis

#### trs_frecuencia

```c
int trs_frecuencia(TrsMotor *motor);
```

Returns the sample rate, in hertz, of the sound that will be delivered. It is the supported rate closest to the `TRS_FRECUENCIA_MUESTREO` parameter. Call it after configuring the engine and before opening the sound device.

#### trs_modo_caracter

```c
int trs_modo_caracter(TrsMotor *motor, int activo);
```

Turns the spelling of all the text on, with 1, or off, with 0. Returns 1.

#### trs_diccionario

```c
int trs_diccionario(TrsMotor *motor, const char *contenido);
```

Replaces the user's pronunciation dictionary. The content is a text with one entry per line, in the form "palabra=texto que se dirá" (word=text that will be said). Empty lines and lines that start with a hash sign are ignored. Returns the number of entries loaded. With an empty or null string, the dictionary is left empty.

Entries whose word is longer than 64 characters or whose text is longer than 256 are discarded.

#### trs_detener

```c
void trs_detener(TrsMotor *motor);
```

Asks for the synthesis in progress to stop as soon as possible. It can be called from any thread. The next call to `trs_sintetizar` clears the request.

#### trs_sintetizar

```c
int trs_sintetizar(TrsMotor *motor, const char *utf8, TrsRetorno retorno, void *usuario);
```

Synthesizes a text. The function does not return until it finishes or is canceled. Meanwhile it calls `retorno` with the sound, in blocks of about 50 milliseconds, and with the index marks.

Return value:

- 0: the synthesis finished. The `TRS_FIN` notification was sent before returning.
- 1: the synthesis was canceled, by `trs_detener` or because the callback returned a nonzero value.
- −1: the engine, the text or the callback were null.
- −2: there was an internal failure.

Because the function blocks, the usual approach is to call it from a thread of its own and cancel it with `trs_detener` from the main thread.

The engine delivers no silence after the last clause of the text. If you want a pause at the end, add it yourself when playing.

## Commands inside the text

The text passed to `trs_sintetizar` can carry commands. A command is written with the ESC character (0x1B), an opening brace, a key, the equals sign, a value and a closing brace.

- `ESC{i=N}`: index mark N. It is reported with `TRS_MARCA` when it is reached.
- `ESC{t=N}`: relative pitch as a percentage. 100 is the configured pitch.
- `ESC{v=N}`: relative rate as a percentage. 100 is the configured rate.
- `ESC{g=N}`: relative volume as a percentage.
- `ESC{l=xx}`: language change, for example "en" or "es-MX". With an empty value, it goes back to the configured language.
- `ESC{p=N}`: pause of N milliseconds.
- `ESC{c=1}`: turns spelling on. `ESC{c=0}` turns it off. With `ESC{c=0}` before it, a single letter that is also a word is read as that word: Spanish "y" is the conjunction and not "i griega".

Important: the caller must remove from the user's text any ESC characters it might contain. If it does not, a document could give commands to the engine.

A command must be closed within the 40 characters that follow the opening brace. Malformed commands and unknown keys are ignored without raising an error.

## Minimal example in C

This example synthesizes a sentence with an index mark and saves the raw sound to a file. It has been compiled with GCC and run on Windows against `tiresias.dll` version 1.1.0.

```c
/* Minimal example: synthesizes a sentence and saves it as raw PCM. */
#include <stdio.h>
#include "tiresias.h"

static int recibir(void *usuario, int tipo, const int16_t *muestras, int cantidad, int marca) {
    FILE *salida = (FILE *)usuario;
    if (tipo == TRS_AUDIO) {
        fwrite(muestras, sizeof(int16_t), (size_t)cantidad, salida);
    } else if (tipo == TRS_MARCA) {
        printf("Marca %d\n", marca);
    } else if (tipo == TRS_FIN) {
        printf("Fin\n");
    }
    return 0; /* 0 = continue */
}

int main(void) {
    TrsMotor *motor = trs_crear();
    if (motor == NULL) {
        return 1;
    }
    printf("Tiresias %s\n", trs_version());
    trs_fijar_voz(motor, "tiresias");
    trs_fijar_idioma(motor, "es-ES");
    trs_fijar_parametro(motor, TRS_VELOCIDAD, 60);
    FILE *salida = fopen("salida.pcm", "wb");
    if (salida == NULL) {
        trs_destruir(motor);
        return 1;
    }
    int resultado = trs_sintetizar(motor, "Hola, \x1b{i=1}mundo.", recibir, salida);
    fclose(salida);
    printf("Resultado %d, frecuencia %d Hz\n", resultado, trs_frecuencia(motor));
    trs_destruir(motor);
    return resultado == 0 ? 0 : 1;
}
```

To compile it with GCC on Windows, with `tiresias.dll` and `tiresias.h` in the same folder:

```
gcc -o ejemplo.exe ejemplo.c tiresias.dll
```

With the Microsoft compiler you link against the import library. This second command was not tested when this document was written:

```
cl ejemplo.c tiresias.lib
```

When you run it, it writes this:

```
Tiresias 1.1.0
Marca 1
Fin
Resultado 0, frecuencia 22050 Hz
```

The file `salida.pcm` contains the sound without a header: signed 16-bit, mono, at 22,050 Hz.

## Minimal example in Python

This example uses `ctypes`, from the standard library, and saves the result to a WAV file. It has been run with 64-bit Python 3.13 on Windows against `tiresias.dll` version 1.1.0. The DLL is 64-bit, so a 64-bit Python is required.

```python
"""Minimal example: synthesizes a sentence with ctypes and saves it to a WAV."""
import ctypes
import wave

lib = ctypes.CDLL("./tiresias.dll")

RETORNO = ctypes.CFUNCTYPE(
    ctypes.c_int,                    # return value: 0 = continue
    ctypes.c_void_p,                 # usuario
    ctypes.c_int,                    # tipo
    ctypes.POINTER(ctypes.c_int16),  # muestras
    ctypes.c_int,                    # cantidad
    ctypes.c_int,                    # marca
)

lib.trs_crear.restype = ctypes.c_void_p
lib.trs_destruir.argtypes = [ctypes.c_void_p]
lib.trs_version.restype = ctypes.c_char_p
lib.trs_fijar_voz.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
lib.trs_fijar_idioma.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
lib.trs_fijar_parametro.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int]
lib.trs_frecuencia.argtypes = [ctypes.c_void_p]
lib.trs_sintetizar.argtypes = [ctypes.c_void_p, ctypes.c_char_p, RETORNO, ctypes.c_void_p]

TRS_AUDIO, TRS_MARCA, TRS_FIN = 0, 1, 2
TRS_VELOCIDAD = 1

sonido = bytearray()


def recibir(usuario, tipo, muestras, cantidad, marca):
    if tipo == TRS_AUDIO:
        # The pointer is only valid during the call: the data is copied.
        sonido.extend(ctypes.string_at(muestras, cantidad * 2))
    elif tipo == TRS_MARCA:
        print("Marca", marca)
    return 0


retorno = RETORNO(recibir)  # the reference must be kept while it is in use
motor = lib.trs_crear()
print("Tiresias", lib.trs_version().decode("utf-8"))
lib.trs_fijar_voz(motor, b"manto")
lib.trs_fijar_idioma(motor, b"es-ES")
lib.trs_fijar_parametro(motor, TRS_VELOCIDAD, 60)
texto = "Hola, \x1b{i=1}mundo."
resultado = lib.trs_sintetizar(motor, texto.encode("utf-8"), retorno, None)
with wave.open("salida.wav", "wb") as wav:
    wav.setnchannels(1)
    wav.setsampwidth(2)
    wav.setframerate(lib.trs_frecuencia(motor))
    wav.writeframes(bytes(sonido))
lib.trs_destruir(motor)
print("Resultado", resultado, "-", len(sonido) // 2, "muestras")
```

Details worth remembering in Python:

- Declare `restype` as `c_void_p` on `trs_crear` and `argtypes` on the functions that receive the engine. Otherwise, on 64-bit the pointer is truncated.
- Keep the object created with `CFUNCTYPE` in a variable for as long as the synthesis lasts. If the garbage collector frees it, the program crashes.
- Copy the samples inside the callback.
- If the callback raises an exception, `ctypes` writes it to the error output and returns 0, so the synthesis continues.

## Use from several threads

The usual scheme in a screen reader:

1. A synthesis thread calls `trs_sintetizar` and, in the callback, passes the sound to the player.
2. When the user presses a key, the main thread calls `trs_detener` and empties the player.
3. The synthesis thread receives the value 1 from `trs_sintetizar` and moves on to the next text.

Changes of voice, language or parameters can be made at any time from the main thread. They apply to the next text.

## Use from Rust

From Rust the C interface is not needed. The `tiresias` crate offers the type `tiresias::motor::Motor`, with `hablar`, which receives a function for the sound and the marks, and `a_muestras`, which returns all the samples of a text. The tool `cli/src/main.rs` is a complete example. Singing is in `tiresias::canto::interpretar`.

## Use from Android

The Android app does not use this interface, but a JNI bridge of its own, in `nucleo/src/android.rs`, whose functions correspond to the `Nativo` class of the app. See [android/README.md](../../android/README.md) (in Spanish).
