# Voces SAPI 5 para Windows

SAPI 5 es el sistema de voces de Windows que usan JAWS, Balabolka, los lectores de libros y muchos otros programas. Este paquete añade a ese sistema las voces de Tiresias.

Si usa NVDA, es mejor el complemento: tiene más ajustes y responde antes. Puede tener las dos cosas instaladas.

English version: [docs/en/windows_sapi.md](../en/windows_sapi.md).

## Requisitos

- Windows 10 u 11 de 64 bits.
- Permiso de administrador para instalar y para cambiar la lista de voces.

Las voces funcionan en programas de 64 y de 32 bits. En Windows para ARM solo se ofrecen a los programas emulados de PC.

## Instalar

1. Abra `TiresiasTTS-1.3.3-SAPI5.exe`.
2. Si aparece un aviso de SmartScreen, pulse «Más información» y después «Ejecutar de todas formas». Aparece porque el programa no lleva firma comercial.
3. Acepte el permiso de administrador.
4. Al terminar, deje marcada la casilla de abrir los ajustes si quiere elegir idiomas y voces.

El instalador nunca cierra otros programas. Si actualiza mientras un programa está hablando con estas voces, la parte en uso se sustituye al reiniciar.

Instalación sin ventanas, para administradores:

```
TiresiasTTS-1.3.3-SAPI5.exe /VERYSILENT /SUPPRESSMSGBOXES
```

## Usar las voces

En la lista de voces de cada programa aparecen con el nombre del personaje y el idioma, por ejemplo «Tiresias TTS Manto - Español (España)».

- JAWS: añada las voces SAPI 5 en el administrador de voces o de perfiles de voz.
- Programas en general: busque la lista de voces en sus opciones.
- El Narrador de Windows no admite voces SAPI 5 de otros fabricantes.

Si un programa ya estaba abierto al instalar, ciérrelo y vuelva a abrirlo.

## Ajustes de las voces de Tiresias

El programa está en el menú Inicio. Es una ventana con pestañas, de controles normales de Windows. Con F1 o Control+H se oye la explicación del control que tiene el foco.

Los cambios se guardan al pulsar Aceptar o Aplicar y se oyen desde la frase siguiente. La frecuencia de muestreo es la excepción: cambia cuando el programa vuelve a elegir la voz.

### Pestaña Voces

- Idiomas de las voces: marque con la barra espaciadora los idiomas que quiera.
- Voces: marque los personajes.

Los programas verán cada personaje en cada idioma marcado. Windows pide permiso de administrador solo si cambia esta lista. Al principio están marcados el idioma de Windows, el inglés de Estados Unidos y las diez voces.

- Buscar actualizaciones: pregunta a GitHub si hay una versión nueva. Si la hay, dice qué cambia y, si acepta, la descarga, comprueba que lleva la firma del autor, cierra esta ventana y abre el instalador. Se conservan los ajustes y las voces elegidas.
- Buscar al abrir esta ventana: hace lo mismo por su cuenta, como mucho cada seis horas. Al principio está marcada.

### Pestaña Voz

- Velocidad normal: lo deprisa que habla cuando el programa pide su velocidad normal. 50 es el ritmo natural.
- Velocidad máxima: cuántas veces más deprisa que la normal habla con la velocidad del programa a tope. De 3 a 12; al principio, 6.
- Tono, entonación y tamaño de cabeza: 50 es el valor propio de cada voz.
- Volumen, rugosidad y soplo.

### Pestaña Sonido

Carácter del sonido, frecuencia de muestreo, agudos, graves, claridad de las consonantes, tensión y énfasis.

### Pestaña Lectura

Lectura del texto, lectura de números, entonación de las preguntas, pausas en milisegundos, emojis, velocidad del deletreo, emojis repetidos, palabras inglesas y deletreo fonético.

### Botones

- Probar la voz: dice una frase con los ajustes que hay en pantalla, sin guardarlos. Usa el idioma y el personaje en los que está la selección de la pestaña Voces.
- Abrir el diccionario: abre un fichero de texto con una palabra por línea, un igual y cómo debe sonar. Por ejemplo, `nvda=ene uve de a`.
- Valores de fábrica: devuelve todos los ajustes a su valor inicial, tras preguntar. No cambia los idiomas, las voces ni el diccionario.

## Dónde se guarda todo

- Ajustes: `%APPDATA%\TiresiasTTS\ajustes.txt`. Es un fichero de texto con líneas `clave=valor`. Las claves están en [Parámetros y voces](parametros.md).
- Diccionario: `%APPDATA%\TiresiasTTS\diccionario.txt`.
- Búsqueda de versiones nuevas: `%APPDATA%\TiresiasTTS\actualizaciones.txt`.
- Programa: `C:\Program Files\Tiresias TTS`.

## Desinstalar

Desde Configuración, Aplicaciones, «Tiresias TTS SAPI 5». El desinstalador quita las voces de Windows y pregunta si quiere borrar también sus ajustes y su diccionario.

## Solución de problemas

- Las voces no aparecen en un programa: abra «Ajustes de las voces de Tiresias», cambie una casilla de la pestaña Voces, vuelva a dejarla como estaba si quiere y pulse Aceptar en cada caso. Después reinicie el programa.
- El programa enseña voces en un idioma que no quiere: desmárquelo en la pestaña Voces.
- La voz va demasiado deprisa o despacio con la velocidad del programa a tope: cambie la velocidad máxima.
- Su perfil es distinto del que usa el programa: los ajustes son de cada usuario de Windows. Un programa que se ejecuta como otro usuario usa los de ese usuario.

## Para quien desarrolla

- `sapi/src/com.rs`: los tipos y las tablas de funciones de COM y de SAPI, escritos a mano. No hay dependencias.
- `sapi/src/voz.rs`: el objeto que habla, con `ISpTTSEngine` e `ISpObjectWithToken`.
- `sapi/src/registro.rs`: el alta y la baja de las voces.
- `sapi/src/ventana.rs`: la ventana de ajustes. Las opciones salen de la tabla de `comun/src/opciones.rs`.
- `sapi/src/actualizador.rs`: las versiones nuevas. Usa WinHTTP y la criptografía de Windows.
- `sapi/instalador/tiresias.iss`: el instalador, para Inno Setup 6.

`TiresiasVoces.exe` admite estas órdenes, con permiso de administrador:

- `/registrar`: da de alta las voces guardadas, o las iniciales.
- `/registrar es-ES,en-US manto,eco`: cambia la selección por estos idiomas y personajes.
- `/desregistrar`: las quita todas.

La velocidad de SAPI, de -10 a 10, se convierte en un multiplicador: 0 es el ritmo configurado, 10 la velocidad máxima y -10 un tercio. El tono de SAPI sube una octava cada 24 pasos.

Para probar sin permiso de administrador, el ejemplo `registrar_usuario` da de alta unas voces solo para su usuario y `sapi\pruebas\probar_sapi.ps1 -Usuario` habla con ellas:

```
cargo run --release -p tiresias-sapi --example registrar_usuario -- C:\ruta\x64\TiresiasSapi.dll C:\ruta\x86\TiresiasSapi.dll
```

```
cargo run --release -p tiresias-sapi --example registrar_usuario -- quitar
```
