# Tiresias TTS

Tiresias TTS es una voz para lectores de pantalla: clara, rápida y sin conexión a Internet. Suena lo más parecido posible a Eloquence, la voz que muchas personas ciegas prefieren para trabajar, y funciona en Windows, Android, Linux y Mac.

No intenta sonar como una persona. Intenta responder al instante, decir siempre lo mismo de la misma manera y entenderse bien a velocidades muy altas.

English version: [README.en.md](README.en.md).

- Versión: 1.3.8.
- Descargas: [última versión publicada](https://github.com/hxebolax/TiresiasTTS/releases/latest).
- Autor: Héctor J. Benítez Corredera.
- Licencia: software libre, GNU GPL versión 2 o posterior. Es gratis.

Este documento tiene dos partes:

1. [Para quien usa la voz](#para-quien-usa-la-voz): qué es, qué descargar, cómo se instala y qué tiene cada plataforma.
2. [Para quien desarrolla](#para-quien-desarrolla): cómo está hecho y cómo se compila en cada sistema.

# Para quien usa la voz

## Qué descargar

Todos los ficheros están en la página de [la última versión](https://github.com/hxebolax/TiresiasTTS/releases/latest), en el apartado «Assets». Elija según dónde vaya a usar la voz:

- NVDA en Windows: `tiresiasTTS-1.3.8.nvda-addon`.
- JAWS, Balabolka y cualquier otro programa de Windows que use voces SAPI 5: `TiresiasTTS-1.3.8-SAPI5.exe`.
- Teléfono o tableta Android: `TiresiasTTS-1.3.8.apk`.
- Linux Debian, Ubuntu y derivadas: `tiresias-tts_1.3.8_amd64.deb`. Para equipos ARM, como Raspberry Pi: `tiresias-tts_1.3.8_arm64.deb`.
- Otras distribuciones de Linux: `tiresias-tts-1.3.8-linux-x86_64.tar.gz` o `tiresias-tts-1.3.8-linux-aarch64.tar.gz`.
- Mac: `tiresias-tts-1.3.8-macos.zip`.

En Windows puede instalar a la vez el complemento de NVDA y las voces SAPI 5: no se estorban.

Los ficheros que terminan en `actualizacion` son para los actualizadores del complemento de NVDA y de las voces SAPI 5. No hace falta descargarlos.

## Qué encontrará en todas las plataformas

- Diez voces: hombres, mujeres, un niño, una voz susurrada y una de robot. Todas hablan todos los idiomas.
- Veinticinco idiomas y variantes: español de España, México, Andalucía, Canarias, Estados Unidos, Argentina, Colombia, Cuba, Chile, Perú y Latinoamérica; inglés, francés, portugués, italiano, alemán, catalán, valenciano, balear, gallego, euskera y finés.
- Respuesta inmediata: la voz empieza a sonar en milésimas de segundo.
- Velocidades muy altas, hasta doce veces el ritmo normal, sin que las palabras se deshagan.
- Lectura correcta de números, fechas, horas, dinero, teléfonos, abreviaturas, siglas, direcciones de Internet y emojis.
- Lectura del texto a su gusto: tal como está escrito, como lo hace Eloquence o con todo desarrollado. Por ejemplo, 1 GB puede leerse «uno ge be» o «un gigabyte».
- Muchos ajustes: velocidad, tono, entonación, tamaño de cabeza, rugosidad, soplo, agudos, graves, claridad de las consonantes, pausas y más. Cada uno tiene su explicación.
- Diccionario propio, para que una palabra suene como usted quiera.
- Privacidad: la voz no se conecta a Internet y no envía nada a nadie. En NVDA, SAPI 5 y Android, el programa pregunta a GitHub si hay una versión nueva. Se puede desactivar.

### Las voces

- Tiresias: hombre adulto, voz clara y firme. Es la inicial.
- Manto: mujer adulta.
- Ícaro: niño.
- Atlas: hombre de voz grave y honda.
- Orfeo: hombre joven, algo más agudo.
- Dafne: mujer joven, voz suave.
- Hécuba: mujer mayor.
- Néstor: hombre mayor, voz cascada.
- Eco: voz susurrada.
- Talos: voz de tono fijo, tipo robot.

## Qué tiene cada plataforma

### NVDA en Windows

Qué necesita: NVDA 2026.1 o posterior, de 64 bits.

Cómo se instala:

1. Descargue `tiresiasTTS-1.3.8.nvda-addon` y pulse Intro sobre él en el Explorador de archivos.
2. Responda que sí cuando NVDA pregunte si quiere instalarlo y reinicie NVDA cuando lo pida.
3. Pulse NVDA+Control+S, elija «Tiresias TTS» y pulse Intro.

Qué tiene:

- Los ajustes de la voz en la categoría «Voz» de NVDA y en los ajustes rápidos (NVDA+Control+flechas), con las mismas escalas que el complemento IBMTTS.
- Una categoría propia, «Tiresias TTS», en las opciones de NVDA, con pestañas para el diccionario, los perfiles, el sonido, la entonación y las pausas, la lectura y las actualizaciones.
- Ayuda en cada control: pulse Control+H.
- Diccionario de pronunciación con importación y exportación.
- Perfiles de voz, para cambiar todos los ajustes de una vez.
- Cambio automático de idioma y de dialecto al leer.
- Actualizaciones desde la propia NVDA. Puede desactivarlas.
- Una casilla para que, al desinstalar, no quede ningún rastro.

Es la versión más completa. Su manual: [complemento para NVDA](nvda/addon/doc/es/readme.md).

### Voces SAPI 5 para Windows

Son para los programas que no son NVDA: JAWS, lectores de libros, Balabolka y todo el que use las voces SAPI 5 del sistema.

Qué necesita: Windows 10 u 11 de 64 bits. Las voces funcionan en programas de 64 y de 32 bits.

Cómo se instala:

1. Descargue `TiresiasTTS-1.3.8-SAPI5.exe` y ábralo.
2. El programa no lleva firma comercial, así que Windows puede mostrar un aviso azul de SmartScreen. Pulse «Más información» y después «Ejecutar de todas formas».
3. Acepte el permiso de administrador y siga los pasos.
4. En el programa donde quiera usarlas, elija una voz que empiece por «Tiresias TTS».

Qué tiene:

- Las diez voces en los idiomas que elija. Al principio están las del idioma de su Windows y las de inglés de Estados Unidos.
- Un programa de ajustes en el menú Inicio, «Ajustes de las voces de Tiresias», con cuatro pestañas: Voces, Voz, Sonido y Lectura. Todos los controles son los normales de Windows, y F1 o Control+H explican el que tiene el foco.
- Botones para probar la voz, abrir el diccionario y volver a los valores de fábrica.
- Actualizaciones desde la pestaña Voces: busca la versión nueva en GitHub, comprueba la firma del autor y abre el instalador.
- Marcas de palabra y de frase, para los programas que siguen la lectura en pantalla.
- Desinstalación limpia desde los ajustes de Windows.

El Narrador de Windows solo usa voces de Microsoft: no puede hablar con estas. Guía completa: [voces SAPI 5](docs/es/windows_sapi.md).

### Android

Qué necesita: Android 7.0 o posterior.

Cómo se instala:

1. Descargue `TiresiasTTS-1.3.8.apk` en el teléfono y ábralo. Android le pedirá permiso para instalar aplicaciones de esa procedencia.
2. Abra la aplicación Tiresias TTS y pulse «Establecer Tiresias como voz del sistema».
3. En los ajustes que se abren, en «Motor preferido», elija Tiresias TTS.

Qué tiene:

- Un motor de voz del sistema, para TalkBack y para cualquier aplicación que lea en voz alta.
- Los mismos ajustes que en NVDA, con explicación en cada uno, además del nivel de puntuación.
- Diccionario, perfiles y copia de seguridad.
- Actualizaciones desde la propia aplicación, en «Actualizaciones». Por eso pide dos permisos: Internet y, la primera vez que actualice, instalar aplicaciones.

Guía: [aplicación para Android](android/README.md).

### Linux

Qué necesita: una distribución con Speech Dispatcher 0.11 o posterior, que es lo normal desde 2022. Vale para PC de 64 bits y para ARM de 64 bits.

Cómo se instala en Debian, Ubuntu y derivadas, desde la carpeta de la descarga:

```
sudo apt install ./tiresias-tts_1.3.8_amd64.deb
```

En las demás distribuciones, descomprima el `.tar.gz` y, dentro de su carpeta:

```
sudo ./instalar.sh
```

Después cierre la sesión y vuelva a entrar. En Orca, abra las preferencias, vaya a la pestaña «Voz» y elija «tiresias» como sintetizador.

Qué tiene:

- Un módulo para Speech Dispatcher, el servicio de voz que usan Orca y los demás programas.
- Las diez voces en los veinticinco idiomas, que Orca muestra en «Persona».
- Los ajustes y el diccionario se escriben en ficheros de texto. No hay ventana de ajustes.
- La herramienta `tiresias-cli`, para convertir texto en sonido desde la terminal.

Guía completa: [Linux](docs/es/linux.md).

### Mac

Qué necesita: macOS 13 o posterior, con procesador Apple o Intel.

Cómo se instala:

1. Descargue `tiresias-tts-1.3.8-macos.zip`, ábralo y copie «Tiresias TTS» en la carpeta Aplicaciones.
2. Ábrala. La primera vez macOS avisa de que no conoce al desarrollador: abra Ajustes del Sistema, Privacidad y seguridad, y pulse «Abrir igualmente».
3. Busque las voces que empiezan por «Tiresias» en Ajustes del Sistema, Accesibilidad, VoiceOver, Voz.

Qué tiene:

- Una app que da las diez voces a VoiceOver, al contenido leído y a los demás programas.
- Casi los mismos ajustes que en Windows, en la ventana de la app. La velocidad máxima y la frecuencia de muestreo las decide macOS.
- La herramienta `tiresias-cli`.

Aviso importante: es la versión más nueva y la menos probada. No está firmada con un certificado de Apple, y macOS puede no mostrar las voces de una app sin esa firma. Si le ocurre, en la guía se explica cómo firmarla usted mismo con una cuenta de Apple gratuita: [Mac](docs/es/macos.md).

## Primeros pasos con los ajustes

- Si la voz le parece apagada, suba los agudos o ponga la frecuencia de muestreo en 22050.
- Si lee muy deprisa y se le escapan palabras, suba la claridad de las consonantes a 70.
- Si las pausas le parecen largas, elija «Acortar todas las pausas» en NVDA y en Android, o baje las pausas en las demás.
- Si quiere oír exactamente lo que está escrito, ponga «Lectura del texto» en «Tal como está escrito».
- Si algo no le gusta, siempre puede volver a los valores de fábrica.

Todos los ajustes, uno a uno, están en el [Manual de usuario](docs/es/manual.md).

## Qué se ha probado y qué no

- El motor pasa todas sus pruebas automáticas: lectura, duraciones, melodía y robustez.
- Las voces SAPI 5 se instalan, hablan en 64 y 32 bits y se desinstalan sin dejar restos en un Windows de prueba. No se han probado con JAWS.
- El módulo de Linux habla con un Speech Dispatcher real en Debian y en Ubuntu, en PC y en ARM. No se ha probado con Orca.
- El complemento de NVDA se ha probado con pruebas automáticas, contra un NVDA simulado.
- La aplicación de Android pasa sus pruebas automáticas, pero esta versión no se ha probado en un teléfono.
- La app de Mac da sus voces al sistema y habla en un servidor con macOS 15. No se ha probado con VoiceOver ni en el Mac de un usuario.
- Ningún idioma lo ha revisado un grupo de hablantes.

Si la prueba, su experiencia es muy valiosa.

## Si algo falla

Cuéntelo en [Incidencias](https://github.com/hxebolax/TiresiasTTS/issues). Diga dónde usa la voz, el idioma, el texto que falla, qué oyó y qué esperaba oír. No hace falta saber de fonética.

## Preguntas rápidas

- ¿Es Eloquence? No. Es una voz propia que ha aprendido a sonar parecida, y no incluye ningún fichero de Eloquence. Su origen se cuenta en [NOTICE](NOTICE).
- ¿Cuesta dinero? No.
- ¿Funciona en iPhone? No hay versión para iPhone.
- ¿Funciona en NVDA de 32 bits? El complemento, no. Puede usar las voces SAPI 5 con un NVDA antiguo.

# Para quien desarrolla

## Cómo está hecho

Todo parte de un mismo motor escrito en Rust, sin dependencias externas, con una interfaz en C. Cada plataforma es una capa fina encima de él.

- `nucleo`: el motor. Analiza el texto, decide la pronunciación y la melodía y genera el sonido.
- `cli`: la herramienta de línea de órdenes `tiresias-cli`.
- `comun`: lo que comparten SAPI 5, Linux y Mac: preferencias, marcas de palabra, tabla de opciones y lector de SSML.
- `nvda`: el complemento de NVDA, en Python.
- `sapi`: las voces SAPI 5, su programa de ajustes y el instalador.
- `android`: la aplicación de Android, en Kotlin.
- `linux`: el módulo de Speech Dispatcher y los paquetes.
- `apple`: la app y la extensión de voz para macOS, en Swift.
- `herramientas` y `pruebas`: guiones para generar tablas, preparar el entorno y medir.
- `docs`: la documentación, en español y en inglés.

Detalles técnicos:

- Síntesis por formantes de la familia Klatt: cascada de cinco formantes a 11 025 Hz internos, rama paralela para los ruidos y conversión de frecuencia a la salida.
- Duraciones, melodía y forma de cada sonido salen de árboles de decisión aprendidos con medidas.
- Determinista: el mismo texto con los mismos ajustes produce exactamente las mismas muestras.
- El motor no abre conexiones ni escribe ficheros.
- En un Intel Core i9-12900K, el primer bloque de sonido sale en unos 2 milisegundos y a 22 050 Hz se genera voz unas 640 veces más rápido que el tiempo real.

## Compilar en cada plataforma

Lo primero, en todas: instale [Rust](https://rustup.rs) y descargue el código.

```
git clone https://github.com/hxebolax/TiresiasTTS.git
```

Motor, herramienta y pruebas, en cualquier sistema:

```
cargo test --release -p tiresias
```

```
cargo build --release -p tiresias -p tiresias-cli
```

### En Windows

`compilar.bat`, en la raíz, reúne todas las tareas. Sin argumentos muestra un menú numerado. Hacen falta las Build Tools de Visual Studio con «Desarrollo para el escritorio con C++».

Preparar las herramientas dentro del proyecto, sin instalar nada en el sistema:

```
compilar.bat entorno
```

Complemento de NVDA, con Python 3.13 de 64 bits:

```
compilar.bat nvda
```

Voces SAPI 5, con [Inno Setup 6](https://jrsoftware.org/isinfo.php) para el instalador:

```
compilar.bat sapi
```

Aplicación de Android:

```
compilar.bat android
```

Todo, con sus pruebas:

```
compilar.bat todo
```

### En Linux

```
rustup target add x86_64-unknown-linux-musl
```

```
cargo build --release -p tiresias-linux -p tiresias-cli --target x86_64-unknown-linux-musl
```

```
linux/paquete/empaquetar.sh x86_64
```

Los paquetes quedan en `dist`. Para ARM, cambie `x86_64` por `aarch64` en las tres órdenes.

### En Mac

Con las herramientas de Xcode (`xcode-select --install`):

```
apple/compilar.sh
```

El fichero `.zip` queda en `dist`. Para firmar con su certificado, páselo como argumento.

Requisitos, opciones y problemas frecuentes: [Compilación](docs/es/compilacion.md). Las compilaciones automáticas de Windows, Linux y macOS están en `.github/workflows/ci.yml`.

## Usar el motor en otro programa

Desde C o cualquier lenguaje que cargue bibliotecas, con la [Interfaz C](docs/es/api_c.md). O desde la línea de órdenes:

```
tiresias-cli -v manto -i es-MX -p velocidad=70 -o prueba.wav "Texto rápido."
```

Ver cómo se va a leer un texto, sin generar sonido:

```
tiresias-cli --normalizar "Son las 10:30 y cuesta 15,50 €."
```

## Documentación

- [Manual de usuario](docs/es/manual.md)
- [Voces SAPI 5](docs/es/windows_sapi.md), [Linux](docs/es/linux.md) y [Mac](docs/es/macos.md)
- [Parámetros y voces](docs/es/parametros.md)
- [Idiomas y variantes](docs/es/idiomas.md), con las medidas del parecido con la voz de referencia
- [Canto](docs/es/canto.md)
- [Arquitectura](docs/es/arquitectura.md)
- [Interfaz C](docs/es/api_c.md)
- [Compilación](docs/es/compilacion.md)
- [Cómo añadir un idioma](docs/es/desarrollo/como_anadir_un_idioma.md)
- [Pruebas](docs/es/desarrollo/pruebas.md)
- [Publicar una versión](docs/es/desarrollo/publicar_en_github.md)
- [Registro de cambios](CHANGELOG.md)
- [Cómo colaborar](CONTRIBUTING.md)

La misma documentación en inglés está en [docs/en](docs/en/manual.md).

## Licencia, origen y agradecimientos

Tiresias TTS. Copyright (C) 2026 Héctor J. Benítez Corredera.

Este programa es software libre: puede redistribuirlo y modificarlo bajo los términos de la Licencia Pública General de GNU, versión 2 o, a su elección, cualquier versión posterior. Se distribuye con la esperanza de que sea útil, pero sin ninguna garantía. El texto completo está en [LICENSE](LICENSE).

Tiresias no es Eloquence ni tiene relación con sus titulares. Todo el código es de este proyecto y no incluye ningún fichero de otro sintetizador, pero buena parte de sus tablas se ha aprendido midiendo a Eloquence. Quien quiera redistribuirlo o explotarlo debe leer antes [NOTICE](NOTICE).

Gracias a la comunidad en español de NVDA, [nvda.es](https://nvda.es); a NV Access y a quienes hacen [NVDA](https://www.nvaccess.org); a los proyectos Reloq-C y OpenEVV, y a Unicode [CLDR](https://github.com/unicode-org/cldr), de donde salen los nombres de los emojis.
