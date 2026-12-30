# Building

This guide explains how to build Tiresias TTS, version 1.3.6: the engine, the command line tool, the NVDA add-on, the SAPI 5 voices, the Android app, the Linux module and the Mac app. Everything is done from the command line, with no graphical environments, so the whole process can be followed with a screen reader.

Versión en español: [docs/es/compilacion.md](../es/compilacion.md).

## Summary

From the project root:

```
compilar.bat entorno
```

```
compilar.bat todo
```

The first command prepares the tools inside the project's `entorno` folder. The second one builds and tests everything and leaves the results in the `dist` folder.

If you only want the engine and the command line tool, having Rust is enough:

```
cargo build --release
```

## Requirements

### For the engine and the command line tool

- 64-bit Windows. It also builds on Linux and on the Mac with `cargo build --release -p tiresias -p tiresias-cli`, with nothing more than Rust and the system linker.
- Rust, 2021 edition, with Cargo. This document has been checked with Rust 1.92.0.
- The Microsoft linker: the Visual Studio "Build Tools" with the "Desktop development with C++" workload. Rust needs it on Windows.

The core has no dependencies on other crates on Windows, so it downloads nothing when building.

The core code is standard Rust. The GitHub servers build it on every change for Windows, Linux and macOS.

### For the SAPI 5 voices

- What the engine needs on Windows.
- The Rust targets `x86_64-pc-windows-msvc` and `i686-pc-windows-msvc`. `compilar.bat entorno` adds them.
- [Inno Setup 6](https://jrsoftware.org/isinfo.php), only to make the installer.

### For Linux

- Rust and the targets `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`. The programs are static and can also be built from Windows.
- `dpkg-deb`, for the .deb package.

### For the Mac

- A Mac with macOS 13 or later, Rust and the Xcode tools (`xcode-select --install`).

### For the NVDA add-on

- The above.
- 64-bit Python 3.13. The script uses it to create a virtual environment in `entorno\python-nvda` and installs `pytest`, `markdown` and `wxPython` there. It installs nothing in NVDA or in the system Python.

### For the Android app

- What the engine needs.
- The portable environment in the `entorno` folder, which is prepared with `compilar.bat entorno` and contains:
  - JDK 17 (Temurin).
  - Android SDK: platform 36, build-tools 36.0.0, platform-tools (with `adb`) and NDK 27.0.12077973.
  - Gradle 8.14.3.
- The Rust Android targets: `aarch64-linux-android`, `armv7-linux-androideabi` and `x86_64-linux-android`. The same script adds them.

Android Studio is not needed.

### For the optional tasks

- Python 3, to regenerate the emoji tables. It only uses the standard library.
- Python 3.10 or later, for the intelligibility measurement. The script creates a virtual environment with `numpy` and `faster-whisper`.

## The portable environment

The `compilar.bat entorno` command runs `herramientas\preparar_entorno.ps1`, which leaves everything inside the project's `entorno` folder, without installing anything on the system:

- `entorno\jdk`: the JDK 17.
- `entorno\android-sdk`: the Android SDK and the NDK.
- `entorno\gradle`: Gradle.
- `entorno\gradle-home`: the Gradle cache. The first Android build creates it.
- `entorno\rust`: Rust, only if there is no `cargo` in the PATH.
- `entorno\python-pruebas`: the Python of the speech recognizer, only if requested.
- `entorno\python-nvda`: the Python of the NVDA add-on. `nvda\compilar_nvda.bat` creates it.
- `entorno\descargas`: the downloaded files.
- `entorno\versiones.txt`: the installed versions and the date.

It is idempotent: what already exists is not downloaded again. The first time it downloads several gigabytes and takes a while.

When it installs the Android SDK, the script accepts the Google licenses on your behalf. Read them first if you do not know them.

If it does not find Rust, it installs it in `entorno\rust` and warns that the Visual Studio linker is also needed, which it cannot install for you.

### Options of the environment script

The options are written after the command and are passed to the script.

Also create the Python of the speech recognizer, for the intelligibility measurement:

```
compilar.bat entorno -ConPruebas
```

Copy the environment from another project that already has it, instead of downloading it. It is much faster:

```
compilar.bat entorno -Origen "D:\otro\proyecto\entorno"
```

See what it would do without doing anything:

```
compilar.bat entorno -Simular
```

The script also accepts the `-Api`, `-BuildTools`, `-Ndk` and `-GradleVersion` options to change the versions. The other scripts of the project expect the default versions, so do not change them without reviewing `android\compilar_android.bat`.

The `entorno` folder is not part of the repository.

## compilar.bat

`compilar.bat` is in the root and gathers all the tasks. With no arguments it shows a numbered menu: you type the number of the option and press Enter. With a command as an argument, it runs it and exits, which is more convenient with a screen reader and is useful for automation.

If there is a Rust of its own in `entorno\rust`, it uses it. If not, it uses the system one.

It returns 0 if everything goes well and a nonzero value if something fails. With an unknown command it returns 2.

### All the commands

#### todo

```
compilar.bat todo
```

Runs, in this order, `nucleo`, `windows`, `sapi`, `nvda`, `linux`, `android` and `muestras`. When it finishes, it lists the contents of `dist`.

#### nucleo

```
compilar.bat nucleo
```

Builds the engine and the command line tool in release mode and runs the engine tests. The results are left in `target\release`.

#### pruebas

```
compilar.bat pruebas
```

Only runs the tests: those of the engine and those of the system voices (SAPI 5, Linux and Mac), which can be run on any computer.

#### windows

```
compilar.bat windows
```

Builds and copies to `dist\windows` the DLL, the import library (with the name `tiresias.lib`), the `tiresias-cli.exe` tool and the `tiresias.h` header.

#### sapi

```
compilar.bat sapi
```

Builds the SAPI 5 voices for 64 and 32 bits and the settings program, leaves them in `dist\sapi` and, if Inno Setup 6 is present, makes the installer `dist\TiresiasTTS-1.3.6-SAPI5.exe`. See [SAPI 5 voices](windows_sapi.md).

#### linux

```
compilar.bat linux
```

Builds the speech module and the tool for Linux, for PC and for ARM. If WSL is present, it also makes the packages.

#### nvda

```
compilar.bat nvda
```

Builds the engine and builds the NVDA add-on in `dist`. It calls `nvda\compilar_nvda.bat complemento`.

#### android

```
compilar.bat android
```

Builds the engine for the three Android architectures and then the signed APK, which is left in `dist`. It needs the Android environment.

#### instalar

```
compilar.bat instalar
```

Installs the already built APK on the phone connected by USB, which must have USB debugging turned on.

#### emojis

```
compilar.bat emojis
```

Regenerates the emoji tables in `nucleo\datos` from Unicode CLDR. It needs the CLDR "annotations" and "annotationsDerived" files in the `adjuntos\Documentacion\cldr` folder, which is not part of the repository. You can also give another folder by calling the script directly:

```
python herramientas\generar_emojis.py D:\ruta\a\cldr
```

You do not need to regenerate them in order to build: the already generated tables are in the repository.

#### medir

```
compilar.bat medir
```

Builds and measures intelligibility in Spanish with the speech recognizer. It needs the test environment, which is created with `compilar.bat entorno -ConPruebas`. The options written after it are passed to `pruebas\inteligibilidad.py`. See [Tests](desarrollo/pruebas.md).

#### muestras

```
compilar.bat muestras
```

It builds and generates, with `herramientas\generar_muestras.py`, sample WAV files of all the voices and all the languages in `dist\muestras`. If the `adjuntos` folder exists, a copy is left there. It needs Python.

#### entorno

```
compilar.bat entorno
```

Prepares the portable environment. See [The portable environment](#the-portable-environment).

#### limpiar

```
compilar.bat limpiar
```

Deletes the generated files: `target`, `dist`, the Android build folders, the native libraries copied into the app and `pruebas\audio`. It does not touch the `entorno` folder or the signing key.

## Building the core by hand

Build the engine and the tool:

```
cargo build --release
```

The results:

- `target\release\tiresias.dll`: the engine.
- `target\release\tiresias.dll.lib`: its import library.
- `target\release\tiresias.lib`: the engine as a static library.
- `target\release\tiresias-cli.exe`: the tool.

Run the tests:

```
cargo test --release -p tiresias
```

If another person or another process is using the `target` folder, you can build in another folder:

```
cargo build --release --target-dir target/docs
```

The `.cargo\config.toml` file makes the DLL on Windows not depend on the installed Visual C++ libraries, and makes the libraries on Android align to 16 KB pages.

The release profile uses maximum optimization, link-time optimization and a single code generation unit, so the build takes longer than a debug build.

## Building the NVDA add-on

From the `nvda` folder:

```
compilar_nvda.bat complemento
```

Commands of `compilar_nvda.bat`:

- `complemento`: builds `dist\tiresiasTTS-1.3.6.nvda-addon`. It is the default command. If `target\release\tiresias.dll` is missing, it builds the engine first.
- `pruebas`: runs the automatic tests of the add-on against the real DLL.
- `todo`: runs the tests and, if they pass, builds the add-on.
- `limpiar`: deletes the generated add-on and the temporary files of the tests.
- `ayuda`: shows the help.

The work is done by `nvda\construir.py`, which takes the version from the `Cargo.toml` in the root, validates the manifest, checks that every Python file compiles, copies the DLL, generates and compiles the translations, converts the manual to HTML and writes the `.nvda-addon` file. It never installs anything: it only generates the file.

`compilar_nvda.bat` uses the project's own Python environment, `entorno\python-nvda`, and creates it if it does not exist.

The use of the add-on is explained in [nvda/addon/doc/en/readme.md](../../nvda/addon/doc/en/readme.md).

## Building the Linux module

On Linux, from the root:

```
rustup target add x86_64-unknown-linux-musl
```

```
cargo build --release -p tiresias-linux -p tiresias-cli --target x86_64-unknown-linux-musl
```

```
linux/paquete/empaquetar.sh x86_64
```

The .deb and the .tar.gz are left in `dist`. For 64-bit ARM, change `x86_64` to `aarch64`.

To test it without installing it, with a separate Speech Dispatcher that makes no sound:

```
linux/paquete/probar.sh target/x86_64-unknown-linux-musl/release
```

## Building the Mac app

On a Mac, from the root:

```
apple/compilar.sh
```

It builds the engine for Apple Silicon and for Intel, the app and the speech extension, signs them locally and leaves `dist/tiresias-tts-1.3.6-macos.zip`. There is no Xcode project: everything is in that script. With the name of a certificate as an argument, it signs with it:

```
apple/compilar.sh "Apple Development"
```

The signature decides whether macOS offers the voices. See [Mac](macos.md#if-the-voices-do-not-appear).

## Building the Android app

From the `android` folder:

```
compilar_android.bat apk
```

With no arguments, `compilar_android.bat` shows a numbered menu. Its commands:

- `apk`: builds the signed APK and copies it to `dist\TiresiasTTS-1.3.6.apk`. When it finishes, it checks the signature and the 16 KB alignment.
- `instalar`: installs the signed APK on the phone connected by USB.
- `todo`: builds the signed APK and installs it.
- `pruebas`: runs the unit tests of the app.
- `lint`: checks the code with lint.
- `nativo`: builds the native libraries, that is, the Rust core, for Android.
- `depuracion`: builds the debug APK.
- `limpiar`: deletes what was built.
- `entorno`: prepares or repairs the build environment.
- `ayuda`: shows the help.

The version is the one in the `Cargo.toml` in the root.

The first build downloads the Maven dependencies and takes several minutes.

### The native libraries

The `herramientas\compilar_nativo_android.ps1` script builds the core for `arm64-v8a`, `armeabi-v7a` and `x86_64`, with the NDK of the environment, and leaves each `libtiresias.so` in `android\app\src\main\jniLibs`. The minimum API is 24, Android 7.0.

To build only one architecture:

```
powershell -NoProfile -ExecutionPolicy Bypass -File herramientas\compilar_nativo_android.ps1 -Abis arm64-v8a
```

If there is Rust on the machine, `compilar_android.bat apk` rebuilds these libraries before packaging. If there is not, it uses the ones that are already there.

### Android signing

Android only lets you update an app with an APK signed with the same key as the installed one.

The first time `compilar_android.bat apk` is run, the script creates a signing key of its own in the `firma` folder in the root:

- `firma\tiresias.jks`: the keystore, with a 4096-bit RSA key.
- `firma\firma.properties`: the path of the keystore, the alias and the password, which is generated at random.

Rules for the signing key:

- Keep a copy of the `firma` folder in a safe place, outside the project. If you lose it, you will not be able to publish updates: users would have to uninstall the app, and would lose their settings, in order to install a version signed with another key.
- Never upload the `firma` folder to a repository. The `.gitignore` file already excludes it.
- `compilar.bat limpiar` does not delete it.
- Whoever builds the project on their own will have their own signing key. Their APK will not be able to update an installation of the official APK, or the other way around.

The structure of the app and the steps to test it with TalkBack are in [android/README.md](../../android/README.md).

## What is left in dist

After `compilar.bat todo`:

- `dist\windows\tiresias.dll`
- `dist\windows\tiresias.lib`
- `dist\windows\tiresias.h`
- `dist\windows\tiresias-cli.exe`
- `dist\tiresiasTTS-1.3.6.nvda-addon`
- `dist\sapi` and `dist\TiresiasTTS-1.3.6-SAPI5.exe`
- `dist\TiresiasTTS-1.3.6.apk`
- the Linux packages, if WSL is present
- the `dist\muestras` folder

The Mac app can only be built on a Mac, or on the GitHub servers: the workflow `.github/workflows/ci.yml` leaves there the packages for Windows (SAPI 5), Linux and the Mac.

The `dist` folder is not part of the repository.

## Changing the version

The version is written in a single place that the others follow: the `version` field of `[workspace.package]`, in the `Cargo.toml` in the root. The engine, the builder of the NVDA add-on and the Android scripts read it from there.

There are three copies that should be updated at the same time:

- The `VERSION` variable of `compilar.bat`, which is only used in the title of the menu.
- `versionTiresias` and `codigoVersionTiresias` in `android\gradle.properties`. Android requires the version code to increase with every release.
- The `version` field of `nvda\manifest.ini`, which the builder replaces anyway.

The complete steps to publish a version are in [Publishing on GitHub](desarrollo/publicar_en_github.md).

## Common problems

### "No encuentro Rust (cargo)" (I cannot find Rust (cargo))

There is no `cargo` in the PATH or in `entorno\rust`. Run `compilar.bat entorno` or install Rust from its official website.

### Linker error: "link.exe not found"

The Microsoft linker is missing. Install the Visual Studio "Build Tools" with the "Desktop development with C++" workload.

### "Falta el entorno de Android" (The Android environment is missing)

`entorno\android-sdk` does not exist. Run `compilar.bat entorno`.

### The build fails because it cannot write tiresias.dll

The DLL is in use. This usually happens if NVDA is using an add-on that points to that same DLL, or if another build is running. Close the program that is using it or build in another folder with `--target-dir`.

### Accented letters look wrong in the console

`compilar.bat` switches the console to UTF-8. If you call the tools by hand from an old console, run this first:

```
chcp 65001
```

### The emojis command says it cannot find the CLDR data

The `adjuntos\Documentacion\cldr` folder is missing. Download CLDR from its official repository and give the folder to the script, as explained in the [emojis](#emojis) command.

### The medir command says the test environment is missing

Run `compilar.bat entorno -ConPruebas`. The first measurement also downloads the model of the speech recognizer, which requires an Internet connection.

### Gradle takes a long time or runs out of memory

The first build downloads dependencies. The following ones are faster. The `android\gradle.properties` file reserves 3 GB of memory for Gradle.

### The APK does not install over an earlier version

It is signed with another key. Recover the original `firma` folder or uninstall the app before installing.

### PowerShell refuses to run the scripts

The scripts are called with the `-ExecutionPolicy Bypass` option from `compilar.bat`. If you call them by hand, use the same option, as in the examples of this document.
