# Pruebas

Este documento explica cómo se prueba Tiresias TTS, qué cubre cada tipo de prueba, cuál es el estado real de las pruebas en la versión 1.3.9 y qué no se ha probado todavía.

English version: [docs/en/desarrollo/pruebas.md](../../en/desarrollo/pruebas.md).

## Resumen del estado

- Motor: tiene pruebas unitarias y de robustez automáticas. El resultado de la última ejecución está en [Resultado de la última ejecución](#resultado-de-la-última-ejecución).
- Inteligibilidad: se mide con un reconocedor de voz. Es una medida de ingeniería que no sustituye a la escucha de personas. Las cifras disponibles están en [Reconocedor de voz y desviación respecto a la referencia](#reconocedor-de-voz-y-desviación-respecto-a-la-referencia).
- Parecido con la voz de referencia: se mide con las herramientas de `pruebas/referencia`, que comparan lectura, duraciones, pausas y melodía frase a frase. Las cifras están en el mismo apartado.
- Complemento de NVDA: tiene 296 pruebas automáticas que se ejecutan fuera de NVDA, contra un NVDA simulado y la DLL real. Quienes han preparado esta documentación no lo han probado dentro de un NVDA real. El autor sí lo ha instalado en su NVDA y dice que le gusta cómo suena.
- Aplicación de Android: tiene 51 pruebas unitarias de la lógica. No tiene pruebas instrumentadas, y las comprobaciones en un dispositivo con TalkBack están pendientes.
- Voces para Windows, Linux y macOS: tienen 32 pruebas unitarias, y guiones que hablan con SAPI 5 y con Speech Dispatcher de verdad. Véase [Pruebas de las voces para Windows, Linux y macOS](#pruebas-de-las-voces-para-windows-linux-y-macos).
- No se han hecho pruebas con usuarios.

## Pruebas del motor

Se ejecutan con Cargo, desde la raíz del proyecto:

```
cargo test --release -p tiresias
```

O con el guion general:

```
compilar.bat pruebas
```

Hay estos grupos.

### Pruebas unitarias de cada idioma

Cada fichero de `nucleo/src/idiomas` tiene al final un módulo de pruebas. Comprueban las reglas de pronunciación, los cardinales y ordinales, las fechas, las horas, las monedas, las letras y las siglas, que los diccionarios internos estén ordenados y sean válidos, y que ninguna entrada rara provoque un fallo.

Dos de ellas, las que vuelcan transcripciones del catalán y del gallego para revisarlas a mano, están marcadas para no ejecutarse por defecto.

### Pruebas del español de principio a fin

El fichero `nucleo/tests/espanol.rs` comprueba, a través de la normalización completa, cómo se lee cada tipo de texto en español: números y cantidades, números enormes, modos de números, fechas y horas, monedas y unidades, ordinales y abreviaturas, siglas y compuestos, direcciones, puntuación y entonación, niveles de puntuación, caracteres sueltos, deletreo, emojis, la tabla de emojis, el diccionario del usuario, las órdenes dentro del texto, la variante americana y la pronunciación.

### Pruebas de lectura en los demás idiomas

- `nucleo/tests/lecturas.rs`: frases enteras en los idiomas con lectura aprendida. Comprueba las palabras que se escriben igual y se dicen de dos maneras, las formas débiles, los enlaces entre palabras, los compuestos con guion, las palabras con mayúsculas en medio, las siglas y las formas con apóstrofo del italiano y del francés.
- `nucleo/tests/numeros.rs`: números romanos, ordinales, letras sueltas, millares, duraciones, fechas en nombres de archivo, plurales de números en inglés, horas con caso en euskera y etiquetas SSML, en todos los idiomas.
- `nucleo/tests/abreviaturas.rs`: abreviaturas, días de la semana, horarios, coordenadas y grados en todos los idiomas.
- `nucleo/tests/lectura.rs`: los tres valores del parámetro `abreviaturas` (tal como está escrito, como la voz clásica y todo desarrollado) y la velocidad del deletreo.

### Pruebas de las pausas y los diálogos

El fichero `nucleo/tests/dialogos.rs` fija las pausas que deben salir dentro de la frase: la de la coma, la más breve ante una fórmula, un vocativo o quien habla, la que sigue a una interrogación interior, a unas comillas de cierre, a una raya, a un paréntesis o a unos puntos suspensivos, y la de los grupos de un teléfono. Los valores son los medidos en la voz de referencia en cada idioma.

### Pruebas de los ajustes y de la melodía

- `nucleo/tests/ajustes.rs`: todos los ajustes se pueden cambiar y se oyen. Cada parámetro, llevado a otro valor, cambia el sonido o el texto leído en la dirección esperada.
- `nucleo/tests/melodia.rs`: los niveles de tono de una frase española, los finales según el signo y el efecto del tono, la entonación y la velocidad.

### Pruebas del modelo acústico

El fichero `nucleo/tests/acustica.rs` comprueba que ningún fonema, voz ni velocidad produce parámetros inválidos y que el sonido sale con un nivel sensato: todos los fonemas en todos los contextos, los parámetros extremos, y el nivel y el determinismo.

### Pruebas de robustez

El fichero `nucleo/tests/robustez.rs` comprueba las propiedades que más importan a quien usa un lector de pantalla:

- Texto aleatorio en todos los idiomas: 400 rondas de texto hecho con trozos difíciles (emojis partidos, órdenes a medias, caracteres de control, otros alfabetos, cifras raras) y caracteres Unicode al azar. Ninguna entrada puede colgar ni tumbar el motor.
- Parámetros extremos: todos los parámetros en sus valores mínimo y máximo.
- Salida determinista: el mismo texto produce exactamente las mismas muestras.
- Sin silencio inicial ni final: el sonido empieza y termina sin silencios añadidos.
- Letra suelta completa: una sola letra suena entera.
- Cancelación inmediata: la síntesis se detiene en cuanto se pide.
- Marcas en orden y completas: todas las marcas de índice llegan, y en su orden.
- Frecuencias de muestreo: todas las admitidas funcionan.
- La velocidad cambia la duración.
- Interfaz C: las funciones de `capi.rs` responden como dice la cabecera.

### Resultado de la última ejecución

Ejecución del 30 de diciembre de 2026, en Windows 11, con Rust 1.92.0, con esta orden:

```
cargo test --release -p tiresias --no-fail-fast
```

Resultado: 292 pruebas en total: 290 superadas, ninguna fallida y 2 omitidas a propósito.

- Pruebas unitarias de la biblioteca: 168 superadas y 2 omitidas.
- `tests/abreviaturas.rs`: 10 superadas.
- `tests/acustica.rs`: 11 superadas.
- `tests/ajustes.rs`: 4 superadas.
- `tests/dialogos.rs`: 11 superadas.
- `tests/duraciones.rs`: 1 superada. Comprueba lo que dura cada sonido en miles de frases de once idiomas.
- `tests/espanol.rs`: 19 superadas.
- `tests/lectura.rs`: 5 superadas.
- `tests/lecturas.rs`: 31 superadas.
- `tests/melodia.rs`: 4 superadas.
- `tests/numeros.rs`: 15 superadas.
- `tests/robustez.rs`: 11 superadas.

Las dos pruebas omitidas son herramientas de desarrollo que se lanzan a mano.

Para comprobar el estado actual, ejecute la orden en su equipo.

## Medición de la inteligibilidad con un reconocedor de voz

### La idea

Si un reconocedor de voz automático entiende lo que dice Tiresias, es poco probable que haya un fonema roto o una regla de pronunciación equivocada. Y si deja de entender una palabra que antes entendía, algo se ha estropeado.

El guion `pruebas/inteligibilidad.py` hace esto:

1. Lee las frases de `pruebas/frases/<idioma>.txt`, una por línea.
2. Sintetiza cada frase con `tiresias-cli`.
3. La transcribe con el reconocedor `faster-whisper`, que funciona en el propio equipo.
4. Compara lo reconocido con lo esperado, palabra a palabra, sin mayúsculas, sin puntuación y sin tildes.
5. Cuenta los errores con la distancia de edición y da el porcentaje de palabras mal reconocidas.

### Preparación

Hace falta el entorno de pruebas, que se crea así:

```
compilar.bat entorno -ConPruebas
```

La primera medición descarga el modelo del reconocedor, para lo que hace falta conexión a Internet. Es la única parte del proyecto que usa la red, y solo en el equipo de desarrollo.

### Uso

La forma más corta, para el español de España:

```
compilar.bat medir
```

Con opciones:

```
entorno\python-pruebas\Scripts\python pruebas\inteligibilidad.py --idioma es-MX --voz manto --velocidad 70 --detalle
```

Opciones del guion:

- `--idioma`: código del idioma. Por defecto, `es-ES`.
- `--voz`: identificador de la voz. Por defecto, `tiresias`.
- `--velocidad`: valor del parámetro de velocidad.
- `--param CLAVE=VALOR`: fija un parámetro. Puede repetirse.
- `--modelo`: modelo del reconocedor. Por defecto, `small`.
- `--frases`: otro fichero de frases.
- `--detalle`: muestra todas las frases, no solo las que tienen errores.
- `--guardar`: carpeta donde conservar los WAV.
- `--referencia`: mide la voz de referencia opcional en lugar de Tiresias. Véase más abajo.

### El fichero de frases

Cada línea es una frase. Las líneas que empiezan por almohadilla son comentarios.

Para probar números y símbolos, la línea puede llevar, tras una barra vertical, lo que debe oírse. Si hay varias formas válidas, se separan con dos barras verticales:

```
Tengo 25 años. | Tengo 25 años. || Tengo veinticinco años.
```

Hay ficheros de frases para español, inglés, portugués, francés, italiano, alemán, catalán, gallego, euskera y finés.

### Cómo leer el resultado

Por cada frase con errores el guion escribe el número de errores, la frase esperada y lo que entendió el reconocedor. Al final escribe una línea con el total de errores, el total de palabras y el porcentaje.

### Límites del método

- El reconocedor no es una persona. Se apoya mucho en el contexto y perdona errores que una persona notaría, y a la vez comete errores propios que no son culpa de la voz.
- Parte del error es del reconocedor y de las frases. Por eso el guion `pruebas/estudio.py` permite medir también, con las mismas frases, un sintetizador externo instalado en el sistema: sirve para saber qué parte del error es propia.
- Los reconocedores están entrenados con voces humanas. Una voz por formantes les resulta más difícil que a una persona acostumbrada a ella.
- No mide lo que más importa a quien usa un lector de pantalla: la comodidad tras horas de uso, la comprensión a velocidades muy altas con entrenamiento y la sensación de respuesta.
- La cifra sirve para comparar un cambio con el estado anterior, no como nota absoluta de calidad.

### Cifras

Las cifras disponibles están al final de este documento, en [Reconocedor de voz y desviación respecto a la referencia](#reconocedor-de-voz-y-desviación-respecto-a-la-referencia). Quien haga mediciones nuevas debe anotar junto a ellas la versión, la voz, la velocidad, el modelo del reconocedor y el fichero de frases.

## Otras herramientas de medida

En la carpeta `pruebas` hay más guiones, todos para el desarrollo. Cada uno explica su uso en su comentario inicial.

- `pares.py`: prueba dirigida de sonidos concretos. Cada caso es una frase y una palabra objetivo, y se comprueba si el reconocedor oye esa palabra. Los casos están en `pruebas/casos`.
- `sonda.py`: obliga al reconocedor a seguir el texto correcto y anota la probabilidad que da a cada palabra. Señala las palabras más débiles con muchas menos frases.
- `estudio.py`: mide todos los idiomas a la vez y guarda un informe en JSON.
- `oir.py`: transcribe uno o varios WAV con el reconocedor.
- `analizar.py`: mide niveles, saturación y chasquidos de la señal en tramos de 10 milisegundos.
- `auditar.py`: sintetiza cada consonante entre vocales y cada vocal aislada, mide nivel, centro de gravedad espectral, duración y formantes, y compara cada medida con el intervalo esperado según la fonética acústica.
- `espectro.py`: mide el espectro por bandas de una consonante, para comparar fricativas.
- `medir.sh` y `medir_pares.sh`: atajos para compilar y medir desde un intérprete de Bash.

### La variable TIRESIAS_AJUSTES

Para afinar la voz sin recompilar, el motor lee al arrancar la variable de entorno `TIRESIAS_AJUSTES`, con pares de nombre y valor separados por comas, por ejemplo `Gh.af=58,R.dur=24`. Cada par sustituye un dato acústico de un fonema. Es una herramienta de desarrollo: en el uso normal la variable no existe y no tiene ningún efecto.

## Comparación con la voz de referencia

El objetivo del proyecto es una voz lo más parecida posible a Eloquence. Durante el desarrollo se usaron, siempre en local y solo como instrumento de medida, dos programas que la hacen sonar. Lo explica el fichero [NOTICE](../../../NOTICE): una compilación local del proyecto de código abierto OpenEVV y, para confirmar las medidas, la versión 6.1 de esa voz que carga Reloq-C. Con ellos se midió cómo lee, cuánto dura cada sonido, dónde hace las pausas y qué melodía pone, y con esas medidas se aprendieron las tablas propias de Tiresias. También se estudiaron sus reglas para entender el método, y se escribieron de nuevo.

Lo que conviene saber:

- La voz de referencia no forma parte del repositorio de Tiresias, ni se distribuye con él. Tiresias no incluye ni necesita ningún fichero de aquel motor.
- Es opcional. Todas las pruebas de este documento funcionan sin ella, salvo la opción `--referencia` y las herramientas de `pruebas/referencia`.
- Quien quiera repetir las comparaciones debe conseguir y compilar ese proyecto por su cuenta, respetando su licencia, y dejar el ejecutable en `entorno/referencia/bin/evv.exe`. El francés de Canadá y el finés se miden con una segunda compilación, en `entorno/referencia/bin_mas/evv.exe`; las herramientas eligen sola la que toca. La carpeta `entorno` está excluida del repositorio.

### Inteligibilidad de la referencia

Con la referencia en su sitio, la misma medición de inteligibilidad se puede hacer sobre ella:

```
entorno\python-pruebas\Scripts\python pruebas\inteligibilidad.py --idioma es-ES --referencia
```

La opción `--referencia` conoce los diez idiomas que habla esa voz: español de España y de México, inglés de Estados Unidos y del Reino Unido, alemán, francés de Francia y de Canadá, italiano, portugués de Brasil y finés.

El guion `pruebas/comprension.py` hace una medida más fina con el mismo reconocedor: en vez de contar palabras falladas, anota con qué seguridad reconoce cada palabra de unas frases gramaticales pero sin sentido, a varias velocidades, y compara a Tiresias con la referencia.

### Herramientas de la carpeta pruebas/referencia

La carpeta `pruebas/referencia` contiene las herramientas con las que se aprende cada idioma de la referencia y con las que se comprueba después, medida a medida. Están en Python 3 con `numpy`. Sus dos documentos son:

- [pruebas/referencia/LEEME.md](../../../pruebas/referencia/LEEME.md): qué es cada herramienta.
- [pruebas/referencia/AFINAR_IDIOMA.md](../../../pruebas/referencia/AFINAR_IDIOMA.md): el método para afinar un idioma, paso a paso.

Las que comprueban el resultado:

- `comparar_frases.py` y `comparar_cifras.py`: comparan cómo lee cada voz miles de frases, palabra por palabra, y cómo dice los números, las fechas y las horas.
- `ritmo.py`: compara la duración de cada sonido y de cada pausa, frase a frase, y da el error medio por segmento en milisegundos.
- `melodia.py`: mide cuánto se aparta la melodía, en semitonos, y con qué tono acaba cada frase.
- `medir_colas.py` y `medir_coletillas.py`: miden cuánto tarda la voz en apagarse ante cada signo y qué palabras acortan la pausa de una coma.

Las que miran un detalle:

- `desviacion.py`: ordena las palabras de un fichero de frases por lo que se desvían de la referencia y da la media. Compara, alineados en el tiempo, los tres primeros formantes y las amplitudes de voz, de fricación y de aspiración. Es la medida que se intenta bajar al afinar. Cero significaría parámetros idénticos.
- `seg.py`: muestra lo que hace la referencia, resumido por segmento.
- `quiebres.py`: muestra los puntos de quiebre de cada parámetro que la referencia entrega a su sintetizador.
- `lado.py`: pone lado a lado, cada 10 milisegundos, los parámetros de la referencia y los de Tiresias. Los de Tiresias salen de la opción `--cuadros` de la herramienta de línea de órdenes.
- `calibrar.py`: compara por clases de sonido el sintetizador de Tiresias con el de la referencia, alimentando ambos con los mismos parámetros.
- `comparar.py`: compara dos ficheros WAV por bandas de frecuencia.
- `duracion.py`: compara la duración total de las frases.

El método, en resumen: se mide en la referencia lo que hace con decenas de miles de frases, se aprenden de esas medidas árboles de decisión propios (lectura, fuerza de las palabras, sonidos, duraciones, melodía), se compila y se vuelve a medir con frases que no entraron en el aprendizaje. Un cambio solo se conserva si no empeora ningún idioma en ninguna de las medidas y no rompe las pruebas. No se copia ningún fichero de la referencia: se mide su salida.

El guion `pruebas/espectro.py` acepta además ficheros WAV ya hechos con la opción `--wav`, de modo que se puede medir con él cualquier grabación usada como referencia.

El objetivo de estas comparaciones es que Tiresias suene lo más parecido posible a esa voz. No es Eloquence: es un motor propio, con tablas propias aprendidas de ella, y las diferencias que quedan son las que dan las cifras del final de este documento.

## Pruebas del complemento de NVDA

Desde la carpeta `nvda`:

```
compilar_nvda.bat pruebas
```

Ejecuta con `pytest` las pruebas de la carpeta `nvda/pruebas`: el controlador del sintetizador, el envoltorio del motor, el panel de preferencias y el paquete generado. Se ejecutan fuera de NVDA, con un NVDA simulado (`nvda/pruebas/nvda_falso.py`) y la DLL real. Las pruebas del panel necesitan `wxPython`.

Resultado de la ejecución hecha para este documento, el 29 de diciembre de 2026: 234 pruebas, de las que 233 pasan y 1 se omite porque en el entorno de pruebas no está instalado el módulo `configobj`.

Estas pruebas no sustituyen a la prueba dentro de NVDA. Quienes han preparado esta documentación no han probado el complemento dentro de un NVDA real. El autor sí lo ha instalado en su NVDA y dice que le gusta cómo suena. La comprobación sistemática pendiente consiste en recorrer el uso normal: leer con flechas, deletrear, leer todo, cambiar de voz y de idioma, usar el anillo de ajustes, cambiar de sintetizador con las opciones abiertas, recorrer las pestañas de la categoría, y abrir el diccionario y los perfiles.

## Pruebas de la aplicación de Android

Desde la carpeta `android`:

```
compilar_android.bat pruebas
```

Ejecuta las pruebas unitarias de la lógica pura de la aplicación. La orden `compilar_android.bat lint` revisa además el código.

Según [android/README.md](../../../android/README.md), las pruebas unitarias cubren los códigos de idioma, la escala de IBMTTS (velocidad, valores absolutos, cambio de voz y pausas), los ajustes que fijan varios parámetros, la traducción de lo guardado con la versión 1.1.0, las órdenes, las marcas de palabra, el diccionario, los perfiles, la copia de seguridad y la presentación de los parámetros. El fichero de pruebas contiene 47. En la ejecución del 29 de diciembre de 2026 pasaron las 47.

No hay pruebas instrumentadas, y la aplicación no se ha probado en un dispositivo. El mismo documento trae la lista de comprobaciones pendientes con TalkBack: que Tiresias aparece como motor y habla, la interrupción al deslizar, la velocidad, que con los valores iniciales suena como Eloquence en NVDA con esos mismos números, el cambio de voz, el arranque en la pantalla de bloqueo, los deslizadores, el foco al cerrar diálogos, la fuente grande y el modo oscuro, y la importación y exportación.

## Pruebas de las voces para Windows, Linux y macOS

### Pruebas unitarias

Se ejecutan juntas, desde la raíz del proyecto. En Windows se pasan todas. Las de `tiresias-sapi` solo existen allí:

```
cargo test --release -p tiresias-comun -p tiresias-sapi -p tiresias-linux -p tiresias-apple
```

- `tiresias-comun`, 14 pruebas: lo que comparten las tres. Comprueban que el texto de fuera no puede dar órdenes al motor, que las marcas de palabra no cambian el sonido, la lectura del SSML, el fichero de ajustes, la velocidad pedida, y las opciones y sus letras de acceso.
- `tiresias-sapi`, 9 pruebas, una de ellas con la red y omitida: el actualizador (la firma del autor, las versiones y la descarga), los códigos de idioma, la selección de voces, los avisos de frase, palabra y marca, y callar, saltar frases y cambiar de velocidad a mitad.
- `tiresias-linux`, 7 pruebas: una conversación entera con el servicio, callar a mitad, la lista de voces, las órdenes raras, la voz y el idioma, los números del servicio, y las letras y las teclas.
- `tiresias-apple`, 2 pruebas: las listas y los ajustes, y hablar y callar.

### Windows, a través de SAPI 5

`sapi/pruebas/probar_sapi.ps1` habla con las voces instaladas como lo haría cualquier programa y mide el sonido: velocidad, volumen, silencios, deletreo y texto vacío. Hay que ejecutarlo dos veces, una con el PowerShell de 64 bits y otra con el de 32, porque cada uno usa una DLL distinta. Con la opción `-Usuario` prueba las voces que da de alta el ejemplo `registrar_usuario`, sin permiso de administrador.

`sapi/pruebas/probar_instalador.ps1` recibe la ruta del instalador. Instala las voces, pasa el guion anterior en 64 y en 32 bits, instala encima para comprobar que se conserva la selección, desinstala y mira que no queden restos. Es solo para el servidor de compilación: necesita permiso de administrador y cambia el equipo.

### Linux, a través de Speech Dispatcher

```
linux/paquete/probar.sh CARPETA
```

CARPETA es la que contiene `sd_tiresias`. El guion levanta un Speech Dispatcher aparte, que no suena ni toca el del equipo, y comprueba que el servicio encuentra el módulo, la lista de voces, la velocidad, una voz pedida por su nombre, el SSML y que se calla cuando se le pide.

### macOS

No hay un guion aparte. La integración continua valida la voz con `auval`, la herramienta de Apple, y abre la aplicación con la opción `--probar`, que busca las voces en el sistema y pide una frase. Este último paso puede fallar sin detener la compilación, porque macOS puede no ofrecer las voces de una aplicación sin certificado de Apple.

## Pruebas de aceptación pendientes

El documento de investigación del proyecto `adjuntos/valoraciones_tts_personas_ciegas.txt` propone una batería de pruebas de aceptación con usuarios: pulsar flechas deprisa en una lista, escribir y borrar, comprensión a varias velocidades, lectura de cantidades y direcciones, lectura de código, tiempo real de interrupción, dos horas de lectura continua, uso sin conexión, cambio de idioma, y auriculares y altavoz con ruido. Ninguna de ellas se ha hecho todavía con personas. Son el trabajo pendiente más importante antes de afirmar nada sobre la calidad de la voz en el uso real.

## Integración continua

El fichero `.github/workflows/ci.yml` se ejecuta en cada envío a la rama `main`, en cada petición de cambios y a mano. Tiene cuatro trabajos:

- Motor: pasa en Windows las pruebas del motor y las de `tiresias-comun`, `tiresias-sapi`, `tiresias-linux` y `tiresias-apple`.
- Windows, SAPI 5: compila para 64 y 32 bits, hace el instalador y pasa `probar_instalador.ps1`.
- Linux: hace los paquetes, instala el `.deb` y pasa `probar.sh`.
- macOS: compila la aplicación y valida la voz.

Los paquetes quedan como resultados de la ejecución. No publica nada. No compila el complemento de NVDA ni la aplicación de Android.

## Reconocedor de voz y desviación respecto a la referencia

Las cifras de este apartado las ha dado el equipo de desarrollo y se midieron el 2026-11-13, antes de la versión 1.2.0. No se han repetido para este documento, porque dependen del entorno de pruebas y de la voz de referencia.

### Reconocedor de voz

Medición con el reconocedor de voz (faster-whisper, modelo `small`, en CPU) sobre las frases de `pruebas/frases`, con la voz Tiresias a velocidad normal. La cifra es el porcentaje de palabras que el reconocedor no acierta. Incluye errores que son del propio reconocedor, por ejemplo escribir «9» donde la frase dice «nueve», así que solo sirve para comparar, no como medida absoluta.

- Español de España: Tiresias, 9,4 % de palabras no reconocidas (36 de 385). La voz de referencia, medida igual, 10,1 % (39 de 385).
- Inglés de Estados Unidos: Tiresias, 4,7 % (12 de 255). La voz de referencia, 2,0 %.

La cifra del inglés es anterior al afinado acústico del inglés y no se ha vuelto a medir después. Los demás idiomas no se han vuelto a medir con el motor acústico actual.

### Desviación respecto a la referencia

El guion `pruebas/referencia/desviacion.py` compara cuadro a cuadro los parámetros de Tiresias con los de la referencia. Cero significaría parámetros idénticos. Desviación media después del afinado, y la que había antes:

- Español: 0,054. Antes, 0,069.
- Italiano: 0,061. Antes, 0,139.
- Alemán: 0,064. Antes, 0,182.
- Portugués de Brasil: 0,073. Antes, 0,201, con una versión anterior de la medida.
- Inglés de Estados Unidos: 0,075. Antes, 0,205.
- Francés: 0,079. Antes, 0,182.

El catalán, el gallego, el euskera y el portugués de Portugal no tenían entonces voz de referencia y no se midieron así.

### Cómo leer estas cifras

- La desviación mide parecido de parámetros con la referencia, no calidad. Bajarla acerca el carácter de la voz al de los sintetizadores clásicos, pero no garantiza que una persona entienda mejor.
- El reconocedor mide si una máquina entiende las palabras. No mide la comodidad ni la comprensión a alta velocidad.
- Ninguna de las dos medidas sustituye a las pruebas con personas, que siguen pendientes.
