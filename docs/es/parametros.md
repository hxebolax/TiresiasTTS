# Parámetros y voces

Referencia de todos los parámetros numéricos del motor de Tiresias TTS, versión 1.3.8, y de sus voces. Los datos proceden de `nucleo/src/voces.rs` y de la salida de `tiresias-cli --parametros` y `tiresias-cli --voces`. Los efectos descritos proceden de la lectura del código de `nucleo/src/acustica.rs`, `nucleo/src/texto.rs`, `nucleo/src/motor.rs` y `nucleo/src/sintetizador.rs`.

English version: [docs/en/parametros.md](../en/parametros.md).

Para una explicación pensada para el uso diario, con los nombres que cada ajuste tiene en NVDA y en Android, véase el [Manual de usuario](manual.md#todos-los-ajustes-uno-a-uno).

## Normas generales

- Todos los parámetros son números enteros.
- Cada parámetro tiene un identificador numérico estable, que forma parte de la interfaz C, y una clave de texto, que se usa en la línea de órdenes y en las partituras de canto.
- Un valor fuera de rango no da error: se recorta al valor válido más próximo.
- Los identificadores van del 1 al 36. El 25 no existe. Hay, por tanto, 35 parámetros.
- Los cambios se aplican a la siguiente síntesis, no a la que está en curso.

Para fijar un parámetro desde la línea de órdenes:

```
tiresias-cli -p velocidad=70 -p brillo=60 "Texto de prueba."
```

Para listar los parámetros con su rango y su valor inicial:

```
tiresias-cli --parametros
```

## Parámetros de voz

### 1. velocidad

- Constante en C: `TRS_VELOCIDAD`.
- Rango: de 0 a 250. Valor inicial: 50.
- Efecto: multiplica el ritmo del habla. El multiplicador es la exponencial de 0,0202 por la diferencia entre el valor y 50. Por encima de 110 crece algo menos. Con 50 el ritmo es el normal, unas 176 palabras por minuto. Con 0, 0,36 veces. Con 100, 2,7 veces. Con 150, unas 7,2 veces. El multiplicador final, contando el acelerador y las órdenes dentro del texto, se limita a 12 veces, de modo que los valores por encima de 177 ya no aceleran más.
- Es la escala clásica de los sintetizadores de esta familia. El complemento de NVDA y la aplicación de Android no la enseñan tal cual: convierten su velocidad de 0 a 100 en los valores 40 a 156 de esta escala.
- La velocidad escala por igual la duración de todos los sonidos y de las pausas. Las transiciones entre sonidos se acortan en la misma proporción por encima del ritmo normal.

### 2. tono

- Constante en C: `TRS_TONO`.
- Rango: de 0 a 100. Valor inicial: 50.
- Efecto: desplaza el tono de base de la voz. Se suma al tono propio de la voz: tono efectivo = tono de la voz + (valor − 50), entre 0 y 100. Con 50 se usa el tono propio de la voz.

### 3. entonacion

- Constante en C: `TRS_ENTONACION`.
- Rango: de 0 a 100. Valor inicial: 50.
- Efecto: amplitud de los movimientos del tono. Se suma a la inflexión propia de la voz: inflexión efectiva = inflexión de la voz + (valor − 50), entre 0 y 100. Con una inflexión efectiva de 0 la voz es monótona. El resultado se multiplica por un factor propio del idioma.

### 4. volumen

- Constante en C: `TRS_VOLUMEN`.
- Rango: de 0 a 100. Valor inicial: 92.
- Efecto: ganancia general. Hasta 92 sigue la escala de los sintetizadores clásicos, para que el mismo número suene igual de fuerte: 80 son unos 6 decibelios menos que 92, y 50, unos 15 menos. De 92 a 100 sube 6 decibelios, el doble de amplitud. Con 0 calla del todo. A la salida hay un limitador suave que evita la saturación.

### 5. cabeza

- Constante en C: `TRS_CABEZA`.
- Rango: de 0 a 100. Valor inicial: 50.
- Efecto: tamaño de la cabeza. Se suma al de la voz: cabeza efectiva = cabeza de la voz + (valor − 50), entre 0 y 100. La diferencia de la cabeza efectiva con 50 escala todas las frecuencias de los formantes: medio punto porcentual por cada punto. Con más cabeza los formantes bajan y la voz suena más grande. Con menos, suben.

### 6. aspereza

- Constante en C: `TRS_ASPEREZA`.
- Rango: de 0 a 100. Valor inicial: 0.
- Efecto: se suma a la rugosidad de la voz. Aumenta la diplofonía (periodos glotales alternos más débiles y retrasados) y añade irregularidad ciclo a ciclo al periodo y a la amplitud.

### 7. soplo

- Constante en C: `TRS_SOPLO`.
- Rango: de 0 a 100. Valor inicial: 0.
- Efecto: se suma al soplo de la voz. Aumenta la inclinación espectral de la fuente y el ruido de aspiración que acompaña a la voz. Si la suma llega a 100, la voz se convierte en susurro: la sonoridad se sustituye por aspiración.

### 8. brillo

- Constante en C: `TRS_BRILLO`.
- Rango: de 0 a 100. Valor inicial: 50.
- Efecto: por debajo de 50 aumenta la inclinación espectral de la fuente y la voz pierde agudos. Por encima de 50 reduce esa inclinación, si la voz la tiene, y además aplica a la salida un realce de agudos proporcional al valor, que actúa en todas las voces.

### 9. pausas

- Constante en C: `TRS_PAUSAS`.
- Rango: de 0 a 100. Valor inicial: 50.
- Efecto: escala todas las pausas de puntuación. Con 50, factor 1. Con 100, factor 2. Con 0, sin pausas.

### 10. claridad

- Constante en C: `TRS_CLARIDAD`.
- Rango: de 0 a 100. Valor inicial: 50.
- Efecto: refuerzo de las consonantes. Con 100, las consonantes duran un 15 por ciento más y suben de nivel: 6 decibelios el roce de las fricativas, 10 la explosión de las oclusivas y 3 las nasales y líquidas. Con 0, duran un 15 por ciento menos y bajan hasta 6 decibelios. Los valores intermedios son proporcionales.

### 11. temblor

- Constante en C: `TRS_TEMBLOR`.
- Rango: de 0 a 100. Valor inicial: 50.
- Efecto: ondulación lenta y determinista del tono. Se suma al temblor de la voz: 50 no cambia nada, 100 añade una unidad y 0 quita una unidad. El resultado no baja de cero. En las voces sin temblor propio, los valores de 0 a 50 dan una voz totalmente estable.

### 28. tension

- Constante en C: `TRS_TENSION`.
- Rango: de 0 a 100. Valor inicial: 50.
- Efecto: tensión de la voz. Cambia el cociente de apertura de la glotis: con más tensión la glotis está abierta menos tiempo en cada ciclo y la voz suena más apretada. Con menos, más relajada.

### 24. enfasis

- Constante en C: `TRS_ENFASIS`.
- Rango: de 0 a 100. Valor inicial: 50.
- Efecto: realce de las sílabas tónicas. Alarga o acorta las vocales tónicas respecto a las demás.

### 33. preguntas

- Constante en C: `TRS_PREGUNTAS`.
- Rango: de 0 a 2. Valor inicial: 2.
- Efecto: entonación de las preguntas. Con 2, como en Reloq-C: en inglés de Estados Unidos y en alemán sube el final de todas, y los demás idiomas preguntan a su manera. Con 1, sube el final de todas en todos los idiomas. Con 0, la entonación original de cada idioma, también en inglés y en alemán: sube el final de las preguntas que se contestan con sí o no y baja el de las que empiezan por una palabra interrogativa y el de las que dan a elegir.

### 35. transiciones

- Constante en C: `TRS_TRANSICIONES`.
- Rango: 0 o 1. Valor inicial: 0.
- Efecto: cómo pasa la voz de unos valores a otros. Con 0, todos los valores del tracto y de la fuente se renuevan a la vez cada 5 milisegundos y se quedan quietos hasta la vez siguiente, como en las voces clásicas; solo los formantes tardan un tercio de milisegundo en saltar, para que no chasquen. Es así en español de España, catalán, gallego y euskera; en los demás idiomas se renuevan cada milisegundo, que es como lo hace la voz de referencia. Con 1, los valores se deslizan sin saltos.

## Parámetros de ritmo y pausas

### 12. acelerar

- Constante en C: `TRS_ACELERAR`.
- Rango: 0 o 1. Valor inicial: 0.
- Efecto: suma 60 puntos a la velocidad antes de calcular el multiplicador. Con velocidad 100 el ritmo llega a unas 8,7 veces el normal. El complemento de NVDA y la aplicación de Android no lo usan: su potenciador multiplica por 1,6 el valor de `velocidad`.

### 21. pausa_frase

- Constante en C: `TRS_PAUSA_FRASE`.
- Rango: de 0 a 300. Valor inicial: 50.
- Efecto: escala la pausa tras punto, interrogación y exclamación (397 milisegundos de base). El factor es el valor dividido entre 50: con 50, 1; con 100, 2; con 300, 6.

### 22. pausa_coma

- Constante en C: `TRS_PAUSA_COMA`.
- Rango: de 0 a 300. Valor inicial: 50.
- Efecto: escala, con el mismo factor, la pausa tras coma y puntos suspensivos (147 milisegundos de base), tras punto y coma (247) y tras dos puntos (397).

Las duraciones de base son a ritmo normal. La pausa real es la de base, multiplicada por el factor del parámetro y por el de `pausas`, y dividida entre el multiplicador de velocidad.

## Parámetros de sonido

### 17. frecuencia_muestreo

- Constante en C: `TRS_FRECUENCIA_MUESTREO`.
- Rango: de 8000 a 48000. Valor inicial: 22050.
- Efecto: frecuencia de muestreo del sonido que se entrega. Las admitidas son 8000, 11025, 16000, 22050, 24000, 32000, 44100 y 48000 Hz. Si se pide otra, se usa la admitida más próxima. La síntesis interna es siempre a 11 025 Hz. Desde los 16 000 Hz la voz gana unos 4 decibelios entre 3 y 5 kHz, y las fricativas, aire por encima de 5,5 kHz, como en Eloquence 6.1. Entre 22 050 y 48 000 Hz apenas hay diferencia.

### 29. agudos_clasicos

- Constante en C: `TRS_AGUDOS_CLASICOS`.
- Rango: 0 o 1. Valor inicial: 0.
- Efecto: sustituye el filtro sinc de la conversión de frecuencia por una repetición de muestras. Deja pasar las imágenes agudas de la señal y da un sonido más brillante y con más grano. No tiene efecto si la frecuencia de salida es 11 025 Hz.

### 31. agudos_extendidos

- Constante en C: `TRS_AGUDOS_EXTENDIDOS`.
- Rango: de 0 a 100. Valor inicial: 0.
- Efecto: añade agudos que la voz clásica no tiene. Realza la voz por encima de unos 3 kHz, hasta 3 decibelios, y refuerza y extiende hasta unos 9500 Hz el ruido propio de las fricativas y de las explosiones. Esa segunda parte necesita una frecuencia de salida de 16 000 Hz o más. Con 0, desde los 16 000 Hz la voz tiene ya la presencia y el aire de Eloquence 6.1 a esas frecuencias.

### 32. graves

- Constante en C: `TRS_GRAVES`.
- Rango: de 0 a 100. Valor inicial: 50.
- Efecto: filtro de graves por debajo de unos 260 Hz. Con 50 no actúa. Con 0 quita hasta 10 decibelios y con 100 añade hasta 6.

## Parámetros de lectura del texto

### 13. puntuacion

- Constante en C: `TRS_PUNTUACION`.
- Rango: de 0 a 3. Valor inicial: 1.
- Efecto: nivel de puntuación. 0 ninguna, 1 alguna, 2 la mayoría, 3 toda. La lista de signos de cada nivel está en el [Manual de usuario](manual.md#niveles-de-puntuación).

### 14. emojis

- Constante en C: `TRS_EMOJIS`.
- Rango: 0 o 1. Valor inicial: 1.
- Efecto: dice el nombre de los emojis. Con 0 se omiten.

### 20. tonos_piel

- Constante en C: `TRS_TONOS_PIEL`.
- Rango: 0 o 1. Valor inicial: 1.
- Efecto: dice el tono de piel de los emojis que lo llevan.

### 23. repeticiones

- Constante en C: `TRS_REPETICIONES`.
- Rango: 0 o 1. Valor inicial: 1.
- Efecto: agrupa los símbolos y emojis repetidos: dice el nombre una vez, el número y la palabra «veces».

### 15. numeros

- Constante en C: `TRS_NUMEROS`.
- Rango: de 0 a 2. Valor inicial: 0.
- Efecto: modo de lectura de los números enteros. 0 como cantidades, 1 cifra a cifra, 2 por pares. En el modo por pares, si el número de cifras es impar la primera va sola.

### 34. cifras_desde

- Constante en C: `TRS_CIFRAS_DESDE`.
- Rango: de 0 a 20. Valor inicial: 0.
- Efecto: los números con esa cantidad de cifras o más se dicen cifra a cifra, aunque `numeros` valga 0. Con 0, nunca. No afecta a los números escritos con separador de miles.

### 18. abreviaturas

- Constante en C: `TRS_ABREVIATURAS`.
- Rango: de 0 a 2. Valor inicial: 1.
- Efecto: cuánto se desarrolla lo que está escrito en corto.
    - Con 0, tal como está escrito: no se desarrollan abreviaturas, unidades, fechas, horas ni números romanos.
    - Con 1, como la voz clásica: se desarrolla lo corriente («km», «Dr.», fechas, horas, meses, días y números romanos) y se deletrea lo técnico («GB», «MHz», «W», «USD», «Ctrl», «RRHH»).
    - Con 2, todo desarrollado: también las unidades técnicas, los códigos de moneda, los nombres de las teclas, algunas siglas y los días de una letra, como «L-V».

### 27. siglas

- Constante en C: `TRS_SIGLAS`.
- Rango: 0 o 1. Valor inicial: 1.
- Efecto: deletrea las palabras en mayúsculas que el idioma considera impronunciables.

### 30. extranjerismos

- Constante en C: `TRS_EXTRANJERISMOS`.
- Rango: 0 o 1. Valor inicial: 1.
- Efecto: lee unas 650 palabras inglesas y marcas corrientes («YouTube», «software», «online») como se dicen en cada idioma. Con 0 se leen con las reglas de ortografía del idioma. No afecta al inglés. En español de España, además, decide la «sh» de «share» o «sushi»: con el ajuste activado tiene el sonido inglés, y desactivado suena como una «s».

## Parámetros de deletreo

### 36. velocidad_deletreo

- Constante en C: `TRS_VELOCIDAD_DELETREO`.
- Rango: de 25 a 200. Valor inicial: 100.
- Efecto: velocidad de las letras sueltas y del deletreo, en tanto por ciento de la velocidad de lectura. Con 50, las letras duran el doble. No cambia la lectura corriente.

### 19. deletreo_fonetico

- Constante en C: `TRS_DELETREO_FONETICO`.
- Rango: 0 o 1. Valor inicial: 0.
- Efecto: al deletrear usa un alfabeto de palabras («alfa», «bravo», «charlie») en lugar del nombre de las letras.

### 26. decir_mayuscula

- Constante en C: `TRS_DECIR_MAYUSCULA`.
- Rango: 0 o 1. Valor inicial: 0.
- Efecto: al deletrear dice la palabra «mayúscula», en el idioma que corresponda, antes de cada letra mayúscula.

### 16. mayusculas_tono

- Constante en C: `TRS_MAYUSCULAS_TONO`.
- Rango: de 0 a 100. Valor inicial: 0.
- Efecto: al deletrear sube el tono de las letras mayúsculas en ese tanto por ciento.

## Lista resumida

La misma información, en el orden de los identificadores, para consultarla deprisa. Cada línea da el identificador, la clave, el rango y el valor inicial.

- 1, `velocidad`, de 0 a 250, inicial 50.
- 2, `tono`, de 0 a 100, inicial 50.
- 3, `entonacion`, de 0 a 100, inicial 50.
- 4, `volumen`, de 0 a 100, inicial 92.
- 5, `cabeza`, de 0 a 100, inicial 50.
- 6, `aspereza`, de 0 a 100, inicial 0.
- 7, `soplo`, de 0 a 100, inicial 0.
- 8, `brillo`, de 0 a 100, inicial 50.
- 9, `pausas`, de 0 a 100, inicial 50.
- 10, `claridad`, de 0 a 100, inicial 50.
- 11, `temblor`, de 0 a 100, inicial 50.
- 12, `acelerar`, de 0 a 1, inicial 0.
- 13, `puntuacion`, de 0 a 3, inicial 1.
- 14, `emojis`, de 0 a 1, inicial 1.
- 15, `numeros`, de 0 a 2, inicial 0.
- 16, `mayusculas_tono`, de 0 a 100, inicial 0.
- 17, `frecuencia_muestreo`, de 8000 a 48000, inicial 22050.
- 18, `abreviaturas`, de 0 a 2, inicial 1.
- 19, `deletreo_fonetico`, de 0 a 1, inicial 0.
- 20, `tonos_piel`, de 0 a 1, inicial 1.
- 21, `pausa_frase`, de 0 a 300, inicial 50.
- 22, `pausa_coma`, de 0 a 300, inicial 50.
- 23, `repeticiones`, de 0 a 1, inicial 1.
- 24, `enfasis`, de 0 a 100, inicial 50.
- 26, `decir_mayuscula`, de 0 a 1, inicial 0.
- 27, `siglas`, de 0 a 1, inicial 1.
- 28, `tension`, de 0 a 100, inicial 50.
- 29, `agudos_clasicos`, de 0 a 1, inicial 0.
- 30, `extranjerismos`, de 0 a 1, inicial 1.
- 31, `agudos_extendidos`, de 0 a 100, inicial 0.
- 32, `graves`, de 0 a 100, inicial 50.
- 33, `preguntas`, de 0 a 2, inicial 2.
- 34, `cifras_desde`, de 0 a 20, inicial 0.
- 35, `transiciones`, de 0 a 1, inicial 0.
- 36, `velocidad_deletreo`, de 25 a 200, inicial 100.

## Ajustes que no son parámetros numéricos

Además de los parámetros, la configuración del motor tiene:

- La voz, que se elige por su identificador.
- El idioma, que se elige por su código.
- El diccionario de pronunciación del usuario.
- El modo carácter, que deletrea todo el texto.

En la interfaz C cada uno tiene su propia función. Véase [Interfaz C](api_c.md).

## Voces

Cada voz es un conjunto de rasgos fijos del hablante, en la misma escala de 0 a 100 que los parámetros. Los parámetros del usuario se combinan con ellos.

Los rasgos son:

- Tracto vocal: de hombre, de mujer o de niño. Decide cómo se transforman los formantes y el cociente de apertura de la glotis de partida.
- Cabeza: tamaño de la cabeza. 50 es el normal. Más es una voz más honda.
- Tono: tono de base. El valor 65 corresponde a unos 118 Hz y el 81, a unos 205 Hz.
- Inflexión: amplitud de la entonación. 0 es una voz monótona.
- Rugosidad: voz cascada.
- Soplo: voz velada. 100 es un susurro.
- Temblor: ondulación lenta del tono, de 0 a 1.

### tiresias

- Nombre: Tiresias. Es la voz predeterminada.
- Descripción: hombre adulto, voz clara y firme.
- Tracto de hombre, cabeza 50, tono 65, inflexión 30, rugosidad 0, soplo 0, temblor 0.

### manto

- Nombre: Manto.
- Descripción: mujer adulta.
- Tracto de mujer, cabeza 50, tono 81, inflexión 30, rugosidad 0, soplo 50, temblor 0.

### icaro

- Nombre: Ícaro.
- Descripción: niño.
- Tracto de niño, cabeza 22, tono 93, inflexión 35, rugosidad 0, soplo 0, temblor 0.

### atlas

- Nombre: Atlas.
- Descripción: hombre de voz grave y honda.
- Tracto de hombre, cabeza 86, tono 56, inflexión 47, rugosidad 0, soplo 0, temblor 0.

### orfeo

- Nombre: Orfeo.
- Descripción: hombre joven, algo más agudo.
- Tracto de hombre, cabeza 50, tono 69, inflexión 34, rugosidad 0, soplo 0, temblor 0.

### dafne

- Nombre: Dafne.
- Descripción: mujer joven, voz suave.
- Tracto de mujer, cabeza 56, tono 89, inflexión 35, rugosidad 0, soplo 40, temblor 0.

### hecuba

- Nombre: Hécuba.
- Descripción: mujer mayor.
- Tracto de mujer, cabeza 45, tono 68, inflexión 30, rugosidad 3, soplo 40, temblor 0.

### nestor

- Nombre: Néstor.
- Descripción: hombre mayor, voz cascada.
- Tracto de hombre, cabeza 30, tono 61, inflexión 44, rugosidad 18, soplo 20, temblor 0.

### eco

- Nombre: Eco.
- Descripción: voz susurrada, sin sonoridad.
- Tracto de hombre, cabeza 46, tono 65, inflexión 30, rugosidad 0, soplo 100, temblor 0.

### talos

- Nombre: Talos.
- Descripción: voz monótona de tono fijo, tipo robot.
- Tracto de hombre, cabeza 55, tono 62, inflexión 0, rugosidad 0, soplo 0, temblor 0.

## Cómo se combinan la voz y los parámetros

- Cabeza efectiva: la de la voz más el parámetro `cabeza` menos 50, entre 0 y 100.
- Tono efectivo: el de la voz más el parámetro `tono` menos 50, entre 0 y 100.
- Soplo efectivo: el de la voz más el parámetro `soplo`, con un máximo de 100.
- Rugosidad efectiva: la de la voz más el parámetro `aspereza`, con un máximo de 100.
- Temblor efectivo: el de la voz más la diferencia entre el parámetro `temblor` y 50, dividida entre 50, entre 0 y 2.
- Inflexión efectiva: la de la voz más el parámetro `entonacion` menos 50, entre 0 y 100. La amplitud de la entonación es esa inflexión dividida entre 30 y multiplicada por el factor del idioma.

Por eso, por ejemplo, la voz Eco susurra con cualquier valor del parámetro `soplo`, y la voz Talos es monótona mientras `entonacion` no pase de 50.

Como las sumas son exactas, un programa puede ofrecer valores absolutos, como hacen el complemento de NVDA y la aplicación de Android: para que el tono efectivo sea 65 con una voz cuyo tono es 81, fija `tono` en 50 + 65 − 81 = 34. Los rasgos de cada voz se leen con la función `trs_voz_rasgo` de la [Interfaz C](api_c.md).

Para añadir una voz nueva, véase [Arquitectura](arquitectura.md#cómo-se-añaden-voces).
