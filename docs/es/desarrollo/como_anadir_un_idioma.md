# Cómo añadir un idioma

Esta guía explica cómo añadir un idioma o una variante nueva al motor de Tiresias TTS. Está pensada para quien sabe programar en Rust y conoce bien la pronunciación del idioma que quiere añadir.

English version: [docs/en/desarrollo/como_anadir_un_idioma.md](../../en/desarrollo/como_anadir_un_idioma.md).

## Cómo están hechos los idiomas

El normalizador de texto, `nucleo/src/texto.rs`, es común a todos los idiomas. Reconoce números, fechas, horas, monedas, direcciones, siglas, emojis y signos, y solo pide a cada idioma lo que es propio de él.

Cada idioma es una estructura de Rust que implementa el rasgo `Idioma`, definido en `nucleo/src/idiomas/mod.rs`. Hay un fichero por idioma en la carpeta `nucleo/src/idiomas`. Un mismo fichero puede dar varias variantes: `es.rs` da todas las del español y `en.rs`, las dos del inglés.

Todos los idiomas comparten el mismo inventario de fonemas y el mismo modelo acústico. Un idioma nuevo no necesita grabaciones: con reglas ya habla. Para que suene tan bien como los demás, además se componen sus sonidos y su melodía, como se explica en el paso 3.

## Antes de empezar

Decida estas tres cosas:

- Si es un idioma nuevo o una variante de uno existente. Para una variante suele bastar con añadir una instancia más de la estructura que ya existe, con otras opciones. Así están hechos los dialectos del español, que comparten todas las reglas y solo cambian las banderas de la estructura `Dialecto`.
- Si el inventario de fonemas le basta. La lista está en el tipo `Fon` de `nucleo/src/fonemas.rs`. Si falta un sonido, lo más sencillo es usar el más parecido. Añadir un fonema nuevo exige darle datos acústicos y es un trabajo de afinación aparte.
- Cómo se obtiene la pronunciación. Si la ortografía es regular, como en español o en euskera, bastan reglas. Si no lo es, como en inglés, hará falta además un diccionario de excepciones escrito por usted.

Sobre la procedencia: todas las reglas y listas del proyecto están escritas para él. No copie reglas ni diccionarios de otros sintetizadores, ni datos con licencias incompatibles con la GPL. Véase el fichero [NOTICE](../../../NOTICE).

## Paso 1: crear el fichero del idioma

Cree `nucleo/src/idiomas/xx.rs`, donde `xx` es el código del idioma. Lo más práctico es partir del fichero del idioma más parecido. `eu.rs`, el del euskera, es el más corto y sirve como plantilla.

El fichero empieza con un comentario que explica cómo se obtiene la pronunciación y qué decisiones se han tomado. Los demás idiomas lo hacen y es la mejor documentación para quien venga después.

Defina la estructura y su instancia:

```rust
pub struct Occitano {
    codigo: &'static str,
    nombre: [&'static str; 2],
}

pub static OC_FR: Occitano = Occitano { codigo: "oc-FR", nombre: ["Occitano", "Occitan"] };
```

El nombre se da en español y en inglés, en ese orden.

## Paso 2: las palabras sueltas

El normalizador necesita unas cuantas palabras en cada idioma. Se dan en una estructura `Palabras`:

- `menos`: cómo se dice el signo menos ante un número.
- `decimal_dicho`: cómo se dice el separador decimal, por ejemplo «coma».
- `decimal`: el carácter separador decimal habitual.
- `miles`: el carácter separador de millares habitual.
- `punto`, `barra`, `dos_puntos`, `guion`, `por_ciento`: nombres de esos signos.
- `mayuscula`: la palabra que se dice ante una letra mayúscula al deletrear.
- `espacio`, `tabulador`, `nueva_linea`: nombres de esos caracteres.
- `simbolo`: nombre genérico para un carácter desconocido.
- `veces`: la palabra de las repeticiones, como en «guion cinco veces».
- `muestra`: una frase de muestra para las pantallas de configuración.

## Paso 3: implementar el rasgo Idioma

### Lo que es obligatorio

- `codigo`: el código BCP 47, por ejemplo «oc-FR».
- `nombre`: el nombre en español y en inglés.
- `palabras`: la estructura del paso anterior.
- `emojis`: la tabla de emojis. Véase el paso 4.
- `fonemas`: convierte una palabra en segmentos. Es el corazón del idioma.
- `atona`: dice si una palabra es átona, como los artículos, las preposiciones y los pronombres clíticos.
- `cardinal`: un número cardinal en letras.
- `letra`: el nombre de una letra al deletrear.
- `fecha`: una fecha completa en letras. Devuelve `None` si el día o el mes no son válidos.
- `hora`: una hora en letras.
- `moneda`: una cantidad de dinero en letras. Devuelve `None` si no conoce la moneda.

### Lo que es opcional

Si no se implementan, el rasgo da un comportamiento razonable:

- `rasgos`: rasgos fonéticos del idioma. Véase más abajo.
- `enlace`: ajustes entre dos palabras seguidas, como la liaison del francés o la asimilación de una nasal final.
- `interrogativa`: dice si una palabra abre una pregunta parcial, como «qué» o «who». Cambia la melodía de la pregunta.
- `fuerza`: la tabla que dice qué palabras pequeñas llevan acento en cada frase. Véase «Las plantillas y la melodía».
- `remata` y `rematar`: ajustes que necesitan la cláusula entera, como los enlaces del francés que dependen de lo que viene dos palabras más allá.
- `abre_con_fuerza`: palabras sin acento que, aun así, cuentan como fuertes al abrir lo que sigue a una pausa. Solo lo usa el inglés británico, donde la «p», la «t» y la «k» finales se apagan antes si lo que sigue empieza por una palabra átona.
- `cardinal_ante`: el cardinal en la forma que precede a un nombre, como «un», «veintiún» o «una».
- `unidad`: el nombre de una unidad de medida que sigue a un número, y si es femenina.
- `sigla`: decide si una palabra en mayúsculas se deletrea. Por defecto se usa una regla general.
- `ordinal` y `sufijo_ordinal`: el ordinal en letras y el reconocimiento del sufijo que lo marca, como «º», «st» o «er».
- `simbolo`: el nombre propio del idioma para un símbolo. Si devuelve `None`, se usa el de CLDR.
- `abreviatura`: la expansión de una abreviatura de una sola palabra, sin el punto final. Las de varias partes («p. ej.»), las que llevan barra («c/») y las que dependen de lo que tienen al lado («vol. 5») van en `nucleo/datos/abreviaturas.txt`, que explica cómo se escriben.
- `mes_primero`: si las fechas numéricas llevan el mes delante.
- `deletreo`: el alfabeto de deletreo por palabras. Por defecto, el radiofónico internacional.

### La función fonemas

Recibe una palabra en minúsculas, que solo contiene letras, apóstrofos o guiones interiores, y debe añadir sus segmentos a la lista de salida. No debe fallar nunca, sea cual sea la entrada: si no sabe qué hacer con una letra, lo correcto es ignorarla o aproximarla.

Cada segmento, de tipo `Seg`, tiene:

- `fon`: el fonema.
- `acento`: 0 átona, 1 acento principal, 2 acento secundario. Se pone en las vocales.
- `nasal`: vocal nasalizada.
- `largo`: sonido largo, como las geminadas italianas o las vocales largas alemanas.
- `ini_palabra`: lo rellena el normalizador.
- `contenido`: palabra de contenido. El normalizador lo desactiva en las palabras átonas.

Un esquema habitual, que siguen casi todos los idiomas del proyecto:

1. Buscar la palabra en el diccionario de excepciones, si lo hay.
2. Dividir en sílabas y decidir dónde cae el acento.
3. Convertir las letras en fonemas con reglas contextuales.
4. Aplicar los alófonos y los ajustes finales.

Para comprobar el resultado, la herramienta de línea de órdenes muestra la transcripción:

```
tiresias-cli -i oc-FR --fonemas "una frase de prueba"
```

### Los rasgos fonéticos

La función `rasgos` devuelve los valores que el modelo acústico usa para todo el idioma. Para empezar bastan dos:

- `aspirar`: las oclusivas sordas se aspiran ante vocal tónica, como en inglés y en alemán.
- `tonos`: la melodía aprendida que usa el idioma. Uno sin melodía propia toma la de otro parecido, como hace el gallego con la del español.

La estructura `Rasgos`, definida en `nucleo/src/acustica.rs`, tiene además estos campos, todos con un valor por omisión que es el del español:

- `ajuste`: una función que recibe cada fonema y puede cambiar sus datos acústicos para este idioma. Véase el apartado siguiente.
- `vot`: milisegundos de aspiración tras una oclusiva sorda, ante vocal tónica y ante vocal átona.
- `proporcion`: proporción de duración de las vocales tónicas, con acento secundario y átonas.
- `escala_dur`: factor general de duración de las vocales y de las consonantes.
- `final_tonica`: alargamiento de la vocal tónica final, en sílaba abierta, en monosílabo trabado y en sílaba trabada de una palabra más larga.
- `final_atona`: lo que se suma a la proporción de una vocal átona final.
- `final_consonante`: alargamiento de la consonante final ante pausa.
- `ante_sonora`: alargamiento de la vocal tónica cuando cierra la sílaba una consonante sonora.
- `deslizada_final`: proporción de duración de la semivocal tras vocal.
- `soplo_final` y `soplo_final_sonora`: milisegundos de soplo al soltar una oclusiva final, sorda o sonora.
- `ensordecer_final`: las fricativas sonoras pierden la voz ante pausa.
- `arco_sibilantes`: las sibilantes distintas de la ese también suben y bajan de nivel.
- `caida_final_fricativa`: decibelios que pierde una fricativa ante pausa.
- `inicio_neutro`: tras pausa, la consonante arranca de una posición neutra y va hacia la vocal.
- `cola_final`: milisegundos de la cola con que se apaga la voz al final.
- `adelanto` y `valle`: para un idioma que usa la melodía de un vecino. El primero dice cuántos sonidos antes que en él sube el tono en los acentos anteriores al último; el segundo, lo más que baja antes del último acento. Los usan el gallego y el euskera.

Se escribe solo lo que cambia y se deja el resto por omisión:

```rust
fn rasgos(&self) -> Rasgos {
    Rasgos { tonos: Some(&TONOS_ES), ajuste: Some(ajuste_oc), ..Rasgos::default() }
}
```

### El ajuste acústico del idioma

La función de ajuste tiene la forma `fn ajuste_oc(f: Fon, d: &mut DatosFon)`. Recibe un fonema y sus datos de la tabla común, y cambia los que hagan falta para el idioma. Los campos de `DatosFon` están en `nucleo/src/fonemas.rs`:

- En las vocales: `f`, los tres primeros formantes en sílaba tónica; `fa`, en sílaba átona; `ff`, el objetivo final si la vocal se mueve mientras suena (ceros si es fija); `av`, la amplitud; `dur` y `min`, la duración inherente y la mínima.
- En las consonantes: `f1`, el primer formante al llegar y al salir; `f2v` y `f3v`, el segundo y el tercer formante según la vocal vecina; `f4`, `f5` y los anchos de banda `b`; `tr` y `trs`, las transiciones; `coart`; `av`, `tl`, `af`, las ganancias `g` y `ab`; `fnz` y `tnz` en las nasales; `dur` y `min`.

El inglés, el alemán, el francés, el italiano y el portugués ya tienen su ajuste y sirven de ejemplo: `ajuste_it` en `it.rs` es el más corto.

Estos ajustes se afinaron midiendo contra una voz de referencia opcional, que no forma parte del repositorio. La guía paso a paso está en [pruebas/referencia/AFINAR_IDIOMA.md](../../../pruebas/referencia/AFINAR_IDIOMA.md) y la descripción de las herramientas, en [pruebas/referencia/LEEME.md](../../../pruebas/referencia/LEEME.md). Un idioma sin voz de referencia, como el gallego o el euskera, se afina de oído y con el reconocedor de voz.

Un aviso: si para un sonido del idioma reutiliza un fonema del inventario y le cambia los datos en el ajuste, la opción `--fonemas` mostrará el símbolo del fonema reutilizado, no el del sonido real. Así ocurre ya en alemán y en francés. Anótelo en el comentario inicial del fichero.

### Las plantillas y la melodía

Con las reglas generales un idioma se entiende, pero los once que tienen voz de referencia suenan mejor porque cada sonido cambia según los que lo rodean. Un idioma sin referencia puede llegar a lo mismo:

1. La melodía. Ponga en `tonos` la de un idioma de ritmo parecido y escriba `nucleo/datos/acentos_xx_XX.txt`, que dice de qué clase es cada palabra (nombre, verbo, preposición...). El catalán, el gallego y el euskera usan la del español.
2. Las duraciones y el sitio de las vocales. Si hay grabaciones libres de hablantes, `pruebas/referencia/nativas.py` las mide.
3. Los sonidos. `pruebas/referencia/donar_plantillas.py` toma cada sonido del idioma que mejor lo tiene, lo mueve a los formantes y las duraciones del nuevo y escribe `plantillas_xx_XX.bin`. Hay que darle una receta por fonema: las del catalán, el gallego, el euskera y el portugués de Portugal sirven de ejemplo.
4. La prueba. `pruebas/comprension.py` compara dos versiones de la voz con las mismas frases y dice cuál se entiende mejor. Quédese con lo que gane, aunque sea lo de las reglas generales: en catalán las vocales se quedaron con ellas.

Un idioma con voz de referencia tiene además su tabla de palabras pequeñas, `fuerza_xx_XX.bin`. `pruebas/referencia/comparar_frases.py --guardar` guarda cómo lee la referencia unas decenas de miles de frases, y `entrenar_fuerza.py` aprende de ellas cuándo lleva acento cada palabra pequeña. Los pasos están en `pruebas/referencia/LEEME.md`.

Hay dos tablas más, de texto y comunes a todos los idiomas, que se editan a mano. Cada una explica su formato en la cabecera:

- `nucleo/datos/colas.txt`: lo que tarda la voz en apagarse al final de cada frase según el idioma, el último sonido y el signo. La mide `pruebas/referencia/medir_colas.py`. Un idioma que no aparece en ella usa los valores generales.
- `nucleo/datos/coletillas.txt`: las fórmulas («¿verdad?», «por favor»), los vocativos y los verbos de decir ante los que la coma es más breve. Tiene un apartado por lengua. Las comprueba `pruebas/referencia/medir_coletillas.py`, y `nucleo/tests/dialogos.rs` fija las pausas que deben salir.

### Números, fechas, horas y monedas

El normalizador hace el reconocimiento y el idioma solo pone las palabras. Por ejemplo, ante «15,50 €» el normalizador llama a `moneda` con el signo del euro, el entero 15 y 50 céntimos.

`cardinal` debe funcionar con cualquier número de 64 bits sin signo. Las pruebas de robustez le pasarán números enormes.

Para ver cómo queda la lectura sin generar sonido:

```
tiresias-cli -i oc-FR --normalizar "El 12/11/2026 a las 10:30 cuesta 15,50 €."
```

## Paso 4: la tabla de emojis

Los nombres de los emojis y de los símbolos proceden de Unicode CLDR.

1. Añada el idioma al diccionario `IDIOMAS` de `herramientas/generar_emojis.py`. Una variante regional puede apoyarse en su idioma base y guardar solo las diferencias.
2. Ejecute el guion. Necesita los datos de CLDR. Véase [Compilación](../compilacion.md#emojis).
3. Compruebe que se ha creado `nucleo/datos/emojis_xx.tsv`.
4. Declare la tabla en `nucleo/src/idiomas/mod.rs` con la macro `tabla!`, como las demás.
5. Devuélvala desde la función `emojis` del idioma.

Si CLDR no tiene datos para el idioma, puede usar de momento la tabla de otro idioma.

## Paso 5: registrar el idioma

En `nucleo/src/idiomas/mod.rs`:

1. Añada la línea `pub mod xx;`.
2. Añada la instancia al final de la lista de la función `lista`. Siempre al final: los índices de los idiomas anteriores no deben cambiar, porque forman parte de la interfaz C.
3. Si hace falta, añada a la función `buscar` las reglas que asignan códigos parecidos a su idioma. Sin reglas, `buscar` ya encuentra el idioma por su código exacto y por su código de dos letras.

## Paso 6: pruebas

### Pruebas unitarias

Añada al final del fichero un módulo de pruebas, como los demás idiomas. Como mínimo:

- Palabras con cada regla de pronunciación.
- Cardinales, incluidos el cero, los números redondos y un número muy grande.
- Fechas, horas y monedas.
- Una prueba de que ninguna entrada rara provoca un fallo.

La prueba de robustez `texto_aleatorio_en_todos_los_idiomas`, de `nucleo/tests/robustez.rs`, recorre todos los idiomas de la lista, así que el idioma nuevo queda cubierto en cuanto se registra.

```
cargo test --release -p tiresias
```

### Prueba de inteligibilidad

Cree `pruebas/frases/xx.txt` con unas cuarenta frases variadas, una por línea, y mida con el reconocedor de voz:

```
entorno\python-pruebas\Scripts\python pruebas\inteligibilidad.py --idioma oc-FR --detalle
```

Los errores señalan las palabras que el reconocedor no entiende. Suelen delatar un fonema mal elegido o una regla equivocada. El método y sus límites se explican en [Pruebas](pruebas.md). El reconocedor debe conocer el idioma: en idiomas con pocos recursos sus propios errores serán muchos.

### Escuchar

Ninguna prueba automática sustituye al oído de una persona que hable el idioma. Antes de dar un idioma por bueno, pida a hablantes nativos que usan lector de pantalla que lo escuchen.

## Paso 7: el complemento de NVDA y la aplicación de Android

El complemento de NVDA y la aplicación de Android piden la lista de idiomas al motor, de modo que un idioma nuevo aparece en ellos sin cambiar su código.

Dos comprobaciones que conviene hacer:

- En Android, el sistema pide los idiomas con códigos de tres letras. La tabla de conversión está en `android/app/src/main/java/es/tiresias/tts/datos/CodigosIdioma.kt`. Compruebe que el código de tres letras de su idioma está en ella o en la tabla del sistema.
- En los dos, compruebe que la documentación que lista los idiomas queda al día.

## Paso 8: documentación

- Añada el idioma a [Idiomas y variantes](../idiomas.md), con sus rasgos y sus limitaciones conocidas, y a la traducción inglesa.
- Actualice la lista del `README.md` y del `README.en.md` con la salida de `tiresias-cli --idiomas`.
- Anote el cambio en `CHANGELOG.md`.

## Lista de comprobación

- El fichero del idioma tiene un comentario inicial que explica el método.
- `tiresias-cli --idiomas` muestra el idioma, al final de la lista.
- `tiresias-cli -i xx --fonemas` da transcripciones correctas para un texto variado.
- `tiresias-cli -i xx --normalizar` lee bien números, fechas, horas y monedas.
- Los emojis se leen en el idioma.
- `cargo test --release -p tiresias` pasa.
- Se ha medido la inteligibilidad y se han revisado los errores.
- Lo ha escuchado al menos una persona que habla el idioma.
- La documentación está al día en español y en inglés.
