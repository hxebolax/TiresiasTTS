# Publicar en GitHub

Esta guía explica, paso a paso, cómo publicar una versión de Tiresias TTS en GitHub. Todas las órdenes se escriben en una consola, desde la raíz del proyecto, así que el proceso se puede seguir con un lector de pantalla.

English version: [docs/en/desarrollo/publicar_en_github.md](../../en/desarrollo/publicar_en_github.md).

## Qué hace falta

- Git para Windows.
- Una cuenta de GitHub.
- Opcional: la herramienta `gh`, la línea de órdenes de GitHub, que permite crear el repositorio y las versiones sin usar la página web.

## Qué se sube y qué no

El fichero `.gitignore` de la raíz ya excluye lo que no debe subirse. Antes de la primera confirmación conviene entender por qué.

### Lo que no se sube nunca

- `entorno/`: el entorno de compilación portátil, con el JDK, el Android SDK, Gradle y los entornos de Python. Ocupa varios gigabytes, se puede regenerar y contiene programas de terceros con sus propias licencias. Dentro está también `entorno/referencia`, la voz de referencia opcional, que no forma parte del proyecto.
- `firma/`: la firma de la aplicación de Android, con su contraseña, y `clave_firma.json`, la clave que firma las actualizaciones de NVDA y SAPI 5. Son privadas. Si se publican, cualquiera podría firmar una aplicación o una actualización que suplantara a la suya.
- `adjuntos/`: material de terceros y de investigación, que no forma parte del proyecto. Contiene código y documentos de otros autores, con otras licencias.
- `target/`: los resultados de compilación de Rust.
- `dist/`: los ficheros para distribuir. Se publican como ficheros adjuntos de cada versión, no dentro del repositorio.

### Otras exclusiones del .gitignore

- `pruebas/audio/` y todos los ficheros `.wav`.
- Los ficheros `.apk`, `.aab` y `.nvda-addon`.
- Las carpetas de compilación de Android y Gradle, `android/local.properties` y las bibliotecas nativas copiadas en `android/app/src/main/jniLibs/`.
- Los ficheros que genera el constructor del complemento de NVDA: la DLL copiada, los `.mo` de las traducciones y los `.html` del manual.
- Las cachés de Python y las carpetas de configuración de los editores.
- Los resultados de las búsquedas de afinación, `pruebas/casos/*.resultado.txt`.

### Lo que sí se sube

- El código: `nucleo/`, `cli/`, `nvda/`, `android/`, `herramientas/`, `pruebas/` (sin la carpeta de audio), `comun/`, `sapi/`, `linux/` y `apple/`.
- Las tablas de emojis ya generadas, en `nucleo/datos/`.
- `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`, `compilar.bat`, `.gitignore` y `.gitattributes`.
- `LICENSE` y `NOTICE`.
- La documentación: `README.md`, `README.en.md`, `CHANGELOG.md`, `CONTRIBUTING.md` y `docs/`.
- `.github/`: las plantillas y el flujo de integración continua.

## Revisión antes de subir

Tómese un momento para estas comprobaciones. Lo que se publica no se puede retirar del todo.

1. Compruebe que no hay claves ni contraseñas en ningún fichero que se vaya a subir.
2. Compruebe que no hay rutas ni datos personales que no quiera publicar.
3. Lea el fichero [NOTICE](../../../NOTICE). Explica la procedencia del motor y recomienda que quien publique o explote el proyecto conozca ese origen y valore por sí mismo sus implicaciones.
4. Compruebe que la documentación y los ejemplos usan los nombres actuales de las voces.
5. Compile y pase las pruebas:

```
compilar.bat nucleo
```

## Etiquetas

Cada versión publicada lleva una etiqueta de Git con la letra uve y el número de versión, por ejemplo `v1.3.9`. La etiqueta señala la confirmación exacta de la que salieron los ficheros publicados.

Crear la etiqueta de la versión 1.3.9:

```
git tag -a v1.3.9 -m "Tiresias TTS 1.3.9"
```

Subirla:

```
git push origin v1.3.9
```

Una etiqueta publicada no se cambia. Si hay que corregir algo, se publica una versión nueva.

## Cómo hacer una versión

### 1. Decidir el número

El proyecto usa tres números: mayor, menor y revisión.

- Revisión: correcciones que no cambian la forma de usarlo.
- Menor: idiomas, voces, parámetros o funciones nuevas, compatibles con lo anterior.
- Mayor: cambios incompatibles en la interfaz C, en los identificadores de los parámetros o en el formato de las partituras.

Los cambios de pronunciación merecen una mención aparte en el registro de cambios aunque sean correcciones: quien usa un lector de pantalla aprende cómo suena cada palabra y nota cualquier cambio.

### 2. Cambiar la versión

- En el `Cargo.toml` de la raíz, el campo `version` de `[workspace.package]`. Es el que manda.
- En `compilar.bat`, la variable `VERSION`.
- En `android\gradle.properties`, `versionTiresias`, y aumente `codigoVersionTiresias` en una unidad.
- En `nvda\manifest.ini`, el campo `version` y el texto de novedades.

### 3. Actualizar la documentación

- Añada la versión nueva al principio de `CHANGELOG.md`, con la fecha y los cambios, en español y en inglés.
- Añada la versión al historial de los manuales del complemento de NVDA, en español y en inglés.
- Regenere las listas de voces, idiomas y parámetros si han cambiado:

```
target\release\tiresias-cli.exe --voces
```

```
target\release\tiresias-cli.exe --idiomas
```

```
target\release\tiresias-cli.exe --parametros
```

- Actualice los nombres de fichero con el número de versión en los README y en los manuales.

### 4. Compilar y probar todo

```
compilar.bat limpiar
```

```
compilar.bat todo
```

No publique una versión con pruebas que fallen. Pruebe además a mano el complemento en NVDA y la aplicación en un teléfono con TalkBack, y anote en la documentación lo que se ha probado y lo que no.

### 5. Confirmar, etiquetar y subir

```
git add .
```

```
git commit -m "Versión 1.2.1"
```

```
git tag -a v1.2.1 -m "Tiresias TTS 1.2.1"
```

```
git push origin main
```

```
git push origin v1.2.1
```

### 6. Publicar los ficheros

El complemento de NVDA y la aplicación de Android se compilan y se firman en su equipo, porque necesitan las claves privadas. Los paquetes de SAPI 5, Linux y Mac se toman de la integración continua, ya probados:

```
gh run download --dir dist\ci
```

Firme el manifiesto del actualizador del complemento. Sin él, los usuarios no reciben la actualización:

```
python nvda\firmar.py manifiesto dist\tiresiasTTS-1.3.9.nvda-addon --novedades-es "Qué cambia." --novedades-en "What changes."
```

Y el de las voces SAPI 5, con el mismo instalador que se va a publicar:

```
python nvda\firmar.py sapi dist\TiresiasTTS-1.3.9-SAPI5.exe --novedades-es "Qué cambia." --novedades-en "What changes."
```

El actualizador de Android no necesita manifiesto: compara el APK con la huella que da GitHub y con la firma de la aplicación instalada. Las novedades las saca de las notas de la versión, así que deben tener los apartados `## Qué cambia` y `## What changes`.

Adjunte todos los ficheros a una «release» de la etiqueta, con el apartado de la versión del registro de cambios en `notas.txt`:

```
gh release create v1.3.9 --title "Tiresias TTS 1.3.9" --notes-file notas.txt FICHEROS
```

Los ficheros son: el complemento, `tiresiasTTS-actualizacion.json`, `TiresiasTTS-SAPI5-actualizacion.txt`, la APK, el instalador de SAPI 5, los dos .deb, los dos .tar.gz y el .zip de Mac. Los nombres no se cambian: los actualizadores y los README dependen de ellos.

### 7. Obligaciones de la licencia al distribuir binarios

Tiresias se distribuye bajo la GPL, versión 2 o posterior. Al publicar binarios:

- El código fuente correspondiente debe estar disponible. La etiqueta de Git cumple esa función: indique en las notas de la versión que el código es el de esa etiqueta.
- Los binarios deben ir acompañados de la licencia y de los avisos. El complemento de NVDA incluye `COPYING.txt`, y la aplicación de Android muestra la licencia y los avisos de terceros en «Acerca de».
- Conserve los avisos de Unicode CLDR y de las bibliotecas de terceros que recoge el fichero [NOTICE](../../../NOTICE).

## La firma de Android y las versiones

Todas las versiones de la aplicación deben firmarse con la misma clave, la de la carpeta `firma`. Guárdela fuera del repositorio, con copia de seguridad. Si la pierde, los usuarios no podrán actualizar sin desinstalar. Véase [Compilación](../compilacion.md#la-firma-de-android).

## La clave de las actualizaciones de NVDA y SAPI 5

Está en `firma/clave_firma.json`. Guarde también copias de seguridad, en otro disco y fuera del equipo. Si se pierde, hay que crear otra con `python nvda\firmar.py generar`, cambiar la parte pública en `firma.py` y en `sapi/src/actualizador.rs`, y pedir a los usuarios que instalen a mano la versión siguiente. Ocurrió en la 1.3.7.

## La integración continua

El flujo `.github/workflows/ci.yml` se ejecuta en cada envío a la rama principal, en cada petición de cambios y a mano, desde la pestaña «Actions». Tiene estos trabajos:

- El motor y las pruebas de Rust, en Windows.
- Las voces SAPI 5: hace el instalador, lo instala, habla en 64 y 32 bits y lo desinstala.
- Linux: hace los paquetes, instala el .deb y habla con Speech Dispatcher. Después repite la prueba en un equipo ARM.
- macOS: compila la app, comprueba la herramienta y valida la voz con `auval`.

Los tres últimos dejan sus paquetes al pie de la ejecución: `windows-sapi5`, `linux` y `macos`. No publica nada, no usa secretos y no tiene ninguna firma. Las versiones se publican siempre a mano.

## Después de publicar

- Compruebe que los ficheros adjuntos se descargan y se instalan.
- Anuncie la versión donde corresponda, por ejemplo en la comunidad nvda.es.
- Atienda los informes de error. Las plantillas de `.github/ISSUE_TEMPLATE` piden los datos necesarios para reproducirlos.
