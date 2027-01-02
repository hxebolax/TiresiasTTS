# Tiresias TTS

Tiresias TTS is a voice for screen readers: clear, fast and with no Internet connection. It sounds as close as possible to Eloquence, the voice many blind people prefer for work, and it runs on Windows, Android, Linux and the Mac.

It does not try to sound like a person. It tries to respond instantly, to always say the same thing the same way and to be easily understood at very high rates.

Versión en español: [README.md](README.md).

- Version: 1.3.8.
- Downloads: [latest published version](https://github.com/hxebolax/TiresiasTTS/releases/latest).
- Author: Héctor J. Benítez Corredera.
- License: free software, GNU GPL version 2 or later. It costs nothing.

This document has two parts:

1. [For those who use the voice](#for-those-who-use-the-voice): what it is, what to download, how to install it and what each platform has.
2. [For developers](#for-developers): how it is made and how to build it on each system.

# For those who use the voice

## What to download

All the files are on the page of [the latest version](https://github.com/hxebolax/TiresiasTTS/releases/latest), under "Assets". Choose according to where you will use the voice:

- NVDA on Windows: `tiresiasTTS-1.3.8.nvda-addon`.
- JAWS, Balabolka and any other Windows program that uses SAPI 5 voices: `TiresiasTTS-1.3.8-SAPI5.exe`.
- Android phone or tablet: `TiresiasTTS-1.3.8.apk`.
- Debian, Ubuntu and derived Linux systems: `tiresias-tts_1.3.8_amd64.deb`. For ARM computers, such as the Raspberry Pi: `tiresias-tts_1.3.8_arm64.deb`.
- Other Linux distributions: `tiresias-tts-1.3.8-linux-x86_64.tar.gz` or `tiresias-tts-1.3.8-linux-aarch64.tar.gz`.
- Mac: `tiresias-tts-1.3.8-macos.zip`.

On Windows you can have the NVDA add-on and the SAPI 5 voices installed at the same time: they do not get in each other's way.

The files that end in `actualizacion` are for the updaters of the NVDA add-on and of the SAPI 5 voices. There is no need to download them.

## What you will find on every platform

- Ten voices: men, women, a child, a whispered voice and a robot voice. All of them speak all the languages.
- Twenty-five languages and variants: Spanish of Spain, Mexico, Andalusia, the Canary Islands, the United States, Argentina, Colombia, Cuba, Chile, Peru and Latin America; English, French, Portuguese, Italian, German, Catalan, Valencian, Balearic, Galician, Basque and Finnish.
- Immediate response: the voice starts within thousandths of a second.
- Very high rates, up to twelve times the normal pace, without the words falling apart.
- Correct reading of numbers, dates, times, money, telephone numbers, abbreviations, Internet addresses and emojis.
- Text read your way: exactly as written, as Eloquence does it or with everything in full. For example, 1 GB can be read "one g b" or "one gigabyte".
- Many settings: rate, pitch, inflection, head size, roughness, breathiness, treble, bass, consonant clarity, pauses and more. Each one has its explanation.
- Your own dictionary, so that a word sounds the way you want.
- Privacy: the voice does not connect to the Internet and sends nothing to anyone. In NVDA, SAPI 5 and Android, the program asks GitHub whether there is a new version. This can be turned off.

### The voices

- Tiresias: adult man, clear and firm. It is the initial one.
- Manto: adult woman.
- Ícaro: child.
- Atlas: man with a low, deep voice.
- Orfeo: young man, slightly higher.
- Dafne: young woman, soft voice.
- Hécuba: older woman.
- Néstor: older man, creaky voice.
- Eco: whispered voice.
- Talos: fixed-pitch, robot-like voice.

## What each platform has

### NVDA on Windows

What it needs: NVDA 2026.1 or later, 64-bit.

How to install it:

1. Download `tiresiasTTS-1.3.8.nvda-addon` and press Enter on it in File Explorer.
2. Answer yes when NVDA asks whether you want to install it, and restart NVDA when it asks you to.
3. Press NVDA+Control+S, choose "Tiresias TTS" and press Enter.

What it has:

- The voice settings in the "Speech" category of NVDA and in the settings ring (NVDA+Control+arrows), with the same scales as the IBMTTS add-on.
- Its own category, "Tiresias TTS", in the NVDA settings, with tabs for the dictionary, the profiles, the sound, the intonation and pauses, the reading and the updates.
- Help on every control: press Control+H.
- Pronunciation dictionary with import and export.
- Voice profiles, to change all the settings at once.
- Automatic language and dialect switching while reading.
- Updates from NVDA itself. You can turn them off.
- A checkbox so that uninstalling leaves no trace.

It is the most complete version. Its manual: [NVDA add-on](nvda/addon/doc/en/readme.md).

### SAPI 5 voices for Windows

They are for programs other than NVDA: JAWS, book readers, Balabolka and anything that uses the SAPI 5 voices of the system.

What it needs: 64-bit Windows 10 or 11. The voices work in 64-bit and 32-bit programs.

How to install it:

1. Download `TiresiasTTS-1.3.8-SAPI5.exe` and open it.
2. The program has no commercial signature, so Windows may show a blue SmartScreen warning. Press "More info" and then "Run anyway".
3. Accept the administrator permission and follow the steps.
4. In the program where you want to use them, choose a voice that starts with "Tiresias TTS".

What it has:

- The ten voices in the languages you choose. At first there are those of the language of your Windows and those of American English.
- A settings program in the Start menu, "Tiresias voice settings", with four tabs: Voices, Voice, Sound and Reading. All the controls are the standard Windows ones, and F1 or Control+H explains the one that has the focus.
- Buttons to try the voice, open the dictionary and return to the factory values.
- Updates from the Voices tab: it looks for the new version on GitHub, checks the signature of the author and opens the installer.
- Word and sentence marks, for programs that follow the reading on the screen.
- Clean uninstallation from the Windows settings.

Windows Narrator only uses Microsoft voices: it cannot speak with these. Full guide: [SAPI 5 voices](docs/en/windows_sapi.md).

### Android

What it needs: Android 7.0 or later.

How to install it:

1. Download `TiresiasTTS-1.3.8.apk` on the phone and open it. Android will ask for permission to install apps from that source.
2. Open the Tiresias TTS app and press the button that sets Tiresias as the system voice.
3. In the settings that open, under "Preferred engine", choose Tiresias TTS.

What it has:

- A system speech engine, for TalkBack and for any app that reads aloud.
- The same settings as in NVDA, each with its explanation, plus the punctuation level.
- Dictionary, profiles and backup.
- Updates from the app itself, in "Updates". That is why it asks for two permissions: Internet and, the first time you update, installing apps.

Guide (in Spanish): [Android app](android/README.md).

### Linux

What it needs: a distribution with Speech Dispatcher 0.11 or later, which is usual since 2022. It works on 64-bit PCs and 64-bit ARM.

How to install it on Debian, Ubuntu and derivatives, from the download folder:

```
sudo apt install ./tiresias-tts_1.3.8_amd64.deb
```

On other distributions, unpack the `.tar.gz` and, inside its folder:

```
sudo ./instalar.sh
```

Then log out and in again. In Orca, open the preferences, go to the "Voice" tab and choose "tiresias" as the synthesizer.

What it has:

- A module for Speech Dispatcher, the speech service used by Orca and other programs.
- The ten voices in the twenty-five languages, which Orca shows under "Person".
- The settings and the dictionary are written in text files. There is no settings window.
- The `tiresias-cli` tool, to turn text into sound from the terminal.

Full guide: [Linux](docs/en/linux.md).

### Mac

What it needs: macOS 13 or later, with an Apple or Intel processor.

How to install it:

1. Download `tiresias-tts-1.3.8-macos.zip`, open it and copy "Tiresias TTS" to the Applications folder.
2. Open it. The first time macOS warns that it does not know the developer: open System Settings, Privacy & Security, and press "Open Anyway".
3. Look for the voices that start with "Tiresias" in System Settings, Accessibility, VoiceOver, Speech.

What it has:

- An app that gives the ten voices to VoiceOver, to spoken content and to other programs.
- Almost the same settings as on Windows, in the app window. macOS decides the maximum rate and the sample rate.
- The `tiresias-cli` tool.

Important notice: it is the newest version and the least tested. It is not signed with an Apple certificate, and macOS may not show the voices of an app without that signature. If that happens to you, the guide explains how to sign it yourself with a free Apple account: [Mac](docs/en/macos.md).

## First steps with the settings

- If the voice sounds dull to you, raise the treble or set the sample rate to 22050.
- If you read very fast and miss words, raise the consonant clarity to 70.
- If the pauses seem long, choose "Shorten all pauses" in NVDA and on Android, or lower the pauses on the others.
- If you want to hear exactly what is written, set "Text reading" to "Exactly as written".
- If you do not like something, you can always return to the factory values.

All the settings, one by one, are in the [User manual](docs/en/manual.md).

## What has been tested and what has not

- The engine passes all its automated tests: reading, durations, melody and robustness.
- The SAPI 5 voices install, speak in 64 and 32 bits and uninstall without leaving anything behind on a test Windows. They have not been tested with JAWS.
- The Linux module speaks with a real Speech Dispatcher on Debian and Ubuntu, on PC and on ARM. It has not been tested with Orca.
- The NVDA add-on has been tested with automated tests, against a simulated NVDA.
- The Android app passes its automated tests, but this version has not been tested on a phone.
- The Mac app gives its voices to the system and speaks on a server with macOS 15. It has not been tested with VoiceOver or on a user's Mac.
- No language has been reviewed by a group of speakers.

If you try it, your experience is very valuable.

## If something fails

Tell us in [Issues](https://github.com/hxebolax/TiresiasTTS/issues). Say where you use the voice, the language, the text that fails, what you heard and what you expected to hear. You do not need to know any phonetics.

## Quick questions

- Is it Eloquence? No. It is a voice of its own that has learned to sound similar, and it includes no Eloquence file. Its origin is told in [NOTICE](NOTICE) (in Spanish).
- Does it cost money? No.
- Does it work on the iPhone? There is no version for the iPhone.
- Does it work in 32-bit NVDA? The add-on does not. You can use the SAPI 5 voices with an old NVDA.

# For developers

## How it is made

Everything starts from a single engine written in Rust, with no external dependencies and with a C interface. Each platform is a thin layer on top of it.

- `nucleo`: the engine. It analyses the text, decides the pronunciation and the melody and generates the sound.
- `cli`: the command line tool `tiresias-cli`.
- `comun`: what SAPI 5, Linux and the Mac share: preferences, word marks, table of options and SSML reader.
- `nvda`: the NVDA add-on, in Python.
- `sapi`: the SAPI 5 voices, their settings program and the installer.
- `android`: the Android app, in Kotlin.
- `linux`: the Speech Dispatcher module and the packages.
- `apple`: the app and the speech extension for macOS, in Swift.
- `herramientas` and `pruebas`: scripts to generate tables, prepare the environment and measure.
- `docs`: the documentation, in Spanish and in English.

Technical details:

- Formant synthesis of the Klatt family: a cascade of five formants at 11,025 Hz internally, a parallel branch for noises and sample rate conversion at the output.
- Durations, melody and the shape of each sound come from decision trees learned from measurements.
- Deterministic: the same text with the same settings produces exactly the same samples.
- The engine opens no connections and writes no files.
- On an Intel Core i9-12900K, the first block of sound comes out in about 2 milliseconds, and at 22,050 Hz speech is generated about 640 times faster than real time.

The code, its comments and its names are in Spanish.

## Building on each platform

First, on all of them: install [Rust](https://rustup.rs) and download the code.

```
git clone https://github.com/hxebolax/TiresiasTTS.git
```

Engine, tool and tests, on any system:

```
cargo test --release -p tiresias
```

```
cargo build --release -p tiresias -p tiresias-cli
```

### On Windows

`compilar.bat`, in the root, gathers all the tasks. Without arguments it shows a numbered menu. The Visual Studio Build Tools with "Desktop development with C++" are needed.

Prepare the tools inside the project, without installing anything in the system:

```
compilar.bat entorno
```

NVDA add-on, with 64-bit Python 3.13:

```
compilar.bat nvda
```

SAPI 5 voices, with [Inno Setup 6](https://jrsoftware.org/isinfo.php) for the installer:

```
compilar.bat sapi
```

Android app:

```
compilar.bat android
```

Everything, with its tests:

```
compilar.bat todo
```

### On Linux

```
rustup target add x86_64-unknown-linux-musl
```

```
cargo build --release -p tiresias-linux -p tiresias-cli --target x86_64-unknown-linux-musl
```

```
linux/paquete/empaquetar.sh x86_64
```

The packages are left in `dist`. For ARM, change `x86_64` to `aarch64` in the three commands.

### On the Mac

With the Xcode tools (`xcode-select --install`):

```
apple/compilar.sh
```

The `.zip` file is left in `dist`. To sign with your certificate, pass it as an argument.

Requirements, options and common problems: [Building](docs/en/compilacion.md). The automatic builds for Windows, Linux and macOS are in `.github/workflows/ci.yml`.

## Using the engine in another program

From C or any language that loads libraries, with the [C interface](docs/en/api_c.md). Or from the command line:

```
tiresias-cli -v manto -i en-GB -p velocidad=70 -o test.wav "Fast text."
```

See how a text will be read, without generating sound:

```
tiresias-cli -i en-US --normalizar "It is 10:30 and it costs $15.50."
```

## Documentation

- [User manual](docs/en/manual.md)
- [SAPI 5 voices](docs/en/windows_sapi.md), [Linux](docs/en/linux.md) and [Mac](docs/en/macos.md)
- [Parameters and voices](docs/en/parametros.md)
- [Languages and variants](docs/en/idiomas.md), with the measurements of the likeness to the reference voice
- [Singing](docs/en/canto.md)
- [Architecture](docs/en/arquitectura.md)
- [C interface](docs/en/api_c.md)
- [Building](docs/en/compilacion.md)
- [How to add a language](docs/en/desarrollo/como_anadir_un_idioma.md)
- [Tests](docs/en/desarrollo/pruebas.md)
- [Publishing a version](docs/en/desarrollo/publicar_en_github.md)
- [Changelog](CHANGELOG.md)
- [How to contribute](CONTRIBUTING.md)

The same documentation in Spanish is in [docs/es](docs/es/manual.md).

## License, origin and thanks

Tiresias TTS. Copyright (C) 2026 Héctor J. Benítez Corredera.

This program is free software: you can redistribute it and modify it under the terms of the GNU General Public License, version 2 or, at your option, any later version. It is distributed in the hope that it will be useful, but without any warranty. The full text is in [LICENSE](LICENSE).

Tiresias is not Eloquence and has no relation to its owners. All the code belongs to this project and it includes no file from any other synthesizer, but a good part of its tables has been learned by measuring Eloquence. Anyone who wants to redistribute it or exploit it should first read [NOTICE](NOTICE).

Thanks to the Spanish-speaking NVDA community, [nvda.es](https://nvda.es); to NV Access and those who make [NVDA](https://www.nvaccess.org); to the Reloq-C and OpenEVV projects, and to Unicode [CLDR](https://github.com/unicode-org/cldr), the source of the emoji names.
