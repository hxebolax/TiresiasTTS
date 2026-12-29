# Compilación

Esta guía explica cómo compilar Tiresias TTS, versión 1.3.3: el motor, la herramienta de línea de órdenes, el complemento de NVDA, las voces SAPI 5, la aplicación de Android, el módulo de Linux y la app de Mac. Todo se hace desde la línea de órdenes, sin entornos gráficos, de modo que el proceso completo se puede seguir con un lector de pantalla.

English version: [docs/en/compilacion.md](../en/compilacion.md).

## Resumen

Desde la raíz del proyecto:

```
compilar.bat entorno
```

```
compilar.bat todo
```

La primera orden prepara las herramientas dentro de la carpeta `entorno` del proyecto. La segunda compila y prueba todo y deja los resultados en la carpeta `dist`.

Si solo quiere el motor y la herramienta de línea de órdenes, basta con tener Rust:

```
cargo build --release
```

## Requisitos

### Para el motor y la herramienta de línea de órdenes

- Windows de 64 bits. En Linux y en Mac también se compila con `cargo build --release -p tiresias -p tiresias-cli`, sin nada más que Rust y el enlazador del sistema.
- Rust, edición 2021, con Cargo. Este documento se ha comprobado con Rust 1.92.0.
- El enlazador de Microsoft: las «Build Tools» de Visual Studio con la carga de trabajo «Desarrollo para el escritorio con C++». Rust lo necesita en Windows.

El núcleo no tiene dependencias de otras cajas en Windows, así que no descarga nada al compilar.

El código del núcleo es Rust estándar. Los servidores de GitHub lo compilan en cada cambio para Windows, Linux y macOS.

### Para las voces SAPI 5

- Lo necesario para el motor en Windows.
- Los destinos de Rust `x86_64-pc-windows-msvc` e `i686-pc-windows-msvc`. Los añade `compilar.bat entorno`.
- [Inno Setup 6](https://jrsoftware.org/isinfo.php), solo para hacer el instalador.

### Para Linux

- Rust y los destinos `x86_64-unknown-linux-musl` y `aarch64-unknown-linux-musl`. Los programas son estáticos y se pueden compilar también desde Windows.
- `dpkg-deb`, para el paquete .deb.

### Para Mac

- Un Mac con macOS 13 o posterior, Rust y las herramientas de Xcode (`xcode-select --install`).

### Para el complemento de NVDA

- Lo anterior.
- Python 3.13 de 64 bits. El guion crea con él un entorno virtual en `entorno\python-nvda` e instala allí `pytest`, `markdown` y `wxPython`. No instala nada en NVDA ni en el Python del sistema.

### Para la aplicación de Android

- Lo necesario para el motor.
- El entorno portátil de la carpeta `entorno`, que se prepara con `compilar.bat entorno` y contiene:
  - JDK 17 (Temurin).
  - Android SDK: plataforma 36, build-tools 36.0.0, platform-tools (con `adb`) y NDK 27.0.12077973.
  - Gradle 8.14.3.
- Los destinos de Android de Rust: `aarch64-linux-android`, `armv7-linux-androideabi` y `x86_64-linux-android`. El mismo guion los añade.

No hace falta Android Studio.

### Para las tareas opcionales

- Python 3, para regenerar las tablas de emojis. Solo usa la biblioteca estándar.
- Python 3.10 o superior, para la medición de inteligibilidad. El guion crea un entorno virtual con `numpy` y `faster-whisper`.

## El entorno portátil

La orden `compilar.bat entorno` ejecuta `herramientas\preparar_entorno.ps1`, que deja todo dentro de la carpeta `entorno` del proyecto, sin instalar nada en el sistema:

- `entorno\jdk`: el JDK 17.
- `entorno\android-sdk`: el Android SDK y el NDK.
- `entorno\gradle`: Gradle.
- `entorno\gradle-home`: la caché de Gradle. La crea la primera compilación de Android.
- `entorno\rust`: Rust, solo si no hay un `cargo` en el PATH.
- `entorno\python-pruebas`: el Python del reconocedor de voz, solo si se pide.
- `entorno\python-nvda`: el Python del complemento de NVDA. Lo crea `nvda\compilar_nvda.bat`.
- `entorno\descargas`: los ficheros descargados.
- `entorno\versiones.txt`: las versiones instaladas y la fecha.

Es idempotente: lo que ya existe no se vuelve a descargar. La primera vez descarga varios gigabytes y tarda.

Al instalar el Android SDK, el guion acepta en su nombre las licencias de Google. Léalas antes si no las conoce.

Si no encuentra Rust, lo instala en `entorno\rust` y avisa de que hace falta además el enlazador de Visual Studio, que no puede instalar por usted.

### Opciones del guion de entorno

Las opciones se escriben detrás de la orden y se pasan al guion.

Crear también el Python del reconocedor de voz, para la medición de inteligibilidad:

```
compilar.bat entorno -ConPruebas
```

Copiar el entorno de otro proyecto que ya lo tenga, en lugar de descargarlo. Es mucho más rápido:

```
compilar.bat entorno -Origen "D:\otro\proyecto\entorno"
```

Ver lo que haría sin hacer nada:

```
compilar.bat entorno -Simular
```

El guion admite además las opciones `-Api`, `-BuildTools`, `-Ndk` y `-GradleVersion` para cambiar las versiones. Los demás guiones del proyecto esperan las versiones predeterminadas, así que no las cambie sin revisar `android\compilar_android.bat`.

La carpeta `entorno` no forma parte del repositorio.

## compilar.bat

`compilar.bat` está en la raíz y reúne todas las tareas. Sin argumentos muestra un menú numerado: se escribe el número de la opción y se pulsa Intro. Con una orden como argumento, la ejecuta y termina, lo que es más cómodo con un lector de pantalla y sirve para automatizar.

Si existe un Rust propio en `entorno\rust`, lo usa. Si no, usa el del sistema.

Devuelve 0 si todo va bien y un valor distinto de cero si algo falla. Con una orden desconocida devuelve 2.

### Todas las órdenes

#### todo

```
compilar.bat todo
```

Ejecuta, en este orden, `nucleo`, `windows`, `sapi`, `nvda`, `linux`, `android` y `muestras`. Al terminar lista el contenido de `dist`.

#### nucleo

```
compilar.bat nucleo
```

Compila el motor y la herramienta de línea de órdenes en modo de publicación y pasa las pruebas del motor. Los resultados quedan en `target\release`.

#### pruebas

```
compilar.bat pruebas
```

Solo pasa las pruebas: las del motor y las de las voces de sistema (SAPI 5, Linux y Mac), que se pueden pasar en cualquier equipo.

#### windows

```
compilar.bat windows
```

Compila y copia a `dist\windows` la DLL, la biblioteca de importación (con el nombre `tiresias.lib`), la herramienta `tiresias-cli.exe` y la cabecera `tiresias.h`.

#### sapi

```
compilar.bat sapi
```

Compila las voces SAPI 5 para 64 y 32 bits y el programa de ajustes, los deja en `dist\sapi` y, si está Inno Setup 6, hace el instalador `dist\TiresiasTTS-1.3.3-SAPI5.exe`. Véase [Voces SAPI 5](windows_sapi.md).

#### linux

```
compilar.bat linux
```

Compila el módulo de voz y la herramienta para Linux, para PC y para ARM. Si hay WSL, hace también los paquetes.

#### nvda

```
compilar.bat nvda
```

Compila el motor y construye el complemento de NVDA en `dist`. Llama a `nvda\compilar_nvda.bat complemento`.

#### android

```
compilar.bat android
```

Compila el motor para las tres arquitecturas de Android y después el APK firmado, que queda en `dist`. Necesita el entorno de Android.

#### instalar

```
compilar.bat instalar
```

Instala el APK ya compilado en el teléfono conectado por USB, que debe tener activada la depuración USB.

#### emojis

```
compilar.bat emojis
```

Regenera las tablas de emojis de `nucleo\datos` a partir de Unicode CLDR. Necesita los ficheros «annotations» y «annotationsDerived» de CLDR en la carpeta `adjuntos\Documentacion\cldr`, que no forma parte del repositorio. También se puede indicar otra carpeta llamando al guion directamente:

```
python herramientas\generar_emojis.py D:\ruta\a\cldr
```

No hace falta regenerarlas para compilar: las tablas ya generadas están en el repositorio.

#### medir

```
compilar.bat medir
```

Compila y mide la inteligibilidad en español con el reconocedor de voz. Necesita el entorno de pruebas, que se crea con `compilar.bat entorno -ConPruebas`. Las opciones que se escriban detrás se pasan a `pruebas\inteligibilidad.py`. Véase [Pruebas](desarrollo/pruebas.md).

#### muestras

```
compilar.bat muestras
```

Compila y genera, con `herramientas\generar_muestras.py`, ficheros WAV de muestra de todas las voces y de todos los idiomas en `dist\muestras`. Si existe la carpeta `adjuntos`, deja allí una copia. Necesita Python.

#### entorno

```
compilar.bat entorno
```

Prepara el entorno portátil. Véase [El entorno portátil](#el-entorno-portátil).

#### limpiar

```
compilar.bat limpiar
```

Borra los ficheros generados: `target`, `dist`, las carpetas de compilación de Android, las bibliotecas nativas copiadas en la aplicación y `pruebas\audio`. No toca la carpeta `entorno` ni la firma.

## Compilar el núcleo a mano

Compilar el motor y la herramienta:

```
cargo build --release
```

Los resultados:

- `target\release\tiresias.dll`: el motor.
- `target\release\tiresias.dll.lib`: su biblioteca de importación.
- `target\release\tiresias.lib`: el motor como biblioteca estática.
- `target\release\tiresias-cli.exe`: la herramienta.

Pasar las pruebas:

```
cargo test --release -p tiresias
```

Si otra persona u otro proceso está usando la carpeta `target`, puede compilar en otra carpeta:

```
cargo build --release --target-dir target/docs
```

El fichero `.cargo\config.toml` hace que en Windows la DLL no dependa de las bibliotecas de Visual C++ instaladas, y que en Android las bibliotecas se alineen a páginas de 16 KB.

El perfil de publicación usa optimización máxima, optimización en el enlazado y una sola unidad de generación de código, así que la compilación tarda más que una de depuración.

## Compilar el complemento de NVDA

Desde la carpeta `nvda`:

```
compilar_nvda.bat complemento
```

Órdenes de `compilar_nvda.bat`:

- `complemento`: construye `dist\tiresiasTTS-1.3.3.nvda-addon`. Es la orden por defecto. Si falta `target\release\tiresias.dll`, compila antes el motor.
- `pruebas`: ejecuta las pruebas automáticas del complemento contra la DLL real.
- `todo`: ejecuta las pruebas y, si pasan, construye el complemento.
- `limpiar`: borra el complemento generado y los temporales de las pruebas.
- `ayuda`: muestra la ayuda.

El trabajo lo hace `nvda\construir.py`, que toma la versión del `Cargo.toml` de la raíz, valida el manifiesto, comprueba que cada fichero de Python compila, copia la DLL, genera y compila las traducciones, convierte el manual a HTML y escribe el fichero `.nvda-addon`. Nunca instala nada: solo genera el fichero.

`compilar_nvda.bat` usa el entorno de Python `entorno\python-nvda` del propio proyecto y, si no existe, lo crea.

El uso del complemento se explica en [nvda/addon/doc/es/readme.md](../../nvda/addon/doc/es/readme.md).

## Compilar el módulo de Linux

En Linux, desde la raíz:

```
rustup target add x86_64-unknown-linux-musl
```

```
cargo build --release -p tiresias-linux -p tiresias-cli --target x86_64-unknown-linux-musl
```

```
linux/paquete/empaquetar.sh x86_64
```

En `dist` quedan el .deb y el .tar.gz. Para ARM de 64 bits, cambie `x86_64` por `aarch64`.

Para probarlo sin instalarlo, con un Speech Dispatcher aparte que no suena:

```
linux/paquete/probar.sh target/x86_64-unknown-linux-musl/release
```

## Compilar la app de Mac

En un Mac, desde la raíz:

```
apple/compilar.sh
```

Compila el motor para Apple Silicon y para Intel, la app y la extensión de voz, las firma en local y deja `dist/tiresias-tts-1.3.3-macos.zip`. No hay proyecto de Xcode: todo está en ese guion. Con el nombre de un certificado como argumento, firma con él:

```
apple/compilar.sh "Apple Development"
```

La firma decide si macOS ofrece las voces. Véase [Mac](macos.md#si-las-voces-no-aparecen).

## Compilar la aplicación de Android

Desde la carpeta `android`:

```
compilar_android.bat apk
```

Sin argumentos, `compilar_android.bat` muestra un menú numerado. Sus órdenes:

- `apk`: compila el APK firmado y lo copia a `dist\TiresiasTTS-1.3.3.apk`. Al terminar comprueba la firma y la alineación a 16 KB.
- `instalar`: instala el APK firmado en el teléfono conectado por USB.
- `todo`: compila el APK firmado y lo instala.
- `pruebas`: pasa las pruebas unitarias de la aplicación.
- `lint`: revisa el código con lint.
- `nativo`: compila las bibliotecas nativas, es decir, el núcleo en Rust, para Android.
- `depuracion`: compila el APK de depuración.
- `limpiar`: borra lo compilado.
- `entorno`: prepara o repara el entorno de compilación.
- `ayuda`: muestra la ayuda.

La versión es la del `Cargo.toml` de la raíz.

La primera compilación descarga las dependencias de Maven y tarda varios minutos.

### Las bibliotecas nativas

El guion `herramientas\compilar_nativo_android.ps1` compila el núcleo para `arm64-v8a`, `armeabi-v7a` y `x86_64`, con el NDK del entorno, y deja cada `libtiresias.so` en `android\app\src\main\jniLibs`. La API mínima es la 24, Android 7.0.

Para compilar solo una arquitectura:

```
powershell -NoProfile -ExecutionPolicy Bypass -File herramientas\compilar_nativo_android.ps1 -Abis arm64-v8a
```

Si hay Rust en el equipo, `compilar_android.bat apk` recompila estas bibliotecas antes de empaquetar. Si no lo hay, usa las que ya estén.

### La firma de Android

Android solo deja actualizar una aplicación con un APK firmado con la misma clave que el instalado.

La primera vez que se ejecuta `compilar_android.bat apk`, el guion crea una firma propia en la carpeta `firma` de la raíz:

- `firma\tiresias.jks`: el almacén de claves, con una clave RSA de 4096 bits.
- `firma\firma.properties`: la ruta del almacén, el alias y la contraseña, que se genera al azar.

Normas para la firma:

- Guarde una copia de la carpeta `firma` en un lugar seguro, fuera del proyecto. Si la pierde, no podrá publicar actualizaciones: los usuarios tendrían que desinstalar la aplicación, y perderían sus ajustes, para instalar una versión firmada con otra clave.
- No suba nunca la carpeta `firma` a un repositorio. El fichero `.gitignore` ya la excluye.
- `compilar.bat limpiar` no la borra.
- Quien compile el proyecto por su cuenta tendrá su propia firma. Su APK no podrá actualizar una instalación del APK oficial, ni al revés.

La estructura de la aplicación y los pasos para probarla con TalkBack están en [android/README.md](../../android/README.md).

## Qué queda en dist

Después de `compilar.bat todo`:

- `dist\windows\tiresias.dll`
- `dist\windows\tiresias.lib`
- `dist\windows\tiresias.h`
- `dist\windows\tiresias-cli.exe`
- `dist\tiresiasTTS-1.3.3.nvda-addon`
- `dist\sapi` y `dist\TiresiasTTS-1.3.3-SAPI5.exe`
- `dist\TiresiasTTS-1.3.3.apk`
- los paquetes de Linux, si hay WSL
- la carpeta `dist\muestras`

La app de Mac solo se puede compilar en un Mac, o en los servidores de GitHub: el flujo `.github/workflows/ci.yml` deja allí los paquetes de Windows (SAPI 5), Linux y Mac.

La carpeta `dist` no forma parte del repositorio.

## Cambiar la versión

La versión se escribe en un solo sitio que mandan los demás: el campo `version` de `[workspace.package]`, en el `Cargo.toml` de la raíz. De ahí la leen el motor, el constructor del complemento de NVDA y los guiones de Android.

Hay tres copias que conviene actualizar a la vez:

- La variable `VERSION` de `compilar.bat`, que solo se usa en el título del menú.
- `versionTiresias` y `codigoVersionTiresias` en `android\gradle.properties`. Android exige que el código de versión aumente en cada publicación.
- El campo `version` de `nvda\manifest.ini`, que el constructor sustituye de todos modos.

Los pasos completos para publicar una versión están en [Publicar en GitHub](desarrollo/publicar_en_github.md).

## Problemas frecuentes

### «No encuentro Rust (cargo)»

No hay `cargo` en el PATH ni en `entorno\rust`. Ejecute `compilar.bat entorno` o instale Rust desde su página oficial.

### Error del enlazador: «link.exe not found»

Falta el enlazador de Microsoft. Instale las «Build Tools» de Visual Studio con la carga de trabajo «Desarrollo para el escritorio con C++».

### «Falta el entorno de Android»

No existe `entorno\android-sdk`. Ejecute `compilar.bat entorno`.

### La compilación falla porque no puede escribir tiresias.dll

La DLL está en uso. Suele ocurrir si NVDA está usando un complemento que apunta a esa misma DLL, o si hay otra compilación en marcha. Cierre el programa que la usa o compile en otra carpeta con `--target-dir`.

### Las tildes salen mal en la consola

`compilar.bat` cambia la consola a UTF-8. Si llama a las herramientas a mano desde una consola antigua, ejecute antes:

```
chcp 65001
```

### La orden emojis dice que no encuentra los datos de CLDR

Falta la carpeta `adjuntos\Documentacion\cldr`. Descargue CLDR de su repositorio oficial e indique la carpeta al guion, como se explica en la orden [emojis](#emojis).

### La orden medir dice que falta el entorno de pruebas

Ejecute `compilar.bat entorno -ConPruebas`. La primera medición descarga además el modelo del reconocedor de voz, para lo que hace falta conexión a Internet.

### Gradle tarda mucho o se queda sin memoria

La primera compilación descarga dependencias. Las siguientes son más rápidas. El fichero `android\gradle.properties` reserva 3 GB de memoria para Gradle.

### El APK no se instala sobre una versión anterior

Está firmado con otra clave. Recupere la carpeta `firma` original o desinstale la aplicación antes de instalar.

### PowerShell se niega a ejecutar los guiones

Los guiones se llaman con la opción `-ExecutionPolicy Bypass` desde `compilar.bat`. Si los llama a mano, use la misma opción, como en los ejemplos de este documento.
