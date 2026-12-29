# Canto

Tiresias TTS puede cantar. Se le da una partitura escrita como texto, con una o varias voces, y devuelve un fichero WAV estéreo con todas las voces mezcladas. Este documento explica el formato de la partitura, da ejemplos y enseña a crear canciones propias.

English version: [docs/en/canto.md](../en/canto.md).

El canto está disponible en la herramienta de línea de órdenes y en la biblioteca de Rust (módulo `canto`). No está en la interfaz C, ni en el complemento de NVDA, ni en la aplicación de Android, ni en las voces para Windows, Linux y macOS.

## Cantar una partitura

```
tiresias-cli --cantar partitura.txt -o cancion.wav
```

Si no se indica el fichero de salida, se escribe `salida.wav`. El resultado es siempre estéreo, de 16 bits, a 44 100 Hz. Al terminar, la herramienta dice la duración. Si la partitura tiene un error, dice en qué línea está y qué falla, y no escribe nada.

## Formato de la partitura

La partitura es un fichero de texto en UTF-8. Se lee línea a línea.

### Comentarios y líneas vacías

Las líneas vacías se ignoran. Las líneas que empiezan por almohadilla son comentarios.

### Tempo

Una línea `tempo=` fija el tempo en negras por minuto:

```
tempo=96
```

El tempo inicial, si no se escribe, es 100. Se admite de 20 a 400. La línea puede repetirse para cambiar el tempo: el valor nuevo se aplica a las notas que se escriban a continuación, en cualquier parte.

### Partes

Cada voz de la canción es una parte. Una parte empieza con una línea `[parte]`, seguida de sus opciones, y contiene todas las líneas de notas que haya hasta la siguiente línea `[parte]`.

```
[parte] voz=manto idioma=es-ES volumen=80 pan=-30
```

Todas las partes empiezan a la vez, en el instante cero, y se mezclan. Para que una voz entre más tarde hay que escribirle silencios al principio.

Las opciones se escriben `clave=valor`, separadas por espacios. Son todas opcionales:

- `voz`: identificador de la voz. Si falta, la voz predeterminada, `tiresias`.
- `idioma`: código del idioma con el que se pronuncian las sílabas. Si falta, el predeterminado, `es-ES`.
- `volumen`: de 0 a 100. Si falta, 80. Se admite hasta 150.
- `pan`: posición en el estéreo, de −100 (izquierda) a 100 (derecha). Si falta, 0, el centro.
- `transporte`: semitonos que se suman a todas las notas de la parte, de −36 a 36. Un valor de −12 baja la parte una octava.
- `coro`: número de cantantes al unísono, de 1 a 8. Con más de uno, cada cantante va ligeramente desafinado, desplazado en el tiempo y repartido en el estéreo, para dar sensación de grupo.
- `vibrato`: profundidad del vibrato, de 0 a 100. Si falta, 50. Con 0 la nota es recta.
- Cualquier parámetro del motor por su clave, por ejemplo `brillo=70`, `soplo=10` o `claridad=80`. La lista está en [Parámetros y voces](parametros.md).

Una opción desconocida es un error.

### Notas

Cada nota se escribe como `altura/duración`, seguida de un espacio y de la sílaba que se canta en ella.

```
la3/1 Ho  si3/1 la
```

La altura es el nombre de la nota, una alteración opcional y el número de octava:

- Nombre: `do`, `re`, `mi`, `fa`, `sol`, `la`, `si`. También se admite la notación con letras: `c`, `d`, `e`, `f`, `g`, `a`, `b`.
- Alteración: `#` para el sostenido o `b` para el bemol, pegada al nombre. Por ejemplo, `do#4` y `sib3`.
- Octava: de 0 a 8. El `do4` es el do central y el `la4` es el la de 440 Hz.

Atención a la notación con letras: como `b` es también el signo del bemol, la nota si bemol se escribe `bb3` y la nota si natural, `b3`. Con los nombres `do`, `re`, `mi` no hay ambigüedad.

La duración se da en tiempos, con punto decimal:

- `1` es una negra.
- `0.5` es una corchea.
- `0.25` es una semicorchea.
- `2` es una blanca.
- `4` es una redonda.
- `1.5` es una negra con puntillo.

Se admite cualquier valor mayor que cero, hasta 64.

### Silencios

Un silencio se escribe con un guion en lugar de la altura, y no lleva sílaba:

```
-/1
```

### Sílabas

- La sílaba se escribe detrás de su nota. Se pronuncia con las reglas del idioma de la parte.
- Una sílaba terminada en guion se une a la siguiente para formar una palabra. Así cada sílaba se pronuncia como dentro de la palabra. Por ejemplo, `co-` seguido de `ro` suena «coro», con erre suave, y no «co» más «ro» con erre fuerte.
- Una sílaba que es solo un guion bajo, o una nota sin sílaba, mantiene la vocal anterior en la nota nueva. Sirve para los melismas, en los que una sílaba dura varias notas.
- Para que las sílabas unidas por guion se repartan bien entre las notas, el número de sílabas escritas debe coincidir con el número de vocales de la palabra. Si no coincide, cada sílaba se pronuncia por separado.
- Las mayúsculas y los signos de puntuación de las sílabas se ignoran.

Una palabra que es en sí misma una sola sílaba se escribe sin guion: `voz`, `es`, `y`.

### Barras de compás

La barra vertical, escrita suelta entre espacios, separa compases. Solo sirve para ordenar la partitura: el motor la ignora y no comprueba que los compases cuadren.

## Ejemplos

### Una escala a dos voces

Este ejemplo se ha probado con la versión 1.1.0 y produce 6,08 segundos de sonido.

```
# Una escala a dos voces.
tempo=100

[parte] voz=tiresias idioma=es-ES pan=-30
do4/1 do  re4/1 re  mi4/1 mi  fa4/1 fa  | sol4/1 sol  la4/1 la  si4/1 si  do5/2 do  -/1

[parte] voz=atlas idioma=es-ES pan=30 volumen=70
do3/2 do  mi3/2 mi  | sol3/2 sol  do3/3 do  -/1
```

### Una palabra repartida en varias notas

La palabra «comunidad» tiene cuatro sílabas y se canta en cuatro notas:

```
[parte] voz=manto
sol4/0.5 co- sol4/0.5 mu- la4/0.5 ni- do5/1.5 dad -/1
```

### Un melisma

La sílaba «la» se mantiene durante tres notas:

```
[parte] voz=dafne
do4/1 la re4/1 _ mi4/2 _
```

### Un coro

Tres cantantes al unísono, una octava por debajo de lo escrito, sin vibrato:

```
[parte] voz=atlas coro=3 transporte=-12 vibrato=0 volumen=60
do4/4 u | sol3/4 u | do4/4 u
```

## Cómo canta el motor

Estos detalles ayudan a escribir partituras que suenen bien:

- Las consonantes duran lo justo y las vocales llenan el resto de la nota. Las consonantes nunca ocupan más del 62 por ciento de una nota.
- Entre dos notas seguidas hay un ligado breve, de unos 45 milisegundos, del tono de una al de la otra.
- El vibrato entra poco a poco: empieza unos 160 milisegundos después del comienzo de la nota. En las notas cortas no llega a oírse.
- Cuando la nota es muy aguda, el primer formante de la vocal sube con ella, como hacen los cantantes, para que la voz no pierda fuerza.
- Al final de la mezcla el volumen se normaliza para que el pico quede cerca del máximo sin saturar.
- Cada voz conserva su timbre, pero la altura la pone la nota. Para que una voz masculina cante una melodía escrita en el registro femenino, bájela una octava con `transporte=-12`.

Las voces por formantes se entienden mejor al cantar en un registro medio. En notas muy agudas las vocales se parecen más entre sí.

## Crear canciones propias

### A mano

Para una canción corta basta con escribir la partitura directamente:

1. Decida el tempo y escriba la línea `tempo=`.
2. Escriba una línea `[parte]` para la melodía, con su voz.
3. Escriba la melodía nota a nota, cada una con su sílaba. Separe las palabras de varias sílabas con guiones.
4. Cántela y escuche el resultado.
5. Añada más partes para las segundas voces, el bajo o un coro.

Compruebe que todas las partes suman el mismo número de tiempos. El motor no lo comprueba: si una parte es más corta, simplemente termina antes.

### Con un programa

Para una canción larga, con estribillos que se repiten y varias voces, es más cómodo generar la partitura con un programa, por ejemplo un guion en Python. Estas ideas ayudan:

- Escribir cada frase como una lista de sílaba, nota y duración, y convertirla después en texto de partitura.
- Comprobar con una suma que cada frase tiene los tiempos que debe, antes de escribir el fichero.
- Reutilizar la misma frase en varias partes, transformando las notas. Por ejemplo, subir una tercera la melodía para crear la armonía.
- Generar el bajo y el colchón de voces a partir de la lista de acordes, en lugar de escribirlos a mano. El bajo puede cantar la fundamental y la quinta de cada acorde, y el colchón, la tercera y la quinta con la vocal «u».

El programa solo tiene que escribir un fichero de texto en UTF-8 con el formato de este documento.

### Consejos

- Empiece con una sola voz y con el vibrato a 0, para oír bien la afinación y la letra.
- Use `claridad=80` en la voz principal si la letra no se entiende.
- Dé a la voz principal más volumen que al acompañamiento. Por ejemplo, 85 para la voz principal y 20 para el colchón de voces.
- Reparta las voces en el estéreo con `pan` para que no se tapen.
- Para el acompañamiento funcionan bien las sílabas sencillas, como «dum», «ba» o la vocal «u».
- Si una palabra extranjera se canta mal, escríbala como suena.

## Errores frecuentes

- «hay notas antes de la primera línea [parte]»: falta la línea `[parte]` al principio.
- «la partitura no tiene ninguna línea [parte]»: el fichero no contiene ninguna parte.
- «no es una nota (altura/duración)»: hay una palabra donde se esperaba una nota. Suele ocurrir cuando se escriben dos sílabas seguidas para una sola nota.
- «altura no válida»: el nombre de la nota o la octava están mal escritos.
- «duración no válida» o «duración fuera de rango»: la duración no es un número, o no está entre 0 y 64.
- «no existe la voz» o «no existe el idioma»: revise los identificadores con `tiresias-cli --voces` y `tiresias-cli --idiomas`.
- «opción desconocida»: la clave de una opción de `[parte]` no es ninguna de las descritas ni un parámetro del motor.
