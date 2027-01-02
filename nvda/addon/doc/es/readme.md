# Tiresias TTS, sintetizador de voz para NVDA

Tiresias TTS es un sintetizador de voz por formantes pensado para las personas ciegas que usan lector de pantalla. No intenta sonar como una persona: intenta responder al instante, decir siempre lo mismo de la misma manera y seguir siendo claro a velocidades muy altas.

- Nombre del complemento: tiresiasTTS.
- Versiones de NVDA: de la 2026.1 a la 2027.1 (64 bits).
- Autor: Héctor J. Benítez Corredera.
- Licencia: GNU GPL, versión 2 o posterior, tanto el complemento como el motor de voz.

## Qué incluye

- El sintetizador «Tiresias TTS», que aparece en la lista de sintetizadores de NVDA.
- Varias voces y varios idiomas y dialectos, con cambio automático de idioma. Cualquier voz habla cualquier idioma.
- Los ajustes de voz habituales de los sintetizadores de tipo Eloquence, con sus mismas escalas, en la categoría Voz de las opciones y en el anillo de ajustes de voz.
- Una categoría «Tiresias TTS» en las opciones de NVDA, repartida en pestañas: diccionario de pronunciación, perfiles de voz, ajustes de sonido, de entonación y pausas, y de lectura, anillo de opciones, actualizaciones y la información de versiones con la ayuda.
- Un actualizador que avisa de las versiones nuevas del complemento y otro que trae las traducciones y los manuales nuevos.

## Requisitos

- NVDA 2026.1 o posterior, hasta 2027.1. Las versiones anteriores de NVDA son de 32 bits y no pueden cargar el motor.
- Windows de 64 bits.
- No hace falta instalar nada más: el motor va dentro del complemento.

## Instalación

1. Abra el archivo `tiresiasTTS-1.3.9.nvda-addon` (el número cambia con cada versión) pulsando Intro sobre él en el Explorador de archivos. También puede instalarlo desde el menú de NVDA, Herramientas, Tienda de complementos, botón «Instalar desde una fuente externa».
2. NVDA pregunta si quiere instalar el complemento. Responda que sí.
3. Reinicie NVDA cuando lo pida.

Para desinstalarlo, vaya a la Tienda de complementos, pestaña «Complementos instalados», elija Tiresias TTS y pulse «Eliminar».

## Elegir Tiresias como sintetizador

1. Pulse NVDA+Control+S para abrir el diálogo «Seleccionar sintetizador».
2. Elija «Tiresias TTS» en la lista y pulse Intro.

Si alguna vez NVDA se queda sin voz, pulse NVDA+Control+S y elija otro sintetizador, por ejemplo eSpeak NG.

## Voces e idiomas

En NVDA, el ajuste «Voz» de Tiresias elige la **voz** (el personaje que habla) y el ajuste «Variante» elige el **idioma** o dialecto. Los dos son independientes: cualquier voz habla cualquier idioma.

### Voces (ajuste «Voz»)

- Tiresias: hombre adulto, voz clara y firme. Es la predeterminada.
- Manto: mujer adulta.
- Ícaro: niño.
- Atlas: hombre de voz grave y honda.
- Orfeo: hombre joven, algo más agudo.
- Dafne: mujer joven, voz suave.
- Hécuba: mujer mayor.
- Néstor: hombre mayor, voz cascada.
- Eco: voz susurrada, sin sonoridad.
- Talos: voz monótona de tono fijo, tipo robot.

### Idiomas (ajuste «Variante»)

La lista de idiomas la da el propio motor: si una versión nueva trae más idiomas o dialectos, aparecen en la lista sin tener que cambiar nada más. Según la versión, encontrará:

- Español de España y sus dialectos.
- Español de América en varias de sus variedades.
- Inglés de Estados Unidos y del Reino Unido.
- Portugués de Brasil y de Portugal.
- Francés de Francia y de Canadá.
- Italiano, alemán y finés.
- Catalán central, valenciano y balear.
- Gallego y euskera.

Para saber exactamente cuáles trae su versión, recorra la lista «Variante».

La primera vez, Tiresias elige el idioma de NVDA si lo tiene.

Si activa en NVDA «Cambio automático de idioma (cuando sea soportado)», Tiresias cambia de idioma en mitad de un texto cuando el documento lo indica y vuelve después al idioma elegido en «Variante». Si el idioma indicado no está en la lista, sigue hablando en el idioma elegido.

## Ajustes de voz

Están en las opciones de NVDA, categoría Voz (NVDA+Control+V), y se aplican al momento. Todos están también en el anillo de ajustes de voz: NVDA+Control+Flecha izquierda o derecha para elegir el ajuste y NVDA+Control+Flecha arriba o abajo para cambiarlo (en la distribución de portátil, añada Mayúsculas).

Aquí está lo que se cambia a menudo. Lo que se elige una vez y se deja está en las pestañas «Sonido», «Entonación y pausas» y «Lectura» de la categoría «Tiresias TTS» de las opciones. Cada cosa se ajusta en un solo sitio, y lo que NVDA ya hace por su cuenta, como decir los símbolos o avisar de las mayúsculas, se elige en NVDA.

Los ajustes propios de Tiresias no tienen tecla de acceso (Alt más una letra) en el panel de Voz, para no repetir las que ya usa NVDA: se llega a ellos con el tabulador.

### Escalas y valores iniciales

Tiresias usa las escalas habituales de los sintetizadores de tipo Eloquence, para que los números signifiquen lo mismo que en ellos:

- La velocidad recorre el mismo intervalo y el potenciador de velocidad la multiplica por 1,6.
- El tono, la inflexión, el tamaño de cabeza, la rugosidad y el soplo son valores absolutos. Por ejemplo, un tono de 65 es el de una voz masculina normal.
- Al cambiar de voz, esos cinco deslizadores se colocan en los valores propios de la voz nueva.
- El ajuste «Pausas» tiene cuatro opciones, y empieza en «No acortar».

Tiresias no copia ni importa los ajustes de ningún otro sintetizador. La primera vez empieza con sus valores de fábrica: velocidad 50, potenciador desactivado, el timbre propio de la voz (en la voz Tiresias, tono 65, inflexión 30, tamaño de cabeza 50, rugosidad 0 y soplo 0), volumen 92, «No acortar» las pausas, 11025 Hz, los números como cantidades y el texto leído «Como Eloquence». El idioma inicial es el de NVDA, si el motor lo tiene.

Para volver a esos valores en cualquier momento, use el botón «Restablecer la voz a los valores de fábrica» de la pestaña «Perfiles».

### Ajustes habituales

- **Voz**: el personaje que habla. Al cambiarla, el tono, la inflexión, el tamaño de cabeza, la rugosidad y el soplo pasan a ser los de la voz nueva.
- **Variante**: el idioma o dialecto.
- **Velocidad**: de 0 a 100. El valor inicial es 50.
- **Potenciador de velocidad**: multiplica la velocidad por 1,6, para quien necesita ir muy rápido.
- **Tono**: de 0 a 100, valor absoluto. La voz Tiresias tiene 65.
- **Entonación**: cuánto sube y baja el tono al hablar. Con 0 la voz es monótona. La voz Tiresias tiene 30.
- **Volumen**: de 0 a 100. El valor inicial, 92, suena igual de fuerte que los sintetizadores clásicos; de ahí a 100 sube bastante más, sin distorsionar.

### Timbre

- **Tamaño de cabeza**: valor absoluto; 50 es una cabeza de tamaño medio. Más alto, voz más grande y oscura; más bajo, más pequeña y aguda.
- **Rugosidad**: añade ronquera a la voz. No puede bajar de la rugosidad propia de la voz.
- **Soplo**: añade aire a la voz; al máximo, la voz susurra. No puede bajar del soplo propio de la voz.

### Pausas

- **Pausas**: cuatro opciones.
    - «No acortar» (inicial): las pausas de los signos de puntuación tienen su duración natural, también al final del texto.
    - «Acortar solo al final del texto»: pausas naturales dentro del texto y ninguna al final.
    - «Acortar todas las pausas»: dentro del texto queda solo una separación muy breve y no hay ninguna pausa al final. Es la opción más ágil para moverse.

    - «Personalizadas (en la categoría Tiresias TTS)»: duran lo que usted elija, en milisegundos, en la pestaña «Entonación y pausas».

Medido con el motor a ritmo normal, la pausa tras un punto dura unos 400 ms sin acortar y unos 30 ms acortada; tras una coma, unos 150 ms y unos 10 ms. A velocidades más altas todas se reducen en proporción: con la velocidad 55, las acortadas quedan en unos 10 ms tras un punto y menos de 5 ms tras una coma.

### Cómo se lee lo escrito

- **Lectura del texto**: cuánto se desarrolla lo que está escrito en corto.
    - «Tal como está escrito»: no se desarrolla nada. Se oye lo que hay: «5 km» es «cinco ka eme»; «Dr.», «de erre», y una fecha, tres números.
    - «Como Eloquence» (inicial): se dicen enteras las abreviaturas y medidas corrientes («5 km» es «cinco kilómetros»; «Dr.», «doctor»), las fechas, las horas y los números romanos. Lo técnico se deletrea: «1 GB» es «uno ge be»; «10 USD», «diez u ese de», y «Ctrl», «ce te erre ele».
    - «Todo desarrollado»: también lo técnico. «1 GB» es «un gigabyte»; «10 USD», «diez dólares», y «Ctrl», «control».
- **Lectura de números**:
    - «Como cantidades» (inicial): 1234 se lee «mil doscientos treinta y cuatro».
    - «Cifra a cifra»: «uno dos tres cuatro».
    - «Por pares»: «doce treinta y cuatro».
    - «Números largos, cifra a cifra»: 2026 sigue siendo una cantidad, pero de un teléfono o un número de pedido se oye cada cifra. Un número es largo a partir de cinco cifras; se cambia en la pestaña «Lectura».

Con cualquiera de las opciones, el signo de euro o el de porcentaje se leen siempre.

### Frecuencia de muestreo

- **Frecuencia de muestreo**: 8000, 11025 (inicial), 16000, 22050, 24000, 32000, 44100 o 48000 Hz. Una frecuencia más alta da más agudos; una más baja, un sonido más apagado. El cambio se oye a partir de la frase siguiente.

## Preferencias de Tiresias TTS

En el menú de NVDA, Preferencias, Opciones, hay una categoría llamada «Tiresias TTS». También puede asignar un gesto para abrirla: menú de NVDA, Preferencias, Gestos de entrada, categoría «Tiresias TTS», la orden que empieza por «Abre las opciones de Tiresias TTS». No tiene ningún gesto asignado de fábrica. En el mismo sitio está la orden «Cambia al siguiente perfil de voz de Tiresias».

En modo seguro (pantalla de inicio de sesión y avisos de control de cuentas) esta categoría no aparece.

La categoría está repartida en ocho pestañas. Con el foco en la fila de pestañas, las flechas izquierda y derecha cambian de pestaña; desde cualquier control, Control+Avance de página pasa a la siguiente y Control+Retroceso de página a la anterior. Control+Tabulador es de NVDA y cambia de categoría.

- «Diccionario»: el diccionario de pronunciación.
- «Perfiles»: los perfiles de voz y el botón que restablece la voz.
- «Sonido», «Entonación y pausas» y «Lectura»: lo que se elige una vez y se deja.
- «Anillo de opciones»: qué ajustes de la voz se recorren con NVDA+Control+flechas.
- «Actualizaciones»: las versiones nuevas del complemento, las traducciones nuevas y lo que se borra al desinstalar.
- «Acerca de»: las versiones, el autor, la licencia y el botón que abre este manual.

Todos los controles tienen etiqueta y tecla de acceso (Alt más una letra), y dentro de cada pestaña se recorren con el tabulador en el orden en que se explican aquí. Las teclas de acceso valen para la pestaña que está a la vista.

### Ayuda de cada control (Control+H)

Con el foco en cualquier control de esta categoría o de sus diálogos, pulse Control+H y NVDA dirá para qué sirve, qué cambia y qué valor se aconseja. También funciona en la categoría Voz de NVDA mientras Tiresias es el sintetizador activo.

### Diccionario de pronunciación

Está en la pestaña «Diccionario». Sirve para que el motor diga una palabra de otra manera. Cada entrada tiene la palabra tal como se escribe y el texto que se dirá en su lugar. Las mayúsculas y minúsculas no importan.

- **Diccionario de pronunciación** (Alt+N): la lista de entradas, con dos columnas: «Palabra» y «Se dice».
- **Añadir** (Alt+I): abre un diálogo con los campos «Palabra» y «Se dice».
- **Editar** (Alt+E, o Intro sobre una entrada): cambia la entrada seleccionada.
- **Eliminar** (Alt+L): borra la entrada seleccionada.
- **Probar** (Alt+P): dice la palabra seleccionada con el diccionario tal como está en la lista, aunque aún no lo haya guardado. Tiresias tiene que ser el sintetizador activo.
- **Importar** (Alt+M): añade las entradas de un archivo de texto. Si una palabra ya existía, se sustituye.
- **Exportar** (Alt+X): guarda una copia del diccionario en el archivo que elija.

Los cambios del diccionario se guardan al pulsar Aceptar o Aplicar; con Cancelar se descartan.

Límites: la palabra, hasta 64 caracteres, sin el signo igual y sin empezar por almohadilla; el texto, hasta 256 caracteres.

El diccionario se guarda en la carpeta de configuración de NVDA del usuario, en `tiresias\diccionario.txt`, fuera de la carpeta del complemento: no se pierde al actualizar ni al reinstalar Tiresias. Es un archivo de texto en UTF-8 con una entrada por línea, con la forma `palabra=texto`. Las líneas que empiezan por `#` son comentarios. Al importar también se admiten los diccionarios de Eloquence, que separan la palabra y el texto con un tabulador; las entradas con fonemas de Eloquence se saltan. Ejemplo:

    nvda=ene uve de a
    github=guit jab

Este diccionario es propio del motor Tiresias y funciona además de los diccionarios del habla de NVDA.

### Perfiles de voz

Están en la pestaña «Perfiles». Un perfil de voz es una fotografía con nombre de todos los ajustes del sintetizador: voz, idioma, velocidad, tono, timbre, pausas y opciones de lectura. Sirve para cambiar de golpe entre, por ejemplo, una voz rápida para trabajar y otra más pausada para leer.

- **Perfiles de voz** (Alt+F): la lista de perfiles guardados.
- **Guardar la voz actual como perfil** (Alt+G): pide un nombre y guarda los ajustes actuales. Si ya hay un perfil con ese nombre, pregunta antes de sustituirlo.
- **Cargar perfil** (Alt+R): aplica el perfil elegido y guarda los ajustes.
- **Borrar perfil** (Alt+O): borra el perfil elegido, tras pedir confirmación.

Para cambiar de perfil sin abrir las opciones, asigne un gesto a la orden «Cambia al siguiente perfil de voz de Tiresias» (menú de NVDA, Preferencias, Gestos de entrada, categoría «Tiresias TTS»). Los recorre por orden alfabético y dice el nombre de cada uno.

Estas órdenes actúan al momento: no esperan a Aceptar ni se deshacen con Cancelar. Para guardar o cargar un perfil, Tiresias tiene que ser el sintetizador activo.

Los perfiles se guardan en la carpeta de configuración de NVDA del usuario, en `tiresias\perfiles.json`, y tampoco se pierden al actualizar el complemento. Son independientes de los perfiles de configuración de NVDA.

### Restablecer la voz a los valores de fábrica

El botón «Restablecer la voz a los valores de fábrica» (Alt+V), en la pestaña «Perfiles», devuelve a su valor inicial la voz, la velocidad, el tono, el timbre, las pausas, las opciones de lectura y los ajustes de las tres pestañas siguientes. Pide confirmación. No cambia el idioma, el diccionario ni los perfiles guardados. Tiresias tiene que ser el sintetizador activo.

### Pestañas «Sonido», «Entonación y pausas» y «Lectura»

Lo normal es no tener que tocarlas: empiezan con los valores que suenan como Eloquence. Los ajustes se aplican al pulsar Aceptar o Aplicar. Los que son un número de 0 a 100 tienen el 50 como valor neutro. Mientras NVDA usa otro sintetizador, las tres pestañas muestran solo un campo de información; los ajustes aparecen en cuanto Tiresias es el sintetizador, sin cerrar las opciones.

Pestaña «Sonido»:

- **Carácter del sonido**: el color general de la voz.
    - «Como Eloquence» (inicial): la voz cambia a pasos diminutos y ataca los sonidos de forma seca y definida.
    - «Rasposo, como en los años 90»: agudos más brillantes y con más grano.
    - «Suave»: cada sonido resbala hacia el siguiente.
    - «Nítido, con más agudos»: añade agudos que los sintetizadores clásicos no tenían, para buenos auriculares y altavoces.
- **Agudos (50: neutro)**: súbalos si la voz suena apagada; bájelos si molestan las eses.
- **Graves (50: neutro)**: bájelos si la voz retumba; súbalos si suena delgada en altavoces pequeños.
- **Claridad de las consonantes (50: neutra)**: las hace algo más largas y más fuertes, para que el habla siga siendo clara a velocidades altas. Entre 60 y 80 va bien para leer muy deprisa.
- **Tensión de la voz (50: neutra)**: de una voz relajada a una voz tensa y apretada.

«Rasposo» y «Nítido» solo se notan con una frecuencia de muestreo de 16000 Hz o más.

Pestaña «Entonación y pausas»:

- **Entonación de las preguntas**: cómo termina la voz las preguntas. Con «Como al hablar», suben las que se contestan con sí o no, y bajan las que empiezan por palabras como «quién» o «cuándo» y las que dan a elegir. Con «Suben todas», la voz sube al final de todas, en cualquier idioma. Con «Como la voz clásica», que es el valor inicial, en inglés de Estados Unidos y en alemán suben todas, como en los sintetizadores clásicos, y los demás idiomas preguntan como al hablar.
- **Énfasis (50: neutro)**: cuánto destacan las sílabas tónicas.
- **Pausa al final de la frase, en milisegundos**: de 0 a 2000; la natural es 400.
- **Pausa tras una coma, en milisegundos**: de 0 a 800; la natural es 150. Las del punto y coma y los dos puntos cambian en la misma proporción.

Las pausas se miden a velocidad normal y se acortan al subirla. Al cambiar una de las dos, «Pausas», en la categoría Voz, pasa a «Personalizadas».

Pestaña «Lectura»:

- **Un número es largo a partir de estas cifras**: de 2 a 20; al empezar, 5. Al cambiarlo, «Lectura de números», en la categoría Voz, pasa a «Números largos, cifra a cifra». Las fechas, las horas, el dinero y los números con separador de miles se leen siempre como lo que son.
- **Emojis**: «No leer», «Leer sin el tono de piel» («mano saludando» en vez de «mano saludando: tono de piel oscuro») o «Leer completos» (inicial). Lo que NVDA ya ha convertido en palabras se lee siempre.
- **Contar los emojis repetidos**: varios emojis iguales seguidos se leen una vez y se dice cuántos hay.
- **Leer las palabras inglesas y las marcas como se dicen**: lee «YouTube», «software» u «online» como se dicen en cada idioma. Si no está marcada, se leen con las reglas del idioma, tal como están escritas.
- **Velocidad del deletreo, en porcentaje de la de lectura**: de 25 a 200; al empezar, 100. Vale para las letras sueltas, también al moverse por caracteres. Con 50, las letras duran el doble.
- **Deletreo fonético (alfa, bravo, charlie)**: al deletrear, dice esas palabras en lugar del nombre de las letras.

### Anillo de opciones

El anillo son los ajustes que se recorren sin abrir ninguna ventana: con NVDA+Control+flecha izquierda y derecha se pasa de uno a otro, y con las flechas arriba y abajo se cambia (en portátiles, NVDA+Mayúsculas+Control+flechas).

La pestaña «Anillo de opciones» tiene la lista «Ajustes que salen en el anillo», con una casilla en cada uno. La barra espaciadora la marca o la desmarca, y el cambio vale al pulsar Aceptar o Aplicar. Puede quitar los que no usa, como «Frecuencia de muestreo», y añadir otros que solo están en las pestañas, como «Énfasis» o «Graves». Los que se eligen de una lista en esas pestañas, como «Emojis», no se ofrecen, porque NVDA diría un número en lugar de la opción. El orden no se puede cambiar y, si los desmarca todos, queda «Velocidad».

### Actualizaciones

La pestaña «Actualizaciones» tiene estos controles:

- **Buscar versiones nuevas de Tiresias TTS automáticamente** (Alt+U): marcada de fábrica. Una vez al día (la primera, unos segundos después de arrancar NVDA) el complemento pregunta a GitHub si hay una versión más reciente. No envía ningún dato suyo ni de su equipo. Si la hay, abre un diálogo que la ofrece.
- **Actualizar los idiomas y el manual automáticamente** (Alt+I): marcada de fábrica. Una vez al día descarga las traducciones del complemento y los manuales nuevos, si los hay, sin esperar a otra versión. Se ven tras reiniciar NVDA. Los idiomas en los que habla la voz forman parte del motor y solo cambian con una versión nueva del complemento.
- **Buscar una versión nueva ahora** (Alt+V): hace la búsqueda en el momento y dice el resultado.
- **Buscar idiomas y documentación nuevos ahora** (Alt+D): lo mismo para las traducciones y los manuales.
- **Eliminar todo rastro de Tiresias TTS al desinstalar el complemento** (Alt+E): desmarcada de fábrica. Se explica en el apartado siguiente.

Las casillas se guardan al pulsar Aceptar o Aplicar y actúan al momento, sin reiniciar NVDA. En modo seguro y en la versión de NVDA de la Tienda de Windows no se busca nada.

Cuando hay una versión nueva se abre el diálogo «Versión nueva de Tiresias TTS», con estos controles:

- **Versión** (Alt+V): la versión publicada, la que tiene y el tamaño de la descarga.
- **Novedades** (Alt+N): lo que cambia, en un campo de solo lectura.
- **Estado** (Alt+E): lo que el actualizador está haciendo, o el error si algo falla. Debajo hay una barra de progreso; el avance se lee en este campo.
- **Descargar e instalar** (Alt+D): descarga el paquete, comprueba que su tamaño y su SHA-256 son los del manifiesto firmado por el autor y lo instala. NVDA pedirá reiniciar.
- **Recordar más tarde** (Alt+T, o Escape): cierra el diálogo; la versión se volverá a ofrecer otro día. Durante la descarga, la cancela.
- **Omitir esta versión** (Alt+O): no vuelve a ofrecer esa versión; las posteriores sí.

Solo se instala lo que lleva la firma del autor. Si no hay conexión o algo falla, una búsqueda automática no dice nada y lo apunta en el registro de NVDA; una búsqueda pedida con el botón dice qué ha pasado.

Tras un fallo, la búsqueda automática espera una hora, y el doble con cada fallo seguido, hasta un día. Si la versión publicada no es válida, espera un día; si GitHub ha limitado las consultas, lo que GitHub pida, entre una hora y un día. Reiniciar NVDA no acorta esa espera. Los botones buscan siempre en el momento.

### Borrado completo al desinstalar

Si la casilla «Eliminar todo rastro de Tiresias TTS al desinstalar el complemento» está marcada cuando se desinstala el complemento, al reiniciar NVDA se borra también todo lo que ha dejado: los ajustes de voz de Tiresias en la configuración normal y en todos los perfiles de configuración, los diccionarios de voz de NVDA de sus voces, la carpeta `tiresias` de la configuración (con `diccionario.txt`, `perfiles.json` y estas opciones) y los gestos asignados a sus órdenes. Si Tiresias era el sintetizador elegido, NVDA vuelve a su sintetizador por defecto.

Si no está marcada, todo eso se conserva para una instalación posterior. Actualizar el complemento nunca borra nada.

### Acerca de

El cuadro «Acerca de» (Alt+D), en la pestaña del mismo nombre, es un texto de solo lectura con la versión del complemento, la versión del motor, el autor y la licencia. El botón «Ayuda» (Alt+Y) abre este manual en el navegador. Para la ayuda de un solo control, use Control+H.

## Solución de problemas

- **Tiresias no aparece en la lista de sintetizadores.** Compruebe que su NVDA es la 2026.1 o posterior y que el complemento está habilitado en la Tienda de complementos. Si un antivirus ha puesto en cuarentena `tiresias.dll`, restáurelo y reinstale el complemento.
- **NVDA dice que el complemento es incompatible.** Su versión de NVDA es anterior a la 2026.1 o posterior a las probadas. Busque una versión más reciente de Tiresias TTS.
- **Hay demasiadas pausas o los puntos se marcan demasiado.** Ponga «Pausas» en «Acortar todas las pausas», en la categoría Voz.
- **Quiero los valores estándar de la voz.** Use el botón «Restablecer la voz a los valores de fábrica» de la pestaña «Perfiles».
- **Tras cambiar de sintetizador, las opciones de Voz no hacen nada.** Es un fallo de NVDA 2026.3: si se cambia de sintetizador con las opciones abiertas, la categoría Voz puede seguir mostrando los controles del sintetizador anterior. Tiresias lo corrige al momento cuando el complemento está instalado y habilitado. Si aun así le ocurre, cierre las opciones de NVDA y vuelva a abrirlas.
- **No encuentra versiones nuevas.** La búsqueda necesita conexión a Internet y acceso a GitHub. GitHub limita las consultas por hora de cada conexión, sumando todos los equipos que la comparten; si el mensaje habla de ese límite, espere una hora. El motivo exacto queda en el registro de NVDA, en una línea que empieza por «Tiresias».
- **Quiero oír justo lo que está escrito.** Ponga «Lectura del texto» en «Tal como está escrito», en la categoría Voz.
- **No se dicen los símbolos o se dicen demasiados.** Lo decide el nivel de puntuación de NVDA (NVDA+P).
- **Los emojis se oyen de forma distinta a la esperada.** NVDA convierte muchos emojis en texto antes de que lleguen al motor. Para que no se lean, ponga «Emojis» en «No leer», en la pestaña «Lectura», y desmarque en la categoría Voz de NVDA la opción de datos del Consorcio Unicode.
- **La voz suena apagada o demasiado aguda.** Revise «Frecuencia de muestreo» y «Tamaño de cabeza» en la categoría Voz, y «Agudos» y «Carácter del sonido» en la pestaña «Sonido», o use el botón para restablecer la voz.
- **No se oye nada tras cambiar de dispositivo de sonido.** Tiresias vuelve a abrir el dispositivo en la frase siguiente. Si no se recupera, pulse NVDA+Control+S y vuelva a elegir Tiresias TTS.
- **Una palabra del diccionario no cambia.** Compruebe que está escrita igual que en el texto y que ha pulsado Aceptar o Aplicar. Use el botón «Probar».
- **Un perfil no cambia algún ajuste.** Los perfiles de la versión 1.1.0 se traducen a los ajustes de ahora. Si uno trae algo que esta versión no conoce, el resto se aplica y un mensaje dice cuántos ajustes no se pudieron aplicar.
- **Para informar de un fallo**, ponga el nivel de registro de NVDA en «Depuración» (menú de NVDA, Preferencias, Opciones, General), repita el problema y adjunte el registro (menú de NVDA, Herramientas, Ver registro). Las líneas de este complemento empiezan por «Tiresias».

## Licencia

Copyright (C) 2026 Héctor J. Benítez Corredera.

- Tiresias TTS, tanto el complemento como el motor de voz `tiresias.dll`, es software libre: puede redistribuirlo y modificarlo bajo los términos de la Licencia Pública General de GNU, versión 2 o (a su elección) cualquier versión posterior. Se distribuye con la esperanza de que sea útil, pero SIN NINGUNA GARANTÍA. El texto de la licencia está en el archivo `COPYING.txt` del complemento.
- Los nombres de los emojis proceden de Unicode CLDR, bajo la licencia Unicode License v3 (Unicode-3.0).

## Historial

### Versión 1.3.9

- Complemento de NVDA: si falla una búsqueda automática de versiones o de idiomas, la espera hasta el intento siguiente se guarda y ya no se pierde al reiniciar NVDA ni al quitar y volver a poner la opción. Con cada fallo seguido se dobla, de una hora hasta un día. Si lo publicado no es válido, se espera un día.
- Complemento de NVDA: si GitHub limita las consultas, las búsquedas automáticas esperan lo que pida, entre una hora y un día. La búsqueda hecha con el botón no espera nunca, y ahora dice que el motivo es ese límite y no la conexión.
- Complemento de NVDA: una fecha dañada o un cambio de la hora del equipo ya no pueden parar ni repetir las búsquedas automáticas.

### Versión 1.3.8

- Español de España: la «sh» de «share», «show» o «sushi» vuelve a decirse con el sonido inglés, como antes de la 1.3.7. Quien la prefiera como una «s», igual que en Reloq-C, tiene que quitar la marca de «Leer las palabras inglesas y las marcas como se dicen». En las demás variantes se dice siempre con el sonido inglés.
- «Audible» se lee como la palabra española, y no «ódibol» como la marca.
- Quien tenga la 1.3.6 o una anterior en NVDA o en SAPI 5 tiene que instalar esta a mano, por el cambio de clave de la 1.3.7. Desde la 1.3.7 llega con el actualizador.

### Versión 1.3.7

- Complemento de NVDA y voces SAPI 5: esta versión hay que descargarla e instalarla a mano, encima de la anterior, una sola vez. Cambia la clave con la que se firman las actualizaciones, y las versiones anteriores no la reconocen: dirán que la firma no es válida. Las siguientes volverán a llegar desde el actualizador. En Android no cambia nada.
- Español de España: la «sh» de «share», «show», «flash» o «sushi» se dice como una «s», igual que en Reloq-C. En las demás variantes sigue con el sonido inglés.
- «Camping», «parking», «marketing» y las demás palabras acabadas en «-ng» ya no llevan el acento al final ni se les oye la «g»: «cámpin», «párkin», «márketin».
- «Samurai», «Dubai», «Shanghai» y las demás acabadas en «ai», «ei» u «oi» sin tilde llevan el acento al final.

### Versión 1.3.6

- Complemento de NVDA: al escribir por palabras, la «y» suelta ya no se dice «i griega», sino como en «pan y vino», igual que en Eloquence. Lo mismo con las palabras de una letra en catalán, gallego, italiano y portugués. Al moverse por caracteres se sigue diciendo su nombre.
- «Los puritanos de todo y los»: cuando la frase termina en la misma palabra pequeña, la primera ya no se lleva el acento de la que va detrás. Mejora en español, francés, inglés e italiano.
- Español: «la», «las», «una», «unos» y «unas» llevan acento cuando la frase o el renglón acaba en ellas, como en Reloq-C.
- Una letra o un número que se dice solo, como la «a» al escribir por palabras, ya no sube de tono: baja como en Eloquence.

### Versión 1.3.5

- Las palabras que se dicen solas suben de tono en la sílaba acentuada, como en Reloq-C. En algunas, como «fácil», «azúcar», «señor» o «había», faltaba esa subida o el tono bajaba demasiado pronto.
- Los adverbios en «-mente» dichos solos, como «realmente» o «lentamente», suben de tono dos veces, como en Reloq-C. Sonaban planos.

### Versión 1.3.4

- La última vocal de los apellidos y palabras acabados en «r» o «l», como «Alcántar», «Héctor», «dólar» o «túnel», dura lo que en Reloq-C. En «Alcántar» duraba la mitad y el final sonaba cortado.
- La «t», la «p» y la «k» ya no se pierden con la voz rápida: «tiene» sonaba a «iene», y la letra «t», a «e». También en gallego, euskera y catalán.
- La «d» final de «build», «gold» o «stand» se apaga suave. En el español de España sonaba a «p».
- Las letras y las palabras de una sílaba dichas solas, como «e», «te», «web» o «plan», duran y suben de tono como en Reloq-C.

### Versión 1.3.3

- «wxPython», escrito de cualquier manera, se lee como una sola palabra, y «python» se lee como se escribe, «píton».
- El signo de «__init__» o «mi_variable» se llama «guion subrayado» y no «guion bajo».
- La hache muda del final ya no se lleva el acento: «Sarah» suena «sára» y no «sará»; igual «Noah», «Deborah» o «Hannah».
- La «t», la «k» y la «p» finales, como en «init», «robot» o «clic», se sueltan con un soplo más flojo. También en catalán, gallego y euskera.

### Versión 1.3.2

- La jota tras ene suena como jota y no como una «k»: «Ángel», «monja», «naranja», «en general». También es más clara al empezar palabra: «jueves», «Jesús».
- En los demás idiomas, varias consonantes con soplo, como la efe, empiezan con toda su fuerza, como en Eloquence.

### Versión 1.3.1

- Pestaña nueva, «Anillo de opciones»: elija qué ajustes se recorren con NVDA+Control+flechas.
- Las palabras escritas con mayúscula y sin su tilde se leen bien: «Angel», «Ultimo», «Martinez», y en francés, «Etre» o «Eglise».
- «Y», «O» y las demás conjunciones con mayúscula en medio de un texto ya no se leen como letras: «Y así. . Y este».
- Gallego: la elle suena como en castellano y la equis de «xente», como la «sh» inglesa.
- Euskera: la equis suena también como la «sh» inglesa.
- Más palabras escritas enteras en mayúsculas se leen y no se deletrean, sobre todo en catalán: «TOTS», «DELS», «TEST».

### Versión 1.3.0

- Melodía más cercana a la de Eloquence en inglés británico, francés de Canadá, catalán, francés e inglés de Estados Unidos.
- Inglés, francés y alemán: las palabras pequeñas llevan fuerza donde la llevan en Eloquence, sobre todo en frases cortas como «How are you?» o «This is it». Dichas solas, suenan enteras.
- Letras sueltas y siglas con una duración más parecida a la de Eloquence en portugués de Brasil y francés de Canadá.
- Las voces Ícaro, Dafne, Manto, Hécuba y Néstor suenan más parecidas a las de Eloquence.
- Gallego y euskera: el tono sube en la sílaba acentuada, como en las grabaciones de hablantes nativos.

### Versión 1.2.0

- Menos opciones y más claras: de 37 ajustes se pasa a 29, sin dos que hagan lo mismo. Lo elegido en la versión 1.1.0 se conserva.
- «Lectura del texto»: tal como está escrito, como Eloquence o todo desarrollado. De fábrica, «1 GB» ya no se convierte en «un gigabyte».
- Pausas personalizadas, en milisegundos.
- Velocidad propia para las letras sueltas y el deletreo.
- Orden para pasar al siguiente perfil de voz.
- El diccionario importa los de Eloquence.
- Melodía más cercana a la de Eloquence en inglés, alemán, francés, francés de Canadá y portugués de Brasil: se aparta de la suya entre un 10 y un 20 % menos.
- Inglés británico: las preguntas de sí o no suben al final y las que empiezan por «what», «where» o «who» bajan, como en Eloquence.
- «R$ 15,50» y «US$ 20» se leen con el nombre de la moneda.

### Versión 1.1.0

- La voz se acerca mucho más a Eloquence: timbre, ritmo y melodía aprendidos de él en los diez idiomas que habla. Los demás suenan con la misma voz.
- Idiomas nuevos: francés de Canadá y finés.
- Control+H dice para qué sirve el ajuste enfocado y qué valor se aconseja.
- Ajustes nuevos: palabras inglesas y marcas como se dicen, agudos extendidos, graves, entonación de las preguntas, números largos cifra a cifra y transiciones suaves.
- Se leen mejor las abreviaturas, las unidades, las fechas, las horas, los teléfonos y las palabras que se escriben igual y se dicen de dos maneras.
- La categoría «Tiresias TTS» de las opciones está repartida en pestañas, y todos sus controles tienen tecla de acceso.
- Actualizador del complemento y de sus traducciones y manuales, con descargas firmadas.
- Casilla para borrar todo rastro de Tiresias TTS al desinstalar.
- Tiresias ya no copia los ajustes de otro sintetizador: empieza con sus valores de fábrica, y el modo de pausas inicial es «No acortar».
- La categoría Voz de NVDA se pone al día al cambiar de sintetizador con las opciones abiertas.
- El sonido se entrega al reproductor de NVDA en trozos mayores, para evitar chasquidos al empezar a hablar.
- La lista completa está en el registro de cambios del proyecto.

### Versión 1.0.0

- Primera versión.
