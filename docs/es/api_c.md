# Interfaz C

Referencia de la interfaz en C del motor de Tiresias TTS, versión 1.3.7. Con ella se puede usar el motor desde C, C++, Python, C#, Kotlin o cualquier lenguaje capaz de llamar a una biblioteca dinámica. Es la interfaz que usa el complemento de NVDA.

English version: [docs/en/api_c.md](../en/api_c.md).

- Cabecera: `nucleo/include/tiresias.h`.
- Implementación: `nucleo/src/capi.rs`.
- Bibliotecas: `tiresias.dll` en Windows, con su biblioteca de importación `tiresias.lib`. En otros sistemas, `libtiresias.so` y la biblioteca estática `libtiresias.a`.

En Windows, `compilar.bat windows` deja la DLL, la biblioteca de importación, la cabecera y la herramienta de línea de órdenes en `dist\windows`.

## Normas generales

- Todas las cadenas son UTF-8 terminadas en cero.
- Las cadenas que devuelve la biblioteca le pertenecen y siguen siendo válidas hasta que el proceso termina. No hay que liberarlas.
- Ninguna función propaga un fallo interno: si algo va mal, devuelve un código de error.
- `trs_detener` y las funciones de configuración pueden llamarse desde cualquier hilo, también mientras otro hilo está dentro de `trs_sintetizar`.
- Los cambios de configuración se aplican a la siguiente llamada a `trs_sintetizar`, no a la que está en curso.
- Solo puede haber una llamada a `trs_sintetizar` en curso por motor. Para sintetizar dos textos a la vez, cree dos motores.
- Pasar un puntero de motor nulo no provoca un fallo: la función devuelve su valor de error.

## Tipos

### TrsMotor

Manejador opaco de un motor. Se crea con `trs_crear` y se destruye con `trs_destruir`.

### TrsRetorno

Función de retorno que recibe el sonido y los avisos.

```c
typedef int (*TrsRetorno)(void *usuario, int tipo, const int16_t *muestras, int cantidad, int marca);
```

- `usuario`: el puntero que se pasó a `trs_sintetizar`, sin tocar.
- `tipo`: `TRS_AUDIO`, `TRS_MARCA` o `TRS_FIN`.
- `muestras` y `cantidad`: en un aviso `TRS_AUDIO`, las muestras y cuántas son. En los demás, nulo y cero.
- `marca`: en un aviso `TRS_MARCA`, el número de la marca. En los demás, cero.
- Valor devuelto: 0 para continuar. Cualquier otro valor interrumpe la síntesis.

El puntero de muestras solo es válido durante la llamada. Si necesita el sonido después, cópielo.

La función de retorno se llama en el mismo hilo que llamó a `trs_sintetizar`.

## Constantes

### Tipos de aviso

- `TRS_AUDIO`, valor 0: llega un bloque de sonido. Es PCM de 16 bits con signo, mono, a la frecuencia que devuelve `trs_frecuencia`.
- `TRS_MARCA`, valor 1: se ha alcanzado una marca de índice.
- `TRS_FIN`, valor 2: la síntesis ha terminado sin cancelarse. Si se cancela, este aviso no llega.

### Identificadores de los parámetros

- `TRS_VELOCIDAD`, 1: de 0 a 250. El ritmo normal es 50.
- `TRS_TONO`, 2: de 0 a 100.
- `TRS_ENTONACION`, 3: de 0 a 100. Con 0, voz monótona.
- `TRS_VOLUMEN`, 4: de 0 a 100.
- `TRS_CABEZA`, 5: de 0 a 100. Tamaño de cabeza. 50 es el de la voz.
- `TRS_ASPEREZA`, 6: de 0 a 100.
- `TRS_SOPLO`, 7: de 0 a 100. 100 es un susurro.
- `TRS_BRILLO`, 8: de 0 a 100.
- `TRS_PAUSAS`, 9: de 0 a 100. Escala de todas las pausas.
- `TRS_CLARIDAD`, 10: de 0 a 100. Refuerzo de las consonantes.
- `TRS_TEMBLOR`, 11: de 0 a 100.
- `TRS_ACELERAR`, 12: 0 o 1. Suma 60 puntos a la velocidad.
- `TRS_PUNTUACION`, 13: 0 ninguna, 1 alguna, 2 la mayoría, 3 toda.
- `TRS_EMOJIS`, 14: 0 o 1. Decir los emojis.
- `TRS_NUMEROS`, 15: 0 cantidades, 1 cifra a cifra, 2 por pares.
- `TRS_MAYUSCULAS_TONO`, 16: de 0 a 100. Subida de tono al deletrear mayúsculas.
- `TRS_FRECUENCIA_MUESTREO`, 17: en hercios, de 8000 a 48000.
- `TRS_ABREVIATURAS`, 18: 0 tal como está escrito, 1 (inicial) como la voz clásica, 2 todo desarrollado.
- `TRS_DELETREO_FONETICO`, 19: 0 o 1. «Alfa, bravo» al deletrear.
- `TRS_TONOS_PIEL`, 20: 0 o 1. Decir el tono de piel de los emojis.
- `TRS_PAUSA_FRASE`, 21: de 0 a 300. Pausa tras punto, interrogación y exclamación. 50 es la natural.
- `TRS_PAUSA_COMA`, 22: de 0 a 300. Pausa tras coma, puntos suspensivos, punto y coma y dos puntos. 50 es la natural.
- `TRS_REPETICIONES`, 23: 0 o 1. «Guion 5 veces» en vez de repetir.
- `TRS_ENFASIS`, 24: de 0 a 100. Realce de las sílabas tónicas.
- `TRS_DECIR_MAYUSCULA`, 26: 0 o 1. Decir «mayúscula» al deletrear.
- `TRS_SIGLAS`, 27: 0 o 1. Deletrear las siglas.
- `TRS_TENSION`, 28: de 0 a 100. Tensión de la voz.
- `TRS_AGUDOS_CLASICOS`, 29: 0 o 1. Sobremuestreo «de época», con más brillo.
- `TRS_EXTRANJERISMOS`, 30: 0 o 1. Leer las palabras inglesas y las marcas como se dicen en cada idioma.
- `TRS_AGUDOS_EXTENDIDOS`, 31: de 0 a 100. Agudos que la voz clásica no tiene.
- `TRS_GRAVES`, 32: de 0 a 100. Graves; 50 es neutro.
- `TRS_PREGUNTAS`, 33: 0 la entonación original de cada idioma, 1 el final de toda pregunta sube, 2 (inicial) suben todas en inglés de Estados Unidos y en alemán y en lo demás como 0.
- `TRS_CIFRAS_DESDE`, 34: de 0 a 20. Decir cifra a cifra los números con tantas cifras o más; 0, nunca.
- `TRS_TRANSICIONES`, 35: 0 por pasos, como las voces clásicas; 1 suaves.
- `TRS_VELOCIDAD_DELETREO`, 36: de 25 a 200. Velocidad de las letras sueltas y del deletreo, en tanto por ciento de la de lectura.

El identificador 25 no existe. El efecto de cada parámetro y su valor inicial están en [Parámetros y voces](parametros.md).

## Funciones

### Vida del motor

#### trs_crear

```c
TrsMotor *trs_crear(void);
```

Crea un motor con la configuración predeterminada: voz `tiresias`, idioma `es-ES` y todos los parámetros en su valor inicial. Devuelve nulo si no se pudo crear.

#### trs_destruir

```c
void trs_destruir(TrsMotor *motor);
```

Destruye un motor. No debe haber ninguna síntesis en curso, y el puntero no debe usarse después. Con un puntero nulo no hace nada.

#### trs_version

```c
const char *trs_version(void);
```

Devuelve la versión del motor, por ejemplo «1.3.7».

### Parámetros

#### trs_fijar_parametro

```c
int trs_fijar_parametro(TrsMotor *motor, int id, int valor);
```

Fija un parámetro numérico. Un valor fuera de rango se recorta al más próximo. Devuelve 1 si el parámetro existe y 0 si no.

#### trs_leer_parametro

```c
int trs_leer_parametro(TrsMotor *motor, int id);
```

Devuelve el valor actual de un parámetro, o −1 si no existe.

#### trs_num_parametros

```c
int trs_num_parametros(void);
```

Devuelve el número de parámetros configurables. En la versión 1.3.7 son 35.

#### trs_info_parametro

```c
int trs_info_parametro(int indice, int *id, int *minimo, int *maximo, int *defecto, const char **clave);
```

Da los datos del parámetro que ocupa la posición `indice`, de 0 a `trs_num_parametros()` menos 1: su identificador, su rango, su valor inicial y su clave de texto. Cualquiera de los punteros de salida puede ser nulo. Devuelve 1 si el índice existe y 0 si no.

Sirve para construir una pantalla de ajustes sin escribir la lista a mano. Atención: el índice es la posición en la lista, no el identificador del parámetro.

### Voces

#### trs_num_voces

```c
int trs_num_voces(void);
```

Devuelve el número de voces. En la versión 1.3.7 son 10.

#### trs_voz_id, trs_voz_nombre, trs_voz_descripcion

```c
const char *trs_voz_id(int indice);
const char *trs_voz_nombre(int indice);
const char *trs_voz_descripcion(int indice, int ingles);
```

Devuelven el identificador, el nombre visible y la descripción de la voz que ocupa la posición `indice`. La descripción se da en español si `ingles` es 0 y en inglés si es otro valor. Devuelven nulo si el índice no existe.

#### trs_voz_rasgo

```c
int trs_voz_rasgo(int indice, int rasgo);
```

Devuelve un rasgo numérico de la voz que ocupa la posición `indice`, en la misma escala de 0 a 100 que los parámetros. Devuelve −1 si la voz o el rasgo no existen.

Valores de `rasgo`:

- 0: género del tracto vocal. 0 hombre, 1 mujer, 2 niño.
- 1: tamaño de cabeza.
- 2: tono.
- 3: inflexión.
- 4: rugosidad.
- 5: soplo.

Sirve para ofrecer valores absolutos al usuario. Los parámetros `TRS_TONO`, `TRS_ENTONACION` y `TRS_CABEZA` valen 50 para dejar el rasgo propio de la voz y se suman a él: tono efectivo = tono de la voz + (parámetro − 50). `TRS_ASPEREZA` y `TRS_SOPLO` se suman desde 0. Así, para que la voz suene con un tono absoluto T, se fija `TRS_TONO` en 50 + T − `trs_voz_rasgo(indice, 2)`.

#### trs_fijar_voz

```c
int trs_fijar_voz(TrsMotor *motor, const char *id);
```

Elige la voz por su identificador. No distingue mayúsculas de minúsculas. Devuelve 1 si la voz existe y 0 si no.

#### trs_voz_actual

```c
const char *trs_voz_actual(TrsMotor *motor);
```

Devuelve el identificador de la voz actual.

### Idiomas

#### trs_num_idiomas

```c
int trs_num_idiomas(void);
```

Devuelve el número de idiomas y variantes.

#### trs_idioma_codigo, trs_idioma_nombre

```c
const char *trs_idioma_codigo(int indice);
const char *trs_idioma_nombre(int indice, int ingles);
```

Devuelven el código BCP 47 del idioma, por ejemplo «es-ES», y su nombre en español o en inglés. Devuelven nulo si el índice no existe.

Los idiomas nuevos se añaden al final de la lista, de modo que los índices de los anteriores no cambian de una versión a otra.

#### trs_fijar_idioma

```c
int trs_fijar_idioma(TrsMotor *motor, const char *codigo);
```

Elige el idioma. Acepta códigos con guion o con guion bajo, en mayúsculas o en minúsculas: «es», «es_MX», «en-GB». Si no hay una coincidencia exacta, busca la variante más cercana. Por ejemplo, «es-VE» elige el español del Caribe y «en-AU», el inglés del Reino Unido. Devuelve 1 si se reconoce el idioma y 0 si no.

#### trs_idioma_actual

```c
const char *trs_idioma_actual(TrsMotor *motor);
```

Devuelve el código del idioma actual.

#### trs_idioma_disponible

```c
int trs_idioma_disponible(const char *codigo);
```

Devuelve 1 si `trs_fijar_idioma` aceptaría ese código y 0 si no.

#### trs_muestra

```c
const char *trs_muestra(TrsMotor *motor);
```

Devuelve un texto de muestra en el idioma actual, pensado para los botones de prueba de las pantallas de ajustes.

### Síntesis

#### trs_frecuencia

```c
int trs_frecuencia(TrsMotor *motor);
```

Devuelve la frecuencia de muestreo, en hercios, del sonido que se entregará. Es la admitida más próxima al parámetro `TRS_FRECUENCIA_MUESTREO`. Llámela después de configurar el motor y antes de abrir el dispositivo de sonido.

#### trs_modo_caracter

```c
int trs_modo_caracter(TrsMotor *motor, int activo);
```

Activa, con 1, o desactiva, con 0, el deletreo de todo el texto. Devuelve 1.

#### trs_diccionario

```c
int trs_diccionario(TrsMotor *motor, const char *contenido);
```

Sustituye el diccionario de pronunciación del usuario. El contenido es un texto con una entrada por línea, con la forma «palabra=texto que se dirá». Las líneas vacías y las que empiezan por almohadilla se ignoran. Devuelve el número de entradas cargadas. Con una cadena vacía o nula, el diccionario queda vacío.

Las entradas cuya palabra pasa de 64 caracteres o cuyo texto pasa de 256 se descartan.

#### trs_detener

```c
void trs_detener(TrsMotor *motor);
```

Pide que la síntesis en curso se detenga cuanto antes. Puede llamarse desde cualquier hilo. La siguiente llamada a `trs_sintetizar` borra la petición.

#### trs_sintetizar

```c
int trs_sintetizar(TrsMotor *motor, const char *utf8, TrsRetorno retorno, void *usuario);
```

Sintetiza un texto. La función no vuelve hasta terminar o ser cancelada. Mientras tanto llama a `retorno` con el sonido, en bloques de unos 50 milisegundos, y con las marcas de índice.

Valor devuelto:

- 0: la síntesis terminó. Antes de volver se envió el aviso `TRS_FIN`.
- 1: la síntesis se canceló, por `trs_detener` o porque la función de retorno devolvió un valor distinto de cero.
- −1: el motor, el texto o la función de retorno eran nulos.
- −2: hubo un fallo interno.

Como la función bloquea, lo habitual es llamarla desde un hilo propio y cancelarla con `trs_detener` desde el hilo principal.

El motor no entrega ningún silencio después de la última cláusula del texto. Si quiere una pausa al final, añádala usted al reproducir.

## Órdenes dentro del texto

El texto que se pasa a `trs_sintetizar` puede llevar órdenes. Una orden se escribe con el carácter ESC (0x1B), una llave de apertura, una clave, el signo igual, un valor y una llave de cierre.

- `ESC{i=N}`: marca de índice N. Se avisa con `TRS_MARCA` al llegar a ella.
- `ESC{t=N}`: tono relativo en tanto por ciento. 100 es el configurado.
- `ESC{v=N}`: velocidad relativa en tanto por ciento. 100 es la configurada.
- `ESC{g=N}`: volumen relativo en tanto por ciento.
- `ESC{l=xx}`: cambio de idioma, por ejemplo «en» o «es-MX». Con el valor vacío, vuelve al idioma configurado.
- `ESC{p=N}`: pausa de N milisegundos.
- `ESC{c=1}`: activa el deletreo. `ESC{c=0}` lo desactiva. Con `ESC{c=0}` delante, una letra sola que también es una palabra se lee como tal: «y» es la conjunción y no «i griega».

Importante: quien llama debe quitar del texto del usuario los caracteres ESC que pudiera traer. Si no lo hace, un documento podría dar órdenes al motor.

Una orden debe cerrarse en los 40 caracteres siguientes a la llave de apertura. Las órdenes mal formadas y las claves desconocidas se ignoran sin dar error.

## Ejemplo mínimo en C

Este ejemplo sintetiza una frase con una marca de índice y guarda el sonido en bruto en un fichero. Se ha compilado con GCC y ejecutado en Windows contra `tiresias.dll` de la versión 1.1.0.

```c
/* Ejemplo mínimo: sintetiza una frase y la guarda como PCM en bruto. */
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
    return 0; /* 0 = continuar */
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

Para compilarlo con GCC en Windows, con `tiresias.dll` y `tiresias.h` en la misma carpeta:

```
gcc -o ejemplo.exe ejemplo.c tiresias.dll
```

Con el compilador de Microsoft se enlaza con la biblioteca de importación. Esta segunda orden no se ha probado al escribir este documento:

```
cl ejemplo.c tiresias.lib
```

Al ejecutarlo escribe esto:

```
Tiresias 1.1.0
Marca 1
Fin
Resultado 0, frecuencia 22050 Hz
```

El fichero `salida.pcm` contiene el sonido sin cabecera: 16 bits con signo, mono, a 22 050 Hz.

## Ejemplo mínimo en Python

Este ejemplo usa `ctypes`, de la biblioteca estándar, y guarda el resultado en un fichero WAV. Se ha ejecutado con Python 3.13 de 64 bits en Windows contra `tiresias.dll` de la versión 1.1.0. La DLL es de 64 bits, así que hace falta un Python de 64 bits.

```python
"""Ejemplo mínimo: sintetiza una frase con ctypes y la guarda en un WAV."""
import ctypes
import wave

lib = ctypes.CDLL("./tiresias.dll")

RETORNO = ctypes.CFUNCTYPE(
    ctypes.c_int,                    # valor devuelto: 0 = continuar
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
        # El puntero solo vale durante la llamada: se copian los datos.
        sonido.extend(ctypes.string_at(muestras, cantidad * 2))
    elif tipo == TRS_MARCA:
        print("Marca", marca)
    return 0


retorno = RETORNO(recibir)  # hay que conservar la referencia mientras se use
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

Detalles que conviene no olvidar en Python:

- Declare `restype` como `c_void_p` en `trs_crear` y `argtypes` en las funciones que reciben el motor. Si no, en 64 bits el puntero se trunca.
- Guarde en una variable el objeto creado con `CFUNCTYPE` mientras dure la síntesis. Si el recolector de basura lo libera, el programa falla.
- Copie las muestras dentro de la función de retorno.
- Si la función de retorno lanza una excepción, `ctypes` la escribe en la salida de errores y devuelve 0, de modo que la síntesis continúa.

## Uso desde varios hilos

El esquema habitual en un lector de pantalla:

1. Un hilo de síntesis llama a `trs_sintetizar` y, en la función de retorno, pasa el sonido al reproductor.
2. Cuando el usuario pulsa una tecla, el hilo principal llama a `trs_detener` y vacía el reproductor.
3. El hilo de síntesis recibe el valor 1 de `trs_sintetizar` y pasa al texto siguiente.

Los cambios de voz, idioma o parámetros pueden hacerse en cualquier momento desde el hilo principal. Se aplican al texto siguiente.

## Uso desde Rust

Desde Rust no hace falta la interfaz C. La caja `tiresias` ofrece el tipo `tiresias::motor::Motor`, con `hablar`, que recibe una función para el sonido y las marcas, y `a_muestras`, que devuelve todas las muestras de un texto. La herramienta `cli/src/main.rs` es un ejemplo completo. El canto está en `tiresias::canto::interpretar`.

## Uso desde Android

La aplicación de Android no usa esta interfaz, sino un puente JNI propio, en `nucleo/src/android.rs`, cuyas funciones corresponden a la clase `Nativo` de la aplicación. Véase [android/README.md](../../android/README.md).
