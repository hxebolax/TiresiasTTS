# Manual de usuario de Tiresias TTS

Este manual explica cómo instalar y usar Tiresias TTS, versión 1.3.9, con NVDA, con Android, con otros programas de Windows, con Linux, con macOS y desde la línea de órdenes. Está escrito para leerse con un lector de pantalla: puede moverse por él saltando de encabezado en encabezado.

English version: [docs/en/manual.md](../en/manual.md).

## Contenido

- [Qué es Tiresias](#qué-es-tiresias)
- [Instalación en NVDA](#instalación-en-nvda)
- [Instalación en Android](#instalación-en-android)
- [Instalación en Windows para otros programas](#instalación-en-windows-para-otros-programas)
- [Instalación en Linux](#instalación-en-linux)
- [Instalación en macOS](#instalación-en-macos)
- [Elegir la voz y el idioma](#elegir-la-voz-y-el-idioma)
- [Todos los ajustes, uno a uno](#todos-los-ajustes-uno-a-uno)
- [Valores recomendados](#valores-recomendados)
- [Cómo lee Tiresias el texto](#cómo-lee-tiresias-el-texto)
- [Diccionario de pronunciación](#diccionario-de-pronunciación)
- [Perfiles](#perfiles)
- [Órdenes dentro del texto](#órdenes-dentro-del-texto)
- [Canto](#canto)
- [La herramienta de línea de órdenes](#la-herramienta-de-línea-de-órdenes)
- [Preguntas frecuentes](#preguntas-frecuentes)
- [Solución de problemas](#solución-de-problemas)

## Qué es Tiresias

Tiresias TTS es un sintetizador de voz por formantes y reglas. El sonido no procede de grabaciones de una persona ni de una red neuronal: lo calcula un modelo matemático del aparato fonador a partir de reglas escritas para cada idioma.

El mismo motor habla en cinco plataformas:

- NVDA, con un complemento.
- Android, con una aplicación que lo pone como voz del sistema para TalkBack y los demás programas.
- Windows, con voces SAPI 5 para JAWS y los demás programas que las admiten.
- Linux, con un módulo de Speech Dispatcher, el servicio con el que habla Orca.
- macOS, con una aplicación que da sus voces al sistema y a VoiceOver.

Esto tiene consecuencias que conviene conocer antes de instalarlo:

- La voz suena sintética, del estilo de los sintetizadores clásicos de los lectores de pantalla.
- Empieza a hablar de inmediato y se calla de inmediato.
- Dice siempre lo mismo de la misma manera.
- Se puede acelerar mucho sin que se rompa el sonido.
- Funciona sin conexión. No envía ningún dato a ningún sitio. Solo se usa la red para buscar versiones nuevas en GitHub, y se puede desactivar.

Está hecho para poder sustituir a Eloquence. Su timbre, su ritmo y su melodía se han aprendido de él, y se le parece mucho, pero no es Eloquence: es un programa distinto, con código propio. La procedencia del motor se explica en el fichero [NOTICE](../../NOTICE).

## Instalación en NVDA

Requisitos: NVDA 2026.1 o posterior, hasta la 2027.1, en Windows de 64 bits. Las versiones anteriores de NVDA son de 32 bits y no pueden cargar el motor.

1. Localice el fichero `tiresiasTTS-1.3.9.nvda-addon` en el Explorador de archivos.
2. Pulse Intro sobre él.
3. NVDA pregunta si quiere instalar el complemento. Responda que sí.
4. Reinicie NVDA cuando lo pida.
5. Pulse NVDA+Control+S para abrir el diálogo «Seleccionar sintetizador».
6. Elija «Tiresias TTS» en la lista y pulse Intro.

Si alguna vez NVDA se queda sin voz, pulse NVDA+Control+S y elija otro sintetizador, por ejemplo eSpeak NG.

El manual completo del complemento, con todas las teclas del panel de preferencias, está en [nvda/addon/doc/es/readme.md](../../nvda/addon/doc/es/readme.md). Una vez instalado, también se abre con el botón «Ayuda» de la categoría «Tiresias TTS» de las opciones de NVDA.

Estado de las pruebas: el complemento tiene pruebas automáticas, que se ejecutan fuera de NVDA. Quienes han preparado esta documentación no lo han probado dentro de un NVDA real. El autor sí lo ha instalado en su NVDA y dice que le gusta cómo suena. Si encuentra un fallo, por favor, comuníquelo.

## Instalación en Android

Requisitos: Android 7.0 o posterior. La aplicación solo pide permisos para actualizarse: Internet e instalar aplicaciones.

Aviso importante: la aplicación se ha compilado y tiene pruebas unitarias, pero no tiene pruebas instrumentadas, y su documentación da como pendientes todas las comprobaciones en un dispositivo con TalkBack. Si depende de TalkBack, haga la primera prueba en un dispositivo secundario o con otra persona cerca, porque si algo fallara podría quedarse sin voz hasta volver al motor anterior.

1. Copie el fichero `TiresiasTTS-1.3.9.apk` al teléfono.
2. Ábralo desde el gestor de archivos. Android puede pedirle que permita instalar aplicaciones desde ese origen.
3. Abra la aplicación Tiresias TTS.
4. Pulse el botón «Establecer Tiresias como voz del sistema». Se abren los ajustes de Android de «Salida de texto a voz».
5. En «Motor preferido», elija Tiresias TTS.
6. Vuelva a la aplicación. La pantalla principal dice si Tiresias ya es la voz del sistema.

Si el botón del paso 4 no abre esos ajustes en su dispositivo, vaya a Ajustes, Accesibilidad, Salida de texto a voz.

Si TalkBack sigue hablando con la voz anterior, abra los ajustes de TalkBack, entre en «Ajustes de texto a voz» y elija Tiresias TTS como motor preferido también allí.

La zona «Probar la voz» de la aplicación habla con el motor directamente, así que funciona aunque Tiresias todavía no sea la voz del sistema. Es una buena forma de oír la voz antes de cambiar nada.

La documentación de la aplicación, con los pasos de comprobación con TalkBack, está en [android/README.md](../../android/README.md). La aplicación trae además su propia ayuda, en el apartado «Ayuda».

## Instalación en Windows para otros programas

Requisitos: Windows 10 o posterior, de 64 bits. El instalador `TiresiasTTS-1.3.9-SAPI5.exe` da de alta voces SAPI 5 para los programas de 64 y de 32 bits, y los idiomas, las voces y los ajustes se eligen en el programa «Ajustes de las voces de Tiresias». Los pasos están en la [guía de las voces para Windows](windows_sapi.md).

Para NVDA no hacen falta estas voces: use el complemento.

## Instalación en Linux

Requisitos: Speech Dispatcher 0.11 o posterior. Hay un paquete `.deb` para Debian, Ubuntu y derivadas, y un `.tar.gz` con instalador para las demás distribuciones. Los pasos, también para elegir la voz en Orca, están en la [guía de Linux](linux.md).

## Instalación en macOS

Requisitos: macOS 13 o posterior, en un Mac con procesador Apple o Intel. La aplicación «Tiresias TTS» da sus voces a VoiceOver y al resto del sistema. No está firmada con un certificado de Apple, y macOS puede no ofrecer las voces de una aplicación sin esa firma. Es la versión menos probada: nadie la ha usado todavía con VoiceOver. Los pasos y las limitaciones están en la [guía de macOS](macos.md).

## Elegir la voz y el idioma

En Tiresias la voz y el idioma son dos cosas independientes. La voz es el personaje que habla. El idioma decide cómo se pronuncia el texto y cómo se leen los números, las fechas y los símbolos. Cualquier voz habla cualquier idioma.

### Las voces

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

En el motor, los ajustes de timbre (tamaño de cabeza, aspereza, soplo, temblor y tono) se suman a los rasgos propios de cada voz. Por eso un mismo valor no suena igual en todas.

### Los idiomas

Tiresias habla español de España y nueve variantes más del español (Andalucía, Canarias, México, Estados Unidos, Río de la Plata, Colombia, Caribe, Chile, Perú y Andes, y un español latinoamericano neutro), inglés de Estados Unidos y del Reino Unido, portugués de Brasil y de Portugal, francés de Francia y de Canadá, italiano, alemán, finés, gallego, catalán (central, valenciano y balear) y euskera. La lista completa con sus códigos y rasgos está en [Idiomas y variantes](idiomas.md).

### Dónde se eligen

- En NVDA: el ajuste «Voz» elige el personaje y el ajuste «Variante» elige el idioma. Los dos están en las opciones de NVDA, categoría Voz (NVDA+Control+V), y en el anillo de ajustes de voz.
- En Android: en la pantalla principal de la aplicación, zona «Voz», o en «Más ajustes», «Voz para cada idioma». Allí puede elegir además una voz distinta para cada idioma. La primera vez, la aplicación elige el idioma del sistema si Tiresias lo tiene.
- En Windows, con SAPI 5: la pestaña «Voces» de «Ajustes de las voces de Tiresias» decide qué idiomas y qué voces ven los programas. Cada combinación aparece como una voz, por ejemplo «Tiresias TTS Manto - Español (España)», y se elige en cada programa.
- En Linux: en Orca o en el programa que hable con Speech Dispatcher. Las voces se llaman con el nombre y el código del idioma, por ejemplo «Manto-es-ES».
- En macOS: en los ajustes de VoiceOver o de contenido leído del sistema. Las voces empiezan por «Tiresias», por ejemplo «Tiresias Manto».
- En la línea de órdenes: con las opciones `-v` y `-i`.

### Cambio automático de idioma

- En NVDA, si activa «Cambio automático de idioma (cuando sea soportado)», Tiresias cambia de idioma cuando el documento lo indica y vuelve después al idioma elegido. Si el idioma indicado no existe en Tiresias, sigue en el idioma elegido.
- En Android, la aplicación que habla pide el idioma. La variante la decide usted: si elige «Español (España)» en «Idioma predeterminado», así suena todo el español, aunque el teléfono esté en español de México. Para usar otra variante solo en TalkBack, elija en él una voz con nombre, como «es-MX-atlas». Si prefiere que Tiresias hable siempre en su idioma predeterminado, active «Hablar siempre en el idioma predeterminado» en el apartado «Android y TalkBack».

## Todos los ajustes, uno a uno

Cada ajuste aparece aquí con su clave interna (la que se usa en la línea de órdenes y en la interfaz C), con su rango y su valor inicial en el motor, y con el nombre y el comportamiento que tiene en NVDA y en Android. La referencia técnica de cada uno está en [Parámetros y voces](parametros.md).

### Dónde está cada ajuste

- En NVDA, a la vista quedan 14 ajustes, en las opciones, categoría Voz, y en el anillo de ajustes de voz, que puede cambiar en la pestaña «Anillo de opciones» de la categoría «Tiresias TTS»: voz, variante, velocidad, potenciador de velocidad, tono, entonación, volumen, tamaño de cabeza, rugosidad, soplo, pausas, lectura del texto, lectura de números y frecuencia de muestreo. Los otros 15 están en la categoría «Tiresias TTS» de las opciones, en las pestañas «Sonido», «Entonación y pausas» y «Lectura».
- En Android, los principales están en la pantalla principal de la aplicación, en la zona «Voz»: idioma, voz, velocidad, potenciador de velocidad, tono, entonación, volumen, tamaño de cabeza, rugosidad, soplo y pausas. En «Más ajustes», el apartado «Ajustes avanzados de la voz» tiene todos los ajustes de la voz, por grupos, y «Lectura de símbolos, números y emojis», solo los de la lectura y el deletreo. Los nombres y las opciones son casi todos los mismos que en NVDA. La aplicación añade el nivel de puntuación.
- En Windows, con SAPI 5, y en macOS, los ajustes tienen los mismos nombres que en NVDA y están en las pestañas «Voz», «Sonido» y «Lectura»: en Windows, del programa «Ajustes de las voces de Tiresias»; en macOS, de la aplicación «Tiresias TTS». Hay dos diferencias: la velocidad se llama «Velocidad normal», y en lugar del potenciador hay, en Windows, una «Velocidad máxima».
- En Linux no hay ventana de ajustes. Se escriben por su clave del motor, uno por línea, como `tono=60`, en el fichero `~/.config/tiresias/ajustes.txt`. Los de todo el equipo están en `/etc/tiresias/ajustes.txt`.
- En la línea de órdenes, todos se fijan con la opción `-p` y la clave del motor.

El complemento de NVDA y la aplicación de Android ya no enseñan algunos parámetros del motor, porque el lector de pantalla hace lo mismo por su cuenta o porque casi nadie los cambiaba. Esos parámetros siguen en el motor. Al actualizar desde la versión 1.1.0, sus ajustes se conservan, traducidos a los nuevos. En Android también se traducen los perfiles y las copias de seguridad.

### Las escalas: el motor, NVDA y Android

El complemento de NVDA y la aplicación de Android no enseñan los números del motor tal cual. Usan las mismas escalas que el complemento IBMTTS de NVDA, para que quien viene de Eloquence pueda poner los mismos números. Las diferencias con el motor son estas:

- Velocidad: en NVDA y en Android va de 0 a 100, y ese intervalo corresponde a los valores 40 a 156 del motor. En el motor va de 0 a 250 y el ritmo normal es el 50.
- Potenciador de velocidad: en NVDA y en Android multiplica la velocidad por 1,6. El ajuste `acelerar` del motor, que suma 60 puntos, solo se usa desde la línea de órdenes y la interfaz C.
- Tono, entonación y tamaño de cabeza: en NVDA y en Android son valores absolutos. Un tono de 65, por ejemplo, es el de una voz masculina normal. En el motor son relativos a la voz: 50 deja el rasgo propio de la voz y cada punto de más o de menos lo mueve un punto.
- Rugosidad y soplo: en NVDA y en Android son valores absolutos y no pueden bajar de los propios de la voz. En el motor se suman desde 0 a los de la voz.
- Al cambiar de voz en NVDA o en Android, el tono, la entonación, el tamaño de cabeza, la rugosidad y el soplo se colocan en los valores propios de la voz nueva.
- Pausas: en NVDA y en Android hay un ajuste «Pausas» con cuatro opciones y dos duraciones en milisegundos. En el motor solo hay tres escalas de duración.

En Windows con SAPI 5, en Linux y en macOS los valores son los del motor: en el tono, la entonación y el tamaño de cabeza, 50 es lo propio de cada voz. En Windows y en macOS, las pausas se escriben en milisegundos, como en NVDA. La velocidad la pide cada programa, a partir de la que usted haya puesto como normal.

En NVDA, Tiresias empieza con sus propios valores iniciales, pensados para quien estrena el sintetizador. No copia nada de otros sintetizadores.

Usar las mismas escalas no significa que la voz suene idéntica a Eloquence. Es una voz propia.

### Valores iniciales

- En el motor, en la línea de órdenes, en Windows con SAPI 5, en Linux y en macOS: los que se indican en cada ajuste.
- En NVDA: voz Tiresias, velocidad 50, tono 65, entonación 30, tamaño de cabeza 50, rugosidad 0, soplo 0, pausas en «No acortar», el texto leído «Como Eloquence», los números como cantidades y 11 025 Hz. El volumen empieza en 92.
- En Android: voz Tiresias, el idioma del sistema si Tiresias lo tiene y, si no, español de España, velocidad 55, potenciador desactivado, tono 65, entonación 35, volumen 95, tamaño de cabeza 50, rugosidad 0, soplo 0, «Acortar todas las pausas», el texto leído «Como Eloquence», los números como cantidades, los emojis completos, nivel de puntuación «Alguna» y 22 050 Hz.

### Velocidad y ritmo

#### Velocidad

- Clave: `velocidad`. En el motor, de 0 a 250. Valor inicial: 50.
- Para qué sirve: lo rápido que habla la voz. En la escala del motor, 50 es el ritmo normal, unas 176 palabras por minuto, 100 es unas 2,7 veces más rápido y 150, unas 7,2 veces. El motor no pasa de 12 veces el ritmo normal, pida lo que se le pida.
- En NVDA y en Android: «Velocidad», de 0 a 100, con la escala de IBMTTS. Con 10 suena al ritmo de una conversación. Con 55, unas tres veces más deprisa. Con 100, unas ocho veces.
- En Android, la velocidad que elija en los ajustes de Android o de TalkBack multiplica además la de Tiresias, salvo que desactive «Respetar la velocidad del sistema».
- En Windows con SAPI 5 y en macOS: «Velocidad normal (50: natural)», de 0 a 100, con la escala del motor. Es la que se oye cuando el programa pide su velocidad normal.

#### Acelerar y potenciador de velocidad

- Clave: `acelerar`. 0 (desactivado) o 1 (activado). Valor inicial: 0.
- Para qué sirve en el motor: suma 60 puntos a la velocidad.
- En NVDA y en Android: «Potenciador de velocidad». Multiplica la velocidad por 1,6, como en IBMTTS. Es para quien ya escucha muy deprisa y se le queda corto el valor 100. El límite de 12 veces el ritmo normal sigue valiendo.
- En Windows con SAPI 5 y en Linux no hay potenciador. La «Velocidad máxima», de 3 a 12 y con 6 de valor inicial, dice cuántas veces más deprisa que la normal habla la voz cuando el programa pone su velocidad al máximo. Su clave es `velocidad_maxima`.
- En macOS no se ofrece: cuánto acelera la voz lo decide el sistema.

### Tono y melodía

#### Tono

- Clave: `tono`. De 0 a 100. Valor inicial: 50.
- Para qué sirve: lo grave o aguda que es la voz. En el motor, 50 es el tono propio de cada voz.
- En NVDA y en Android: «Tono», valor absoluto de 0 a 100. La voz Tiresias tiene 65.

#### Entonación

- Clave: `entonacion`. De 0 a 100. Valor inicial: 50.
- Para qué sirve: cuánto sube y baja el tono al hablar. En el motor, 50 es la entonación propia de cada voz. Como el ajuste se suma a ella, la voz Talos, que no tiene ninguna, es monótona con 50 o menos y gana melodía por encima de 50.
- En NVDA y en Android: «Entonación». En los dos es un valor absoluto: con 0 la voz es monótona. La voz Tiresias tiene 30.

#### Énfasis

- Clave: `enfasis`. De 0 a 100. Valor inicial: 50.
- Para qué sirve: cuánto se alargan las sílabas tónicas respecto a las demás. Más énfasis marca más el ritmo de las palabras.
- En NVDA: «Énfasis», en la pestaña «Entonación y pausas». En Android: «Énfasis».

#### Entonación de las preguntas

- Clave: `preguntas`. De 0 a 2. Valor inicial: 2.
- Para qué sirve: con 2, en inglés de Estados Unidos y en alemán suben al final todas las preguntas, como en Reloq-C, y en los demás idiomas suenan como al hablar. Con 0, suenan como al hablar en todos los idiomas. Suben al final las que se contestan con sí o no, como «¿Vienes mañana?». Bajan las que empiezan por una palabra interrogativa, como «¿Cuándo vienes?», y las que dan a elegir, como «¿Vienes o te quedas?». Con 1 suben todas, para reconocerlas siempre de oído.
- En NVDA: «Entonación de las preguntas», en la pestaña «Entonación y pausas», con las opciones «Como la voz clásica» (2), «Como al hablar» (0) y «Suben todas» (1). En Android: «Entonación de las preguntas», con las mismas opciones.

### Volumen

#### Volumen

- Clave: `volumen`. De 0 a 100. Valor inicial: 92.
- Para qué sirve: lo fuerte que suena la voz, aparte del volumen del equipo. Con 92 suena igual de fuerte que los sintetizadores clásicos. De ahí a 100 sube bastante más, hasta el doble de amplitud, y un limitador suave evita que sature.
- En NVDA y en Android: «Volumen», con el mismo valor que en el motor.

### Timbre

#### Tamaño de cabeza

- Clave: `cabeza`. De 0 a 100. Valor inicial: 50.
- Para qué sirve: cambia el cuerpo de la voz. Más alto, la voz suena más grande y oscura. Más bajo, más pequeña y aguda. En el motor, 50 es el tamaño propio de la voz.
- En NVDA y en Android: «Tamaño de cabeza», valor absoluto. 50 es una cabeza de tamaño medio.

#### Aspereza o rugosidad

- Clave: `aspereza`. De 0 a 100. Valor inicial: 0.
- Para qué sirve: añade ronquera. Hace irregulares los ciclos de la voz, como en una voz cascada.
- En NVDA y en Android: «Rugosidad». No puede bajar de la rugosidad propia de la voz.

#### Soplo

- Clave: `soplo`. De 0 a 100. Valor inicial: 0.
- Para qué sirve: añade aire a la voz y la hace más velada. Si la suma del soplo de la voz y el de este ajuste llega a 100, la voz susurra.
- En NVDA y en Android: «Soplo». No puede bajar del soplo propio de la voz.

#### Brillo

- Clave: `brillo`. De 0 a 100. Valor inicial: 50.
- Para qué sirve: refuerza o suaviza los agudos. Por encima de 50 la voz es más nítida y penetrante. Por debajo, más apagada.
- En NVDA: «Agudos», en la pestaña «Sonido». En Android: «Agudos».

#### Tensión

- Clave: `tension`. De 0 a 100. Valor inicial: 50.
- Para qué sirve: lleva la voz de relajada (valores bajos) a tensa y apretada (valores altos).
- En NVDA: «Tensión de la voz», en la pestaña «Sonido». En Android: «Tensión de la voz».

#### Claridad de consonantes

- Clave: `claridad`. De 0 a 100. Valor inicial: 50.
- Para qué sirve: por encima de 50, alarga un poco las consonantes y las hace más fuertes, sobre todo el golpe de la pe, la te y la ka y el roce de la ese, la efe, la zeta y la jota. Ayuda a entender las palabras a velocidades altas. Por debajo de 50, las suaviza.
- En NVDA: «Claridad de las consonantes», en la pestaña «Sonido». En Android: «Claridad de las consonantes».

#### Transiciones suaves

- Clave: `transiciones`. 0 o 1. Valor inicial: 0.
- Para qué sirve: con 0, la voz cambia a pasos diminutos, 200 veces por segundo, como Eloquence. Eso le da un ataque seco y nítido. Con 1, cada sonido se desliza hasta el siguiente y la voz es más redonda y suave.
- En NVDA y en Android: la opción «Suave» de «Carácter del sonido».

#### Temblor

- Clave: `temblor`. De 0 a 100. Valor inicial: 50.
- Para qué sirve: añade una ondulación lenta del tono. El valor 50 deja el temblor propio de cada voz: ninguno en las voces actuales. Por encima de 50 se añade temblor. Por debajo no se nota.
- En NVDA y en Android no se ofrece.

### Pausas

Las pausas se acortan solas al subir la velocidad. El motor no añade ningún silencio detrás de la última frase de un texto: lo que venga después lo decide el lector de pantalla.

#### Pausas, el ajuste de NVDA y de Android

No es un parámetro del motor, sino un ajuste del complemento y de la aplicación, parecido al de IBMTTS. Se llama «Pausas» y tiene estas opciones:

- «No acortar»: las pausas de los signos de puntuación tienen su duración natural, también al final del texto. Es la opción inicial en NVDA.
- «Acortar solo al final del texto»: pausas naturales dentro del texto y ninguna al final.
- «Acortar todas las pausas»: dentro del texto queda solo una separación muy breve y no hay ninguna pausa al final. Es la opción inicial en Android.
- «Personalizadas»: duran los milisegundos que usted elija. En NVDA se eligen en la categoría «Tiresias TTS», pestaña «Entonación y pausas». En Android, en «Ajustes avanzados de la voz», grupo «Pausas».

A ritmo normal, la pausa tras un punto dura unos 400 milisegundos sin acortar y unos 30 acortada, y la de una coma, unos 150 y unos 10.

Las dos duraciones en milisegundos solo cuentan con «Personalizadas». Al cambiar una de ellas, «Pausas» pasa sola a esa opción.

#### Duración de todas las pausas

- Clave: `pausas`. De 0 a 100. Valor inicial: 50.
- Para qué sirve: escala todas las pausas de puntuación. Con 50 quedan como están. Con 100 duran el doble. Con 0 desaparecen.
- En NVDA y en Android no se ofrece.

#### Pausa tras punto

- Clave: `pausa_frase`. De 0 a 300. Valor inicial: 50.
- Para qué sirve: el silencio al final de cada frase, tras punto, interrogación o exclamación. Con 50 y a ritmo normal dura 397 milisegundos. Con 100 dura el doble. Con 300, seis veces la natural.
- En NVDA: «Pausa al final de la frase, en milisegundos», en la pestaña «Entonación y pausas». Va de 0 a 2000 y la natural es 400. Al cambiarla, «Pausas» pasa a «Personalizadas». En Android: «Pausa al final de la frase», con el mismo intervalo y en pasos de 50 milisegundos.

#### Pausa tras coma

- Clave: `pausa_coma`. De 0 a 300. Valor inicial: 50.
- Para qué sirve: el silencio tras una coma o unos puntos suspensivos, y también tras punto y coma y dos puntos. Con 50 y a ritmo normal, dura 147 milisegundos tras coma y puntos suspensivos, 247 tras punto y coma y 397 tras dos puntos.
- En NVDA: «Pausa tras una coma, en milisegundos», en la pestaña «Entonación y pausas». Va de 0 a 800 y la natural es 150. Al cambiarla, «Pausas» pasa a «Personalizadas». En Android: «Pausa tras una coma», con el mismo intervalo y en pasos de 50 milisegundos.

### Sonido

#### Frecuencia de muestreo

- Clave: `frecuencia_muestreo`. Valores: 8000, 11025, 16000, 22050, 24000, 32000, 44100 o 48000 Hz. Valor inicial: 22050.
- Para qué sirve: la frecuencia del sonido que entrega el motor. El motor calcula siempre la voz a 11 025 Hz y después la convierte a la frecuencia elegida, de modo que subirla no añade información nueva a la voz. Con 8000 Hz el sonido es más apagado. El cambio se oye a partir de la frase siguiente.
- En NVDA y en Android: «Frecuencia de muestreo».
- En macOS no se ofrece: las voces suenan siempre a 22 050 Hz.

#### Carácter del sonido, el ajuste de NVDA y de Android

En NVDA y en Android, un solo ajuste reúne los agudos clásicos, los agudos extendidos y las transiciones suaves. En NVDA está en la pestaña «Sonido» y en Android, en «Ajustes avanzados de la voz», grupo «Sonido». Tiene cuatro opciones:

- «Como Eloquence», la inicial.
- «Rasposo, como en los años 90»: activa los agudos clásicos.
- «Suave»: activa las transiciones suaves.
- «Nítido, con más agudos»: pone los agudos extendidos a 100.

Los sonidos «Rasposo» y «Nítido» solo se notan con una frecuencia de muestreo de 16 000 Hz o más.

#### Agudos clásicos

- Clave: `agudos_clasicos`. 0 o 1. Valor inicial: 0.
- Para qué sirve: si está activado, la conversión de frecuencia se hace repitiendo muestras, como en los sintetizadores de los años noventa. La voz gana unos agudos más brillantes y con más grano. Si está desactivado, el sonido es más limpio.
- En NVDA y en Android: la opción «Rasposo, como en los años 90» de «Carácter del sonido».

#### Agudos extendidos

- Clave: `agudos_extendidos`. De 0 a 100. Valor inicial: 0.
- Para qué sirve: añade más agudos de los que da Eloquence, para que la ese, la efe y la te suenen más nítidas con buenos auriculares o altavoces. Con 0 el sonido es el de Eloquence a la frecuencia de muestreo elegida. Es distinto de «Agudos clásicos», que añade un brillo con grano: este es limpio.
- Se nota del todo con una frecuencia de muestreo de 22 050 Hz o más. Por debajo de 16 000 Hz, apenas.
- En NVDA y en Android: la opción «Nítido, con más agudos» de «Carácter del sonido».

#### Graves

- Clave: `graves`. De 0 a 100. Valor inicial: 50.
- Para qué sirve: refuerza o debilita los graves. Bájelo si la voz retumba en sus auriculares. Súbalo si suena delgada en altavoces pequeños.
- En NVDA: «Graves», en la pestaña «Sonido». En Android: «Graves».

### Puntuación, símbolos y emojis

#### Nivel de puntuación

- Clave: `puntuacion`. 0 ninguna, 1 alguna, 2 la mayoría, 3 toda. Valor inicial en el motor: 1.
- Para qué sirve: cuántos signos se dicen por su nombre. La lista de signos de cada nivel está en [Niveles de puntuación](#niveles-de-puntuación).
- En NVDA no se ofrece y vale siempre «ninguna», porque NVDA ya dice los símbolos según su propio nivel (NVDA+P).
- En Android: «Nivel de puntuación», con las opciones «Ninguna», «Alguna», «La mayoría» y «Toda».
- En Linux lo decide el programa que habla, por ejemplo Orca. En Windows con SAPI 5 y en macOS no aparece en los ajustes y vale «alguna».

#### Decir los emojis

- Clave: `emojis`. 0 o 1. Valor inicial: 1.
- Para qué sirve: si está activado, el motor dice el nombre de cada emoji y de los emoticonos de texto. Si está desactivado, se los salta.
- En NVDA: «Emojis», en la pestaña «Lectura», con las opciones «No leer», «Leer sin el tono de piel» y «Leer completos». En Android: «Emojis», con las mismas opciones.

#### Decir los tonos de piel

- Clave: `tonos_piel`. 0 o 1. Valor inicial: 1.
- Para qué sirve: si está desactivado, «pulgar hacia arriba tono de piel medio» se queda en «pulgar hacia arriba».
- En NVDA y en Android: va incluido en el ajuste «Emojis».

#### Agrupar repeticiones

- Clave: `repeticiones`. 0 o 1. Valor inicial: 1.
- Para qué sirve: una fila del mismo símbolo o del mismo emoji se dice una vez seguida del número de veces, por ejemplo «cara llorando de risa tres veces». Si está desactivado, se repite el nombre.
- En NVDA: «Contar los emojis repetidos», en la pestaña «Lectura». En Android: «Contar los símbolos y emojis repetidos».

### Números y palabras

#### Números

- Clave: `numeros`. 0 como cantidades, 1 cifra a cifra, 2 por pares. Valor inicial: 0.
- Para qué sirve: decide cómo se leen los números enteros. El número 1234 se lee «mil doscientos treinta y cuatro» como cantidad, «uno dos tres cuatro» cifra a cifra y «doce treinta y cuatro» por pares.
- En NVDA: «Lectura de números», con las opciones «Como cantidades», «Cifra a cifra», «Por pares» y «Números largos, cifra a cifra». Esta última usa el ajuste siguiente. En Android: «Lectura de números», con las mismas opciones.

#### Cifra a cifra según la longitud

- Clave: `cifras_desde`. De 0 a 20. Valor inicial: 0.
- Para qué sirve: dice cifra a cifra solo los números largos. Con 7, por ejemplo, 1500 sigue siendo «mil quinientos», y el número de pedido 4815162 se dice cifra a cifra. Con 0 la longitud no importa. Los números con separador de miles son siempre cantidades.
- En NVDA y en Android: elija «Números largos, cifra a cifra» en «Lectura de números». Un número es largo a partir de cinco cifras. Puede cambiarlo con «Un número es largo a partir de estas cifras», de 2 a 20. En NVDA está en la pestaña «Lectura». En Android, junto a «Lectura de números», y al cambiarlo «Lectura de números» pasa sola a esa opción.

#### Lectura del texto: abreviaturas y unidades

- Clave: `abreviaturas`. De 0 a 2. Valor inicial: 1.
- Para qué sirve: decide cuánto se desarrolla lo que está escrito en corto.
- Con 0 se lee tal como está escrito: «5 km» es «cinco ka eme» y una fecha, tres números.
- Con 1 se lee como la voz clásica. Se desarrolla lo corriente: «5 km» es «cinco kilómetros»; «Dr.», «doctor», y también las fechas, las horas, los meses y los días abreviados y los números romanos. Lo técnico se deletrea: «1 GB» es «uno ge be»; «10 USD», «diez u ese de», y «Ctrl», «ce te erre ele».
- Con 2 se desarrolla todo: «1 GB» es «un gigabyte»; «10 USD», «diez dólares»; «Ctrl», «control», y «RRHH», «recursos humanos».
- Los signos de euro, dólar y porcentaje se leen siempre.
- En NVDA: «Lectura del texto», con las opciones «Tal como está escrito» (0), «Como Eloquence» (1) y «Todo desarrollado» (2). En Android: «Lectura del texto», con las mismas opciones.

#### Deletrear las siglas

- Clave: `siglas`. 0 o 1. Valor inicial: 1.
- Para qué sirve: deletrea las palabras que no se pueden leer como una palabra, estén en mayúsculas o en minúsculas: «DNI» se lee «de ene i» y «pdf», «pe de efe». Las que sí se pueden leer, como «ONU», se leen como palabra.
- En NVDA y en Android no se ofrece y está siempre activado.

#### Palabras inglesas y marcas

- Clave: `extranjerismos`. 0 o 1. Valor inicial: 1.
- Para qué sirve: lee las palabras inglesas y las marcas corrientes como las dice la gente en cada idioma. En español, «YouTube» se lee «yutub», «Wi-Fi», «wifi», y «software», «sofwer». Si está desactivado, se leen con las reglas del idioma, lo que permite saber cómo están escritas. En español de España, además, decide la «sh» de «share» o «sushi»: con el ajuste activado tiene el sonido inglés, y desactivado suena como una «s».
- Si una palabra no se lee como quiere, añádala al diccionario de pronunciación, que siempre tiene preferencia.
- En NVDA: «Leer las palabras inglesas y las marcas como se dicen», en la pestaña «Lectura». En Android se llama igual.

### Deletreo

Estos ajustes actúan cuando el lector de pantalla pide leer carácter a carácter.

#### Velocidad del deletreo

- Clave: `velocidad_deletreo`. De 25 a 200. Valor inicial: 100.
- Para qué sirve: lo rápido que se dicen las letras sueltas y el deletreo, en tanto por ciento de la velocidad de lectura. Con 50, las letras duran el doble. La lectura corriente no cambia.
- En NVDA: «Velocidad del deletreo, en porcentaje de la de lectura», en la pestaña «Lectura». En Android: «Velocidad del deletreo», con el mismo intervalo.

#### Deletreo fonético

- Clave: `deletreo_fonetico`. 0 o 1. Valor inicial: 0.
- Para qué sirve: al deletrear dice «alfa, bravo, charlie» en lugar del nombre de las letras.
- En NVDA: «Deletreo fonético (alfa, bravo, charlie)», en la pestaña «Lectura». En Android se llama igual.

#### Decir «mayúscula»

- Clave: `decir_mayuscula`. 0 o 1. Valor inicial: 0.
- Para qué sirve: dice «mayúscula» antes de cada letra mayúscula al deletrear.
- En NVDA no se ofrece: use la opción del propio NVDA, en la categoría Voz. En Android no se ofrece: use la de TalkBack, en sus ajustes, «Verbosidad», «Letras mayúsculas».

#### Subida de tono en mayúsculas

- Clave: `mayusculas_tono`. De 0 a 100. Valor inicial: 0.
- Para qué sirve: sube el tono, en ese tanto por ciento, en las letras mayúsculas al deletrear. Con 0 no cambia.
- En NVDA no se ofrece: use la opción del propio NVDA, en la categoría Voz. En Android no se ofrece: TalkBack puede subir el tono en las mayúsculas, y Tiresias lo hace si está activado «Respetar el tono del sistema».

### Ajustes que solo existen en Android

Están en «Más ajustes», apartado «Android y TalkBack»:

- «Respetar la velocidad del sistema»: la velocidad elegida en Android o en TalkBack multiplica la de Tiresias. Si se desactiva, solo cuenta la velocidad de Tiresias.
- «Respetar el tono del sistema»: deja que Android y TalkBack cambien el tono, por ejemplo en las mayúsculas.
- «Hablar siempre en el idioma predeterminado»: no hace caso del idioma que pidan el sistema y las aplicaciones.
- «Avisar de cada palabra a las aplicaciones»: permite que las aplicaciones de lectura resalten la palabra que suena. Desactívelo si nota que alguna frase se lee de forma extraña.

## Valores recomendados

No hay unos valores mejores para todo el mundo. Lo que sigue son puntos de partida: los que usan los perfiles de ejemplo que trae la aplicación de Android. No proceden de pruebas con usuarios. Las velocidades están en la escala de NVDA y de Android, de 0 a 100, no en la del motor.

### Si viene de Eloquence con IBMTTS

En NVDA, ponga a mano los números que tenía en IBMTTS: las escalas son las mismas. El complemento no copia los ajustes de otros sintetizadores. En Android, el perfil de ejemplo «Como Eloquence en NVDA» vuelve a los valores iniciales de la aplicación, que según su código son los que el autor usa en IBMTTS: velocidad 55, tono 65, entonación 35, volumen 95 y «Acortar todas las pausas».

### Si está empezando

Son los valores del perfil de ejemplo «Principiante: lento y claro»:

- Velocidad: 10.
- Potenciador de velocidad: desactivado.
- Pausas: «Personalizadas».
- Pausa al final de la frase: 600 milisegundos.
- Pausa tras una coma: 200 milisegundos.
- Claridad de las consonantes: 65.
- Énfasis: 60.
- Nivel de puntuación: alguna.

Suba la velocidad poco a poco, de cinco en cinco puntos, a medida que se acostumbre a la voz.

### Si ya escucha muy deprisa

Son los valores del perfil de ejemplo «Navegación rápida»:

- Velocidad: 70.
- Potenciador de velocidad: desactivado.
- Pausas: «Acortar todas las pausas».
- Claridad de las consonantes: 70.
- Agudos: 55.

Si el valor 100 de velocidad se le queda corto, active el potenciador y vuelva a ajustar la velocidad desde un valor bajo, porque el potenciador la multiplica de golpe por 1,6.

### Para leer libros y textos largos

Son los valores del perfil de ejemplo «Lectura: libros y textos largos»: velocidad 25, potenciador desactivado, pausas en «Personalizadas», con 450 milisegundos al final de la frase y 150 tras una coma, nivel de puntuación «Ninguna», emojis en «No leer» y lectura del texto «Como Eloquence».

### Para programar

Son los valores del perfil de ejemplo «Programación: toda la puntuación»: velocidad 45, potenciador desactivado, pausas en «Acortar solo al final del texto», claridad de las consonantes 65, nivel de puntuación «Toda», números como cantidades, lectura del texto «Tal como está escrito» y símbolos repetidos contados.

En NVDA, la puntuación y el aviso de mayúsculas se eligen en el propio NVDA. En Android, el aviso de mayúsculas se elige en TalkBack.

## Cómo lee Tiresias el texto

Los ejemplos de este apartado se han obtenido con la opción `--normalizar` de la herramienta de línea de órdenes, en español de España y con los ajustes iniciales del motor, salvo que se diga otra cosa. Puede comprobar cualquier texto así:

```
tiresias-cli --normalizar "15,50 €"
```

Con un lector de pantalla, parte de este trabajo lo hace antes el propio lector. NVDA, por ejemplo, convierte muchos símbolos y emojis en palabras antes de pasar el texto al sintetizador.

### Niveles de puntuación

El ajuste «Nivel de puntuación» decide qué signos se dicen por su nombre:

- Siempre, en cualquier nivel: los signos que tienen significado propio, como por ciento, euro, dólar, libra, yen, más, igual, menor, mayor, grados, et, arroba, almohadilla, por, dividido, copyright, marca registrada, párrafo, fracciones y superíndices.
- Desde «alguna»: barra, barra inversa, asterisco, guion subrayado, acento circunflejo, virgulilla, barra vertical, acento grave, acento agudo, diéresis, barra partida, topo y punto medio.
- Desde «la mayoría»: comillas de todo tipo, paréntesis, corchetes, llaves, guion, apóstrofo, puntos suspensivos, dos puntos, punto y coma y rayas.
- Solo en «toda»: punto, coma, exclamación e interrogación.

Ejemplo con el texto «Hola (mundo): a_b #1»:

- Ninguna: «hola, mundo: a b almohadilla uno».
- Alguna: «hola, mundo: a guion subrayado b almohadilla uno».
- La mayoría: «hola abrir paréntesis mundo cerrar paréntesis dos puntos: a guion subrayado b almohadilla uno».

Aunque un signo no se nombre, sigue marcando la pausa y la entonación: los paréntesis y las rayas hacen una pausa breve, y la interrogación cambia la melodía de la frase.

Hay casos en que el signo se nombra siempre porque forma parte de un dato:

- El punto entre letras o cifras: «archivo.txt» se lee «archivo punto te equis te».
- Los dos puntos pegados entre letras o cifras.
- Todos los signos de una dirección de Internet o de correo.

### Un solo carácter

Cuando el texto es un único carácter, Tiresias lo nombra siempre, sea cual sea el nivel de puntuación: «a» se lee «a», «B» se lee «be» y «.» se lee «punto». Así funciona la lectura por caracteres del lector de pantalla.

### Símbolos repetidos

Una fila de cuatro o más signos iguales, o de tres si no son puntos, se dice una vez con el número de veces, por ejemplo «guion cinco veces». Esto solo ocurre si el signo se nombra en el nivel de puntuación elegido: con el nivel «alguna», una fila de guiones no se dice y solo hace una pausa.

### Emojis

Tiresias usa los nombres de Unicode CLDR en cada idioma. Reconoce emojis sencillos, con tono de piel, banderas, teclas y secuencias compuestas, como las familias.

- «Hola 😀» se lee «hola cara sonriendo».
- «👍🏽» se lee «pulgar hacia arriba tono de piel medio», o «pulgar hacia arriba» si elige «Leer sin el tono de piel».
- «🇪🇸» se lee «bandera españa».
- «😂😂😂» se lee «cara llorando de risa tres veces».

Si un emoji no tiene nombre en la tabla del idioma, se omite.

Los emoticonos escritos con signos se leen con el nombre del emoji equivalente, en el idioma activo, siempre que estén separados del resto por espacios:

- «:-)» se lee «cara sonriendo ligeramente».
- «<3» se lee «corazón rojo».
- «xD» se lee «cara sonriendo con los ojos cerrados».
- «;)» se lee «cara guiñando el ojo».

Si pone «Emojis» en «No leer», los emoticonos dejan de leerse así.

### Números

- Enteros: «1234» se lee «mil doscientos treinta y cuatro».
- Un número seguido de un nombre concuerda con él: «1 perro» se lee «un perro», «1 casa» se lee «una casa» y «21 casas», «veintiuna casas».
- Ceros a la izquierda: se dicen uno a uno. «007» se lee «cero cero siete».
- Números de más de 18 cifras: se leen cifra a cifra.
- Negativos: «-5 grados» se lee «menos cinco grados».
- Decimales: «3,14» se lee «tres coma catorce». Si la parte decimal tiene más de tres cifras significativas, se lee cifra a cifra.
- Millares: «1.234,56» se lee «mil doscientos treinta y cuatro coma cincuenta y seis».
- Varios grupos que no son millares, como una dirección IP o un número de versión: «192.168.1.1» se lee «ciento noventa y dos punto ciento sesenta y ocho punto uno punto uno».

El separador decimal y el de millares dependen del idioma. En español de España, coma decimal y punto de millares. En español de México, al revés. Los detalles están en [Idiomas y variantes](idiomas.md).

### Fechas

Tiresias reconoce las fechas escritas con cifras en estos formatos:

- Día, mes y año con barras, guiones o puntos: «12/11/2026», «12-11-2026», «12.11.2026».
- Año, mes y día con guiones: «2026-11-12».
- Año de dos cifras, solo con barras o guiones: de 00 a 49 se entiende 2000 a 2049, y de 50 a 99, 1950 a 1999.

Los cuatro ejemplos se leen «doce de noviembre de dos mil veintiséis». En inglés de Estados Unidos el primer número se toma como el mes.

Una fecha con solo dos partes, como «3/4», no se lee como fecha.

### Horas

- «A las 10:30» se lee «a las diez y treinta».
- «9:05:07» se lee «las nueve y cinco y siete segundos».
- «Abierto lun-vie 9:00-14:00» se lee «abierto lunes a viernes de las nueve a las catorce». Los días de una sola letra, como «L-V», solo se desarrollan con `abreviaturas` en 2.

Solo se reconocen horas válidas, de 0 a 23, con dos cifras de minutos.

### Monedas

Tiresias reconoce el euro, el dólar, la libra y el yen, con el signo delante o detrás del número:

- «15,50 €» se lee «quince euros con cincuenta céntimos».
- «$5» se lee «cinco dólares».
- «£200» se lee «doscientas libras».
- «20 EUR» se lee «veinte euros» solo con `abreviaturas` en 2. Con el valor inicial, el código se lee como está escrito.

En varias variantes americanas del español el signo «$» se lee «pesos». Véase [Idiomas y variantes](idiomas.md).

### Unidades y ordinales

Una unidad corriente que sigue a un número se lee con su nombre y el número concuerda con ella:

- «20 °C» se lee «veinte grados centígrados».
- «5 km» se lee «cinco kilómetros».
- «1 kg» se lee «un kilogramo».
- «21 h» se lee «veintiuna horas».
- «80 m² a 1.200 €/mes» se lee «ochenta metros cuadrados a mil doscientos euros al mes».
- «40° 26′ 46″ N» se lee «cuarenta grados veintiséis minutos cuarenta y seis segundos norte».

Las unidades técnicas, como «GB», «MHz», «W» o «kWh», se deletrean con el valor inicial: «1 GB» se lee «uno ge be». Con `abreviaturas` en 2 se lee «un gigabyte». Con 0 no se desarrolla ninguna unidad.

Los ordinales con su signo se leen como ordinales: «1º, 2ª, 3.º y el 21º» se lee «primero, segunda, tercero y el vigésimo primero».

### Abreviaturas

Salvo con `abreviaturas` en 0, las abreviaturas conocidas que acaban en punto se expanden: «El Sr. Pérez y la Dra. Ruiz, etc.» se lee «el señor pérez y la doctora ruiz, etcétera». Cada idioma tiene su propia lista; entre todas suman unas mil. También se reconocen abreviaturas de dos partes, como «p. ej.», y grafías con barra o con letra volada: «c/ Mayor, n.º 5, avda. del Mar, s/n» se lee «calle mayor, número cinco, avenida del mar, sin número».

Lo que va al lado decide cómo se lee cada una. «En la pág. 5 y ss.» se lee «en la página cinco y siguientes». El punto de una abreviatura solo hace pausa si de verdad acaba la frase: «etc. Luego se fue» la hace y «etc. y se fue», no.

### Siglas y palabras compuestas

- Una palabra de dos a cinco letras, toda en mayúsculas, se deletrea si no se puede pronunciar: «DNI» se lee «de ene i», «PDF» se lee «pe de efe» y «HTML» se lee «hache te eme ele». Las que se pueden pronunciar se leen como palabra: «ONU» se lee «onu».
- Una palabra corta en minúsculas que no se puede pronunciar también se deletrea: «nvda» se lee «ene uve de a», «html», «hache te eme ele», y «txt», «te equis te». Las que sí se pueden pronunciar, como «app», se leen como palabra.
- Una palabra con mayúsculas en medio se separa por ellas: «MiArchivoNuevo» se lee «mi archivo nuevo».

La decisión de deletrear es una regla general, sin lista de siglas. Con `abreviaturas` en 2, unas pocas siglas y los nombres de las teclas se desarrollan: «RRHH» se lee «recursos humanos» y «Ctrl», «control». Si una sigla concreta no se lee como quiere, añádala al diccionario de pronunciación.

### Direcciones de Internet y de correo

Las direcciones se leen nombrando todos sus signos, sea cual sea el nivel de puntuación:

- «https://ejemplo.es» se lee «hache te te pe ese dos puntos barra barra ejemplo punto es».
- «ana.perez@gmail.com» se lee «ana punto perez arroba gmail punto com».
- «nvda.es» se lee «ene uve de a punto es»: las partes impronunciables de una dirección se deletrean.

Una palabra con puntos se reconoce como dirección si empieza por «www.», si contiene «://» o si acaba en un dominio de una lista de dominios frecuentes («com», «es», «org», «net» y otros).

### Entonación y pausas

- El punto hace bajar el tono al final. La coma lo deja en suspenso.
- Una pregunta que se responde con sí o no sube al final. Una pregunta que empieza con una palabra interrogativa («qué», «cuándo») baja, y también la que da a elegir («¿café o té?»). Si prefiere que suban todas, elija «Suben todas» en «Entonación de las preguntas».
- La exclamación empieza más alta y cae con más fuerza.
- Un salto de línea hace una pausa de frase algo más corta. Dos o más saltos de línea, de párrafo, algo más larga.

### Deletreo

Cuando el lector de pantalla pide deletrear, cada carácter se dice con su nombre, con una pausa breve entre uno y otro. El espacio, el tabulador y el salto de línea también tienen nombre. Los ajustes del apartado [Deletreo](#deletreo) cambian cómo suena.

## Diccionario de pronunciación

El diccionario sirve para que el motor diga una palabra de otra manera: un nombre propio, una sigla o una palabra extranjera.

Cada entrada tiene dos partes: la palabra tal como se escribe y el texto que se dirá en su lugar. Por ejemplo:

```
nvda=ene uve de a
github=guit jab
```

Con ese diccionario, «Uso NVDA y GitHub.» se lee «uso ene uve de a y guit jab».

Reglas del diccionario:

- Las mayúsculas y minúsculas de la palabra no importan.
- La palabra debe ser una sola palabra hecha de letras. Las entradas con espacios o con cifras no llegan a aplicarse, porque el motor busca en el diccionario palabra por palabra.
- El texto de sustitución debe escribirse con letras, tal como suena. Las cifras y los signos que contenga se ignoran: escriba «tres» y no «3».
- La palabra admite hasta 64 caracteres y el texto, hasta 256.
- El diccionario se aplica en todos los idiomas. El texto de sustitución se pronuncia con las reglas del idioma que esté activo.

Dónde se edita:

- En NVDA: en las opciones, categoría «Tiresias TTS», con botones para añadir, editar, eliminar, probar, importar y exportar. También importa los diccionarios de Eloquence, que separan la palabra y el texto con un tabulador. Se guarda en la carpeta de configuración de NVDA del usuario, en `tiresias\diccionario.txt`. Los detalles están en el [manual del complemento](../../nvda/addon/doc/es/readme.md).
- En Android: en «Más ajustes», «Diccionario de pronunciación». Permite oír la palabra antes de guardarla, e importar y exportar el diccionario como fichero de texto.
- En Windows con SAPI 5 y en macOS: con el botón «Abrir el diccionario» de sus ajustes, que lo abre en el editor de texto.
- En Linux: en el fichero `~/.config/tiresias/diccionario.txt`.
- En la línea de órdenes: con la opción `-d` y un fichero de texto en UTF-8 con una entrada por línea. Las líneas vacías y las que empiezan por almohadilla se ignoran.

El formato del fichero es el mismo en todos los casos, así que puede llevar su diccionario de NVDA a Android exportándolo e importándolo.

## Perfiles

Un perfil es un conjunto de ajustes con nombre. Sirve para cambiar de golpe entre, por ejemplo, una voz rápida para trabajar y otra pausada para leer.

Los perfiles no son una función del motor, sino del complemento de NVDA y de la aplicación de Android. Cada uno los guarda a su manera. En Windows con SAPI 5, en Linux y en macOS no hay perfiles.

- En NVDA: en las opciones, categoría «Tiresias TTS», están la lista «Perfiles de voz» y los botones para guardar la voz actual como perfil, cargar un perfil y borrarlo. La orden «Cambia al siguiente perfil de voz de Tiresias», a la que puede asignar un gesto, cambia de perfil sin abrir las opciones. Son independientes de los perfiles de configuración de NVDA. Se guardan en `tiresias\perfiles.json`, en la carpeta de configuración de NVDA del usuario.
- En Android: en «Más ajustes», «Perfiles y copia de seguridad». La aplicación trae cinco perfiles de ejemplo: «Como Eloquence en NVDA», «Principiante: lento y claro», «Lectura: libros y textos largos», «Navegación rápida» y «Programación: toda la puntuación». Puede guardar los suyos, cambiarles el nombre y borrarlos. Cargar un perfil no cambia el diccionario. El perfil «Como Eloquence en NVDA» fija también la voz Tiresias y el español de España. Los otros cuatro no cambian la voz, su timbre ni el idioma.

En Android, desde «Más opciones» de ese mismo apartado, puede exportar toda la configuración (ajustes, diccionario y perfiles) a un fichero e importarla en este dispositivo o en otro.

## Órdenes dentro del texto

El motor entiende órdenes escritas dentro del propio texto. Sirven para cambiar el tono, la velocidad, el volumen o el idioma a mitad de una frase, para insertar pausas y para marcar posiciones.

Una orden se escribe con el carácter de control ESC (código 27, hexadecimal 1B), una llave de apertura, una clave, el signo igual, un valor y una llave de cierre.

Las órdenes disponibles son:

- `i=N`: marca de índice número N. El motor avisa a quien lo usa cuando la voz llega a ese punto.
- `t=N`: tono relativo en tanto por ciento. 100 es el tono configurado. Se admite de 25 a 400.
- `v=N`: velocidad relativa en tanto por ciento. 100 es la velocidad configurada. Se admite de 20 a 600.
- `g=N`: volumen relativo en tanto por ciento. Se admite de 0 a 150.
- `l=código`: cambia de idioma, por ejemplo `l=en` o `l=es-MX`. Con el valor vacío vuelve al idioma configurado.
- `p=N`: pausa de N milisegundos, hasta 10 000.
- `c=1`: activa el deletreo. `c=0` lo desactiva.

Una orden de tono, velocidad, volumen o idioma vale hasta que otra la cambia o hasta el final del texto.

### Quién puede usarlas

Estas órdenes son para quien programa con el motor y para hacer pruebas. En el uso normal las genera el lector de pantalla: el complemento de NVDA, la aplicación de Android y las voces para Windows, Linux y macOS quitan el carácter ESC de todo el texto que reciben, de modo que un documento o una página web no pueden dar órdenes al motor.

Para probarlas con la línea de órdenes, guarde el texto con los caracteres ESC en un fichero y use la opción `-f`. Por ejemplo, en PowerShell:

```
"Texto con $([char]27){t=150}tono alto$([char]27){t=100} y $([char]27){p=500}una pausa." | Set-Content -Encoding utf8 prueba.txt
```

```
tiresias-cli -f prueba.txt -o prueba.wav
```

## Canto

Tiresias puede cantar. Se le da una partitura escrita en un fichero de texto, con las notas y las sílabas de cada voz, y escribe un fichero WAV estéreo con todas las voces mezcladas.

```
tiresias-cli --cantar mi_cancion.txt -o cancion.wav
```

El canto solo está disponible en la herramienta de línea de órdenes y en la biblioteca de Rust. El complemento de NVDA, la aplicación de Android y las voces para Windows, Linux y macOS no cantan.

El formato de la partitura, con ejemplos y consejos para crear canciones propias, se explica en [Canto](canto.md).

## La herramienta de línea de órdenes

`tiresias-cli.exe` convierte texto en un fichero WAV. Sirve para oír la voz sin lector de pantalla, para preparar ficheros de sonido y para hacer pruebas. En Linux y en macOS se llama `tiresias-cli` y viene con el paquete de cada sistema.

Uso general:

```
tiresias-cli [opciones] "texto que se va a decir"
```

Opciones:

- `-o FICHERO` o `--salida FICHERO`: fichero WAV de salida. Si no se indica, `salida.wav`.
- `-f FICHERO` o `--archivo FICHERO`: lee el texto de un fichero en UTF-8. Un guion en lugar del nombre lee de la entrada estándar.
- `-v ID` o `--voz ID`: voz, por su identificador.
- `-i CÓDIGO` o `--idioma CÓDIGO`: idioma, por ejemplo `es-ES`, `es-MX` o `en-US`.
- `-p CLAVE=VALOR` o `--param CLAVE=VALOR`: fija un parámetro. Puede repetirse.
- `-d FICHERO` o `--diccionario FICHERO`: diccionario de pronunciación.
- `--deletrear`: deletrea todo el texto.
- `--voces`: lista las voces.
- `--idiomas`: lista los idiomas.
- `--parametros`: lista los parámetros con su rango y su valor inicial.
- `--cantar FICHERO`: canta una partitura y escribe un WAV estéreo.
- `--medir`: mide la latencia y la velocidad de síntesis y no escribe ningún WAV.
- `--normalizar`: muestra cómo se va a leer el texto y no escribe ningún WAV.
- `--fonemas`: muestra la transcripción fonética y no escribe ningún WAV.
- `--por-linea`: con `--fonemas`, una línea de salida por cada línea de texto.
- `--muestra`: muestra el texto de ejemplo del idioma elegido.
- `--cuadros FICHERO`: vuelca en un fichero de texto los parámetros del sintetizador cada 5 milisegundos. Es una opción de diagnóstico para el desarrollo.
- `--segmentos` y `--tonos`: muestran la duración de cada sonido y de cada pausa, y el contexto melódico de cada palabra. Son de diagnóstico.
- `--version`: muestra la versión.
- `-h` o `--help`: muestra la ayuda.

Si el texto empieza por un guion, escriba antes dos guiones sueltos para que no se confunda con una opción:

```
tiresias-cli -- "-5 grados"
```

El WAV de salida es mono, de 16 bits, a la frecuencia de muestreo configurada. El del canto es estéreo, a 44 100 Hz.

## Preguntas frecuentes

### ¿Suena igual que Eloquence?

Se le parece mucho, pero no es idéntico. En los diez idiomas que Eloquence habla, Tiresias ha aprendido de él la forma de cada sonido, las duraciones y la melodía. Con las escalas de IBMTTS, los mismos números dan casi la misma voz.

Hay diferencias buscadas. Tiresias corrige palabras que Eloquence lee mal, entiende mejor las abreviaturas, las fechas y los teléfonos, y su volumen llega más alto.

El gallego, el euskera y el portugués de Portugal no los habla Eloquence. El catalán solo lo habla Reloq-C, y de él salen los sonidos del catalán central. En Tiresias todos suenan con esa misma voz.

### ¿Por qué no suena natural?

Porque no lo pretende. Una voz por formantes no imita a una persona concreta. A cambio responde al instante, es totalmente predecible y aguanta velocidades muy altas. Véase [Por qué formantes y no una voz neuronal](arquitectura.md#por-qué-formantes-y-no-una-voz-neuronal).

### ¿Necesita Internet?

No. Todo se calcula en el propio equipo. Solo hace falta conexión para buscar y descargar versiones nuevas.

### ¿Cómo se actualiza?

- NVDA: en las opciones de NVDA, categoría «Tiresias TTS», pestaña «Actualizaciones».
- Windows, SAPI 5: en «Ajustes de las voces de Tiresias», pestaña Voces, botón «Buscar actualizaciones».
- Android: en la aplicación, botón «Actualizaciones». La primera vez, Android le pedirá que permita a Tiresias instalar aplicaciones. Mientras se instala, la voz puede callarse unos segundos.
- Linux y Mac: descargue el paquete nuevo de GitHub e instálelo encima.

En los tres primeros se busca también solo. Puede desactivarlo en el mismo sitio. Nunca se instala nada sin preguntar. En SAPI 5 y en Android, el actualizador está desde la versión 1.3.3: para llegar a ella hay que descargarla a mano.

### ¿Envía datos a alguien?

No. No hay telemetría de ningún tipo.

### ¿Puedo usar una voz distinta para cada idioma?

En Android, sí: en «Voz para cada idioma». En NVDA, la voz es la misma para todos los idiomas, y puede cambiarla a mano o con perfiles. En Windows con SAPI 5, en Linux y en macOS, cada voz lleva ya su idioma, así que depende de si el programa deja elegir una para cada uno.

### ¿Funciona con JAWS, con Narrador, con VoiceOver o con Orca?

- JAWS: sí. JAWS y cualquier programa de Windows que admita SAPI 5 pueden usar las voces de Tiresias. Véase la [guía de las voces para Windows](windows_sapi.md).
- Narrador: no. Solo usa voces de Microsoft.
- VoiceOver: sí en el Mac, con macOS 13 o posterior y con las limitaciones que explica la [guía de macOS](macos.md). No hay versión para iPhone ni para iPad.
- Orca: sí, en Linux, con Speech Dispatcher. Véase la [guía de Linux](linux.md).

### ¿Funciona en NVDA de 32 bits?

No. El complemento exige NVDA 2026.1 o posterior, que es de 64 bits.

### ¿Qué velocidad máxima alcanza?

En NVDA y en Android, con velocidad 100, unas ocho veces el ritmo normal, y hasta 12 con el potenciador. En Windows con SAPI 5 y en Linux, con la velocidad normal en 50, hasta 6 veces, o hasta 12 si sube la «Velocidad máxima». El motor no pasa de 12 veces el ritmo normal. Estas cifras salen de la fórmula del motor, no de mediciones con cronómetro. Que se entienda a esas velocidades depende de la costumbre de cada persona. No se han hecho pruebas de comprensión con usuarios.

### ¿Puedo añadir un idioma?

Sí. El proyecto es software libre. Véase [Cómo añadir un idioma](desarrollo/como_anadir_un_idioma.md).

## Solución de problemas

### En NVDA

Los problemas propios del complemento (Tiresias no aparece en la lista de sintetizadores, complemento incompatible, símbolos que no se dicen o que sobran, no se oye nada tras cambiar de dispositivo de sonido) están resueltos paso a paso en el apartado «Solución de problemas» del [manual del complemento](../../nvda/addon/doc/es/readme.md). Lo más frecuente:

- No se dicen los símbolos o se dicen demasiados: lo decide el nivel de puntuación de NVDA (NVDA+P).
- NVDA se queda sin voz: pulse NVDA+Control+S y elija otro sintetizador.

### En Android

- TalkBack no usa Tiresias: compruebe el motor preferido en los ajustes de salida de texto a voz de Android y también en los ajustes de texto a voz de TalkBack.
- La voz va demasiado rápida o demasiado lenta: recuerde que la velocidad de Android o de TalkBack multiplica la de Tiresias. Ajuste una de las dos o desactive «Respetar la velocidad del sistema».
- El tono cambia sin que lo haya pedido: desactive «Respetar el tono del sistema».
- Habla en un idioma que no espera: active «Hablar siempre en el idioma predeterminado».
- La aplicación dice que no se ha podido cargar el motor de voz: vuelva a instalarla. Si sigue fallando, el dispositivo no es compatible.

### En Windows, en Linux y en macOS

Los problemas propios de cada sistema están en su guía: [Windows](windows_sapi.md), [Linux](linux.md) y [macOS](macos.md).

### La voz

- La voz suena apagada: suba «Agudos», compruebe que la frecuencia de muestreo no esté en 8000 Hz o pruebe «Rasposo» o «Nítido» en «Carácter del sonido».
- La voz suena demasiado aguda o chillona: baje «Agudos», ponga «Carácter del sonido» en «Como Eloquence» y revise el tamaño de cabeza.
- La voz susurra sin haberlo pedido: revise el ajuste «Soplo». Con la voz Eco es lo normal.
- A mucha velocidad se pierden consonantes: suba la claridad de las consonantes en lugar de subir más la velocidad.
- Hay demasiadas pausas o los puntos se marcan demasiado: ponga «Pausas» en «Acortar todas las pausas». Donde no exista ese ajuste, baje las dos pausas en milisegundos.
- Una palabra se pronuncia mal: añádala al diccionario de pronunciación. Si es un fallo de las reglas del idioma, por favor, comuníquelo.
- No sabe qué ha cambiado: use el botón de restablecer los valores de fábrica, que existe en NVDA, en Android, en Windows y en macOS. En Linux, borre las líneas que haya añadido en `ajustes.txt`.

### Informar de un fallo

Indique el texto exacto que se leyó mal, el idioma, la voz y los ajustes que haya cambiado. Si puede, adjunte lo que muestra esta orden con ese texto:

```
tiresias-cli -i es-ES --normalizar "el texto que falla"
```

y lo que muestra esta otra:

```
tiresias-cli -i es-ES --fonemas "el texto que falla"
```

Las plantillas para informar de fallos están descritas en [Cómo colaborar](../../CONTRIBUTING.md).
