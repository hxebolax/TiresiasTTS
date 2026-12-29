# Tiresias TTS para Android

App Android de Tiresias TTS: un motor de texto a voz del sistema pensado para personas ciegas que usan TalkBack. La síntesis la hace la biblioteca nativa `libtiresias.so` (el núcleo en Rust, carpeta `nucleo` de la raíz). Esta carpeta contiene la app en Kotlin: el servicio de voz y las pantallas de ajustes.

- Paquete: `es.tiresias.tts`. Nombre visible: «Tiresias TTS».
- Versión: la del `Cargo.toml` de la raíz (`[workspace.package] version`).
- Android 7.0 (API 24) o posterior. Compilada para Android 16 (API 36).
- Arquitecturas: `arm64-v8a`, `armeabi-v7a` y `x86_64`, alineadas a páginas de 16 KB.
- Dos permisos, los dos para las actualizaciones: Internet, para buscar y descargar de GitHub, e instalar aplicaciones, que Android pide la primera vez. La voz no usa la red.
- Interfaz en español (idioma por defecto) y en inglés.
- Licencia: GPL-2.0-or-later. Copyright (C) 2026 Héctor J. Benítez Corredera.

## Compilar

Desde esta carpeta, con doble clic o desde una ventana de órdenes:

```
compilar_android.bat
```

Sin argumentos muestra un menú numerado. Con una orden, la ejecuta y termina:

| Orden | Qué hace |
|---|---|
| `apk` | Compila las bibliotecas nativas, crea la firma si falta, compila el APK firmado, lo copia a `..\dist\TiresiasTTS-<versión>.apk` y comprueba la firma y la alineación a 16 KB |
| `instalar` | Instala ese APK en el móvil conectado por USB |
| `todo` | `apk` y después `instalar` |
| `pruebas` | Pasa las pruebas unitarias |
| `lint` | Revisa el código con lint |
| `nativo` | Compila solo las bibliotecas nativas |
| `depuracion` | Compila el APK de depuración |
| `limpiar` | Borra lo compilado |
| `entorno` | Prepara o repara el entorno de compilación |

Devuelve 0 si todo va bien y 1 si algo falla.

### El entorno

No hace falta Android Studio ni instalar nada en el sistema. El JDK 17, el Android SDK (plataforma 36, build-tools 36.0.0, NDK 27), Gradle 8.14.3 y la caché de Gradle están en `..\entorno`. Las variables `JAVA_HOME`, `ANDROID_HOME` y `GRADLE_USER_HOME` solo valen dentro del `.bat`.

Para prepararlo en otro equipo:

```
powershell -NoProfile -ExecutionPolicy Bypass -File ..\herramientas\preparar_entorno.ps1 -Simular
powershell -NoProfile -ExecutionPolicy Bypass -File ..\herramientas\preparar_entorno.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File ..\herramientas\preparar_entorno.ps1 -Origen "D:\otro\proyecto\entorno"
```

- `-Simular` dice lo que haría sin hacer nada.
- Sin opciones, descarga lo que falte. Al instalar el Android SDK se aceptan las licencias de Google.
- `-Origen` copia el entorno de otro proyecto, que es mucho más rápido que descargarlo.
- Es idempotente: lo que ya está no se toca.

Lo único que debe estar en el sistema es Rust con los destinos de Android. Si no hay Rust, `preparar_entorno.ps1` lo instala dentro de `..\entorno\rust`.

### Las bibliotecas nativas

`..\herramientas\compilar_nativo_android.ps1` compila el núcleo con `cargo build --release -p tiresias --target <destino>` y el `clang` del NDK como enlazador. Deja el resultado en `app\src\main\jniLibs\<abi>\libtiresias.so` y comprueba con `llvm-readelf` que cada biblioteca está alineada a 16 KB. La alineación se pide en `..\.cargo\config.toml`.

La orden `apk` las recompila siempre que haya Rust en el equipo. Si nada ha cambiado, tarda segundos.

### La firma

La primera vez, `compilar_android.bat apk` crea la firma propia en `..\firma`: `tiresias.jks` y `firma.properties`, con una clave aleatoria.

**Guarda esa carpeta aparte.** Android solo deja actualizar una app con un APK firmado con la misma clave. Si se pierde, hay que desinstalar la app, y con ella se pierden sus ajustes. La carpeta `firma` no debe subirse a ningún repositorio: está en `.gitignore`.

Para ver la huella del certificado:

```
..\entorno\android-sdk\build-tools\36.0.0\apksigner.bat verify --print-certs ..\dist\TiresiasTTS-<versión>.apk
```

## Instalar

- Con el móvil conectado por USB y la depuración USB activada: `compilar_android.bat instalar`.
- O copia `TiresiasTTS-<versión>.apk` al móvil y ábrelo desde el gestor de archivos.

## Activar el motor en Android

1. Abre la app Tiresias TTS.
2. Pulsa «Establecer Tiresias como voz del sistema». Se abren los ajustes de Android de «Salida de texto a voz».
3. En «Motor preferido», elige Tiresias TTS.
4. Vuelve a la app. La pantalla principal dice si Tiresias ya es la voz del sistema.

Si el botón no abre esos ajustes en tu dispositivo, ve a Ajustes, Accesibilidad, Salida de texto a voz. En algunos móviles está en Ajustes, Sistema, Idiomas e introducción de texto.

La zona «Probar la voz» habla con el motor directamente, así que funciona aunque Tiresias no sea todavía la voz del sistema.

## Activar el motor en TalkBack

TalkBack usa el motor preferido del sistema. Si después del paso anterior sigue con la voz de antes:

1. Abre los ajustes de TalkBack: Ajustes, Accesibilidad, TalkBack, Ajustes.
2. Entra en «Ajustes de texto a voz».
3. En «Motor preferido», elige Tiresias TTS.

Notas:

- La velocidad de TalkBack y la de Android multiplican la de Tiresias. 100 por ciento la deja igual.
- TalkBack puede subir el tono en las mayúsculas. Tiresias lo respeta.
- Ambas cosas se pueden desactivar en la app, en «Android y TalkBack».
- Tiresias habla también en la pantalla de bloqueo tras reiniciar, antes del primer desbloqueo.

No cambies por `adb` los servicios de accesibilidad de un móvil físico: quien use TalkBack para manejarlo podría quedarse sin acceso.

## Qué ofrece la app

- **Pantalla principal:** estado de la voz del sistema y botón para establecerla, prueba de voz, idioma, voz, velocidad, potenciador de velocidad, tono, entonación, volumen, tamaño de cabeza, rugosidad, soplo y pausas.
- **Voz para cada idioma:** idioma predeterminado, voz general y una voz distinta por idioma.
- **Lectura de símbolos, números y emojis:** nivel de puntuación, emojis, repeticiones, lectura del texto, lectura de números, palabras inglesas y deletreo.
- **Ajustes avanzados de la voz:** todos los ajustes de la voz, por grupos, con «Restablecer». Salen de los parámetros que enumera el motor.
- **Android y TalkBack:** respetar la velocidad y el tono del sistema, forzar el idioma y avisar de cada palabra.
- **Diccionario de pronunciación:** añadir, editar, oír, borrar, importar y exportar.
- **Perfiles y copia de seguridad:** guardar, cargar, renombrar y borrar perfiles; exportar e importar toda la configuración; valores de fábrica.
- **Ayuda** (manual en español e inglés) y **Acerca de** (versión, autor, licencia y avisos de terceros).

Los idiomas, las voces y los parámetros no están escritos en la app: los enumera la biblioteca nativa. Un idioma, una voz o un parámetro que el motor añada aparece sin tocar el código Kotlin. Para que un parámetro nuevo tenga nombre traducido, añade `ajuste_<clave>` y `resumen_<clave>` a los dos `strings.xml`.

## Equivalencia con IBMTTS (Eloquence) de NVDA

La app usa las mismas escalas que el complemento IBMTTS de NVDA y que el controlador de Tiresias para NVDA (`..\nvda\addon\synthDrivers\tiresias.py`). Los mismos números dan el mismo resultado. La traducción a la escala del motor está en `datos/Escala.kt`.

| Ajuste de la app | Qué llega al motor |
|---|---|
| Velocidad, de 0 a 100 | `velocidad` = 40 + valor × 116 / 100. El motor usa la escala clásica de ECI: 50 es el ritmo normal |
| Potenciador de velocidad | Multiplica esa velocidad por 1,6, con tope en 250. El `acelerar` del motor no se usa |
| Tono, de 0 a 100 | Valor absoluto: 65 es una voz masculina normal. `tono` = 50 + valor − tono de la voz |
| Entonación, de 0 a 100 | Valor absoluto. `entonacion` = 50 + valor − inflexión de la voz |
| Tamaño de cabeza, de 0 a 100 | Valor absoluto. `cabeza` = 50 + valor − cabeza de la voz |
| Rugosidad, de 0 a 100 | `aspereza` = valor − rugosidad de la voz, nunca menos de 0 |
| Soplo, de 0 a 100 | `soplo` = valor − soplo de la voz, nunca menos de 0 |
| Volumen, de 0 a 100 | `volumen`, directo |
| Pausas | Los tres modos de IBMTTS y «Personalizadas» |

Más detalles:

- **Cambio de voz.** Al elegir otra voz, el tono, la entonación, el tamaño de cabeza, la rugosidad y el soplo pasan a ser los propios de la voz nueva. Es lo que hace IBMTTS al cambiar de variante. Los rasgos de cada voz los da el motor (`trs_voz_rasgo`).
- **Pausas.**
  - «No acortar»: pausas naturales, también al final del texto. El motor no pone silencio tras la última cláusula, así que ese silencio lo añade el servicio.
  - «Acortar solo al final del texto»: pausas naturales dentro del texto y ninguna al final.
  - «Acortar todas las pausas» (inicial): `pausa_frase` 4 y `pausa_coma` 4 en el motor, y ningún silencio al final.
  - «Personalizadas»: las duraciones que elija el usuario, también al final del texto.
- **Velocidad y tono del sistema.** Lo que piden Android y TalkBack (100 = normal) multiplica los valores de la app. Con el sistema en 100 no se añade ninguna orden: suena exactamente con los valores de la app.
- **Voz distinta para un idioma.** Los valores absolutos se calculan respecto a la voz general. Otra voz conserva su carácter, desplazado lo mismo que se hayan movido los ajustes.
- **Valores iniciales** (instalación nueva y «Restablecer»): voz Tiresias, el idioma del sistema Android (lo resuelve el motor con `resolverIdioma`; si no lo tiene, español de España), velocidad 55, potenciador desactivado, tono 65, entonación 35, volumen 95, tamaño de cabeza 50, rugosidad 0, soplo 0, «Acortar todas las pausas» y 22 050 Hz. El perfil de ejemplo «Como Eloquence en NVDA» vuelve a ellos, con la voz Tiresias en español de España.

## Ajustes que fijan varios parámetros del motor

Los nombres y las opciones son los del [manual del complemento de NVDA](../nvda/addon/doc/es/readme.md). Donde NVDA pone la unidad o el valor neutro en el nombre, como «en milisegundos» o «50: neutro», la app los dice en el valor o en la explicación.

| Ajuste de la app | Clave | Qué llega al motor |
|---|---|---|
| Lectura del texto | `abreviaturas` | Directo: 0 «Tal como está escrito», 1 «Como Eloquence» (inicial), 2 «Todo desarrollado» |
| Lectura de números | `numeros` | Las tres primeras opciones, directas. «Números largos, cifra a cifra» (3) envía `numeros` 0 y `cifras_desde` con el límite |
| Un número es largo a partir de estas cifras | `cifras_largo` | El límite, de 2 a 20; inicial, 5 |
| Emojis | `lectura_emojis` | «No leer», «Leer sin el tono de piel» o «Leer completos» (inicial): `emojis` y `tonos_piel` |
| Carácter del sonido | `caracter_sonido` | «Como Eloquence» (inicial), `agudos_clasicos` 1, `transiciones` 1 o `agudos_extendidos` 100 |
| Pausas | `modo_pausas` | «Personalizadas» (3) envía las dos duraciones siguientes |
| Pausa al final de la frase | `pausa_frase_ms` | De 0 a 2000 ms; natural, 400. `pausa_frase` = 50 × valor / 400 |
| Pausa tras una coma | `pausa_coma_ms` | De 0 a 800 ms; natural, 150. `pausa_coma` = 50 × valor / 150 |

Al cambiar una de las dos duraciones, «Pausas» pasa a «Personalizadas». Al cambiar el límite de cifras, «Lectura de números» pasa a «Números largos, cifra a cifra».

## Actualizaciones

En «Actualizaciones» se busca a mano si hay una versión nueva y se decide si se busca también al abrir la app, como mucho cada seis horas. El código está en `actualizaciones/`:

- `Actualizador.kt` lee la última versión de GitHub, descarga su APK a la caché y comprueba el tamaño, el SHA-256, el nombre del paquete, que sea más nueva y que lleve la misma firma que la instalada.
- `GestorActualizaciones.kt` es lo que se ve: el aviso con las novedades, la descarga con su progreso y Cancelar, y el paso al instalador de Android, que pide la confirmación.

El servicio de voz no interviene: nada de esto ocurre mientras TalkBack habla, solo con la app abierta.

### Lo que la app no ofrece

Estos parámetros se quedan en el valor inicial del motor:

- `acelerar`: lo sustituye el potenciador de velocidad.
- `pausas`: la escala general la sustituyen las pausas personalizadas.
- `temblor` y `siglas`: retirados, como en NVDA.
- `decir_mayuscula` y `mayusculas_tono`: TalkBack ya avisa de las mayúsculas. En sus ajustes, «Verbosidad», «Letras mayúsculas», deja elegir entre no hacer nada, decir «mayúscula», cambiar el tono o reproducir un sonido. Con las dos cosas activadas, el aviso se oiría dos veces.

El nivel de puntuación (`puntuacion`), en cambio, se conserva, aunque en NVDA se retiró. TalkBack solo tiene un ajuste propio de puntuación desde su versión 15, y Tiresias habla también para otras aplicaciones, como los lectores de libros, que envían el texto sin nombrar ningún símbolo.

### Ajustes guardados con versiones anteriores

`datos/Migracion.kt` traduce lo guardado con la versión 1.1.0 o una anterior, con las mismas reglas que el controlador de NVDA:

- `agudos_clasicos`, `transiciones` y `agudos_extendidos` (desde 50) pasan, en ese orden de preferencia, a «Carácter del sonido».
- `emojis` y `tonos_piel` pasan a «Emojis».
- `cifras_desde`, de 2 en adelante y con los números como cantidades, pasa a «Números largos, cifra a cifra» con ese límite.
- `pausas`, `pausa_frase` y `pausa_coma` pasan a milisegundos. Si no eran las naturales, «No acortar» pasa a «Personalizadas». Los modos que acortan no cambian.
- Lo que la app ya no ofrece se descarta.

Los ajustes se traducen una vez, al arrancar. Los perfiles y las copias de seguridad, cada vez que se leen. No hace falta marcar la versión: los ajustes de ahora tienen claves que antes no existían.

## Estructura del código

- `compilar_android.bat`: menú y órdenes de compilación.
- `settings.gradle.kts`, `build.gradle.kts`, `gradle.properties`: proyecto Gradle sin wrapper.
- `app/build.gradle.kts`: configuración de la app, versión leída de `..\Cargo.toml` y firma leída de `..\firma\firma.properties`.
- `app/src/main/AndroidManifest.xml`: el servicio de voz, las pantallas y las tres actividades que Android pide a un motor (`CHECK_TTS_DATA`, `INSTALL_TTS_DATA`, `GET_SAMPLE_TEXT`).
- `app/src/main/jniLibs/<abi>/libtiresias.so`: bibliotecas nativas compiladas. No van al repositorio.
- `app/src/main/java/es/tiresias/tts/`:
  - `motor/`
    - `Nativo.kt`: puente JNI. Sus funciones deben coincidir exactamente con las `Java_es_tiresias_tts_motor_Nativo_*` de `nucleo/src/android.rs`.
    - `Motor.kt`: envoltorio seguro. Hay un motor para el servicio y otro para la prueba de voz.
    - `Reproductor.kt`: la prueba de voz de la app, con su propia salida de audio.
  - `servicio/`
    - `ServicioTts.kt`: el `TextToSpeechService`. Idiomas, voces, síntesis en flujo, parada y marcas de palabra.
    - `ActividadesDelSistema.kt`: las tres actividades sin interfaz.
  - `datos/`
    - `Almacen.kt`: todos los ajustes, en almacenamiento protegido por dispositivo para el arranque directo.
    - `Catalogo.kt`: lee las listas de idiomas, voces y parámetros que da el motor.
    - `CodigosIdioma.kt`: conversión entre los códigos de Android (dos y tres letras) y los del motor.
    - `Escala.kt`: la escala de IBMTTS. Traduce los ajustes de la app a parámetros del motor y calcula la pausa final.
    - `Ordenes.kt`: velocidad y tono de cada petición y marcas de palabra.
    - `Presentacion.kt`: en qué grupo y con qué control se muestra cada parámetro.
    - `Migracion.kt`: traduce los ajustes, los perfiles y las copias de versiones anteriores.
    - `Perfil.kt`: perfiles, esquema de ajustes y copia de seguridad en JSON.
    - `Diccionario.kt`: diccionario de pronunciación.
  - `interfaz/`: pantalla principal, pantallas de ajustes, diccionario, perfiles, ayuda y «Acerca de».
  - `accesibilidad/`: ayudantes para TalkBack: foco que vuelve al cerrar diálogos, deslizadores con valor y unidad, diálogos y espera con Cancelar.
- `app/src/main/res/values/` (español) y `values-en/` (inglés): todas las cadenas.
- `app/src/test/`: pruebas unitarias de la lógica pura.

## Cómo habla el servicio

- El sonido se entrega según se produce. El primer bloque sale en cuanto hay unos milisegundos de audio.
- `onStop` solo levanta una señal: la síntesis se corta en el bloque siguiente.
- La frecuencia de muestreo es la misma durante toda la frase.
- Un texto vacío termina bien, con `start` y `done`.
- La velocidad y el tono que pide Android se pasan al motor como órdenes relativas: 100 es normal y no genera ninguna orden. El motor admite de 20 a 600 por ciento de velocidad y de 25 a 400 de tono.
- Un carácter suelto, que es lo que TalkBack envía al leer letra a letra, lo nombra el motor aunque lleve órdenes de velocidad o de tono. No se le ponen marcas de palabra.
- El motor no añade silencio tras la última cláusula. Solo en los modos de pausas «No acortar» y «Personalizadas» el servicio entrega ese silencio, en trozos de 10 ms que una parada corta al momento.
- Con «Avisar de cada palabra a las aplicaciones» activado, el servicio pone marcas entre palabras y llama a `rangeStart`. Las aplicaciones lo reciben en `onRangeStart`.
- Cada idioma tiene una voz con su nombre, por ejemplo `es-ES`, que habla con la voz elegida en la app, y una por cada voz del motor, por ejemplo `es-ES-atlas`.

## Probar

- `compilar_android.bat pruebas` pasa las pruebas unitarias. Cubren la lógica pura: códigos de idioma, escala de IBMTTS (velocidad, valores absolutos, cambio de voz y pausas), ajustes que fijan varios parámetros, traducción de lo guardado con la 1.1.0, órdenes, marcas de palabra, diccionario, perfiles, copia de seguridad y presentación de los parámetros.
- `compilar_android.bat lint` revisa el código.
- No hay pruebas instrumentadas. Lo que solo se puede comprobar en un dispositivo, con TalkBack, está en la lista siguiente.

### Comprobaciones pendientes en un dispositivo con TalkBack

1. Tiresias TTS aparece en «Salida de texto a voz» y se puede elegir como motor preferido.
2. «Escuchar un ejemplo» de los ajustes de Android habla.
3. TalkBack habla con Tiresias, interrumpe al instante al deslizar y lee letra a letra.
4. La velocidad de TalkBack cambia la de la voz, también en valores muy altos. Con Android y TalkBack en 100 por ciento, suena igual que la prueba de voz de la app.
5. Con los valores iniciales suena como Eloquence en NVDA con esos mismos números, y las pausas son igual de cortas.
6. Al cambiar de voz, los cinco deslizadores de timbre se colocan en los valores de la voz nueva.
7. Tras reiniciar, TalkBack habla en la pantalla de bloqueo antes del primer desbloqueo.
8. En la app, cada deslizador es una sola parada, dice el valor con «por ciento» y cambia de 5 en 5 al deslizar o con las teclas de volumen. Las pausas dicen «milisegundos» y cambian de 50 en 50; el límite de cifras dice «cifras» y cambia de una en una.
9. Al cerrar un diálogo, el foco vuelve al control de partida.
10. Con la fuente al 200 % y en modo oscuro, nada se corta ni pierde contraste.
11. Importar y exportar el diccionario y la configuración con el selector de ficheros.
12. En «Ajustes avanzados de la voz», al cambiar una pausa el foco sigue en el deslizador y «Pausas» dice «Personalizadas». Lo mismo con el límite de cifras y «Lectura de números».
13. Al actualizar desde la 1.0.0, los ajustes y los perfiles se conservan traducidos.
14. Con el aviso de mayúsculas de TalkBack activado, se oye una sola vez al leer letra a letra.
