# Arquitectura

Este documento explica cómo funciona por dentro el motor de Tiresias TTS, versión 1.3.7: sus capas, el camino que sigue un texto hasta convertirse en sonido, el modelo acústico, la entonación, las duraciones, la latencia y la cancelación. Todo lo que se afirma procede de la lectura del código de la carpeta `nucleo/src`.

English version: [docs/en/arquitectura.md](../en/arquitectura.md).

## Por qué formantes y no una voz neuronal

Tiresias es un sintetizador por formantes y reglas por decisión de diseño. La decisión se apoya en dos documentos de investigación del proyecto, que no forman parte del repositorio publicado:

- `adjuntos/valoraciones_tts_personas_ciegas.txt`, «Investigación: qué exige una persona ciega a una voz TTS».
- `adjuntos/Documentacion/investigacion_sintesis_para_ciegos.md`, «Informe técnico: sintetizador por formantes y reglas para usuarios ciegos».

Lo que esos documentos recogen, en resumen:

- Para quien usa un lector de pantalla de forma intensiva, la voz es ante todo una herramienta de acceso a la información. Los estudios que citan (entre ellos uno de Google presentado en Interspeech 2016 y una encuesta de NV Access sobre sintetizadores) sitúan la inteligibilidad, también a velocidades altas, y la rapidez de respuesta por delante de la naturalidad.
- La investigación sobre escucha rápida que citan (Moos y Trouvain; Stent, Syrdal y Mishra) indica que las personas ciegas con experiencia entienden el habla sintética a velocidades muy superiores a las de las personas videntes, y que en esas condiciones la síntesis por formantes se entiende bien.
- La voz debe empezar sin esperas, callarse en cuanto se le pide, decir siempre lo mismo de la misma manera, no comerse el primer ni el último sonido y funcionar con fragmentos de una sola letra.
- Una voz por formantes cumple esos requisitos con poco esfuerzo: calcula el sonido mucho más deprisa que el tiempo real, es determinista, gasta muy poca memoria y batería y no depende de la red.

Los mismos documentos advierten de que no debe darse por hecho que toda voz neuronal sea lenta ni que toda voz tradicional sea inteligible a gran velocidad, y de que las preferencias varían de una persona a otra. Las notas de importancia que proponen son una rúbrica de diseño, no resultados de una encuesta. Tiresias no demuestra que un enfoque sea mejor que otro: elige el que encaja con el uso para el que está pensado. Para la lectura recreativa de textos largos, la prioridad de cada persona puede ser otra.

## Principios de diseño

- Latencia mínima: el primer bloque de sonido sale cuanto antes y la síntesis se puede cancelar en cualquier momento.
- Determinismo: no hay nada aleatorio que cambie de una ejecución a otra. El único generador de números pseudoaleatorios, el del ruido, se reinicia con la misma semilla al empezar cada síntesis.
- Robustez: el analizador de texto es total. Cualquier secuencia de caracteres produce sonido o silencio, nunca un fallo.
- Sin dependencias: el núcleo solo usa la biblioteca estándar de Rust. La única dependencia externa es la caja `jni`, y solo al compilar para Android.
- Sin red, sin ficheros, sin telemetría: el núcleo no abre conexiones ni lee o escribe ficheros. Las tablas de emojis van dentro del propio binario.

## Capas del motor

El núcleo es una caja de Rust llamada `tiresias`, en la carpeta `nucleo`. Sus módulos, de abajo arriba:

- `sintetizador`: la fuente glotal y los filtros de formantes. Genera el sonido a partir de cuadros de parámetros.
- `fonemas`: el inventario de sonidos y sus objetivos acústicos generales.
- `plantillas`: cómo se mueve cada parámetro durante un sonido según los que tiene alrededor, y cuánto dura el sonido.
- `tonos` y `melodia`: la curva de entonación de cada cláusula.
- `acustica`: convierte una cláusula de fonemas en un plan de parámetros en el tiempo.
- `idiomas`: las reglas de cada idioma. Pronunciación, números, fechas, horas, monedas, abreviaturas y nombres de símbolos.
- `lectura`: de letras a sonidos, con árboles aprendidos, en las lenguas de ortografía irregular.
- `timbre`: si la «e» y la «o» tónicas son abiertas o cerradas, en catalán, gallego y portugués de Portugal.
- `extranjerismos`: cómo dice cada idioma las palabras inglesas y las marcas.
- `tipografia` y `letras`: letras decorativas, pegadas o de otros alfabetos, convertidas en las de siempre.
- `abreviaturas`: las abreviaturas de cada idioma y lo que tiene que ir al lado para que valgan.
- `cantidades`, `unidades`, `romanos`, `siglas` y `genero`: dinero, teléfonos, fechas, medidas, números romanos, siglas y concordancia de los números.
- `texto`: la normalización, común a todos los idiomas. Convierte el texto en cláusulas de fonemas.
- `voces`: las voces y los parámetros configurables.
- `motor`: lo une todo y entrega el sonido en bloques.
- `canto`: interpreta partituras con una o varias voces.
- `capi`: la interfaz en C para otros lenguajes.
- `android`: el puente JNI. Solo se compila para Android.

Alrededor del núcleo hay tres programas que lo usan:

- `cli`: la herramienta de línea de órdenes. Usa el núcleo como biblioteca de Rust.
- `nvda`: el complemento de NVDA, en Python. Carga `tiresias.dll` y usa la interfaz C.
- `android`: la aplicación de Android, en Kotlin. Carga `libtiresias.so` y usa el puente JNI.

## El camino de un texto hasta el sonido

Tomemos el texto «Hola, mundo.».

### Paso 1: análisis del texto

La función `texto::analizar` recorre el texto carácter a carácter y lo divide en cláusulas. Una cláusula es un grupo de palabras que termina en un signo de puntuación. Cada cláusula lleva:

- Sus segmentos: los fonemas, cada uno con su acento, con la marca de principio de palabra y con la indicación de si pertenece a una palabra de contenido o a una palabra átona.
- Su tonema: el tipo de final. Punto, coma, interrogación, interrogación parcial, exclamación, dos puntos, suspensivos o continuación sin frontera.
- La pausa que la sigue, en milisegundos a ritmo normal.
- Las marcas de índice que contenga.
- Los ajustes locales de tono, velocidad y volumen que hayan fijado las órdenes dentro del texto.
- Los rasgos fonéticos del idioma.

Durante el recorrido, el analizador reconoce números, fechas, horas, monedas, unidades, direcciones, abreviaturas, siglas, emojis y signos, y los convierte en palabras con ayuda del idioma. Cada palabra se pasa a la función `fonemas` del idioma, que la convierte en segmentos. El idioma puede además enlazar cada palabra con la anterior, por ejemplo para asimilar una nasal o sonorizar una ese.

Cuando la cláusula está completa, el analizador reparte la fuerza de las palabras pequeñas (`fuerza.rs`). «No», «muy», «what», «is», «être» o «è» llevan acento o no según la frase: en «No hay red» el «no» va acentuado y en «No se puede», no. Cada idioma con voz de referencia tiene una tabla pequeña de árboles de decisión, aprendida de cómo acentúa esa voz decenas de miles de frases. Los árboles miran las palabras vecinas, su clase, el sitio en la cláusula y el signo con que acaba.

Después el idioma puede rematar la cláusula entera con `Idioma::rematar`. El inglés decide ahí formas como «that» o «have to». El francés decide los enlaces y la «e» final que dependen de lo que viene dos palabras más allá: «il peut aussi venir» enlaza y «il peut aussi» no.

Nuestro texto produce dos cláusulas. Se pueden ver con la herramienta de línea de órdenes:

```
tiresias-cli --fonemas "Hola, mundo."
```

La salida es una línea por cláusula: la transcripción, el tonema y la pausa.

```
ˈola  [Coma, pausa 147 ms]
mˈundo  [Punto, pausa 0 ms]
```

La última cláusula de un texto no lleva pausa detrás. Así el lector de pantalla puede encadenar el texto siguiente sin esperar.

Si un texto sin puntuación supera los 600 segmentos, el analizador corta la cláusula para no acumular memoria ni retraso.

### Paso 2: plan acústico

Para cada cláusula, `acustica::Plan::nuevo` construye un plan: una pista por cada parámetro del sintetizador. Una pista es una lista de puntos unidos por tramos rectos. Hay 25 pistas: los cinco formantes y sus anchos de banda, las amplitudes de voz, aspiración y fricación, las seis ganancias de la rama paralela, el cero nasal, la inclinación espectral, la frecuencia fundamental, la apertura de la glotis, la diplofonía y el realce de las consonantes.

El plan se calcula en este orden:

1. El contexto de cada sonido: qué tiene a cada lado, dónde está el acento, qué lugar ocupa en la palabra y en la frase, y cuánto destaca su palabra.
2. La duración de cada sonido.
3. Los movimientos de los formantes, los anchos de banda y las fuentes, con las plantillas del idioma o, si no las hay para ese sonido, con las reglas generales.
4. El apagado final de la voz.
5. La curva de entonación.

### Paso 3: síntesis

El motor avanza por el plan a pasos de 5 milisegundos en español de España, catalán, gallego y euskera, y de 1 milisegundo en los demás idiomas. En cada paso pide al plan el cuadro de parámetros de ese instante y el sintetizador lo mantiene hasta el siguiente: los valores cambian a saltos, y solo los formantes se deslizan durante cuatro muestras para que el salto no se oiga como un chasquido. Así lo hacían las voces clásicas, y es lo que les da su ataque seco.

Con el parámetro `transiciones` a 1, los pasos son de 2,5 milisegundos y todos los valores se deslizan de un cuadro al siguiente. El sonido es algo más suave.

Al evaluar cada cuadro, el plan aplica la transformación de la voz: tipo de tracto vocal, tamaño de cabeza, inclinación espectral, aspiración añadida, diplofonía, susurro, claridad y ganancia.

### Paso 4: conversión de frecuencia y entrega

El sintetizador trabaja a 11 025 Hz. Un filtro sinc lleva el sonido a la frecuencia de salida y lo convierte a 16 bits con un limitador suave. Desde los 16 000 Hz de salida, la voz gana presencia entre 3 y 5 kHz y el ruido de las consonantes, una banda propia por encima de 5,5 kHz, calculada ya a la frecuencia de salida. El motor acumula las muestras en bloques de unos 10 milisegundos. La interfaz C los junta y los entrega de 50 en 50, para que un programa ocupado no deje al altavoz sin sonido. Calcular esos 50 milisegundos no lleva ni uno, así que la voz no empieza más tarde.

### Paso 5: pausa

Después de cada cláusula, salvo la última, el motor entrega su pausa como silencio explícito, también en bloques de 10 milisegundos, de modo que la pausa se puede cancelar igual que el habla. Tras la última cláusula de un texto no añade silencio: quien usa el motor decide qué viene después.

Lo que dura la pausa depende del signo: a velocidad normal, 147 milisegundos una coma, 247 un punto y coma y 397 un punto. Antes de la pausa la voz no se corta en seco: se apaga en una cola cuya duración depende del idioma, del último sonido y del signo (`colas.rs` y `nucleo/datos/colas.txt`).

Algunas comas son mucho más breves. Ante una coletilla («¿verdad?», «por favor»), ante un vocativo («Hola, Juan») o ante un inciso de quien habla («—dijo ella») la pausa baja a unos 48 o 33 milisegundos. El módulo `coletillas.rs` reconoce esos casos con las listas de cada idioma que hay en `nucleo/datos/coletillas.txt`: coletillas, verbos de decir, tratamientos y, en español, los pronombres que se pegan al verbo («díjole», «preguntándose»).

## El modelo acústico

### El sintetizador

Es un sintetizador fuente-filtro de la familia Klatt, escrito a partir de las ecuaciones publicadas por D. H. Klatt en 1980 y por Klatt y Klatt en 1990. Las referencias completas están en el fichero [NOTICE](../../NOTICE).

Sus elementos:

- Fuente sonora: la derivada del pulso glotal polinómico de Klatt. Se controla con el cociente de apertura de la glotis, la inclinación espectral (un filtro de paso bajo que atenúa hasta 35 decibelios a 3 kHz) y la diplofonía.
- Rejilla de muestras: al hablar, cada periodo glotal dura un número entero de muestras y el error se compensa en el periodo siguiente. Al cantar, los periodos son exactos para que la afinación sea precisa.
- Fuente de ruido: un generador pseudoaleatorio determinista. Alimenta la aspiración y la fricación. Mientras la glotis está cerrada, el ruido se reduce a la mitad.
- Rama en cascada: cinco resonadores de segundo orden en serie, uno por formante, precedidos de una pareja polo-cero nasal y otra traqueal. Por ella pasan la voz y la aspiración.
- Rama en paralelo: cinco resonadores con ganancias propias y signo alterno, más un paso directo. Por ella pasa el ruido de las fricativas y de las explosiones de las oclusivas.
- Salida: un filtro que quita la componente continua, el control de volumen, el realce de graves y de agudos, el conversor de frecuencia y el limitador.

Cada cuadro de parámetros contiene, en hercios y decibelios: la frecuencia fundamental, la amplitud de la voz, el cociente de apertura, la inclinación espectral, la diplofonía, las amplitudes de aspiración y de fricación, las frecuencias y los anchos de banda de los cinco formantes, los polos y ceros nasal y traqueal, las ganancias de la rama paralela y la ganancia general.

### Los fonemas

El inventario, en `fonemas.rs`, es común a todos los idiomas: vocales cardinales, abiertas, centrales, anteriores redondeadas y nasales; deslizadas; oclusivas; las aproximantes del español; fricativas; africadas; nasales; líquidas y varios tipos de erre; y dos silencios, la pausa y el golpe de glotis.

Cada fonema se describe con:

- Su clase articulatoria: vocal, deslizada, líquida, nasal, fricativa, aproximante, oclusiva, africada, percusiva, vibrante o silencio.
- En las vocales, los objetivos de los tres primeros formantes en sílaba tónica y en sílaba átona, y un segundo objetivo opcional hacia el que la vocal se mueve mientras suena.
- En las consonantes, el segundo y el tercer formante según la vocal vecina. Se dan para cinco vocales de referencia («u», «o», «a», «e», «i») y se interpolan para cualquier otra según su segundo formante.
- La duración de sus transiciones, cuánto arrastra a la vocal vecina hacia su lugar de articulación, sus amplitudes de voz y de ruido, las ganancias de la rama paralela, y su duración inherente y mínima.

Los valores corresponden a una voz masculina. Cada voz los transforma después. Según el fichero [NOTICE](../../NOTICE), parten de la literatura fonética y se afinaron midiendo y comparando con una voz de referencia, usada solo como instrumento de medida.

### Las plantillas

Una «g» no suena igual en «lago» que en «la gata», ni una «n» igual ante «t» que entre vocales. Las reglas generales describen cada clase de sonido; las plantillas las sustituyen por valores propios de cada contexto.

Cada fonema tiene un árbol de decisión para cada grupo de parámetros: formantes y nasalidad, anchos de banda, voz, ruido, y apertura de la glotis y voz quebrada. Otro árbol da lo que dura. Un árbol mira hasta 58 rasgos del contexto (los dos sonidos de cada lado, el acento, el sitio en la palabra y en la frase, la palabra que destaca, la entonación, si la cláusula es una coletilla, la duración) y llega a una hoja con los valores: a dónde va cada parámetro tras la transición, a media altura y al final, y cuándo se corta o arranca cada fuente.

Los datos de cada idioma están en `nucleo/datos/plantillas_<idioma>.bin`, dentro del programa. Los genera `pruebas/referencia/entrenar_plantillas.py` ajustando medidas de la salida de la voz de referencia; no se editan a mano. Un fonema sin árbol, un idioma sin plantillas y el canto siguen las reglas generales.

El catalán central se mide en Reloq-C, como los demás. El gallego, el euskera, el portugués de Portugal y lo propio de Valencia y Baleares no tienen voz de referencia. Sus plantillas las compone `pruebas/referencia/donar_plantillas.py`: toma de los idiomas medidos el sonido más parecido a cada uno de los suyos y lo mueve a los formantes y las duraciones medidos en grabaciones libres de hablantes nativos.

### Los rasgos de cada idioma

La función `rasgos` de cada idioma devuelve una estructura `Rasgos`, definida en `acustica.rs`, con lo que cambia de un idioma a otro:

- `plantillas` y `elegir`: las plantillas del idioma y cómo se elige la de cada sonido. En `elegir`, un idioma pone lo que quiere que suene mejor que en la voz de referencia.
- `tonos` y `sin_acentuar`: la melodía aprendida del idioma y cuántas sílabas tiene que haber entre dos palabras que destacan.
- `paso_ms`: cada cuántos milisegundos cambian los valores de la voz.
- `tono`: lo que la voz habla más aguda en ese idioma. En francés, algo más.
- `ajuste`: una función que recibe cada fonema y puede cambiar sus datos acústicos generales.
- `vocal_suelta` y `vocal_final`: lo que dura la vocal de una palabra de una sílaba dicha sola («web») y la última vocal átona de la frase («Alcántar»), cuando la regla medida vale más que la plantilla.
- `explosion_minima` y `pico_suelto`: lo menos que dura la explosión de «p», «t» y «k» con la voz rápida, y el tono más alto de una sílaba suelta.
- Una serie de valores para las reglas generales de duración y de fuentes: aspiración de las oclusivas, proporción de tónicas y átonas, alargamientos ante pausa, soplos finales y ensordecimientos. Solo intervienen en los sonidos sin plantilla y en el canto.

Una consecuencia que conviene conocer: en algunos idiomas, ciertas variantes de sonido usan internamente un fonema «prestado» del inventario, con otros datos acústicos. La opción `--fonemas` muestra en esos casos el símbolo del fonema prestado. Es una salida de diagnóstico.

### Objetivos dobles y transiciones

En las reglas generales, cada sonido aporta dos objetivos por formante. El primero se alcanza tras una transición de duración fija desde el sonido anterior. El segundo se alcanza al terminar el sonido. Lo que queda en medio absorbe la duración que le toque. La coarticulación es explícita: el principio de una vocal se desplaza hacia el lugar de articulación de la consonante anterior, y su final, hacia el de la siguiente.

Las plantillas siguen la misma idea con un punto más, el de media altura, y con los valores medidos para cada contexto.

### Las fuentes según la clase de sonido

- Vocales y deslizadas: voz con una ligera aspiración de acompañamiento.
- Oclusivas sordas: cierre en silencio y explosión de ruido al final. En los idiomas que las aspiran, como el inglés y el alemán, siguen unos milisegundos de aspiración antes de que empiece la voz de la vocal.
- Oclusivas sonoras: barra de sonoridad durante el cierre y explosión débil.
- Africadas: cierre seguido de un tramo de fricación.
- Fricativas: ruido por la rama paralela. Las sibilantes tienen forma de arco, más fuertes en el centro.
- Aproximantes, nasales y líquidas: voz continua, con el cero nasal en las nasales.
- Erre simple: un contacto breve. Tiene un tratamiento propio según su posición: entre vocales, tras consonante, al final de sílaba y al final de palabra. Erre múltiple: varios contactos de unos 20 milisegundos separados por aperturas.

### Las voces

Una voz no es un juego de datos distinto, sino una transformación:

- El tipo de tracto vocal (hombre, mujer o niño) decide cómo se escalan los formantes. En los tractos de mujer y de niño los formantes no suben todos en la misma proporción, se ensanchan sus anchos de banda, la voz va algo más fuerte y el ruido de las consonantes, entre 6 y 8 dB más flojo. El cuarto y el quinto formante tienen un tope y no pasan de él por pequeña que sea la cabeza. Estas leyes se han medido en Reloq-C.
- El tamaño de cabeza escala todos los formantes. En una cabeza pequeña (hasta 25 en una voz de hombre y hasta 35 en una de mujer) el quinto formante no cabe en la banda y la voz se queda con cuatro. Un tracto de mujer con una cabeza menor de 30 da la voz de niño.
- El brillo por encima de su valor neutro aplica un realce de agudos a la salida.
- El soplo aumenta la inclinación espectral y la aspiración de las vocales, y quita fuerza al aire de las consonantes para que no las tape. Al máximo convierte la voz en susurro.
- La rugosidad añade diplofonía e irregularidad.
- El temblor añade una ondulación lenta del tono, hecha de tres senoides fijas.
- La tensión cambia el cociente de apertura de la glotis.

## Duraciones

La duración de cada sonido sale del árbol de duraciones de su idioma, que mira el mismo contexto que las plantillas: los sonidos vecinos, el acento, el número de sílabas, si la palabra es átona, si va ante pausa y con qué entonación.

Los sonidos sin árbol siguen reglas generales, con el enfoque de las reglas de Klatt de 1979 citadas en [NOTICE](../../NOTICE): una duración inherente, una mínima y un porcentaje entre ambas que suben o bajan el acento, la pausa y las consonantes vecinas. El canto tiene su propio reparto: las consonantes duran lo justo y las vocales llenan la nota.

Al final, todo se divide entre el multiplicador de velocidad. No hay un procesado posterior que comprima el sonido en el tiempo: la voz rápida se calcula directamente con duraciones más cortas, y el sonido, las transiciones y las pausas se acortan en la misma proporción. Los estudios sobre comprensión rápida que se consultaron dan ventaja a esa compresión uniforme frente a imitar cómo acelera una persona.

## Entonación

La melodía de una cláusula son unos pocos puntos unidos por rectas. Cada punto tiene un nivel, en tantos por ciento de una ventana que depende del tono y de la inflexión de la voz. Con inflexión 0 la melodía es plana. La velocidad no cambia los niveles: solo acerca los puntos.

El módulo `tonos` decide los puntos en tres pasos, con árboles aprendidos de la voz de referencia (`nucleo/datos/tonos_<idioma>.bin`):

1. Cuánto destaca cada palabra (nada, a medias o del todo) y con qué tipo de tono. Los árboles miran la clase de la palabra (nombre, verbo, artículo, preposición), las que tiene al lado y las sílabas que las separan. Las clases están en `nucleo/datos/acentos_<idioma>.txt`.
2. Qué figura dibuja cada zona: el arranque, cada acento y el acento final. Los árboles miran el sitio del acento, la entonación de la frase y los sonidos vecinos, y eligen una de las figuras del idioma.
3. En qué sonido cae cada punto. Se cuenta en sonidos y no en milisegundos, así que la figura se encoge con la frase al subir la velocidad.

En inglés, alemán, francés y portugués, los dos primeros pasos los deciden doce árboles por mayoría, que fallan menos que uno solo.

El catalán tiene la suya, aprendida de Reloq-C. El gallego y el euskera, sin referencia, usan la del español con dos cambios medidos en las grabaciones de hablantes nativos: el tono sube ya en la sílaba acentuada, y no en la siguiente, y baja menos entre una palabra y otra. En los tres, el fichero de clases, escrito a mano, dice a qué palabra española equivale cada una de las suyas. El portugués de Portugal usa la de Brasil, con menos palabras destacadas.

El final depende del tonema: punto, coma, pregunta de sí o no, pregunta con palabra interrogativa, exclamación, dos puntos, suspensivos o continuación sin frontera. El analizador decide si una pregunta es parcial mirando si alguna de sus primeras palabras es interrogativa en ese idioma. Una alternativa («¿té o café?») baja al final.

Con el parámetro `preguntas` a 1, todas las preguntas suben al final, también las que llevan palabra interrogativa.

Una palabra átona dicha sola, como «con» o «el», se pronuncia con acento, porque no tiene otra palabra en la que apoyarse.

## Latencia y cancelación

### Latencia

Lo que hace que el primer sonido salga pronto:

- No hay carga de datos al empezar a hablar. Las tablas de fonemas son constantes del programa. Las tablas de emojis se construyen la primera vez que hace falta buscar un emoji o un símbolo.
- El análisis del texto es un único recorrido.
- El plan acústico se calcula cláusula a cláusula, no para todo el texto.
- El primer bloque se entrega en cuanto hay unos 2,5 milisegundos de sonido.
- No hay silencio inicial: la primera muestra es ya el comienzo del primer sonido.

La orden `tiresias-cli --medir` mide el tiempo hasta el primer bloque y la velocidad de síntesis. En el equipo de desarrollo (Windows 11, Intel Core i9-12900K), el 13 de noviembre de 2026, doce ejecuciones repartidas a lo largo del día dieron un primer bloque entre 0,12 y 0,57 milisegundos, y unos 5 segundos de sonido en 4,5 a 9,2 milisegundos. Estas cifras dependen del equipo y miden solo el motor. La latencia que percibe el usuario incluye además al lector de pantalla y al sistema de sonido, que no se han medido.

### Cancelación

El motor tiene una señal de parada, una variable atómica que puede activarse desde cualquier hilo. La consulta antes de cada cláusula y antes de entregar cada bloque de sonido o de silencio. Además, la función que recibe el sonido puede devolver un valor que pide parar.

Como los bloques son de unos 10 milisegundos de sonido y se calculan cientos de veces más deprisa que el tiempo real, la síntesis se detiene casi en el acto. Cortar el sonido que ya se entregó al sistema de audio es tarea de quien usa el motor.

Al empezar cada síntesis se borra la memoria de los filtros, de modo que no queda rastro del texto anterior.

### Marcas de índice

Las marcas de índice que el lector de pantalla inserta en el texto se entregan en orden, intercaladas con el sonido: antes de avisar de una marca, el motor entrega todo el sonido anterior a ella. Las marcas que abren la cláusula siguiente se avisan antes de la pausa, para que el lector de pantalla no tenga que esperar al silencio de puntuación.

## Por qué 11 025 Hz internos

El código fija la frecuencia interna de síntesis en 11 025 Hz y lo justifica en una frase: es la arquitectura que hizo famosas a las voces clásicas de los lectores de pantalla. Lo que se deduce del código:

- A 11 025 Hz el sonido llega hasta 5512 Hz. Los cinco formantes de la cascada caben por debajo de ese límite: el cuarto y el quinto están, en reposo, en 3600 y 3900 Hz, y el sintetizador no admite formantes por encima de 5000 Hz.
- Esa banda contiene lo que hace inteligible el habla en un modelo de cinco formantes. Sintetizar a más frecuencia obligaría a añadir formantes superiores y a medir otra vez todos los sonidos.
- El coste de cálculo es proporcional a la frecuencia de muestreo. A 11 025 Hz el motor es muy barato, lo que ayuda a la latencia y al consumo en un teléfono.
- El carácter del sonido, que es parte del objetivo del proyecto, depende de esa frecuencia.

Para que la salida no suene a 11 kHz, el sonido se lleva después a la frecuencia pedida con un filtro sinc enventanado de 64 coeficientes y 128 fases, con una ventana de Kaiser. Ese filtro no inventa agudos por encima de 5,5 kHz: solo evita que aparezcan imágenes. El parámetro `agudos_clasicos` lo sustituye por una repetición de muestras, que deja pasar esas imágenes y da el brillo con grano de los sintetizadores antiguos. Lo que sí cambia desde los 16 000 Hz es el timbre: un estante agudo de 5,3 decibelios realza la voz por encima de unos 3 kHz y las consonantes llevan ruido propio por encima de 5,5 kHz. Los dos se han ajustado a lo que hace Reloq-C a cada frecuencia. El parámetro `agudos_extendidos` aumenta las dos cosas.

El canto usa siempre 44 100 Hz de salida, con la misma síntesis interna a 11 025 Hz.

## Cómo se añaden voces

Las voces están en la lista `VOCES` de `nucleo/src/voces.rs`. Para añadir una:

1. Añada una entrada nueva al final de la lista. No la ponga al principio: la primera voz es la predeterminada, y el orden es el que ven el complemento de NVDA y la aplicación de Android.
2. Dele un identificador en minúsculas y sin tildes, un nombre visible y una descripción breve en español y en inglés.
3. Elija el tipo de tracto: 0 hombre, 1 mujer, 2 niño.
4. Fije el tamaño de cabeza, el tono, la inflexión, la rugosidad, el soplo y el temblor. Puede tomar como punto de partida una voz parecida.
5. Compile y escuche la voz con frases variadas.

```
cargo build --release
```

```
target\release\tiresias-cli.exe -v identificador "Hola, soy una voz nueva."
```

Una forma cómoda de buscar los valores sin recompilar es partir de una voz existente y probar con los parámetros `cabeza`, `tono`, `entonacion`, `aspereza`, `soplo` y `temblor`, que se suman a los rasgos de la voz. La correspondencia exacta está en [Parámetros y voces](parametros.md#cómo-se-combinan-la-voz-y-los-parámetros).

No hace falta tocar nada más: la interfaz C, la herramienta de línea de órdenes y el canto enumeran las voces a partir de esa lista. El complemento de NVDA y la aplicación de Android también las piden al motor, pero conviene comprobar en su documentación si guardan textos propios para cada voz.

## Dónde está cada cosa

- `nucleo/src/sintetizador.rs`: resonadores, fuente glotal, conversor de frecuencia.
- `nucleo/src/fonemas.rs`: inventario y tablas acústicas.
- `nucleo/src/plantillas.rs`: movimiento y duración de cada sonido según su contexto.
- `nucleo/src/tonos.rs` y `nucleo/src/melodia.rs`: la melodía.
- `nucleo/src/acustica.rs`: el plan de parámetros, las reglas generales y la transformación de cada voz.
- `nucleo/src/texto.rs`: normalización, niveles de puntuación, órdenes dentro del texto, emojis y diccionario.
- `nucleo/src/abreviaturas.rs`, `cantidades.rs`, `unidades.rs`, `romanos.rs`, `siglas.rs`, `genero.rs`, `tipografia.rs` y `letras.rs`: la lectura de lo que no son palabras corrientes.
- `nucleo/src/lectura.rs`, `timbre.rs` y `extranjerismos.rs`: pronunciación aprendida y palabras de fuera.
- `nucleo/src/fuerza.rs`: qué palabras pequeñas llevan acento en cada frase.
- `nucleo/src/colas.rs`: cuánto tarda en apagarse la voz al final de cada cláusula, según el idioma, el último sonido y el signo que la cierra.
- `nucleo/src/coletillas.rs`: qué comas llevan una pausa breve porque lo que sigue es una coletilla, un vocativo o un inciso de quien habla.
- `nucleo/src/idiomas/`: un fichero por idioma y `mod.rs` con la interfaz común y la lista.
- `nucleo/src/voces.rs`: voces y parámetros.
- `nucleo/src/motor.rs`: bucle de síntesis, bloques, marcas y cancelación.
- `nucleo/src/canto.rs`: partituras.
- `nucleo/src/capi.rs` y `nucleo/include/tiresias.h`: interfaz C.
- `nucleo/src/android.rs`: puente JNI.
- `nucleo/datos/`: tablas de emojis de Unicode CLDR, plantillas, melodías, lecturas, vocales y clases de palabras de cada idioma, la tabla de palabras extranjeras, la de abreviaturas, la de colas y la de coletillas.
- `nucleo/tests/`: pruebas de integración.
