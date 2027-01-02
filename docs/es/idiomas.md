# Idiomas y variantes

Este documento describe los idiomas y variantes de Tiresias TTS, versión 1.3.8: sus códigos, sus rasgos de pronunciación, cómo leen los números, las fechas, el dinero y las abreviaturas, y sus limitaciones conocidas.

English version: [docs/en/idiomas.md](../en/idiomas.md).

Todo lo que se afirma procede del código de la carpeta `nucleo/src/idiomas` y de ejemplos obtenidos con la herramienta de línea de órdenes. Lo que no se ha podido comprobar se dice expresamente.

Los ejemplos de lectura se copian tal como los muestra la opción `--normalizar` de la herramienta: en minúsculas y, en los números, con las palabras separadas o unidas por un punto alto, aunque la ortografía del idioma las una o lleve mayúsculas. En francés, un número que se enlaza con la palabra siguiente aparece con una marca interna: «dix'v heures» es «dix heures» dicho con el enlace.

## Lo que conviene saber antes

- Hay 25 idiomas y variantes. Cualquier voz habla cualquiera de ellos.
- Once se han ajustado sonido a sonido con una voz de referencia, la voz clásica que usan muchas personas ciegas, tal como la da Reloq-C: español de España y de México, inglés de Estados Unidos y del Reino Unido, francés de Francia y de Canadá, alemán, italiano, portugués de Brasil, finés y catalán central. Las demás variantes del español comparten sonidos y melodía con las dos primeras.
- El gallego, el euskera y el portugués de Portugal no los habla esa voz, y al valenciano y al balear les faltan los sonidos que no comparten con el catalán central. Esos sonidos se han construido con los de las lenguas más próximas y con medidas de grabaciones libres de hablantes nativos. Véase [Cómo se ha hecho la voz de cada idioma](#cómo-se-ha-hecho-la-voz-de-cada-idioma).
- Ningún idioma ha sido validado todavía por un grupo de hablantes nativos. Durante el desarrollo se mide la inteligibilidad con un reconocedor de voz automático, que detecta errores gruesos pero no sustituye al oído de una persona. Véase [Pruebas](desarrollo/pruebas.md).

## Lista de idiomas

Lista obtenida con esta orden:

```
tiresias-cli --idiomas
```

El orden es el del motor. Los idiomas nuevos se añaden siempre al final.

- `es-ES`: español (España). Es el predeterminado.
- `es-MX`: español (México).
- `en-US`: inglés (Estados Unidos).
- `en-GB`: inglés (Reino Unido).
- `pt-BR`: portugués (Brasil).
- `pt-PT`: portugués (Portugal).
- `fr-FR`: francés.
- `it-IT`: italiano.
- `de-DE`: alemán.
- `ca-ES`: catalán.
- `gl-ES`: gallego.
- `es-ES-andaluz`: español (Andalucía).
- `es-IC`: español (Canarias).
- `es-US`: español (Estados Unidos).
- `es-AR`: español (Río de la Plata).
- `es-CO`: español (Colombia).
- `es-CU`: español (Caribe).
- `es-CL`: español (Chile).
- `es-PE`: español (Perú y Andes).
- `es-419`: español (Latinoamérica).
- `ca-ES-valencia`: catalán (valenciano).
- `ca-ES-balear`: catalán (balear).
- `eu-ES`: euskera.
- `fr-CA`: francés de Canadá.
- `fi-FI`: finés.

## Cómo se elige el idioma a partir de un código

El motor acepta códigos con guion o con guion bajo, en mayúsculas o en minúsculas. Si el código no coincide exactamente con uno de la lista, busca el más cercano:

- Un código de solo idioma elige la primera variante de ese idioma: «es» elige `es-ES`, «en» elige `en-US`, «pt» elige `pt-BR`, «fr» elige `fr-FR` y «ca» elige `ca-ES`.
- En español, cada país se asigna a la variante más próxima. Véase [Asignación de países](#asignación-de-países).
- En portugués, Brasil elige `pt-BR` y cualquier otro país, `pt-PT`.
- En francés, Canadá elige `fr-CA` y cualquier otro país, `fr-FR`.
- En inglés, Reino Unido, Australia, Nueva Zelanda, Irlanda, Sudáfrica e India eligen `en-GB`. Los demás, `en-US`.
- En catalán, los subcódigos «valencia» y «balear» eligen esas variantes.
- Si el idioma no existe en Tiresias, el código se rechaza. El complemento de NVDA y la aplicación de Android siguen entonces en el idioma configurado.

## Lo que es común a todos los idiomas

El reconocimiento de números, fechas, horas, dinero, medidas, abreviaturas, direcciones, siglas, símbolos y emojis lo hace una parte del motor común a todos los idiomas. Cada idioma pone las palabras y su manera de decirlas. Los ejemplos de esta sección son de `es-ES`.

### Números

- Cardinales, ordinales, decimales, negativos, fracciones y porcentajes: «-3,5 %» se lee «menos tres coma cinco por ciento» y «½ kg», «medio kilogramo».
- El separador de millares puede ser el del idioma o un espacio: «1.234,56» y «1 234,56».
- Intervalos: «3-4 días» se lee «tres a cuatro días».
- Números romanos cuando de verdad lo son: «el siglo XXI», «Felipe VI», «siglos XVI-XVIII» (que se lee «siglos dieciséis a dieciocho»).
- Teléfonos, por grupos: «912 345 678» se lee «novecientos doce trescientos cuarenta y cinco seiscientos setenta y ocho».
- Hay un ajuste para leer los números cifra a cifra, por parejas o solo a partir de cierto número de cifras. Véase [Parámetros](parametros.md).

### Fechas, días y horas

- Fechas con barras, guiones o puntos, y con el año delante. El orden de día y mes es el del idioma.
- Horas con y sin segundos, con «h», y en inglés con «am» y «pm».
- Horarios: «lun-vie 9:00-14:00» se lee «lunes a viernes de las nueve a las catorce». Lo entiende en los diez idiomas principales, con sus días abreviados: «Mon-Fri», «Mo-Fr», «lun-ven», «seg-sex», «dl-dv», «al-or», «ma-pe». Los días de una sola letra, como «L-V», solo se desarrollan con `abreviaturas` en 2.
- Duraciones: «2h 15min» se lee «dos horas quince minutos».

### Dinero y medidas

- Los signos del euro, el dólar, la libra y el yen, delante o detrás de la cantidad y con los céntimos dichos como en cada lengua.
- El real, «R$», y los demás signos compuestos, como «US$», se leen siempre con el nombre de la moneda. Los códigos, como «EUR» o «USD», solo con `abreviaturas` en 2; si no, se deletrean.
- Medidas con su nombre completo y en singular o plural según el número: «5 km/h, 20 °C y 3 m²» se lee «cinco kilómetros por hora, veinte grados centígrados y tres metros cuadrados». Las unidades técnicas se deletrean con el valor inicial, y con `abreviaturas` en 2 se leen con su nombre: «250 GB» es «doscientos cincuenta gigabytes».
- El signo «°» se entiende por lo que lo rodea: «5° piso» es «quinto piso»; «a 5° bajo cero», «a cinco grados bajo cero»; y «40° 26′ 46″ N», «cuarenta grados veintiséis minutos cuarenta y seis segundos norte».

### Abreviaturas

Hay una tabla propia con cerca de mil abreviaturas entre todos los idiomas: tratamientos, direcciones, libros y páginas, unidades sueltas, días y expresiones como «p. ej.» o «etc.». Cada una se lee según lo que la rodea:

- «Compró pan, leche, etc. Luego se fue.» se lee con la pausa de final de frase tras «etcétera». «Compró pan, etc. y se fue.», sin ella.
- «el Dr. Pérez» es «doctor»; «n° 5», «número cinco»; «JJ. OO.», «juegos olímpicos».
- Una abreviatura que también es una palabra solo se abrevia donde no puede ser la palabra.

Cuánto se desarrolla lo decide el parámetro `abreviaturas`, que en NVDA se llama «Lectura del texto»:

- 0, tal como está escrito: «5 km» se lee «cinco ka eme».
- 1, como la voz clásica. Es el valor inicial, y el de los ejemplos de este documento si no se dice otra cosa. Se desarrolla lo corriente y se deletrea lo técnico: «1 GB» se lee «uno ge be».
- 2, todo desarrollado: «1 GB» se lee «un gigabyte»; «10 USD», «diez dólares»; «Ctrl», «control», y «RRHH», «recursos humanos».

### Letras, símbolos y emojis

- Siglas: se leen seguidas las que se pueden leer, como «OTAN», y se deletrean las demás, como «NVDA» o «PDF».
- Direcciones de Internet y rutas de archivos, con cada símbolo por su nombre.
- Letras decoradas («𝐇𝐨𝐥𝐚»), superíndices, subíndices, ligaduras, letras de ancho completo y otras tipografías se leen como el texto que representan.
- Palabras de otros alfabetos, como el cirílico o el griego: se leen por su sonido aproximado en lugar de callarse. «Москва» se lee «moskva».
- Emojis, con los nombres de Unicode CLDR en cada idioma.

### Palabras extranjeras

Una lista propia de unas 650 palabras frecuentes en la tecnología, casi todas inglesas, dice cómo se pronuncian en cada idioma: «Bluetooth», «streaming» o «Facebook» en español suenan [blˈutuθ], [estɾˈimin] y [fˈejzβuk]. Se puede desactivar con el ajuste «Leer las palabras inglesas y las marcas como se dicen»; entonces se leen con las reglas del idioma. En español de España, además, decide la «sh» de «share» o «sushi»: con el ajuste activado tiene el sonido inglés, y desactivado suena como una «s».

## Cómo se ha hecho la voz de cada idioma

La voz clásica que muchas personas ciegas usan desde hace décadas ha servido de modelo. Se ha medido lo que hace, con miles de frases por idioma, y con esas medidas se han construido datos propios para el sintetizador de Tiresias. Son estas piezas:

- Los sonidos: a dónde va cada formante, cuánto ruido hay, cuándo empieza la voz y cómo cambia todo ello según los sonidos vecinos, el acento y el lugar en la frase.
- Las duraciones de cada sonido.
- La melodía: qué palabras destacan, qué figura hace el tono en cada una y cómo termina la frase.
- La lectura de las palabras, en los idiomas cuya ortografía no la dice: inglés, alemán, francés, italiano, portugués y finés. A lo aprendido se añaden reglas y listas propias, que corrigen lo que el modelo leía mal.

El catalán central se ha medido igual que los demás. Su lectura es propia, por reglas, porque distingue mejor las vocales abiertas y cerradas; de la voz de referencia salen los sonidos, las duraciones y la melodía.

El gallego, el euskera y el portugués de Portugal no tienen modelo, y al valenciano y al balear les falta en parte. Para ellos:

- Cada sonido parte del más parecido de las lenguas medidas. Por ejemplo, la «x» gallega y la vasca, de la «sh» inglesa.
- Los formantes de las vocales y las consonantes propias se han llevado a lo medido en grabaciones libres de hablantes nativos, del proyecto [OpenSLR](https://openslr.org): 69 para el catalán, 77 para el gallego y 76 para el euskera.
- La melodía es la aprendida de la lengua más próxima, con las terminaciones de las preguntas ajustadas a esas grabaciones y a los estudios de entonación publicados. En gallego y en euskera, además, el tono sube en la sílaba acentuada, como en las grabaciones, y no en la siguiente, como en español.

La velocidad, el tono, el volumen y los demás ajustes actúan igual en todos los idiomas.

### Cuánto se parece a la referencia

Medido frente a la voz de Reloq-C, con frases que no se usaron para aprender. Las duraciones son las de la versión 1.1.0; la melodía, la de la 1.3.0. Primero va lo que se aparta de media la duración de cada sonido, en milisegundos, y después lo que se aparta la melodía, en semitonos:

- Español de España: 0,42 ms y 0,20 semitonos.
- Español de México: 0,43 ms y 0,28 semitonos.
- Inglés de Estados Unidos: 0,57 ms y 0,39 semitonos.
- Inglés del Reino Unido: 0,53 ms y 0,45 semitonos.
- Alemán: 0,56 ms y 0,26 semitonos.
- Italiano: 0,47 ms y 0,18 semitonos.
- Francés de Francia: 0,84 ms y 0,46 semitonos.
- Francés de Canadá: 1,42 ms y 0,49 semitonos.
- Portugués de Brasil: 1,24 ms y 0,42 semitonos.
- Finés: 0,74 ms y 0,46 semitonos.
- Catalán central: 1,39 ms y 0,48 semitonos.

Las tablas que se publican se aprenden después también con esas frases de duración, salvo unas pocas que quedan de testigo, así que en ellas el error baja más. El nivel del sonido con la voz Tiresias, a 11 025 Hz, coincide con menos de 1 dB de diferencia en casi todas las bandas, descontando que la nuestra va unos 2 dB más baja. En las demás voces la diferencia media suele quedar también por debajo de 1 dB, y pasa algo de 2 en los agudos más altos de Ícaro.

Lo que más se aparta: la melodía del francés de Canadá, el catalán, el francés y el inglés británico, alrededor de medio semitono de media. Son medidas de ingeniería; ningún grupo de oyentes las ha comprobado.

## Español

Fichero: `nucleo/src/idiomas/es.rs`.

La ortografía española es casi fonémica, así que la pronunciación se obtiene solo por reglas: división en sílabas, acento según las normas de acentuación y alófonos. Entre ellos:

- Be, de y ge suaves entre vocales.
- Nasales que se asimilan a la consonante siguiente, también entre palabras: «un beso» suena con eme.
- Erre simple y erre múltiple.
- Diptongos e hiatos.
- Ese sonora ante consonante sonora.

Todas las variantes comparten las mismas reglas. Lo que las distingue son unos pocos rasgos:

- Seseo: la zeta, y la ce ante «e» o «i», suenan como ese.
- Aspiración de la ese al final de sílaba, que suena como una hache aspirada.
- Jota aspirada: la jota es una aspiración suave y no el sonido velar fuerte del castellano.
- Yeísmo rehilado: la elle y la ye suenan como la «j» francesa.
- Ene final velar: la ene final de palabra suena como la de «tengo».
- Pérdida de la de en «-ado» y de la de final: «cansado» suena «cansao».
- Distinción entre elle y ye.

### Español de España, `es-ES`

- Distingue ese y zeta. Sin aspiración. Jota velar. Yeísta: elle y ye tienen el mismo sonido, pero la elle se pronuncia más firme y larga.
- La palabra «muy» lleva el acento en la «u».
- Coma decimal y punto de millares: «1.234,56» se lee «mil doscientos treinta y cuatro coma cincuenta y seis».
- Fechas con el día delante: «12/11/2026» se lee «doce de noviembre de dos mil veintiséis». El día 1 se lee «uno».
- El signo «$» se lee «dólares». «15,50 €» se lee «quince euros con cincuenta céntimos».
- La barra se llama «barra» y el signo «#», «almohadilla».
- Frase de muestra: «¿Qué tal me oyes?».

### Español de Andalucía, `es-ES-andaluz`

- Seseo.
- Aspiración de la ese en toda posición final de sílaba: «los amigos» suena «loh amigoh».
- Jota aspirada.
- Pérdida de la de: «cansado» suena «cansao».
- Números, fechas y monedas como en `es-ES`.
- Representa un andaluz general con seseo. No recoge el ceceo, ni la abertura de vocales del andaluz oriental, ni otras diferencias internas.

### Español de Canarias, `es-IC`

- Seseo.
- Aspiración de la ese ante consonante y ante pausa, pero se conserva ante la vocal de la palabra siguiente: «los amigos» suena «los amigoh» y «las casas», «lah casah».
- Jota aspirada.
- Números, fechas y monedas como en `es-ES`.

### Rasgos comunes de las variantes americanas

Todas las variantes de América tienen seseo. Además usan los nombres americanos: el signo «#» se llama «numeral», el día 1 de una fecha se lee «primero» y la frase de muestra pregunta «¿Qué tal me escuchas?». Los nombres de los emojis son los de CLDR para Latinoamérica.

### Español de México, `es-MX`

- Seseo y ese firme, sin aspiración. Jota velar.
- La equis de «México» suena como jota.
- Punto decimal y coma de millares: «1,234.56» se lee «mil doscientos treinta y cuatro punto cincuenta y seis».
- El signo «$» se lee «pesos».
- La barra se llama «diagonal».
- Emojis con los nombres de CLDR para México.
- También se usa para Guatemala, El Salvador, Honduras, Nicaragua, Costa Rica y Belice.

### Español de Estados Unidos, `es-US`

- Como el de México en la pronunciación, el punto decimal y la «diagonal».
- El signo «$» se lee «dólares».

### Español del Río de la Plata, `es-AR`

- Seseo.
- Yeísmo rehilado: «calle» y «yo» suenan con el sonido de la «j» francesa.
- Aspiración de la ese solo ante consonante: «los pastos» suena «loh pahtos».
- Coma decimal y punto de millares.
- El signo «$» se lee «pesos».
- También se usa para Uruguay y Paraguay.
- No recoge la entonación rioplatense.

### Español de Colombia, `es-CO`

- Seseo, ese firme y jota aspirada.
- Coma decimal y punto de millares.
- El signo «$» se lee «pesos».

### Español del Caribe, `es-CU`

- Seseo.
- Aspiración de la ese en toda posición final de sílaba.
- Jota aspirada.
- Ene final velar: «pan» y «jamón» acaban con la ene de «tengo».
- Punto decimal y coma de millares.
- El signo «$» se lee «pesos».
- También se usa para la República Dominicana, Puerto Rico, Venezuela y Panamá.

### Español de Chile, `es-CL`

- Seseo.
- Aspiración de la ese ante consonante y ante pausa, que se conserva ante vocal.
- Coma decimal y punto de millares.
- El signo «$» se lee «pesos».

### Español de Perú y los Andes, `es-PE`

- Seseo y ese firme.
- Distingue la elle de la ye: «calle» suena con elle lateral.
- Punto decimal y coma de millares.
- El signo «$» se lee «dólares».
- También se usa para Bolivia y Ecuador.

### Español de Latinoamérica, `es-419`

- Un español americano neutro: seseo, ese firme, jota velar y yeísmo.
- Punto decimal y coma de millares.
- El signo «$» se lee «dólares».
- Es la variante que se usa para cualquier país que no esté en la lista de abajo.

### Asignación de países

Cuando el sistema o un documento piden un español con código de país, el motor elige así:

- España, Ceuta y Melilla, Guinea Ecuatorial, Filipinas y Andorra: `es-ES`.
- Canarias (código «IC»): `es-IC`.
- México, Guatemala, El Salvador, Honduras, Nicaragua, Costa Rica y Belice: `es-MX`.
- Estados Unidos y Canadá: `es-US`.
- Argentina, Uruguay y Paraguay: `es-AR`.
- Colombia: `es-CO`.
- Cuba, República Dominicana, Puerto Rico, Venezuela y Panamá: `es-CU`.
- Chile: `es-CL`.
- Perú, Bolivia y Ecuador: `es-PE`.
- Cualquier otro país: `es-419`.

Para Andalucía no existe un código de país. Se elige con el código completo `es-ES-andaluz`.

### Limitaciones conocidas del español

- Cada variante es una aproximación general. Recoge los rasgos más característicos de la pronunciación, no todos los matices de cada país, y no cambia la entonación: todas tienen la de España o la de México.
- Las variantes no cambian el vocabulario de las expresiones que genera el motor, salvo los casos indicados.
- Las palabras extranjeras que no están en el diccionario del motor se leen con las reglas del español. Use el diccionario de pronunciación para las que necesite.

## Inglés

Fichero: `nucleo/src/idiomas/en.rs`. Datos: `nucleo/datos/lectura_en_US.bin` y `lectura_en_GB.bin`.

La ortografía inglesa es muy irregular. La lectura se obtiene así:

1. Una lista de excepciones con las palabras que se apartan de lo corriente, el vocabulario de los lectores de pantalla y unas 57 000 correcciones hechas por usuarios de la voz clásica, que las han cedido al dominio público.
2. Para las demás palabras, árboles que deciden el sonido de cada letra por las letras vecinas. En una prueba con palabras que no habían visto, leen bien el 91 % en inglés americano y el 94 % en británico.
3. La frase: las palabras cortas se debilitan («to», «that», «have»), la «t» entre vocales se suaviza en Estados Unidos y la erre final vuelve a sonar ante vocal en el Reino Unido. Allí enlaza también una erre que no está escrita, como en «law and order».
4. Palabras que se escriben igual y suenan distinto: «record» (nombre) y «to record» (verbo), «live region» y «they live», «mark as read» y «read more», «lead paint» y «lead the way», «take a bow» y «a bow and arrow», «your resume» y «resume».

Los estados y las siglas de las direcciones, las cantidades, los teléfonos, las fechas, las horas y las duraciones se leen con las costumbres de cada país.

### Inglés de Estados Unidos, `en-US`

- Rótico: la erre tras vocal se pronuncia. «car» acaba en erre.
- Punto decimal y coma de millares.
- Fechas con el mes delante: «12/11/2026» se lee «december eleventh twenty twenty six».
- «$5.20» se lee «five dollars and twenty cents».

### Inglés del Reino Unido, `en-GB`

- No rótico: la erre tras vocal no se pronuncia y alarga la vocal.
- Vocales propias en palabras como «lot» y «bath».
- Fechas con el día delante: «12/11/2026» se lee «the twelfth of november twenty twenty six».
- «£5.20» se lee «five pounds and twenty pence».
- Los números llevan «and»: «one thousand two hundred and thirty four».

### Limitaciones conocidas del inglés

- Un nombre propio o una palabra rara que no esté en la lista puede llevar el acento o alguna vocal equivocados.
- Las palabras de doble lectura se deciden por las que tienen al lado, no por el sentido de la frase.
- Solo hay dos variantes. Los demás países se asignan a una de las dos.

## Portugués

Fichero: `nucleo/src/idiomas/pt.rs`. Datos: `nucleo/datos/lectura_pt_BR.bin` y `timbre_pt_PT.bin`.

En Brasil la lectura se aprende como en inglés. En Portugal se obtiene por reglas: vocales nasales, dígrafos, valores de la equis, diptongos e hiatos, y acento según las normas ortográficas. El timbre abierto o cerrado de las vocales tónicas, que la ortografía no dice, lo deciden unos árboles aprendidos del diccionario de pronunciación libre [WikiPron](https://github.com/CUNY-CL/wikipron), que aciertan el 89 % de las palabras que no han visto, y la lista de las que ese diccionario trae.

En las dos, algunas palabras cambian de vocal según sean nombre o verbo: «o jogo» y «eu jogo», «o gosto» y «eu gosto». Entre palabras, la ese final se sonoriza ante vocal o consonante sonora.

Números y monedas: coma decimal y punto de millares en las dos variantes. «12/11/2026» se lee «doze de novembro de dois mil e vinte e seis».

### Portugués de Brasil, `pt-BR`

- Ritmo silábico, sin la fuerte reducción de vocales de Portugal. «Tia» y «dia» suenan [tʃˈia] y [dʒˈia].
- «R$ 15,50» se lee «quinze reais e cinquenta centavos», y «15,50 €», «quinze euros e cinquenta centavos».
- Vocabulario brasileño en las expresiones del motor, como «quilômetros».

### Portugués de Portugal, `pt-PT`

- Ritmo acentual, con vocales átonas muy reducidas: «pequeno» suena [pɨkˈenu].
- La ese final de sílaba suena como la «sh» inglesa, y como la «j» francesa ante consonante sonora: «os meninos» suena [uʒ mɨnˈinuʃ].
- Los primeros elementos de las palabras compuestas conservan sus vocales abiertas, como recoge WikiPron: «telemóvel» suena [tɛlɛmˈɔvɛɫ].
- La voz de referencia no habla esta variante. Sus sonidos se han compuesto con los de la voz de Brasil y los de las lenguas vecinas.
- «15,50 €» se lee «quinze euros e cinquenta cêntimos».
- Numerales europeos, como «dezasseis».

### Limitaciones conocidas del portugués

- En Portugal, el timbre de «e» y «o» puede ser el equivocado en una de cada diez palabras que no estén en la lista.
- En Portugal «ei» no se pronuncia a la manera de Lisboa, y la erre fuerte es la vibrante alveolar, la variante tradicional, y no la uvular que hoy es la más extendida.
- La voz de Portugal no se ha podido comparar con un modelo: la voz de referencia solo habla el portugués de Brasil.

## Francés

Fichero: `nucleo/src/idiomas/fr.rs`. Datos: `nucleo/datos/lectura_fr_FR.bin` y `lectura_fr_CA.bin`.

La lectura de cada palabra se aprende como en inglés: los árboles leen bien el 99 % de las palabras que no han visto. Sobre ella trabajan las reglas de la frase: la liaison («les amis» suena con la ese de enlace y «sont ici», con la te), la «e» muda, los pronombres pospuestos («faut-il», «est-ce que») y las palabras que cambian según lo que llevan al lado: «plus», «tous», «dix», «les os» y «un os», «le sens» y «je sens», «le président» y «ils président», «Jean» y «un jean».

Rasgos: sin aspiración, ritmo silábico, acento en la última sílaba y erre uvular.

- Coma decimal: «15,50 €» se lee «quinze euros cinquante».
- Fechas con el día delante: «12/11/2026» se lee «douze novembre deux mille vingt six». «1er mai» se lee «premier mai».
- Horas: «10:30» y «10h30» se leen «dix heures trente».
- «Mme», «M.», «Mlle», «Me» y «Dr» se leen completos.

### Francés de Francia, `fr-FR`

- Numerales en base veinte: «75 et 92» se lee «soixante quinze et quatre vingt douze».
- El deletreo fonético usa el alfabeto tradicional francés de nombres propios, que empieza por «Anatole» y «Berthe».

### Francés de Canadá, `fr-CA`

- La «t» y la «d» ante «i» y «u» suenan con un soplo de ese: «tu dis» es [tsy dzi].
- La «i», la «u» y la «ou» se relajan en sílaba cerrada: «petite», «route», «vite».
- Conserva vocales largas: «maître» y «fête» suenan con vocal larga.
- Los números y el dinero son los de Canadá: «15,50 $» se lee «quinze dollars cinquante».

### Limitaciones conocidas del francés

- La liaison se hace en los casos en que es obligatoria o corriente. En los que es optativa no siempre coincide con lo que haría una persona.
- Los numerales de Bélgica y Suiza («septante», «nonante») no están.
- La opción `--fonemas` puede mostrar símbolos aproximados en algunas variantes de sonido. Es una salida de diagnóstico y no afecta a lo que se oye.

## Italiano

Fichero: `nucleo/src/idiomas/it.rs`. Código: `it-IT`. Datos: `nucleo/datos/lectura_it_IT.bin`.

La ortografía italiana es regular en las consonantes, pero no marca la posición del acento, salvo en las palabras agudas, ni el timbre abierto o cerrado de «e» y «o», ni si la ese y la zeta son sordas o sonoras. Todo eso se aprende: los árboles leen bien el 98 % de las palabras que no han visto. Si el acento está escrito, manda: «àncora» y «ancora», «prìncipi» y «principi».

Rasgos: sin aspiración, ritmo silábico y consonantes dobles alargadas.

- Coma decimal: «3,14» se lee «tre virgola quattordici» y «15,50 €», «quindici euro e cinquanta centesimi».
- «12/11/2026» se lee «dodici novembre duemila ventisei».
- «p.zza Roma», «v.le Italia» y «f.lli Rossi» se leen «piazza roma», «viale italia» y «fratelli rossi».

### Limitaciones conocidas del italiano

- Una palabra poco frecuente puede llevar el acento en la sílaba equivocada si no está escrito.
- El timbre de «e» y «o» y la sonoridad de la ese y la zeta pueden no coincidir con la norma en palabras raras.

## Alemán

Fichero: `nucleo/src/idiomas/de.rs`. Código: `de-DE`. Datos: `nucleo/datos/lectura_de_DE.bin`.

En alemán, la cantidad de las vocales, el acento y el ensordecimiento final dependen de la estructura de la palabra. La lectura se aprende, con el 97 % de aciertos en palabras no vistas, y se completa con reglas propias para las palabras compuestas, los préstamos y las que cambian con la frase («weg» y «Weg»).

Rasgos: oclusivas sordas aspiradas, ritmo acentual, golpe de glotis ante vocal inicial y erre final vocalizada.

- Coma decimal: «3,5» se lee «drei komma fünf».
- Fechas con puntos: «12.11.2026» se lee «zwölfter november zwei tausend sechs und zwanzig». «1. Mai» es «erster mai» y «am 1. Mai», «am ersten mai».
- Horas: «10:30» se lee «zehn uhr dreißig».
- «15,50 €» se lee «fünfzehn euro fünfzig».
- Abreviaturas: «z. B.» es «zum beispiel», «Hauptstr. 5», «hauptstraße fünf» y «die franz. Küche», «die französische küche».

### Limitaciones conocidas del alemán

- Una palabra compuesta larga cuyas partes sean poco corrientes puede dividirse mal, y con ello cambiar la cantidad de las vocales y el acento.
- Como en francés, la opción `--fonemas` puede mostrar símbolos aproximados. Es solo diagnóstico.

## Finés

Fichero: `nucleo/src/idiomas/fi.rs`. Código: `fi-FI`. Datos: `nucleo/datos/lectura_fi_FI.bin`.

La ortografía finesa es casi fonémica. El acento va en la primera sílaba, con acentos secundarios en las palabras compuestas, y se distinguen las vocales y las consonantes largas de las breves.

Lo más delicado son los números, que se declinan con la palabra que acompañan:

- «3 päivän» se lee «kolmen päivän» y «25 oppilasta», con el número en nominativo.
- Los números y siglas con terminación se declinan enteros: «WC:ssä» es «tupla vee seessä»; «50 €:n lasku», «viiden kymmenen euron lasku».
- «12.11.2026» se lee «kahdes toista marraskuuta kaksi tuhatta kaksi kymmentä kuusi» y «klo 10.30», «kello kymmenen kolme kymmentä».
- «15,50 €» se lee «viisi toista euroa viisi kymmentä senttiä».

### Limitaciones conocidas del finés

- El caso del número se deduce de las palabras vecinas. En frases con otro orden puede elegir el equivocado.
- No se ha comprobado con hablantes.

## Catalán

Fichero: `nucleo/src/idiomas/ca.rs`. Datos: `nucleo/datos/plantillas_ca_ES.bin`, `nucleo/datos/tonos_ca_ES.bin` y `nucleo/datos/timbre_ca_ES.bin`, este uno por variante.

La ortografía catalana marca el acento y, cuando hay tilde, el timbre de la vocal tónica. Lo demás se obtiene por reglas: división en sílabas con hiatos, reducción de las vocales átonas, ensordecimiento final, consonantes finales mudas, sonorización entre palabras y dígrafos. La ele geminada, «l·l», se reconoce como una sola palabra.

El timbre de «e» y «o» tónicas sin tilde lo deciden unos árboles aprendidos de las indicaciones de pronunciación del [Viccionari](https://ca.wiktionary.org), que aciertan en torno al 95 % de las palabras que no han visto, y la lista de las palabras que ese diccionario trae.

Las palabras de la frase se enlazan como al hablar: «la casa és gran» suena [lʌ kˈazʌ ˈez ɣɾˈan]; «vint-i-una», «fer-ho» y «anar-hi» se leen como una sola palabra.

Números y monedas, en las tres variantes: coma decimal y punto de millares. «15,50 €» se lee «quinze euros amb cinquanta cèntims» y «12/11/2026», «dotze de novembre de dos mil vinti sis».

### Catalán central, `ca-ES`

- Reducción vocálica completa: la «a» y la «e» átonas suenan como vocal neutra y la «o» átona, como «u».
- Erre final muda en palabras como «cantar» y «carrer», y oclusivas finales mudas en palabras como «pont» y «camp».

### Valenciano, `ca-ES-valencia`

- Sin reducción de las vocales átonas.
- Se pronuncian la erre final y las oclusivas finales.
- Africadas donde el central tiene fricativas, en palabras como «jove», «gent» y «xiquet».
- Numerales valencianos: el 8 se lee «huit» y el 19, «dènou», donde el central dice «vuit» y «dinou».

### Balear, `ca-ES-balear`

- La «a» y la «e» átonas se reducen a vocal neutra, pero la «o» átona se conserva.
- Distingue la uve labiodental de la be.

### Limitaciones conocidas del catalán

- No se ha comprobado la pronunciación con hablantes. La voz de referencia solo habla el catalán central.
- El valenciano y el balear cambian los puntos indicados sobre las reglas del catalán central. No recogen las diferencias de cada comarca o isla, ni la vocal neutra tónica del mallorquín.

## Gallego

Fichero: `nucleo/src/idiomas/gl.rs`. Código: `gl-ES`. Datos: `nucleo/datos/timbre_gl_ES.bin`.

Sigue la normativa de la Real Academia Galega. La división en sílabas y la acentuación son casi las del español, con estas diferencias:

- Siete vocales tónicas: la «e» y la «o» pueden ser abiertas o cerradas, cosa que la ortografía no distingue. Se decide con las reglas de la gramática para los verbos y con unos árboles aprendidos del [Galizionario](https://gl.wiktionary.org) y del diccionario de pronunciación del [Instituto da Lingua Galega](https://ilg.usc.gal/pronuncia/).
- La equis suena como la «sh» inglesa, salvo en los cultismos: «exame» suena con [ks].
- El dígrafo «nh» y la ene final son velares: «ten unha» suena [tˈɛŋ uŋa].
- La elle suena como en el español de España, con yeísmo: es lo que pidió un hablante que la probó. Hasta la versión 1.3.0 era lateral.
- Diptongos decrecientes propios, como en «partiu» y «moito».
- No hay gheada ni seseo.

Números y monedas: coma decimal y punto de millares. «15,50 €» se lee «quince euros con cincuenta céntimos» y «12/11/2026», «doce de novembro de dous mil vinte e seis».

### Limitaciones conocidas del gallego

- El timbre de «e» y «o» tónicas puede ser el equivocado en palabras que no estén en esas listas.
- No hay variantes dialectales. La elle y la equis se corrigieron con lo que contó un hablante; lo demás no se ha comprobado.

## Euskera

Fichero: `nucleo/src/idiomas/eu.rs`. Código: `eu-ES`.

Sigue el euskera batua y la [norma 87 de Euskaltzaindia](https://www.euskaltzaindia.eus/dok/arauak/Araua_0087.pdf) sobre la pronunciación cuidada. La ortografía vasca es muy regular: cada letra o dígrafo tiene un solo sonido, la hache es muda en la pronunciación estándar peninsular y las vocales son las cinco del español. Tras «i», la ele y la ene ante vocal se palatalizan.

Distingue las tres eses y las tres africadas: «z» y «tz», con la punta de la lengua abajo; «s» y «ts», con la punta arriba; y «x» y «tx». Se han ajustado a lo medido en 23 hablantes nativos.

- El acento no se escribe y varía mucho de un dialecto a otro. Tiresias usa una regla sencilla y estable: acento en la segunda sílaba contando desde el principio, con un acento secundario en la última en las palabras de cuatro sílabas o más. Las palabras de dos sílabas se acentúan en la primera.
- Los números siguen el sistema vigesimal y se declinan en las fechas y los horarios: «9:00-14:00» se lee «bederatzietatik hamalauretara».
- Coma decimal y punto de millares.
- «15,50 €» se lee «hamabost euro eta berrogeita hamar zentimo», «10:30» se lee «hamar eta hogeita hamar» y «5 km», «bost kilometro».
- «12/11/2026» se lee «bi mila eta hogeita seiko azaroaren hamabia».

### Limitaciones conocidas del euskera

- No hay voz de referencia con la que compararlo, y no se ha comprobado con hablantes.
- La regla de acento es una simplificación. No recoge los acentos de ningún dialecto concreto.
- El reconocedor de voz usado en las pruebas conoce peor el euskera que los idiomas mayores, de modo que la medición automática es menos fiable.

## Cambio de idioma dentro de un texto

Un lector de pantalla puede pedir al motor que cambie de idioma a mitad de un texto, por ejemplo cuando una página web marca un párrafo en inglés. El motor cambia entonces las reglas de pronunciación, los sonidos, la melodía y la lectura de números y símbolos, y conserva la voz. Al terminar el fragmento vuelve al idioma configurado.

Todos los idiomas están en el mismo motor y usan el mismo sintetizador, de modo que el cambio no carga nada ni añade retraso.

## Por qué no hay otros idiomas

Para que un idioma nuevo quede tan bien como los demás hace falta un modelo con el que medir o, al menos, grabaciones libres, reglas de lectura fiables y una persona que lo hable y lo escuche. Estos se han estudiado y no se han añadido:

- Polaco y griego: las voces libres de la misma familia que la de referencia los leen con los sonidos del italiano y del español. Copiarlas daría una voz con acento extranjero.
- Aragonés: es viable con los sonidos del castellano y reglas propias, pero no hay un hablante que lo compruebe.
- Japonés, coreano y chino mandarín: necesitan antes un analizador de su escritura, y nadie en el proyecto puede juzgar el resultado.

## Cómo comprobar la pronunciación

Para ver cómo se va a leer un texto en un idioma:

```
tiresias-cli -i fr-FR --normalizar "Il est 10:30."
```

Para ver la transcripción fonética, en el Alfabeto Fonético Internacional:

```
tiresias-cli -i es-AR --fonemas "calle"
```

Si encuentra una palabra mal pronunciada, por favor, comuníquelo indicando el idioma, la palabra y cómo debería sonar. Véase [Cómo colaborar](../../CONTRIBUTING.md).

Para añadir un idioma nuevo, véase [Cómo añadir un idioma](desarrollo/como_anadir_un_idioma.md).
