# Comparación con una voz de referencia (opcional)

Estas herramientas sirven para afinar el motor comparándolo, medida a medida, con una voz de formantes de referencia. No son necesarias para compilar ni para usar Tiresias, y la voz de referencia NO forma parte de este repositorio.

La primera referencia que se usó durante el desarrollo es una compilación local del proyecto de código abierto OpenEVV, dejada en `entorno/referencia/bin/evv.exe` (la carpeta `entorno` no se sube al repositorio). El guion `compilar_referencia.sh` muestra cómo se compiló a partir de una copia de ese proyecto. Solo se usa como instrumento de medida: Tiresias no incluye ningún fichero suyo. Véase el fichero `NOTICE` de la raíz.

## Qué voz se mide

La referencia principal es Reloq-C 2.7.0, y OpenEVV queda para lo que Reloq-C no tiene o no deja medir. La variable `REFERENCIA` elige: `reloq` (lo que vale si no se dice nada) u `openevv`. Las dos se piden con el mismo código de idioma; Reloq-C añade el catalán, `0x140000,ca-ES`.

En `entorno/referencia/bin61` están los programas que miden Reloq-C, hechos con `compilar_evv61.sh`:

- `evv61.exe`: escribe los parámetros que recibe su sintetizador. Con `EVV61_PREGUNTAS=1` usa la entonación original de las preguntas, que en inglés y alemán baja al final en las que empiezan por palabra interrogativa; sin ella suben todas, como viene Reloq-C de fábrica.
- `fonemas61.exe`: escribe cómo lee cada línea de un fichero. Tarda mucho más por línea cuanto más largo es el fichero: conviene darle lotes de cincuenta líneas o menos. A `palabras.exe`, de OpenEVV, le pasa lo mismo.

`reloq_audio.py` saca el sonido final, para comparar el espectro y buscar chasquidos.

Dos diferencias que hay que tener en cuenta al comparar. Reloq-C renueva los valores cada 5 ms en español de España, griego, aragonés y catalán, y cada milisegundo en los demás idiomas. Y en francés habla en el tono 65, como en los otros, donde OpenEVV usa el 69.

Herramientas, todas en Python 3 con numpy:

- `quiebres.py texto`: muestra los puntos de quiebre de cada parámetro que la referencia entrega a su sintetizador.
- `seg.py texto`: lo mismo, resumido por segmento (fonema).
- `lado.py texto`: pone lado a lado, cada 10 ms, los parámetros de la referencia y los de Tiresias (`tiresias-cli --cuadros`). Con la variable `IDIOMA=0x10000,en-US` compara inglés.
- `calibrar.py texto...`: compara por clases de sonido (voz, fricativas) el sintetizador de Tiresias con el de la referencia, alimentando ambos con los mismos parámetros. Necesita `reproductor/main.rs` compilado.
- `comparar.py a.wav b.wav`: compara dos WAV por bandas de frecuencia.
- `duracion.py velocidad texto...`: compara la duración total de las frases midiendo el sonido (la velocidad es la de la escala clásica, 50 = normal, y se pasa igual a los dos motores).
- `ritmo.py [-s 50,104] [-v] [-c] [fichero | "frase"...]`: compara duraciones y ritmo segmento a segmento. Véase más abajo.
- `entonacion.py [-s velocidad] [-p tono] [-P inflexión] texto...`: escribe, cada 10 ms, el f0 de la referencia y el de Tiresias para un texto.
- `tonos.py [-s velocidad] [-p tono] [-P inflexión] texto...`: muestra los tonos con que la referencia construye la melodía de un texto. Véase «La melodía (f0)».
- `melodia.py [-s v] [-p t] [-P i] [-v] [-c corpus] [frase...]`: mide cuánto se aparta la melodía de Tiresias de la de la referencia. Véase «La melodía (f0)».

## Las tablas aprendidas

Desde la versión 1.1 casi todo lo que distingue un idioma de otro se aprende midiendo la voz de referencia y se guarda en `nucleo/datos`. Esos ficheros no llevan nada de la referencia: son árboles de decisión y medias que calculan estos guiones a partir de lo que ella dice y de los signos que escribe su programa de fonemas.

Otras herramientas, para casos concretos (cada una explica su uso en la cabecera):

- Frases para medir: `corpus_textos.py` (textos ya traducidos), `corpus_frecuencias.py` (las palabras más usadas), `corpus_lector.py` (lo que más dice un lector de pantalla), `corpus_cobertura.py` (todas las combinaciones de sonidos) y `corpus_sustituido.py` (las mismas frases con otras palabras).
- `auditar_fonemas.py`: en qué parámetro se aparta cada sonido, contexto por contexto.
- `hibridos.py`: qué parte de la voz (melodía, formantes, ruido, ritmo) se entiende peor que en la referencia.
- `unidades_leidas.py`: qué abreviaturas de medidas dice enteras la referencia y cuáles deletrea.
- `comunidad.py` y `palabras_cortas.py`: las lecturas corregidas por los usuarios de Eloquence y las palabras que parecen siglas.
- `tildes_mayusculas.py`: las palabras que se escriben con mayúscula y sin su tilde («Angel», «Etude»), en `nucleo/datos/tildes.txt`.

Todos los guiones leen tres variables: `IDIOMA=<código de la referencia>,<código de Tiresias>` (por ejemplo `0x20000,es-ES`), `TIRESIAS_CLI` con la ruta de `tiresias-cli.exe` y `PROCESOS` con cuántos trabajos lanzar a la vez. Cada uno explica su uso en la cabecera.

El orden importa, porque cada tabla se aprende con el motor que ya tiene las anteriores. Si se cambia una, hay que repetir las que vienen detrás.

1. La lectura, `lectura_<idioma>.bin`. `leer_referencia.py`, `leer_contextos.py` y `leer_debiles.py` guardan cómo lee la referencia el vocabulario, suelto y dentro de la frase. `entrenar_lectura.py` aprende de ahí las reglas que pasan de letras a sonidos. `comparar_fonemas.py` dice qué palabras siguen distintas.
2. La clase de cada palabra, `acentos_<idioma>.txt`. La escribe `clases_palabras.py` y la usan la melodía y la fuerza.
3. La fuerza de las palabras pequeñas, `fuerza_<idioma>.bin`. Véase el apartado siguiente.
4. Los sonidos y las duraciones, `plantillas_<idioma>.bin`. `medir_plantillas.py` mide cómo mueve la referencia cada parámetro en cada sonido y `entrenar_plantillas.py` lo aprende. Al aprender las duraciones solo se descartan los dos o tres valores más apartados de cada sonido: recortar una parte fija, por pequeña que sea, borra lo que la voz hace pocas veces, como alargar la vocal final ante una coma o en una pregunta («No, gracias»). Medir es lo lento (unos diez minutos por idioma con veinte mil frases). Solo se miden las palabras que las dos voces leen igual, y sus vecinas tampoco si la de al lado se lee distinto. Por eso hay que medir otra vez cuando cambia la lectura de palabras frecuentes, como al aprender qué palabras pequeñas van sin acento: `recontexto.py` pone al día el contexto de lo ya medido, pero no añade lo que se quedó fuera. Pasó con el finés: «on» se leía distinto el día de la medida, y ni ella ni sus vecinas tenían duración aprendida. Dos cosas más:
   - En los textos corrientes casi no hay frases de una o dos palabras, que son las que más oye quien usa un lector de pantalla («No.», «¿Y tú?», «Sí, claro»). `corpus_signos.py` las escribe con cada signo a partir de las palabras más frecuentes; se miden y se añaden a las demás al aprender. Aparta una de cada cinco palabras para comprobar después. Incluye el punto y coma y los dos puntos, porque ante ellos la referencia no alarga la vocal final como ante la coma. De sus frases de dos palabras al azar solo vale lo medido en la última palabra de cada cláusula (`corpus_signos.py` lo explica).
   - `corpus_cortas.py` hace lo mismo con frases cortas de verdad («ven aquí», «no lo sé», «guardar como»), que están en `pruebas/frases/cortas_<lengua>.txt`: lo que dura cada sonido en una frase corta depende de qué clase de palabras la forman, y eso no se aprende con palabras al azar. `corpus_siglas.py` escribe frases con siglas deletreadas y letras con números («la A3», «el DNI»).
   - Una frase medida que entra en el aprendizaje sale después casi exacta: menos de cuatro sonidos de cada diez mil se apartan 15 ms. Una que se queda fuera puede moverse unos milisegundos cada vez que se aprende de nuevo, y así se «estropea» lo que ayer estaba bien. Por eso se trabaja en dos pasos. Primero se aprende dejando fuera las frases de comprobación y se mira con `comparar_medidas.py` que el resultado mejora al anterior en todos los juegos de frases. Después, las tablas que se publican se aprenden otra vez con todo lo medido, comprobación incluida, menos un juego pequeño de frases generales que hace de testigo.
   - `medir_plantillas.py` pide las frases a la referencia de diez en diez, unidas en un solo texto, porque arrancarla es lo que más tarda. En francés de Canadá hay que medir cada frase sola (`LOTE=1`): allí la referencia alarga la primera vocal de «je», «ce», «que» o «le» cuando la frase va detrás de otra en el mismo texto, unas veces sí y otras no, y lo aprendido con esas medidas no valía para una frase suelta. En los otros nueve idiomas da lo mismo medir de una forma o de otra.
5. La cola con que se apaga la voz al acabar cada cláusula, `colas.txt`. `medir_colas.py --apuntar` mide cuánto dura en la referencia según el último sonido y el signo que cierra (punto, coma, pregunta, exclamación, dos puntos o punto y coma, suspensivos), y de paso compara la pausa que sigue a cada signo. Con `--medidas` guarda lo medido para no repetirlo.
6. Las pausas breves, `coletillas.txt`. Tras una coma la referencia calla 147 ms, pero mucho menos ante una fórmula («por favor»), un vocativo («señora») o quien habla («dijo Juan»). `medir_coletillas.py` le pregunta qué palabras acortan la pausa. Las listas van, por lengua, en `nucleo/datos/coletillas.txt`, y `nucleo/tests/dialogos.rs` fija las pausas que deben salir. La coletilla y lo que la precede duran y suenan de otra manera, así que entre las frases de los pasos 4 y 7 tiene que haber de ese tipo: el contexto de las plantillas y los rasgos de la melodía llevan una marca que las distingue.
7. La melodía, `tonos_<idioma>.bin`. `corpus_melodia.py` y `corpus_conversacion.py` escriben las frases, `medir_melodia.py` mide los tonos de la referencia y `entrenar_tonos.py` aprende. La variable `HOJAS` pone el tamaño máximo de los árboles. Solo se aprende de las cláusulas que las dos voces leen igual; `TOLERA` dice qué parte de las palabras puede leerse distinta. En catalán, donde la lectura es propia y casi toda cláusula larga tiene alguna diferencia, vale 0,4: sin eso solo quedaban las frases cortas.
8. La comprobación. `comparar_frases.py` y `comparar_cifras.py` para la lectura, `ritmo.py` y `comparar_medidas.py` para las duraciones, `melodia.py` para la melodía y `pruebas/comprension.py` para saber si se entiende igual de bien que la referencia. `comparar_medidas.py` compara el motor con unas medidas ya guardadas de frases que no entraron en el aprendizaje: no vuelve a llamar a la referencia, así que sirve para comparar varias versiones del motor en un momento, y no se equivoca al emparejar los sonidos largos del finés, como le pasa a `ritmo.py`. `ritmo.py` sigue haciendo falta para las pausas y las colas. Por último, `exportar_duraciones.py` guarda en `nucleo/tests/datos` lo que dura cada sonido de las frases de comprobación, y `nucleo/tests/duraciones.rs` falla si el motor se aparta de eso más que el día en que se guardó: quien cambie una regla o aprenda otra vez las tablas se entera de lo que mueve antes de publicar.
9. Las voces de mujer, de niño y de mayores. `comparar_voces.py` dice la misma frase con cada una en los dos motores y compara el sonido banda a banda.

El orden importa: primero la lectura, después la melodía y al final las duraciones. Lo que dura un sonido depende de qué palabras destacan, y eso lo decide la tabla de melodía. Si se cambia la melodía hay que pasar `recontexto.py` por las medidas de duración y aprenderlas otra vez; si no, las duraciones empeoran sin que nadie las haya tocado.

Los idiomas que ninguna referencia habla (gallego, euskera y portugués europeo) siguen otro camino: `nativas.py` mide grabaciones libres de hablantes, `donar_plantillas.py` compone sus plantillas con sonidos de los idiomas que sí tienen referencia y `entrenar_timbre.py` aprende de diccionarios libres si la «e» y la «o» son abiertas o cerradas.

El catalán está en medio. Reloq-C lo habla, así que sus sonidos, sus duraciones, su melodía y sus colas se miden allí; lo que solo tienen el valenciano y el balear se compone como en los otros tres:

    set IDIOMA=0x140000,ca-ES
    python medir_plantillas.py medidas.json 0 frases.txt
    python donar_plantillas.py ca-ES,ca-ES-valencia,ca-ES-balear ../../nucleo/datos/plantillas_ca_ES.bin ../frases/ca.txt --medidas medidas.json

Con `--medidas` manda lo medido, y solo se toma de otras lenguas el sonido del que hay menos de veinte ejemplos.

A las medidas hay que añadir las de `medir_atonas.py`, lo que duran «la», «el» o «que» dichas solas: las dos voces les ponen vocales distintas y el paso anterior las deja fuera.

### La fuerza de las palabras pequeñas

«No», «muy», «what», «is» o «être» llevan acento o no según la frase. Se aprende así:

    set IDIOMA=0x20000,es-ES
    python comparar_frases.py frases.txt -n 60000 --guardar lecturas.tsv
    python entrenar_fuerza.py es-ES lecturas.tsv ../../nucleo/datos/fuerza_es_ES.bin --nivel --probar otras.tsv
    cargo build --release
    python comparar_frases.py --lecturas lecturas.tsv,otras.tsv

El primer paso guarda cómo dice la referencia cada frase. Hacen falta decenas de miles, con las palabras pequeñas en todos sus sitios: textos de verdad y las frases de `corpus_conversacion.py`. También las de `corpus_pequenas.py`, frases cortas hechas casi solo de palabras pequeñas («how are you?», «this is it», «c'est ça»): son de las que más se oyen y en los textos apenas salen. Conviene repetirlas tres veces en el fichero para que pesen. El segundo ajusta un árbol por palabra y dice cuánto acierta con las frases de `--probar`, que no ha visto. El último compara todo otra vez sin volver a preguntar a la referencia.

Opciones de `entrenar_fuerza.py`:

- `--nivel`: cuenta el acento de frase y no el de la sílaba. Hace falta en español y en finés, donde la referencia marca una sílaba de «para» o «tämä» aunque las diga sin acento.
- `--comun`: un solo árbol para todas las palabras. Acierta más en alemán y en portugués, donde la fuerza depende más de la frase que de la palabra.
- `--inicio`: mira también si la palabra siguiente empieza por vocal y si hay un guion de por medio: el «la» de «prends-la» se acentúa y el de «prends la clé», no. Ayuda en francés.
- `--lejos n`: no distingue sitios a más de `n` palabras del principio o del final.
- `--excluir`: palabras que se quedan como están.

Las lecturas hay que compararlas con un motor sin la tabla que se va a sustituir (la de `fuerza_<idioma>.bin` vacía). Si no, se aprende a corregir una base que después ya no está. En francés de Canadá, además, Reloq-C marca con «0» el acento rebajado de una palabra llena («encore», «toujours»), y OpenEVV con «00».

`comprobar_sueltas.py` dice cuáles de esas palabras se leen distinto cuando van solas. La tabla no decide ahí: en el motor, una palabra que forma sola su cláusula lleva siempre la vocal entera.

La tabla nueva hay que declararla en `nucleo/src/fuerza.rs` y devolverla en `fuerza()` del idioma. Como cambia qué sílabas llevan acento, después hay que repetir los pasos 4 y 7.

## Duraciones y ritmo

La referencia entrega la duración de cada fonema (cada tramo «run» de `EVV_ARRAY_TAP`, contado desde que empieza la transición hacia él) y Tiresias la suya con `tiresias-cli --segmentos "texto"`: una línea por segmento con fonema, clase, acento, inicio y duración en ms, marca de comienzo de palabra, grupo, rasgos de contexto y ms que la vocal cede a la consonante siguiente; además, una línea `cola` (la voz que se apaga) y otra `pausa` por cláusula.

`ritmo.py` pone las dos listas lado a lado. Sin argumentos usa `pruebas/frases/ritmo_es.txt` (frases de lector de pantalla) a las velocidades 50 y 104:

    set TIRESIAS_CLI=D:\ruta\target\release\tiresias-cli.exe
    python ritmo.py                 # las 30 frases a velocidad 50 y 104
    python ritmo.py -s 70,140 -c    # otras velocidades, solo el cuadro por clases
    python ritmo.py -v "Aceptar, botón."   # alineación segmento a segmento (ref/mío)

Para cada velocidad imprime la duración total de cada frase en una y otra (con el error en %) y un cuadro por clase de segmento (vocal tónica, átona, ante pausa, oclusivas, fricativas, nasales, líquidas, erres, pausa de coma, de punto, cola final…): cuántos hay, duración media en la referencia y en Tiresias, diferencia media con signo y error absoluto medio. Las frases en que los dos motores no dan el mismo número de segmentos (por ejemplo las que llevan «ch», que la referencia entrega en dos tramos) cuentan para la duración total pero no para el cuadro. Meta: duración total dentro de ±3 % y menos de 10 ms de error medio por segmento.

Qué hace la referencia con la velocidad (medido): todo se acorta por el mismo factor, `exp(-(v - 50) · 0,0202)`: segmentos, transiciones de formantes, explosiones, colas y pausas (150 ms tras coma, 250 tras punto y coma, 400 tras punto y dos puntos, a velocidad 50). Solo hay redondeo a milisegundos y suelos de 3 o 4 ms por tramo, que hacen que por encima de 110 acelere algo menos que la fórmula (un 2 % a 120, un 4 % a 140, un 8 % a 170; `Ajustes::tempo` lo corrige) y que desde 200 todo quede en el mínimo; Tiresias no pasa de 12 veces el ritmo normal (velocidad 173). Ante coma, paréntesis, raya o puntos suspensivos la vocal final se alarga más (59 → 105 ms la átona) y la voz se apaga en 30 ms; ante punto, punto y coma o dos puntos la vocal no se alarga y la voz se apaga en 60 ms. Las diferencias de ritmo entre los dos motores son, por tanto, las mismas a cualquier velocidad, y lo que se afina a 50 vale para 104.

## La melodía (f0)

Los valores de velocidad, tono e inflexión de `entonacion.py`, `tonos.py` y `melodia.py` son los de la escala clásica de la referencia (velocidad 50, tono 65 e inflexión 30 son los de su primera voz). Para Tiresias se traducen así: `velocidad` igual, `tono = 50 + tono − 65` y `entonacion = 50 + inflexión − 30`.

### Cómo la construye la referencia

La referencia no dibuja una curva: inserta puntos (instante, nivel) y los une con rectas. El nivel es un número entero, en tantos por ciento de una «ventana» que depende de la voz:

- `P` es el tono de la voz en hercios (118,9 Hz para el tono 65) e `I` la inflexión (de 0 a 100);
- la ventana es `V = P · I / 100` y la base `B = P − 0,9 · V`;
- un punto de nivel `n` vale `B + n · V / 100`, y nunca menos de `P / 2`.

Con inflexión 0 la melodía es plana en `P`. La velocidad no cambia ningún nivel: solo acerca los puntos. La base baja unas tres décimas de hercio por sílaba (declinación), hasta un tope de 127 pasos de 1/2048 de logaritmo. Las demás voces siguen la misma cuenta con su propio tono e inflexión.

Los niveles del español de España, medidos con `tonos.py`:

- Arranque: 50 si la frase empieza por palabras átonas y, al acabar la primera sílaba, 100 (si la palabra es un monosílabo y sigue una consonante sorda) u 80. Si empieza por una palabra acentuada, el nivel del valle de su acento; 70 si esa palabra tiene dos o más sílabas antes de la tónica. El último tramo de una oración, tras una coma, arranca en 30 y 50 (70 y 50 si solo lleva un acento).
- Acentos anteriores al último: valle al empezar la sílaba tónica (y la anterior) y pico al acabar la palabra, cien puntos más arriba. El pico es 180 en el primer acento, 140 en los intermedios y 110 en el que precede al último (120 si además es el primero). Si la sílaba anterior también es tónica, el valle solo baja 50 puntos. En las exclamaciones los picos suben 40 puntos.
- Último acento: bajo (25 antes y dentro de la vocal tónica) en general; alto (50 y 70) cuando la frase enunciativa es una sola palabra acentuada («Aceptar», «botón»); ascendente (50 y 170) en las exclamaciones.
- Final (tono de frase y tono de linde): punto y dos puntos 0 y −40; coma 120 y 100; pregunta total 170 y 190; pregunta parcial 130 y 150; exclamación −10 y −50; puntos suspensivos 20 y 30; punto y coma, coma ante «y», «pero», «o»... e inciso entre paréntesis 20 y 0.
- No llevan acento tonal, aunque tengan acento léxico: las formas de «haber», los demostrativos y, salvo al principio de la frase, las de «ser» y «estar»; el primer numeral de cada pareja («dos mil», «treinta y dos»); la primera palabra de una pregunta total de dos palabras («¿Quiere continuar?»). «Muy», «según» y «uno» se comportan como átonas.

Tiresias dibuja la curva con estas mismas cuentas (`nucleo/src/melodia.rs`); qué tonos lleva cada frase se aprende por idioma (`nucleo/src/tonos.rs` y `entrenar_tonos.py`).

### `tonos.py`

Deshace la cuenta anterior y escribe, para cada punto de la referencia, el segmento en que cae y su nivel. Es la herramienta para averiguar qué hace la referencia con una frase concreta:

    python tonos.py "La casa es bonita."
    == La casa es bonita.
      _l°:50 a°:36 _k:120 A:78 s:100 a:41 _E:75 z:85 _bv:46 o:66 n:85 I:50 t:90 a:59 #Punto:460
      _l°+0/50=50  _k+28/120=100  A+0/78=80  a+33/41=180  o+45/66=25  I+12/50=25  a+17/59=0  a+58/59=-40  #Punto+460/460=-40

La primera línea son los segmentos con su duración en milisegundos (en mayúscula la vocal tónica, `_` ante el primer sonido de cada palabra, `°` tras los de las palabras átonas). En la segunda, `a+33/41=180` es un punto de nivel 180 a 33 ms del comienzo de una «a» que dura 41. Los nombres de los segmentos se piden a `tiresias-cli` con la variable de entorno `TIRESIAS_DEPURA_F0`, que le hace escribir en la salida de errores los segmentos de cada cláusula.

### `melodia.py`

Sin argumentos recorre `melodia_corpus.txt` (55 frases: enunciativas cortas y largas, comas, preguntas, exclamaciones, palabras sueltas y texto de interfaz) a velocidad 50 y 104, con tono 65 e inflexión 30 y 35, y da para cada condición:

- el error cuadrático medio del f0 en semitonos, como media de las frases y global;
- el sesgo medio (positivo si Tiresias suena más agudo);
- la diferencia media, en hercios, del f0 con que acaba la voz de cada frase, y cuántas acaban dentro de ±5 Hz.

Los cuadros de ambos motores se alinean en el tiempo (DTW) por los formantes y las amplitudes, no por el f0, de modo que las diferencias de duración no cuentan y las de melodía sí. Opciones: `-s`, `-p` y `-P` miden una sola condición; `-v` lista las frases de peor a mejor; `-c fichero` usa otro corpus (una frase por línea; sirven los de `pruebas/frases`); las frases también pueden darse en la línea de órdenes, detrás de las opciones. Con `IDIOMA=0x10000,en-US` mide otro idioma.

    python melodia.py
    python melodia.py -v -s 104 -P 35
    python melodia.py -c ../frases/es.txt -s 104 -P 35 -v

Cifras del corpus (error medio de las frases, antes y después de adoptar el modelo de tonos):

| Condición | Antes | Después | Finales dentro de ±5 Hz |
| --- | --- | --- | --- |
| velocidad 50, inflexión 30 | 1,54 st | 0,43 st | de 51 a 55 (de 55) |
| velocidad 50, inflexión 35 | 1,94 st | 0,52 st | de 42 a 55 (de 55) |
| velocidad 104, inflexión 30 | 1,57 st | 0,54 st | de 51 a 55 (de 55) |
| velocidad 104, inflexión 35 | 1,98 st | 0,65 st | de 42 a 55 (de 55) |

En las caídas rápidas (palabras sueltas como «sí» o «botón») la medida ronda 1 semitono aunque las dos curvas coincidan, porque unos milisegundos de diferencia en la duración bastan para separarlas. Meta: menos de 1 semitono de media y finales dentro de ±5 Hz.

`melodia_validacion.txt` es un segundo corpus (50 frases de lector de pantalla y de conversación) que no se usó para ajustar el modelo: `python melodia.py -c melodia_validacion.txt -s 104 -P 35` da 0,48 st de media y todos los finales dentro de ±5 Hz; `pruebas/frases/es.txt`, 0,56 st.
