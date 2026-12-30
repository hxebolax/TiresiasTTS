# Tests

This document explains how Tiresias TTS is tested, what each kind of test covers, what the real state of the tests is in version 1.3.5 and what has not been tested yet.

Versión en español: [docs/es/desarrollo/pruebas.md](../../es/desarrollo/pruebas.md).

## Status summary

- Engine: it has automatic unit tests and robustness tests. The result of the last run is in [Result of the last run](#result-of-the-last-run).
- Intelligibility: it is measured with a speech recognizer. It is an engineering measure that does not replace listening by people. The available figures are in [Speech recognizer and deviation from the reference](#speech-recognizer-and-deviation-from-the-reference).
- Likeness to the reference voice: it is measured with the tools in `pruebas/referencia`, which compare reading, durations, pauses and melody sentence by sentence. The figures are in the same section.
- NVDA add-on: it has 235 automatic tests that run outside NVDA, against a simulated NVDA and the real DLL. Those who prepared this documentation have not tested it inside a real NVDA. The author has installed it in his NVDA and says he likes how it sounds.
- Android app: it has 51 unit tests of the logic. It has no instrumented tests, and the checks on a device with TalkBack are pending.
- Voices for Windows, Linux and macOS: they have 32 unit tests, and scripts that speak through the real SAPI 5 and Speech Dispatcher. See [Tests of the voices for Windows, Linux and macOS](#tests-of-the-voices-for-windows-linux-and-macos).
- No tests with users have been done.

## Engine tests

They are run with Cargo, from the project root:

```
cargo test --release -p tiresias
```

Or with the general script:

```
compilar.bat pruebas
```

There are these groups.

### Unit tests of each language

Each file in `nucleo/src/idiomas` has a test module at the end. They check the pronunciation rules, the cardinals and ordinals, the dates, the times, the currencies, the letters and the acronyms, that the internal dictionaries are sorted and valid, and that no odd input causes a failure.

Two of them, the ones that dump transcriptions of Catalan and Galician so they can be reviewed by hand, are marked not to run by default.

### End-to-end tests of Spanish

The file `nucleo/tests/espanol.rs` checks, through the complete normalization, how each kind of text is read in Spanish: numbers and quantities, huge numbers, number modes, dates and times, currencies and units, ordinals and abbreviations, acronyms and compounds, addresses, punctuation and intonation, punctuation levels, single characters, spelling, emojis, the emoji table, the user dictionary, the commands inside the text, the American variant and the pronunciation.

### Reading tests in the other languages

- `nucleo/tests/lecturas.rs`: whole sentences in the languages with learned reading. It checks words that are written alike and said in two ways, weak forms, links between words, hyphenated compounds, words with capital letters in the middle, acronyms, and the forms with an apostrophe of Italian and French.
- `nucleo/tests/numeros.rs`: Roman numerals, ordinals, single letters, thousands, durations, dates in file names, plurals of numbers in English, times with a case ending in Basque and SSML tags, in every language.
- `nucleo/tests/abreviaturas.rs`: abbreviations, days of the week, opening hours, coordinates and degrees in every language.
- `nucleo/tests/lectura.rs`: the three values of the `abreviaturas` parameter (exactly as written, like the classic voice and everything in full) and the spelling rate.

### Pause and dialogue tests

The file `nucleo/tests/dialogos.rs` fixes the pauses that must come out inside a sentence: that of a comma, the shorter one before a tag, a vocative or the words that say who is speaking, the one that follows an inner question mark, a closing quotation mark, a dash, a bracket or an ellipsis, and that of the groups of a phone number. The values are those measured in the reference voice in each language.

### Settings and melody tests

- `nucleo/tests/ajustes.rs`: every setting can be changed and can be heard. Each parameter, taken to another value, changes the sound or the text read in the expected direction.
- `nucleo/tests/melodia.rs`: the pitch levels of a Spanish sentence, the endings according to the punctuation mark, and the effect of pitch, intonation and rate.

### Acoustic model tests

The file `nucleo/tests/acustica.rs` checks that no phoneme, voice or rate produces invalid parameters and that the sound comes out at a sensible level: every phoneme in every context, the extreme parameters, and level and determinism.

### Robustness tests

The file `nucleo/tests/robustez.rs` checks the properties that matter most to people who use a screen reader:

- Random text in all languages: 400 rounds of text made from difficult pieces (split emojis, half-written commands, control characters, other alphabets, odd digits) and random Unicode characters. No input may hang or crash the engine.
- Extreme parameters: all the parameters at their minimum and maximum values.
- Deterministic output: the same text produces exactly the same samples.
- No leading or trailing silence: the sound starts and ends without added silences.
- Complete single letter: a single letter sounds in full.
- Immediate cancellation: the synthesis stops as soon as it is requested.
- Marks in order and complete: all the index marks arrive, and in their order.
- Sample rates: all the supported ones work.
- The rate changes the duration.
- C interface: the functions in `capi.rs` respond as the header says.

### Result of the last run

Run of December 29, 2026, on Windows 11, with Rust 1.92.0, with this command:

```
cargo test --release -p tiresias --no-fail-fast
```

Result: 290 tests in total: 288 passed, none failed and 2 skipped on purpose.

- Unit tests of the library: 168 passed and 2 skipped.
- `tests/abreviaturas.rs`: 10 passed.
- `tests/acustica.rs`: 11 passed.
- `tests/ajustes.rs`: 4 passed.
- `tests/dialogos.rs`: 11 passed.
- `tests/duraciones.rs`: 1 passed. It checks how long each sound lasts in thousands of sentences in eleven languages.
- `tests/espanol.rs`: 19 passed.
- `tests/lectura.rs`: 4 passed.
- `tests/lecturas.rs`: 31 passed.
- `tests/melodia.rs`: 3 passed.
- `tests/numeros.rs`: 15 passed.
- `tests/robustez.rs`: 11 passed.

The two skipped tests are development aids that are run by hand.

To check the current state, run the command on your machine.

## Measuring intelligibility with a speech recognizer

### The idea

If an automatic speech recognizer understands what Tiresias says, it is unlikely that there is a broken phoneme or a wrong pronunciation rule. And if it stops understanding a word that it understood before, something has been broken.

The script `pruebas/inteligibilidad.py` does this:

1. It reads the sentences in `pruebas/frases/<idioma>.txt`, one per line.
2. It synthesizes each sentence with `tiresias-cli`.
3. It transcribes it with the `faster-whisper` recognizer, which runs on the machine itself.
4. It compares what was recognized with what was expected, word by word, without capital letters, without punctuation and without accent marks.
5. It counts the errors with the edit distance and gives the percentage of words recognized wrongly.

### Setup

You need the test environment, which is created like this:

```
compilar.bat entorno -ConPruebas
```

The first measurement downloads the recognizer model, which requires an Internet connection. It is the only part of the project that uses the network, and only on the development machine.

### Usage

The shortest form, for the Spanish of Spain:

```
compilar.bat medir
```

With options:

```
entorno\python-pruebas\Scripts\python pruebas\inteligibilidad.py --idioma es-MX --voz manto --velocidad 70 --detalle
```

Options of the script:

- `--idioma`: language code. By default, `es-ES`.
- `--voz`: voice identifier. By default, `tiresias`.
- `--velocidad`: value of the rate parameter.
- `--param CLAVE=VALOR`: sets a parameter. It can be repeated.
- `--modelo`: recognizer model. By default, `small`.
- `--frases`: another sentence file.
- `--detalle`: shows all the sentences, not only the ones that have errors.
- `--guardar`: folder where the WAV files are kept.
- `--referencia`: measures the optional reference voice instead of Tiresias. See below.

### The sentence file

Each line is a sentence. Lines that start with a hash sign are comments.

To test numbers and symbols, the line can carry, after a vertical bar, what must be heard. If there are several valid forms, they are separated with two vertical bars:

```
Tengo 25 años. | Tengo 25 años. || Tengo veinticinco años.
```

There are sentence files for Spanish, English, Portuguese, French, Italian, German, Catalan, Galician, Basque and Finnish.

### How to read the result

For each sentence with errors the script writes the number of errors, the expected sentence and what the recognizer understood. At the end it writes a line with the total number of errors, the total number of words and the percentage.

### Limits of the method

- The recognizer is not a person. It relies heavily on context and forgives errors that a person would notice, and at the same time it makes errors of its own that are not the fault of the voice.
- Part of the error belongs to the recognizer and to the sentences. That is why the script `pruebas/estudio.py` also lets you measure, with the same sentences, an external synthesizer installed on the system: it helps to know what part of the error is Tiresias's own.
- Recognizers are trained with human voices. A formant voice is harder for them than for a person who is used to it.
- It does not measure what matters most to people who use a screen reader: comfort after hours of use, comprehension at very high rates with training and the feeling of responsiveness.
- The figure is useful for comparing a change with the previous state, not as an absolute quality score.

### Figures

The available figures are at the end of this document, in [Speech recognizer and deviation from the reference](#speech-recognizer-and-deviation-from-the-reference). Whoever makes new measurements should note alongside them the version, the voice, the rate, the recognizer model and the sentence file.

## Other measurement tools

In the `pruebas` folder there are more scripts, all for development. Each one explains its usage in its initial comment.

- `pares.py`: targeted test of specific sounds. Each case is a sentence and a target word, and it checks whether the recognizer hears that word. The cases are in `pruebas/casos`.
- `sonda.py`: forces the recognizer to follow the correct text and records the probability it gives to each word. It points out the weakest words with far fewer sentences.
- `estudio.py`: measures all the languages at once and saves a report in JSON.
- `oir.py`: transcribes one or several WAV files with the recognizer.
- `analizar.py`: measures levels, clipping and clicks of the signal in 10-millisecond frames.
- `auditar.py`: synthesizes each consonant between vowels and each vowel in isolation, measures level, spectral center of gravity, duration and formants, and compares each measurement with the range expected according to acoustic phonetics.
- `espectro.py`: measures the spectrum by bands of a consonant, to compare fricatives.
- `medir.sh` and `medir_pares.sh`: shortcuts to build and measure from a Bash shell.

### The TIRESIAS_AJUSTES variable

To tune the voice without recompiling, the engine reads at startup the environment variable `TIRESIAS_AJUSTES`, with name and value pairs separated by commas, for example `Gh.af=58,R.dur=24`. Each pair replaces one acoustic datum of a phoneme. It is a development tool: in normal use the variable does not exist and has no effect.

## Comparison with the reference voice

The aim of the project is a voice as close as possible to Eloquence. During development two programs that make it speak were used, always locally and only as measuring instruments. The [NOTICE](../../../NOTICE) file (in Spanish) explains it: a local build of the open source project OpenEVV and, to confirm the measurements, version 6.1 of that voice as loaded by Reloq-C. With them it was measured how it reads, how long each sound lasts, where it pauses and what melody it uses, and from those measurements the project's own tables were learned. Its rules were also studied to understand the method, and written again.

What you should know:

- The reference voice is not part of the Tiresias repository, and is not distributed with it. Tiresias does not include or need any file of that engine.
- It is optional. All the tests in this document work without it, except the `--referencia` option and the tools in `pruebas/referencia`.
- Whoever wants to repeat the comparisons must obtain and build that project on their own, respecting its license, and leave the executable at `entorno/referencia/bin/evv.exe`. Canadian French and Finnish are measured with a second build, at `entorno/referencia/bin_mas/evv.exe`; the tools pick the right one by themselves. The `entorno` folder is excluded from the repository.

### Intelligibility of the reference

With the reference in place, the same intelligibility measurement can be made on it:

```
entorno\python-pruebas\Scripts\python pruebas\inteligibilidad.py --idioma es-ES --referencia
```

The `--referencia` option knows the ten languages that voice speaks: Spanish of Spain and of Mexico, English of the United States and of the United Kingdom, German, French of France and of Canada, Italian, Portuguese of Brazil and Finnish.

The script `pruebas/comprension.py` makes a finer measurement with the same recognizer: instead of counting missed words, it notes how confidently each word of grammatical but meaningless sentences is recognized, at several rates, and compares Tiresias with the reference.

### Tools in the pruebas/referencia folder

The `pruebas/referencia` folder contains the tools used to learn each language from the reference and to check it afterwards, measurement by measurement. They are in Python 3 with `numpy`. Its two documents, both in Spanish, are:

- [pruebas/referencia/LEEME.md](../../../pruebas/referencia/LEEME.md): what each tool is.
- [pruebas/referencia/AFINAR_IDIOMA.md](../../../pruebas/referencia/AFINAR_IDIOMA.md): the method for tuning a language, step by step.

The ones that check the result:

- `comparar_frases.py` and `comparar_cifras.py`: compare how each voice reads thousands of sentences, word by word, and how it says numbers, dates and times.
- `ritmo.py`: compares the duration of each sound and of each pause, sentence by sentence, and gives the mean error per segment in milliseconds.
- `melodia.py`: measures how far the melody deviates, in semitones, and at what pitch each sentence ends.
- `medir_colas.py` and `medir_coletillas.py`: measure how long the voice takes to die away before each punctuation mark and which words shorten the pause of a comma.

The ones that look at a detail:

- `desviacion.py`: sorts the words of a sentence file by how much they deviate from the reference and gives the mean. It compares, aligned in time, the first three formants and the amplitudes of voicing, frication and aspiration. It is the measure that tuning tries to lower. Zero would mean identical parameters.
- `seg.py`: shows what the reference does, summarized by segment.
- `quiebres.py`: shows the breakpoints of each parameter that the reference delivers to its synthesizer.
- `lado.py`: puts side by side, every 10 milliseconds, the parameters of the reference and those of Tiresias. Those of Tiresias come from the `--cuadros` option of the command line tool.
- `calibrar.py`: compares by classes of sound the synthesizer of Tiresias with that of the reference, feeding both with the same parameters.
- `comparar.py`: compares two WAV files by frequency bands.
- `duracion.py`: compares the total duration of the sentences.

The method, in short: what the reference does with tens of thousands of sentences is measured, the project's own decision trees are learned from those measurements (reading, word strength, sounds, durations, melody), the engine is built and measured again with sentences that were not used for learning. A change is kept only if it makes no language worse in any of the measures and breaks no test. No file of the reference is copied: its output is measured.

The script `pruebas/espectro.py` also accepts ready-made WAV files with the `--wav` option, so any recording used as a reference can be measured with it.

The aim of these comparisons is for Tiresias to sound as close as possible to that voice. It is not Eloquence: it is an engine of its own, with tables of its own learned from it, and the differences that remain are those given by the figures at the end of this document.

## Tests of the NVDA add-on

From the `nvda` folder:

```
compilar_nvda.bat pruebas
```

It runs with `pytest` the tests in the `nvda/pruebas` folder: the synthesizer driver, the engine wrapper, the settings panel and the generated package. They run outside NVDA, with a simulated NVDA (`nvda/pruebas/nvda_falso.py`) and the real DLL. The panel tests need `wxPython`.

Result of the run made for this document, on December 29, 2026: 234 tests, of which 233 pass and 1 is skipped because the `configobj` module is not installed in the test environment.

These tests do not replace testing inside NVDA. Those who prepared this documentation have not tested the add-on inside a real NVDA. The author has installed it in his NVDA and says he likes how it sounds. The pending systematic check consists of going through normal use: reading with the arrow keys, spelling, say all, changing the voice and the language, using the synth settings ring, changing the synthesizer with the settings open, going through the tabs of the category, and opening the dictionary and the profiles.

## Tests of the Android app

From the `android` folder:

```
compilar_android.bat pruebas
```

It runs the unit tests of the pure logic of the app. The command `compilar_android.bat lint` also checks the code.

According to [android/README.md](../../../android/README.md) (in Spanish), the unit tests cover the language codes, the IBMTTS scale (rate, absolute values, voice change and pauses), the settings that set several parameters, the translation of what was saved with version 1.1.0, the commands, the word marks, the dictionary, the profiles, the backup and the presentation of the parameters. The test file contains 47. In the run of December 29, 2026, all 47 passed.

There are no instrumented tests, and the app has not been tested on a device. The same document contains the list of pending checks with TalkBack: that Tiresias appears as an engine and speaks, interruption when swiping, rate, that with the initial values it sounds like Eloquence in NVDA with those same numbers, the voice change, start-up on the lock screen, the sliders, focus when closing dialogs, large font and dark mode, and import and export.

## Tests of the voices for Windows, Linux and macOS

### Unit tests

They are run together, from the project root. On Windows all of them run. Those of `tiresias-sapi` only exist there:

```
cargo test --release -p tiresias-comun -p tiresias-sapi -p tiresias-linux -p tiresias-apple
```

- `tiresias-comun`, 14 tests: what the three share. They check that outside text cannot give commands to the engine, that the word marks do not change the sound, the reading of SSML, the settings file, the requested rate, and the options and their access keys.
- `tiresias-sapi`, 9 tests, one of them with the network and skipped: the updater (the signature of the author, the versions and the download), the language codes, the voice selection, the sentence, word and mark notifications, and falling silent, skipping sentences and changing the rate midway.
- `tiresias-linux`, 7 tests: a whole conversation with the service, falling silent midway, the voice list, odd commands, the voice and the language, the numbers of the service, and letters and keys.
- `tiresias-apple`, 2 tests: the lists and the settings, and speaking and falling silent.

### Windows, through SAPI 5

`sapi/pruebas/probar_sapi.ps1` speaks with the installed voices as any program would and measures the sound: rate, volume, silences, spelling and empty text. It has to be run twice, once with the 64-bit PowerShell and once with the 32-bit one, because each uses a different DLL. With the `-Usuario` option it tests the voices registered by the `registrar_usuario` example, without administrator permission.

`sapi/pruebas/probar_instalador.ps1` receives the path of the installer. It installs the voices, runs the previous script in 64 and in 32 bits, installs on top to check that the selection is kept, uninstalls and checks that nothing is left behind. It is only for the build server: it needs administrator permission and changes the computer.

### Linux, through Speech Dispatcher

```
linux/paquete/probar.sh CARPETA
```

CARPETA is the folder that contains `sd_tiresias`. The script starts a separate Speech Dispatcher, which makes no sound and does not touch the one on the computer, and checks that the service finds the module, the voice list, the rate, a voice requested by name, SSML and that it falls silent when asked.

### macOS

There is no separate script. Continuous integration validates the voice with `auval`, the Apple tool, and opens the app with the `--probar` option, which looks for the voices in the system and requests a sentence. This last step can fail without stopping the build, because macOS may not offer the voices of an app without an Apple certificate.

## Pending acceptance tests

The project's research document `adjuntos/valoraciones_tts_personas_ciegas.txt` proposes a battery of acceptance tests with users: pressing arrow keys quickly in a list, typing and deleting, comprehension at several rates, reading of quantities and addresses, reading of code, real interruption time, two hours of continuous reading, offline use, language switching, and headphones and speaker with noise. None of them has been done with people yet. They are the most important pending work before claiming anything about the quality of the voice in real use.

## Continuous integration

The file `.github/workflows/ci.yml` runs on every push to the `main` branch, on every pull request and by hand. It has four jobs:

- Engine: on Windows, it runs the tests of the engine and those of `tiresias-comun`, `tiresias-sapi`, `tiresias-linux` and `tiresias-apple`.
- Windows, SAPI 5: it builds for 64 and 32 bits, makes the installer and runs `probar_instalador.ps1`.
- Linux: it makes the packages, installs the `.deb` and runs `probar.sh`.
- macOS: it builds the app and validates the voice.

The packages are kept as results of the run. It does not publish anything. It does not build the NVDA add-on or the Android app.

## Speech recognizer and deviation from the reference

The figures in this section were given by the development team and were measured on 2026-11-13, before version 1.2.0. They have not been repeated for this document, because they depend on the test environment and on the reference voice.

### Speech recognizer

Measurement with the speech recognizer (faster-whisper, `small` model, on CPU) over the sentences in `pruebas/frases`, with the Tiresias voice at normal rate. The figure is the percentage of words that the recognizer gets wrong. It includes errors that belong to the recognizer itself, for example writing "9" where the sentence says "nueve", so it is only useful for comparing, not as an absolute measure.

- Spanish (Spain): Tiresias, 9.4 % of words not recognized (36 of 385). The reference voice, measured the same way, 10.1 % (39 of 385).
- English (United States): Tiresias, 4.7 % (12 of 255). The reference voice, 2.0 %.

The English figure predates the acoustic tuning of English and has not been measured again since. The other languages have not been measured again with the current acoustic engine.

### Deviation from the reference

The script `pruebas/referencia/desviacion.py` compares, frame by frame, the parameters of Tiresias with those of the reference. Zero would mean identical parameters. Mean deviation after tuning, and what it was before:

- Spanish: 0.054. Before, 0.069.
- Italian: 0.061. Before, 0.139.
- German: 0.064. Before, 0.182.
- Portuguese (Brazil): 0.073. Before, 0.201, with an earlier version of the measure.
- English (United States): 0.075. Before, 0.205.
- French: 0.079. Before, 0.182.

Catalan, Galician, Basque and Portuguese (Portugal) had no reference voice then and were not measured this way.

### How to read these figures

- The deviation measures similarity of parameters to the reference, not quality. Lowering it brings the character of the voice closer to that of the classic synthesizers, but it does not guarantee that a person understands better.
- The recognizer measures whether a machine understands the words. It does not measure comfort or comprehension at high rates.
- Neither measure replaces testing with people, which is still pending.
