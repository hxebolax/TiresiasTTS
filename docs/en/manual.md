# Tiresias TTS user manual

This manual explains how to install and use Tiresias TTS, version 1.3.8, with NVDA, with Android, with other Windows programs, with Linux, with macOS and from the command line. It is written to be read with a screen reader: you can move through it by jumping from heading to heading.

Versión en español: [docs/es/manual.md](../es/manual.md).

## Contents

- [What Tiresias is](#what-tiresias-is)
- [Installation in NVDA](#installation-in-nvda)
- [Installation in Android](#installation-in-android)
- [Installation in Windows for other programs](#installation-in-windows-for-other-programs)
- [Installation in Linux](#installation-in-linux)
- [Installation in macOS](#installation-in-macos)
- [Choosing the voice and the language](#choosing-the-voice-and-the-language)
- [All the settings, one by one](#all-the-settings-one-by-one)
- [Recommended values](#recommended-values)
- [How Tiresias reads text](#how-tiresias-reads-text)
- [Pronunciation dictionary](#pronunciation-dictionary)
- [Profiles](#profiles)
- [Commands inside the text](#commands-inside-the-text)
- [Singing](#singing)
- [The command line tool](#the-command-line-tool)
- [Frequently asked questions](#frequently-asked-questions)
- [Troubleshooting](#troubleshooting)

## What Tiresias is

Tiresias TTS is a rule-based formant speech synthesizer. The sound does not come from recordings of a person or from a neural network: a mathematical model of the vocal apparatus calculates it from rules written for each language.

The same engine speaks on five platforms:

- NVDA, with an add-on.
- Android, with an app that makes it the system voice for TalkBack and the other programs.
- Windows, with SAPI 5 voices for JAWS and the other programs that support them.
- Linux, with a module for Speech Dispatcher, the service that Orca speaks through.
- macOS, with an app that gives its voices to the system and to VoiceOver.

This has consequences that are worth knowing before you install it:

- The voice sounds synthetic, in the style of the classic synthesizers of screen readers.
- It starts speaking immediately and falls silent immediately.
- It always says the same thing in the same way.
- It can be sped up a lot without the sound breaking up.
- It works offline. It does not send any data anywhere. The network is only used to look for new versions on GitHub, and that can be turned off.

It is made to be able to replace Eloquence. Its timbre, rhythm and melody were learned from it, and it is very much like it, but it is not Eloquence: it is a different program, with its own code. The origin of the engine is explained in the [NOTICE](../../NOTICE) file (in Spanish).

## Installation in NVDA

Requirements: NVDA 2026.1 or later, up to 2027.1, on 64-bit Windows. Earlier NVDA versions are 32-bit and cannot load the engine.

1. Find the file `tiresiasTTS-1.3.8.nvda-addon` in File Explorer.
2. Press Enter on it.
3. NVDA asks whether you want to install the add-on. Answer yes.
4. Restart NVDA when asked.
5. Press NVDA+Control+S to open the "Select Synthesizer" dialog.
6. Choose "Tiresias TTS" in the list and press Enter.

If NVDA ever stops speaking, press NVDA+Control+S and choose another synthesizer, for example eSpeak NG.

The complete manual of the add-on, with all the keys of the settings panel, is in [nvda/addon/doc/en/readme.md](../../nvda/addon/doc/en/readme.md). Once the add-on is installed, the manual also opens with the "Help" button of the "Tiresias TTS" category of the NVDA settings.

Test status: the add-on has automated tests, which run outside NVDA. Those who prepared this documentation have not tested it inside a real NVDA. The author has installed it in his NVDA and says he likes how it sounds. If you find a bug, please report it.

## Installation in Android

Requirements: Android 7.0 or later. The app only asks for permissions to update itself: Internet and installing apps.

Important warning: the app has been built and has unit tests, but it has no instrumented tests, and its documentation lists every check on a device with TalkBack as pending. If you depend on TalkBack, do the first test on a secondary device or with another person nearby, because if something failed you could be left without speech until you go back to the previous engine.

1. Copy the file `TiresiasTTS-1.3.8.apk` to the phone.
2. Open it from the file manager. Android may ask you to allow installing apps from that source.
3. Open the Tiresias TTS app.
4. Press the "Set Tiresias as the system voice" button. The Android "Text-to-speech output" settings open.
5. Under "Preferred engine", choose Tiresias TTS.
6. Go back to the app. The main screen says whether Tiresias is already the system voice.

If the button in step 4 does not open those settings on your device, go to Settings, Accessibility, Text-to-speech output.

If TalkBack keeps speaking with the previous voice, open the TalkBack settings, go to "Text-to-speech settings" and choose Tiresias TTS as the preferred engine there too.

The "Try the voice" area of the app speaks with the engine directly, so it works even if Tiresias is not the system voice yet. It is a good way to hear the voice before changing anything.

The documentation of the app, with the steps for checking it with TalkBack, is in [android/README.md](../../android/README.md) (in Spanish). The app also has its own help, in the "Help" section.

## Installation in Windows for other programs

Requirements: Windows 10 or later, 64-bit. The installer `TiresiasTTS-1.3.8-SAPI5.exe` registers SAPI 5 voices for 64-bit and 32-bit programs, and the languages, the voices and the settings are chosen in the "Tiresias voice settings" program. The steps are in the [guide to the voices for Windows](windows_sapi.md).

NVDA does not need these voices: use the add-on.

## Installation in Linux

Requirements: Speech Dispatcher 0.11 or later. There is a `.deb` package for Debian, Ubuntu and derivatives, and a `.tar.gz` with an installer for the other distributions. The steps, including how to choose the voice in Orca, are in the [Linux guide](linux.md).

## Installation in macOS

Requirements: macOS 13 or later, on a Mac with an Apple or Intel processor. The "Tiresias TTS" app gives its voices to VoiceOver and to the rest of the system. It is not signed with an Apple certificate, and macOS may not offer the voices of an app without that signature. It is the least tested version: nobody has used it with VoiceOver yet. The steps and the limitations are in the [macOS guide](macos.md).

## Choosing the voice and the language

In Tiresias the voice and the language are two independent things. The voice is the character that speaks. The language decides how the text is pronounced and how numbers, dates and symbols are read. Any voice speaks any language.

### The voices

- Tiresias: adult man, clear and firm voice. It is the default.
- Manto: adult woman.
- Ícaro: child.
- Atlas: man with a low, deep voice.
- Orfeo: young man, slightly higher.
- Dafne: young woman, soft voice.
- Hécuba: elderly woman.
- Néstor: elderly man, creaky voice.
- Eco: whispered voice, without voicing.
- Talos: monotone voice with a fixed pitch, robot style.

In the engine, the timbre settings (head size, roughness, breathiness, tremor and pitch) are added to the traits of each voice. That is why the same value does not sound the same in all of them.

### The languages

Tiresias speaks Spanish from Spain and nine more variants of Spanish (Andalusia, Canary Islands, Mexico, United States, Río de la Plata, Colombia, Caribbean, Chile, Peru and the Andes, and a neutral Latin American Spanish), English from the United States and from the United Kingdom, Portuguese from Brazil and from Portugal, French from France and from Canada, Italian, German, Finnish, Galician, Catalan (central, Valencian and Balearic) and Basque. The complete list with their codes and features is in [Languages and variants](idiomas.md).

### Where they are chosen

- In NVDA: the "Voice" setting chooses the character and the "Variant" setting chooses the language. Both are in the NVDA settings, Speech category (NVDA+Control+V), and in the synth settings ring.
- In Android: on the main screen of the app, "Voice" area, or in "More settings", "Voice for each language". There you can also choose a different voice for each language. The first time, the app chooses the system language if Tiresias has it.
- In Windows, with SAPI 5: the "Voices" tab of "Tiresias voice settings" decides which languages and which voices programs see. Each combination appears as one voice, for example "Tiresias TTS Manto - Spanish (Spain)", and is chosen in each program.
- In Linux: in Orca or in the program that speaks through Speech Dispatcher. The voices are named with the character and the language code, for example "Manto-es-ES".
- In macOS: in the VoiceOver or spoken content settings of the system. The voices start with "Tiresias", for example "Tiresias Manto".
- On the command line: with the `-v` and `-i` options.

### Automatic language switching

- In NVDA, if you turn on "Automatic language switching (when supported)", Tiresias changes language when the document says so and then returns to the chosen language. If the indicated language does not exist in Tiresias, it stays in the chosen language.
- In Android, the app that speaks requests the language. You decide the variant: if you choose "Spanish (Spain)" in "Default language", all Spanish sounds that way, even if the phone is in Mexican Spanish. To use another variant only in TalkBack, choose there a voice with a name, such as "es-MX-atlas". If you prefer Tiresias to always speak in its default language, turn on "Always speak in the default language" in the "Android and TalkBack" section.

## All the settings, one by one

Each setting appears here with its internal key (the one used on the command line and in the C interface), with its range and its initial value in the engine, and with the name and the behavior it has in NVDA and in Android. The technical reference for each one is in [Parameters and voices](parametros.md).

### Where each setting is

- In NVDA, 14 settings are in view, in the settings, Speech category, and in the synth settings ring, which you can change in the "Settings ring" tab of the "Tiresias TTS" category: voice, variant, rate, rate boost, pitch, inflection, volume, head size, roughness, breathiness, pauses, text reading, number reading and sample rate. The other 15 are in the "Tiresias TTS" category of the settings, in the "Sound", "Intonation and pauses" and "Reading" tabs.
- In Android, the main ones are on the main screen of the app, in the "Voice" area: language, voice, rate, rate boost, pitch, inflection, volume, head size, roughness, breathiness and pauses. In "More settings", the "Advanced voice settings" section has all the voice settings, in groups, and "Reading of symbols, numbers and emoji", only those for reading and spelling. The names and the options are almost all the same as in NVDA. The app adds the punctuation level.
- In Windows, with SAPI 5, and in macOS, the settings have the same names as in NVDA and are in the "Voice", "Sound" and "Reading" tabs: in Windows, of the "Tiresias voice settings" program; in macOS, of the "Tiresias TTS" app. There are two differences: the rate is called "Normal rate", and instead of the rate boost there is, on Windows, a "Maximum rate".
- In Linux there is no settings window. They are written by their engine key, one per line, such as `tono=60`, in the file `~/.config/tiresias/ajustes.txt`. Those for the whole computer are in `/etc/tiresias/ajustes.txt`.
- On the command line, all of them are set with the `-p` option and the engine key.

The NVDA add-on and the Android app no longer show some engine parameters, because the screen reader does the same by itself or because hardly anyone changed them. Those parameters are still in the engine. When you update from version 1.1.0, your settings are kept, translated to the new ones. In Android, profiles and backups are translated too.

### The scales: the engine, NVDA and Android

The NVDA add-on and the Android app do not show the engine numbers as they are. They use the same scales as the IBMTTS add-on for NVDA, so that people coming from Eloquence can use the same numbers. The differences from the engine are these:

- Rate: in NVDA and in Android it goes from 0 to 100, and that range corresponds to the engine values 40 to 156. In the engine it goes from 0 to 250 and the normal pace is 50.
- Rate boost: in NVDA and in Android it multiplies the rate by 1.6. The engine setting `acelerar`, which adds 60 points, is only used from the command line and the C interface.
- Pitch, inflection and head size: in NVDA and in Android they are absolute values. A pitch of 65, for example, is that of a normal male voice. In the engine they are relative to the voice: 50 leaves the trait of the voice itself and each point above or below moves it by one point.
- Roughness and breathiness: in NVDA and in Android they are absolute values and cannot go below those of the voice itself. In the engine they are added, from 0, to those of the voice.
- When you change the voice in NVDA or in Android, pitch, inflection, head size, roughness and breathiness move to the values of the new voice.
- Pauses: in NVDA and in Android there is a "Pauses" setting with four options and two lengths in milliseconds. In the engine there are only three length scales.

In Windows with SAPI 5, in Linux and in macOS the values are those of the engine: for pitch, inflection and head size, 50 is what belongs to each voice. In Windows and in macOS, the pauses are written in milliseconds, as in NVDA. Each program requests the rate, starting from the one you have set as normal.

In NVDA, Tiresias starts with its own initial values, meant for people who are new to the synthesizer. It copies nothing from other synthesizers.

Using the same scales does not mean that the voice sounds identical to Eloquence. It is its own voice.

### Initial values

- In the engine, on the command line, in Windows with SAPI 5, in Linux and in macOS: those given for each setting.
- In NVDA: voice Tiresias, rate 50, pitch 65, inflection 30, head size 50, roughness 0, breathiness 0, pauses at "Do not shorten", text read "Like Eloquence", numbers as quantities and 11,025 Hz. The volume starts at 92.
- In Android: voice Tiresias, the system language if Tiresias has it and otherwise Spanish (Spain), rate 55, rate boost off, pitch 65, inflection 35, volume 95, head size 50, roughness 0, breathiness 0, "Shorten all pauses", text read "Like Eloquence", numbers as quantities, emojis in full, punctuation level "Some" and 22,050 Hz.

### Rate and rhythm

#### Rate

- Key: `velocidad`. In the engine, from 0 to 250. Initial value: 50.
- What it is for: how fast the voice speaks. On the engine scale, 50 is the normal pace, about 176 words per minute, 100 is about 2.7 times faster and 150 is about 7.2 times. The engine never goes beyond 12 times the normal pace, whatever is requested.
- In NVDA and in Android: "Rate", from 0 to 100, with the IBMTTS scale. At 10 it sounds at the pace of a conversation. At 55, about three times faster. At 100, about eight times.
- In Android, the speech rate you choose in the Android or TalkBack settings also multiplies that of Tiresias, unless you turn off "Follow the system speech rate".
- In Windows with SAPI 5 and in macOS: "Normal rate (50: natural)", from 0 to 100, with the engine scale. It is the one heard when the program asks for its normal rate.

#### Acelerar and the rate boost

- Key: `acelerar`. 0 (off) or 1 (on). Initial value: 0.
- What it is for in the engine: it adds 60 points to the rate.
- In NVDA and in Android: "Rate boost". It multiplies the rate by 1.6, as in IBMTTS. It is for people who already listen very fast and find the value 100 too slow. The limit of 12 times the normal pace still applies.
- In Windows with SAPI 5 and in Linux there is no boost. The "Maximum rate", from 3 to 12 and with 6 as its initial value, says how many times faster than normal the voice speaks when the program sets its rate to the maximum. Its key is `velocidad_maxima`.
- In macOS it is not offered: the system decides how much the voice speeds up.

### Pitch and melody

#### Pitch

- Key: `tono`. From 0 to 100. Initial value: 50.
- What it is for: how low or high the voice is. In the engine, 50 is the pitch of each voice itself.
- In NVDA and in Android: "Pitch", an absolute value from 0 to 100. The Tiresias voice has 65.

#### Intonation

- Key: `entonacion`. From 0 to 100. Initial value: 50.
- What it is for: how much the pitch rises and falls while speaking. In the engine, 50 is the inflection of each voice itself. As the setting is added to it, the Talos voice, which has none, is monotone at 50 or below and gains melody above 50.
- In NVDA and in Android: "Inflection". In both it is an absolute value: at 0 the voice is monotone. The Tiresias voice has 30.

#### Emphasis

- Key: `enfasis`. From 0 to 100. Initial value: 50.
- What it is for: how much the stressed syllables are lengthened compared with the others. More emphasis marks the rhythm of the words more.
- In NVDA: "Emphasis", in the "Intonation and pauses" tab. In Android: "Emphasis".

#### Intonation of questions

- Key: `preguntas`. From 0 to 2. Initial value: 2.
- What it is for: at 2, every question goes up at the end in American English and German, as in Reloq-C, and in the other languages questions sound as people say them. At 0, they sound as people say them in every language. Those answered with yes or no, such as "Are you coming tomorrow?", go up at the end. Those that start with a question word, such as "When are you coming?", and those that offer a choice, such as "Are you coming or staying?", go down. At 1 they all go up, so that you always recognize them by ear.
- In NVDA: "Question intonation", in the "Intonation and pauses" tab, with the options "As the classic voice" (2), "As in everyday speech" (0) and "Every question goes up" (1). In Android: "Question intonation", with the same options.

### Volume

#### Volume

- Key: `volumen`. From 0 to 100. Initial value: 92.
- What it is for: how loud the voice sounds, apart from the volume of the device. At 92 it is as loud as the classic synthesizers. From there to 100 it gets clearly louder, up to twice the amplitude, and a soft limiter prevents clipping.
- In NVDA and in Android: "Volume", with the same value as in the engine.

### Timbre

#### Head size

- Key: `cabeza`. From 0 to 100. Initial value: 50.
- What it is for: it changes the body of the voice. Higher, the voice sounds bigger and darker. Lower, smaller and thinner. In the engine, 50 is the size of the voice itself.
- In NVDA and in Android: "Head size", an absolute value. 50 is a medium-sized head.

#### Roughness

- Key: `aspereza`. From 0 to 100. Initial value: 0.
- What it is for: it adds hoarseness. It makes the cycles of the voice irregular, as in a creaky voice.
- In NVDA and in Android: "Roughness". It cannot go below the roughness of the voice itself.

#### Breathiness

- Key: `soplo`. From 0 to 100. Initial value: 0.
- What it is for: it adds air to the voice and makes it more veiled. If the sum of the breathiness of the voice and that of this setting reaches 100, the voice whispers.
- In NVDA and in Android: "Breathiness". It cannot go below the breathiness of the voice itself.

#### Brightness

- Key: `brillo`. From 0 to 100. Initial value: 50.
- What it is for: it boosts or softens the treble. Above 50 the voice is crisper and more penetrating. Below, duller.
- In NVDA: "Treble", in the "Sound" tab. In Android: "Treble".

#### Tension

- Key: `tension`. From 0 to 100. Initial value: 50.
- What it is for: it takes the voice from relaxed (low values) to tense and pressed (high values).
- In NVDA: "Voice tension", in the "Sound" tab. In Android: "Voice tension".

#### Consonant clarity

- Key: `claridad`. From 0 to 100. Initial value: 50.
- What it is for: above 50, it makes the consonants a little longer and louder, above all the burst of p, t and k and the friction of s, f, Spanish z and Spanish j. It helps words to be understood at high rates. Below 50, it softens them.
- In NVDA: "Consonant clarity", in the "Sound" tab. In Android: "Consonant clarity".

#### Smooth transitions

- Key: `transiciones`. 0 or 1. Initial value: 0.
- What it is for: at 0, the voice changes in tiny steps, 200 times per second, as Eloquence does. That gives it a crisp, dry attack. At 1, each sound glides into the next and the voice is rounder and softer.
- In NVDA and in Android: the "Soft" option of "Sound character".

#### Tremor

- Key: `temblor`. From 0 to 100. Initial value: 50.
- What it is for: it adds a slow waver of the pitch. The value 50 leaves the tremor of each voice itself: none in the current voices. Above 50 tremor is added. Below, nothing changes.
- In NVDA and in Android it is not offered.

### Pauses

Pauses get shorter by themselves as the rate goes up. The engine adds no silence after the last sentence of a text: what comes next is decided by the screen reader.

#### Pauses, the setting of NVDA and Android

It is not an engine parameter, but a setting of the add-on and of the app, similar to that of IBMTTS. It is called "Pauses" and has these options:

- "Do not shorten": the pauses of punctuation marks have their natural length, also at the end of the text. It is the initial option in NVDA.
- "Shorten at end of text only": natural pauses inside the text and none at the end.
- "Shorten all pauses": inside the text only a very short gap remains and there is no pause at the end. It is the initial option in Android.
- "Custom": they last the milliseconds you choose. In NVDA they are chosen in the "Tiresias TTS" category, "Intonation and pauses" tab. In Android, in "Advanced voice settings", "Pauses" group.

At normal pace, the pause after a full stop lasts about 400 milliseconds unshortened and about 30 shortened, and that of a comma, about 150 and about 10.

The two lengths in milliseconds only count with "Custom". When you change one of them, "Pauses" moves to that option by itself.

#### Length of all pauses

- Key: `pausas`. From 0 to 100. Initial value: 50.
- What it is for: it scales all punctuation pauses. At 50 they stay as they are. At 100 they last twice as long. At 0 they disappear.
- In NVDA and in Android it is not offered.

#### Pause after a full stop

- Key: `pausa_frase`. From 0 to 300. Initial value: 50.
- What it is for: the silence at the end of each sentence, after a full stop, question mark or exclamation mark. At 50 and at normal pace it lasts 397 milliseconds. At 100 it lasts twice as long. At 300, six times the natural length.
- In NVDA: "Pause at the end of a sentence, in milliseconds", in the "Intonation and pauses" tab. It goes from 0 to 2000 and the natural one is 400. When you change it, "Pauses" moves to "Custom". In Android: "Pause at the end of a sentence", with the same range and in steps of 50 milliseconds.

#### Pause after a comma

- Key: `pausa_coma`. From 0 to 300. Initial value: 50.
- What it is for: the silence after a comma or an ellipsis, and also after a semicolon and a colon. At 50 and at normal pace, it lasts 147 milliseconds after a comma or an ellipsis, 247 after a semicolon and 397 after a colon.
- In NVDA: "Pause after a comma, in milliseconds", in the "Intonation and pauses" tab. It goes from 0 to 800 and the natural one is 150. When you change it, "Pauses" moves to "Custom". In Android: "Pause after a comma", with the same range and in steps of 50 milliseconds.

### Sound

#### Sample rate

- Key: `frecuencia_muestreo`. Values: 8000, 11025, 16000, 22050, 24000, 32000, 44100 or 48000 Hz. Initial value: 22050.
- What it is for: the rate of the sound that the engine delivers. The engine always computes the voice at 11,025 Hz and then converts it to the chosen rate, so raising it adds no new information to the voice. At 8000 Hz the sound is duller. The change is heard from the next sentence.
- In NVDA and in Android: "Sample rate".
- In macOS it is not offered: the voices always sound at 22,050 Hz.

#### Sound character, the setting of NVDA and Android

In NVDA and in Android, a single setting brings together classic treble, extended treble and smooth transitions. In NVDA it is in the "Sound" tab and in Android, in "Advanced voice settings", "Sound" group. It has four options:

- "Like Eloquence", the initial one.
- "Grainy, as in the 1990s": turns on classic treble.
- "Soft": turns on smooth transitions.
- "Crisp, with extra treble": sets extended treble to 100.

The "Grainy" and "Crisp" sounds are only noticeable with a sample rate of 16,000 Hz or more.

#### Classic treble

- Key: `agudos_clasicos`. 0 or 1. Initial value: 0.
- What it is for: when on, the rate conversion is done by repeating samples, as in the synthesizers of the 1990s. The voice gains a brighter, grainier treble. When off, the sound is cleaner.
- In NVDA and in Android: the "Grainy, as in the 1990s" option of "Sound character".

#### Extended treble

- Key: `agudos_extendidos`. From 0 to 100. Initial value: 0.
- What it is for: it adds more high frequencies than Eloquence gives, so that s, f and t sound crisper on good headphones or speakers. At 0 the sound is that of Eloquence at the chosen sample rate. It is different from "Classic treble", which adds a grainy brightness: this one is clean.
- It is fully noticeable with a sample rate of 22,050 Hz or more. Below 16,000 Hz, hardly at all.
- In NVDA and in Android: the "Crisp, with extra treble" option of "Sound character".

#### Bass

- Key: `graves`. From 0 to 100. Initial value: 50.
- What it is for: it strengthens or weakens the low frequencies. Lower it if the voice booms in your headphones. Raise it if it sounds thin on small speakers.
- In NVDA: "Bass", in the "Sound" tab. In Android: "Bass".

### Punctuation, symbols and emojis

#### Punctuation level

- Key: `puntuacion`. 0 none, 1 some, 2 most, 3 all. Initial value in the engine: 1.
- What it is for: how many signs are spoken by name. The list of signs of each level is in [Punctuation levels](#punctuation-levels).
- In NVDA it is not offered and is always "none", because NVDA already speaks the symbols according to its own level (NVDA+P).
- In Android: "Punctuation level", with the options "None", "Some", "Most" and "All".
- In Linux it is decided by the program that speaks, for example Orca. In Windows with SAPI 5 and in macOS it does not appear in the settings and is "some".

#### Say emojis

- Key: `emojis`. 0 or 1. Initial value: 1.
- What it is for: when on, the engine says the name of each emoji and of text emoticons. When off, it skips them.
- In NVDA: "Emojis", in the "Reading" tab, with the options "Do not read", "Read without the skin tone" and "Read in full". In Android: "Emojis", with the same options.

#### Say emoji skin tones

- Key: `tonos_piel`. 0 or 1. Initial value: 1.
- What it is for: when off, "pulgar hacia arriba tono de piel medio" (thumbs up, medium skin tone) becomes just "pulgar hacia arriba".
- In NVDA and in Android: it is part of the "Emojis" setting.

#### Group repeated characters

- Key: `repeticiones`. 0 or 1. Initial value: 1.
- What it is for: a run of the same symbol or of the same emoji is said once followed by the number of times, for example "cara llorando de risa tres veces" (face with tears of joy, three times). When off, the name is repeated.
- In NVDA: "Count repeated emojis", in the "Reading" tab. In Android: "Count repeated symbols and emojis".

### Numbers and words

#### Numbers

- Key: `numeros`. 0 as quantities, 1 digit by digit, 2 in pairs. Initial value: 0.
- What it is for: it decides how whole numbers are read. The number 1234 is read "mil doscientos treinta y cuatro" as a quantity, "uno dos tres cuatro" digit by digit and "doce treinta y cuatro" in pairs.
- In NVDA: "Number reading", with the options "As quantities", "Digit by digit", "In pairs" and "Long numbers digit by digit". The last one uses the next setting. In Android: "Number reading", with the same options.

#### Digit by digit depending on the length

- Key: `cifras_desde`. From 0 to 20. Initial value: 0.
- What it is for: it reads only long numbers digit by digit. With 7, for example, 1500 is still "one thousand five hundred", and the order number 4815162 is read one digit at a time. With 0 the length does not matter. Numbers with thousands separators are always quantities.
- In NVDA and in Android: choose "Long numbers digit by digit" in "Number reading". A number is long from five digits. You can change this with "A number is long from this many digits", from 2 to 20. In NVDA it is in the "Reading" tab. In Android, next to "Number reading", and when you change it "Number reading" moves to that option by itself.

#### Text reading: abbreviations and units

- Key: `abreviaturas`. From 0 to 2. Initial value: 1.
- What it is for: it decides how much of what is written in short form is said in full.
- At 0 it is read exactly as written: "5 km" is "cinco ka eme" and a date is three numbers.
- At 1 it is read like the classic voice. Everyday things are said in full: "5 km" is "cinco kilómetros"; "Dr.", "doctor", and so are dates, times, abbreviated months and weekdays and Roman numerals. Technical things are spelled: "1 GB" is "uno ge be"; "10 USD", "diez u ese de", and "Ctrl", "ce te erre ele".
- At 2 everything is said in full: "1 GB" is "un gigabyte"; "10 USD", "diez dólares"; "Ctrl", "control", and "RRHH", "recursos humanos".
- The euro, dollar and percent signs are always read.
- In NVDA: "Text reading", with the options "Exactly as written" (0), "Like Eloquence" (1) and "Everything in full" (2). In Android: "Text reading", with the same options.

#### Spell acronyms

- Key: `siglas`. 0 or 1. Initial value: 1.
- What it is for: it spells the words that cannot be read as a word, whether in capitals or in lower case: "DNI" is read "de ene i" and "pdf", "pe de efe". Those that can be read, such as "ONU", are read as a word.
- In NVDA and in Android it is not offered and is always on.

#### English words and brands

- Key: `extranjerismos`. 0 or 1. Initial value: 1.
- What it is for: it reads common English words and brands as people say them in each language. In Spanish, "YouTube" is read "yutub"; "Wi-Fi", "wifi"; and "software", "sofwer". When off, they are read with the spelling rules of the language, which lets you know how they are written. In the Spanish of Spain it also decides the "sh" of "share" or "sushi": with the setting on it has the English sound, and with it off it sounds like an "s".
- If a word is not read the way you want, add it to the pronunciation dictionary, which always comes first.
- In NVDA: "Read English words and brands as people say them", in the "Reading" tab. In Android it has the same name.

### Spelling

These settings act when the screen reader asks to read character by character.

#### Spelling rate

- Key: `velocidad_deletreo`. From 25 to 200. Initial value: 100.
- What it is for: how fast single letters and spelling are said, as a percentage of the reading rate. At 50, letters last twice as long. Ordinary reading does not change.
- In NVDA: "Spelling rate, as a percentage of the reading rate", in the "Reading" tab. In Android: "Spelling rate", with the same range.

#### Phonetic spelling

- Key: `deletreo_fonetico`. 0 or 1. Initial value: 0.
- What it is for: while spelling it says "alfa, bravo, charlie" instead of the letter names.
- In NVDA: "Phonetic spelling (alfa, bravo, charlie)", in the "Reading" tab. In Android it has the same name.

#### Say "capital"

- Key: `decir_mayuscula`. 0 or 1. Initial value: 0.
- What it is for: it says "mayúscula" (capital) before each capital letter while spelling.
- In NVDA it is not offered: use the option of NVDA itself, in the Speech category. In Android it is not offered: use that of TalkBack, in its settings, "Verbosity", "Capital letters".

#### Pitch rise for capitals

- Key: `mayusculas_tono`. From 0 to 100. Initial value: 0.
- What it is for: it raises the pitch, by that percentage, on capital letters while spelling. At 0 it does not change.
- In NVDA it is not offered: use the option of NVDA itself, in the Speech category. In Android it is not offered: TalkBack can raise the pitch on capital letters, and Tiresias does so if "Follow the system pitch" is on.

### Settings that only exist in Android

They are in "More settings", section "Android and TalkBack":

- "Follow the system speech rate": the rate chosen in Android or in TalkBack multiplies that of Tiresias. When off, only the Tiresias rate counts.
- "Follow the system pitch": lets Android and TalkBack change the pitch, for example on capital letters.
- "Always speak in the default language": ignores the language requested by the system and the apps.
- "Tell apps about each word": lets reading apps highlight the word being spoken. Turn it off if you notice that some sentence is read oddly.

## Recommended values

There are no values that are best for everyone. What follows are starting points: those used by the example profiles that come with the Android app. They do not come from user testing. The rates are on the scale of NVDA and Android, from 0 to 100, not on that of the engine.

### If you come from Eloquence with IBMTTS

In NVDA, enter by hand the numbers you had in IBMTTS: the scales are the same. The add-on does not copy the settings of other synthesizers. In Android, the example profile "Like Eloquence in NVDA" goes back to the initial values of the app, which according to its code are those the author uses in IBMTTS: rate 55, pitch 65, inflection 35, volume 95 and "Shorten all pauses".

### If you are starting out

These are the values of the example profile "Beginner: slow and clear":

- Rate: 10.
- Rate boost: off.
- Pauses: "Custom".
- Pause at the end of a sentence: 600 milliseconds.
- Pause after a comma: 200 milliseconds.
- Consonant clarity: 65.
- Emphasis: 60.
- Punctuation level: some.

Raise the rate little by little, five points at a time, as you get used to the voice.

### If you already listen very fast

These are the values of the example profile "Fast navigation":

- Rate: 70.
- Rate boost: off.
- Pauses: "Shorten all pauses".
- Consonant clarity: 70.
- Treble: 55.

If the value 100 of the rate is too slow for you, turn on the boost and adjust the rate again from a low value, because the boost multiplies it at once by 1.6.

### For reading books and long texts

These are the values of the example profile "Reading: books and long texts": rate 25, rate boost off, pauses set to "Custom", with 450 milliseconds at the end of a sentence and 150 after a comma, punctuation level "None", emojis set to "Do not read" and text reading "Like Eloquence".

### For programming

These are the values of the example profile "Programming: all punctuation": rate 45, rate boost off, pauses set to "Shorten at end of text only", consonant clarity 65, punctuation level "All", numbers as quantities, text reading "Exactly as written" and repeated symbols counted.

In NVDA, punctuation and the announcement of capitals are chosen in NVDA itself. In Android, the announcement of capitals is chosen in TalkBack.

## How Tiresias reads text

The examples in this section were obtained with the `--normalizar` option of the command line tool, in Spanish from Spain and with the initial settings of the engine, unless stated otherwise. The readings are shown in Spanish, as the engine says them. You can check any text like this:

```
tiresias-cli --normalizar "15,50 €"
```

With a screen reader, part of this work is done beforehand by the screen reader itself. NVDA, for example, turns many symbols and emojis into words before passing the text to the synthesizer.

### Punctuation levels

The punctuation level setting decides which signs are spoken by name:

- Always, at any level: the signs that have a meaning of their own, such as percent, euro, dollar, pound, yen, plus, equals, less than, greater than, degrees, ampersand, at sign, number sign, times, divided by, copyright, registered trademark, section sign, fractions and superscripts.
- From "some": slash, backslash, asterisk, underscore, circumflex accent, tilde, vertical bar, grave accent, acute accent, diaeresis, broken bar, bullet and middle dot.
- From "most": quotation marks of every kind, parentheses, square brackets, braces, hyphen, apostrophe, ellipsis, colon, semicolon and dashes.
- Only at "all": full stop, comma, exclamation mark and question mark.

Example with the text "Hola (mundo): a_b #1":

- None: "hola, mundo: a b almohadilla uno".
- Some: "hola, mundo: a guion subrayado b almohadilla uno".
- Most: "hola abrir paréntesis mundo cerrar paréntesis dos puntos: a guion subrayado b almohadilla uno".

Even if a sign is not named, it still marks the pause and the intonation: parentheses and dashes make a short pause, and the question mark changes the melody of the sentence.

There are cases in which the sign is always named because it is part of a piece of data:

- The dot between letters or digits: "archivo.txt" is read "archivo punto te equis te".
- The colon attached between letters or digits.
- All the signs of an Internet or e-mail address.

### A single character

When the text is a single character, Tiresias always names it, whatever the punctuation level: "a" is read "a", "B" is read "be" and "." is read "punto". This is how the character-by-character reading of the screen reader works.

### Repeated symbols

A run of four or more identical signs, or of three if they are not dots, is said once with the number of times, for example "guion cinco veces" (hyphen five times). This only happens if the sign is named at the chosen punctuation level: at the "some" level, a run of hyphens is not spoken and only makes a pause.

### Emojis

Tiresias uses the Unicode CLDR names in each language. It recognizes simple emojis, emojis with a skin tone, flags, keycaps and compound sequences, such as families.

- "Hola 😀" is read "hola cara sonriendo".
- "👍🏽" is read "pulgar hacia arriba tono de piel medio", or "pulgar hacia arriba" if you choose "Read without the skin tone".
- "🇪🇸" is read "bandera españa".
- "😂😂😂" is read "cara llorando de risa tres veces".

If an emoji has no name in the table of the language, it is skipped.

Emoticons written with signs are read with the name of the equivalent emoji, in the active language, provided they are separated from the rest by spaces:

- ":-)" is read "cara sonriendo ligeramente" (slightly smiling face).
- "<3" is read "corazón rojo" (red heart).
- "xD" is read "cara sonriendo con los ojos cerrados" (grinning squinting face).
- ";)" is read "cara guiñando el ojo" (winking face).

If you set "Emojis" to "Do not read", emoticons are no longer read this way.

### Numbers

- Whole numbers: "1234" is read "mil doscientos treinta y cuatro".
- A number followed by a noun agrees with it: "1 perro" is read "un perro", "1 casa" is read "una casa" and "21 casas" is read "veintiuna casas".
- Leading zeros: they are said one by one. "007" is read "cero cero siete".
- Numbers with more than 18 digits: they are read digit by digit.
- Negative numbers: "-5 grados" is read "menos cinco grados".
- Decimals: "3,14" is read "tres coma catorce". If the decimal part has more than three significant digits, it is read digit by digit.
- Thousands: "1.234,56" is read "mil doscientos treinta y cuatro coma cincuenta y seis".
- Several groups that are not thousands, such as an IP address or a version number: "192.168.1.1" is read "ciento noventa y dos punto ciento sesenta y ocho punto uno punto uno".

The decimal separator and the thousands separator depend on the language. In Spanish from Spain, decimal comma and thousands dot. In Spanish from Mexico, the other way round. The details are in [Languages and variants](idiomas.md).

### Dates

Tiresias recognizes dates written with digits in these formats:

- Day, month and year with slashes, hyphens or dots: "12/11/2026", "12-11-2026", "12.11.2026".
- Year, month and day with hyphens: "2026-11-12".
- Two-digit year, only with slashes or hyphens: 00 to 49 is understood as 2000 to 2049, and 50 to 99, as 1950 to 1999.

The four examples are read "doce de noviembre de dos mil veintiséis" (the twelfth of November, two thousand twenty-six). In English from the United States the first number is taken as the month.

A date with only two parts, such as "3/4", is not read as a date.

### Times

- "A las 10:30" is read "a las diez y treinta".
- "9:05:07" is read "las nueve y cinco y siete segundos".
- "Abierto lun-vie 9:00-14:00" is read "abierto lunes a viernes de las nueve a las catorce". Single-letter days, such as "L-V", are only said in full with `abreviaturas` at 2.

Only valid times are recognized, from 0 to 23, with two digits for the minutes.

### Currencies

Tiresias recognizes the euro, the dollar, the pound and the yen, with the sign before or after the number:

- "15,50 €" is read "quince euros con cincuenta céntimos" (fifteen euros and fifty cents).
- "$5" is read "cinco dólares".
- "£200" is read "doscientas libras".
- "20 EUR" is read "veinte euros" only with `abreviaturas` at 2. With the initial value, the code is read as it is written.

In several American variants of Spanish the "$" sign is read "pesos". See [Languages and variants](idiomas.md).

### Units and ordinals

An everyday unit that follows a number is read with its name and the number agrees with it:

- "20 °C" is read "veinte grados centígrados".
- "5 km" is read "cinco kilómetros".
- "1 kg" is read "un kilogramo".
- "21 h" is read "veintiuna horas".
- "80 m² a 1.200 €/mes" is read "ochenta metros cuadrados a mil doscientos euros al mes".
- "40° 26′ 46″ N" is read "cuarenta grados veintiséis minutos cuarenta y seis segundos norte".

Technical units, such as "GB", "MHz", "W" or "kWh", are spelled with the initial value: "1 GB" is read "uno ge be". With `abreviaturas` at 2 it is read "un gigabyte". At 0 no unit is said in full.

Ordinals with their sign are read as ordinals: "1º, 2ª, 3.º y el 21º" is read "primero, segunda, tercero y el vigésimo primero".

### Abbreviations

Except with `abreviaturas` at 0, the known abbreviations that end in a dot are expanded: "El Sr. Pérez y la Dra. Ruiz, etc." is read "el señor pérez y la doctora ruiz, etcétera". Each language has its own list; together they add up to about a thousand. Two-part abbreviations, such as "p. ej.", are also recognized, as are spellings with a slash or a raised letter: "c/ Mayor, n.º 5, avda. del Mar, s/n" is read "calle mayor, número cinco, avenida del mar, sin número".

What is next to it decides how each one is read. "En la pág. 5 y ss." is read "en la página cinco y siguientes". The dot of an abbreviation only makes a pause if the sentence really ends: "etc. Luego se fue" makes it and "etc. y se fue" does not.

### Acronyms and compound words

- A word of two to five letters, all in capitals, is spelled if it cannot be pronounced: "DNI" is read "de ene i", "PDF" is read "pe de efe" and "HTML" is read "hache te eme ele". The ones that can be pronounced are read as a word: "ONU" is read "onu".
- A short lower-case word that cannot be pronounced is also spelled: "nvda" is read "ene uve de a", "html" is read "hache te eme ele" and "txt" is read "te equis te". The ones that can be pronounced, such as "app", are read as a word.
- A word with capitals in the middle is split at them: "MiArchivoNuevo" is read "mi archivo nuevo".

The decision to spell is a general rule, without a list of acronyms. With `abreviaturas` at 2, a few acronyms and the names of keys are said in full: "RRHH" is read "recursos humanos" and "Ctrl", "control". If a particular acronym is not read the way you want, add it to the pronunciation dictionary.

### Internet and e-mail addresses

Addresses are read naming all their signs, whatever the punctuation level:

- "https://ejemplo.es" is read "hache te te pe ese dos puntos barra barra ejemplo punto es".
- "ana.perez@gmail.com" is read "ana punto perez arroba gmail punto com".
- "nvda.es" is read "ene uve de a punto es": the unpronounceable parts of an address are spelled.

A word with dots is recognized as an address if it starts with "www.", if it contains "://" or if it ends in a domain from a list of frequent domains ("com", "es", "org", "net" and others).

### Intonation and pauses

- The full stop makes the pitch fall at the end. The comma leaves it suspended.
- A question that is answered with yes or no rises at the end. A question that starts with a question word ("qué", "cuándo") falls, and so does one that offers a choice ("¿café o té?"). If you prefer all of them to rise, choose "Every question goes up" in "Question intonation".
- The exclamation starts higher and falls more strongly.
- One line break makes a sentence pause that is slightly shorter. Two or more line breaks make a paragraph pause, slightly longer.

### Spelling

When the screen reader asks to spell, each character is said with its name, with a short pause between one and the next. The space, the tab and the line break also have a name. The settings in the [Spelling](#spelling) section change how it sounds.

## Pronunciation dictionary

The dictionary makes the engine say a word in a different way: a proper name, an acronym or a foreign word.

Each entry has two parts: the word as it is written and the text that will be spoken instead. For example:

```
nvda=ene uve de a
github=guit jab
```

With that dictionary, "Uso NVDA y GitHub." is read "uso ene uve de a y guit jab".

Rules of the dictionary:

- Upper and lower case in the word do not matter.
- The word must be a single word made of letters. Entries with spaces or with digits are never applied, because the engine looks in the dictionary word by word.
- The replacement text must be written with letters, the way it sounds. Any digits and signs it contains are ignored: write "tres" and not "3".
- The word can have up to 64 characters and the text, up to 256.
- The dictionary is applied in all languages. The replacement text is pronounced with the rules of the language that is active.

Where it is edited:

- In NVDA: in the settings, "Tiresias TTS" category, with buttons to add, edit, remove, test, import and export. It also imports Eloquence dictionaries, which separate the word and the text with a tab. It is stored in the user's NVDA configuration folder, in `tiresias\diccionario.txt`. The details are in the [add-on manual](../../nvda/addon/doc/en/readme.md).
- In Android: in "More settings", "Pronunciation dictionary". It lets you hear the word before saving it, and import and export the dictionary as a text file.
- In Windows with SAPI 5 and in macOS: with the "Open the dictionary" button of their settings, which opens it in the text editor.
- In Linux: in the file `~/.config/tiresias/diccionario.txt`.
- On the command line: with the `-d` option and a UTF-8 text file with one entry per line. Empty lines and lines that start with a number sign are ignored.

The file format is the same in every case, so you can take your dictionary from NVDA to Android by exporting it and importing it.

## Profiles

A profile is a named set of settings. It lets you switch at once between, for example, a fast voice for working and a calmer one for reading.

Profiles are not a feature of the engine, but of the NVDA add-on and of the Android app. Each one stores them in its own way. In Windows with SAPI 5, in Linux and in macOS there are no profiles.

- In NVDA: in the settings, "Tiresias TTS" category, there are the "Voice profiles" list and the buttons to save the current voice as a profile, load a profile and delete it. The command "Changes to the next Tiresias voice profile", to which you can assign a gesture, changes the profile without opening the settings. They are independent of the NVDA configuration profiles. They are stored in `tiresias\perfiles.json`, in the user's NVDA configuration folder.
- In Android: in "More settings", "Profiles and backup". The app comes with five example profiles: "Like Eloquence in NVDA", "Beginner: slow and clear", "Reading: books and long texts", "Fast navigation" and "Programming: all punctuation". You can save your own, rename them and delete them. Loading a profile does not change the dictionary. The "Like Eloquence in NVDA" profile also sets the Tiresias voice and Spanish (Spain). The other four do not change the voice, its timbre or the language.

In Android, from "More options" in that same section, you can export all the settings (settings, dictionary and profiles) to a file and import them on this device or on another one.

## Commands inside the text

The engine understands commands written inside the text itself. They are used to change the pitch, the rate, the volume or the language in the middle of a sentence, to insert pauses and to mark positions.

A command is written with the ESC control character (code 27, hexadecimal 1B), an opening brace, a key, the equals sign, a value and a closing brace.

The available commands are:

- `i=N`: index mark number N. The engine notifies whoever is using it when the voice reaches that point.
- `t=N`: relative pitch as a percentage. 100 is the configured pitch. Values from 25 to 400 are accepted.
- `v=N`: relative rate as a percentage. 100 is the configured rate. Values from 20 to 600 are accepted.
- `g=N`: relative volume as a percentage. Values from 0 to 150 are accepted.
- `l=código`: changes the language, for example `l=en` or `l=es-MX`. Here `código` stands for a language code. With an empty value it returns to the configured language.
- `p=N`: pause of N milliseconds, up to 10000.
- `c=1`: turns spelling on. `c=0` turns it off.

A pitch, rate, volume or language command stays in effect until another one changes it or until the end of the text.

### Who can use them

These commands are for people who program with the engine and for testing. In normal use the screen reader generates them: the NVDA add-on, the Android app and the voices for Windows, Linux and macOS remove the ESC character from all the text they receive, so a document or a web page cannot give commands to the engine.

To try them with the command line, save the text with the ESC characters in a file and use the `-f` option. For example, in PowerShell:

```
"Texto con $([char]27){t=150}tono alto$([char]27){t=100} y $([char]27){p=500}una pausa." | Set-Content -Encoding utf8 prueba.txt
```

```
tiresias-cli -f prueba.txt -o prueba.wav
```

## Singing

Tiresias can sing. You give it a score written in a text file, with the notes and the syllables of each voice, and it writes a stereo WAV file with all the voices mixed.

```
tiresias-cli --cantar mi_cancion.txt -o cancion.wav
```

Singing is only available in the command line tool and in the Rust library. The NVDA add-on, the Android app and the voices for Windows, Linux and macOS do not sing.

The format of the score, with examples and advice for creating your own songs, is explained in [Singing](canto.md).

## The command line tool

`tiresias-cli.exe` turns text into a WAV file. It is useful for hearing the voice without a screen reader, for preparing sound files and for testing. In Linux and in macOS it is called `tiresias-cli` and comes with the package for each system.

General usage:

```
tiresias-cli [opciones] "texto que se va a decir"
```

Here `[opciones]` stands for the options and the quoted text is the text that will be spoken.

Options:

- `-o FICHERO` or `--salida FICHERO`: output WAV file. If it is not given, `salida.wav`. In these options, `FICHERO` stands for a file name.
- `-f FICHERO` or `--archivo FICHERO`: reads the text from a UTF-8 file. A hyphen instead of the name reads from standard input.
- `-v ID` or `--voz ID`: voice, by its identifier.
- `-i CÓDIGO` or `--idioma CÓDIGO`: language, for example `es-ES`, `es-MX` or `en-US`.
- `-p CLAVE=VALOR` or `--param CLAVE=VALOR`: sets a parameter, as key=value. It can be repeated.
- `-d FICHERO` or `--diccionario FICHERO`: pronunciation dictionary.
- `--deletrear`: spells the whole text.
- `--voces`: lists the voices.
- `--idiomas`: lists the languages.
- `--parametros`: lists the parameters with their range and their initial value.
- `--cantar FICHERO`: sings a score and writes a stereo WAV.
- `--medir`: measures the latency and the synthesis speed and does not write any WAV.
- `--normalizar`: shows how the text is going to be read and does not write any WAV.
- `--fonemas`: shows the phonetic transcription and does not write any WAV.
- `--por-linea`: with `--fonemas`, one output line for each line of text.
- `--muestra`: shows the sample text of the chosen language.
- `--cuadros FICHERO`: dumps the synthesizer parameters every 5 milliseconds to a text file. It is a diagnostic option for development.
- `--segmentos` and `--tonos`: show the duration of each sound and each pause, and the melodic context of each word. They are for diagnostics.
- `--version`: shows the version.
- `-h` or `--help`: shows the help.

If the text starts with a hyphen, write two separate hyphens before it so that it is not mistaken for an option:

```
tiresias-cli -- "-5 grados"
```

The output WAV is mono, 16-bit, at the configured sample rate. The one for singing is stereo, at 44100 Hz.

## Frequently asked questions

### Does it sound the same as Eloquence?

It is very much like it, but not identical. In the ten languages Eloquence speaks, Tiresias has learned from it the shape of each sound, the durations and the melody. With the IBMTTS scales, the same numbers give almost the same voice.

Some differences are intended. Tiresias corrects words that Eloquence reads wrongly, understands abbreviations, dates and phone numbers better, and its volume goes higher.

Eloquence does not speak Galician, Basque or European Portuguese. Only Reloq-C speaks Catalan, and the sounds of central Catalan come from it. In Tiresias they all sound with that same voice.

### Why does it not sound natural?

Because it does not try to. A formant voice does not imitate a particular person. In exchange it responds instantly, is completely predictable and withstands very high rates. See [Why formants and not a neural voice](arquitectura.md#why-formants-and-not-a-neural-voice).

### Does it need the Internet?

No. Everything is calculated on the device itself. A connection is only needed to look for and download new versions.

### How is it updated?

- NVDA: in the NVDA settings, "Tiresias TTS" category, "Updates" tab.
- Windows, SAPI 5: in "Tiresias voice settings", Voices tab, "Check for updates" button.
- Android: in the app, "Updates" button. The first time, Android will ask you to allow Tiresias to install apps. While it is being installed, the voice may go silent for a few seconds.
- Linux and Mac: download the new package from GitHub and install it on top.

The first three also look for updates on their own. You can turn that off in the same place. Nothing is ever installed without asking. In SAPI 5 and Android, the updater is there from version 1.3.3: to get to it, it has to be downloaded by hand.

### Does it send data to anyone?

No. There is no telemetry of any kind.

### Can I use a different voice for each language?

In Android, yes: in "Voice for each language". In NVDA, the voice is the same for all languages, and you can change it by hand or with profiles. In Windows with SAPI 5, in Linux and in macOS, each voice already has its language, so it depends on whether the program lets you choose one for each.

### Does it work with JAWS, with Narrator, with VoiceOver or with Orca?

- JAWS: yes. JAWS and any Windows program that supports SAPI 5 can use the Tiresias voices. See the [guide to the voices for Windows](windows_sapi.md).
- Narrator: no. It only uses Microsoft voices.
- VoiceOver: yes on the Mac, with macOS 13 or later and with the limitations explained in the [macOS guide](macos.md). There is no version for iPhone or iPad.
- Orca: yes, in Linux, with Speech Dispatcher. See the [Linux guide](linux.md).

### Does it work in 32-bit NVDA?

No. The add-on requires NVDA 2026.1 or later, which is 64-bit.

### What is the maximum rate it reaches?

In NVDA and in Android, at rate 100, about eight times the normal pace, and up to 12 with the boost. In Windows with SAPI 5 and in Linux, with the normal rate at 50, up to 6 times, or up to 12 if you raise the "Maximum rate". The engine never goes beyond 12 times the normal pace. These figures come from the engine formula, not from stopwatch measurements. Whether it can be understood at those rates depends on what each person is used to. No comprehension tests with users have been carried out.

### Can I add a language?

Yes. The project is free software. See [How to add a language](desarrollo/como_anadir_un_idioma.md).

## Troubleshooting

### In NVDA

The problems specific to the add-on (Tiresias does not appear in the synthesizer list, incompatible add-on, symbols missing or too many, nothing is heard after changing the audio device) are solved step by step in the "Troubleshooting" section of the [add-on manual](../../nvda/addon/doc/en/readme.md). The most frequent ones:

- Symbols are not spoken or there are too many: the punctuation level of NVDA (NVDA+P) decides it.
- NVDA stops speaking: press NVDA+Control+S and choose another synthesizer.

### In Android

- TalkBack does not use Tiresias: check the preferred engine in the Android text-to-speech output settings and also in the TalkBack text-to-speech settings.
- The voice is too fast or too slow: remember that the Android or TalkBack rate multiplies the Tiresias rate. Adjust one of the two or turn off "Follow the system speech rate".
- The pitch changes without you having asked for it: turn off "Follow the system pitch".
- It speaks in a language you do not expect: turn on "Always speak in the default language".
- The app says that the voice engine could not be loaded: reinstall it. If it still fails, the device is not compatible.

### In Windows, in Linux and in macOS

The problems specific to each system are in its guide: [Windows](windows_sapi.md), [Linux](linux.md) and [macOS](macos.md).

### The voice

- The voice sounds dull: raise "Treble", check that the sample rate is not at 8000 Hz or try "Grainy" or "Crisp" in "Sound character".
- The voice sounds too high or shrill: lower "Treble", set "Sound character" to "Like Eloquence" and check the head size.
- The voice whispers without you having asked for it: check the "Breathiness" setting. With the Eco voice this is normal.
- At a very high rate consonants are lost: raise "Consonant clarity" instead of raising the rate further.
- There are too many pauses or full stops are too marked: set "Pauses" to "Shorten all pauses". Where that setting does not exist, lower the two pauses in milliseconds.
- A word is pronounced wrong: add it to the pronunciation dictionary. If it is a fault in the rules of the language, please report it.
- You do not know what has changed: use the button that resets the factory values, which exists in NVDA, in Android, in Windows and in macOS. In Linux, delete the lines you have added to `ajustes.txt`.

### Reporting a bug

Give the exact text that was read wrong, the language, the voice and the settings you have changed. If you can, attach what this command shows with that text:

```
tiresias-cli -i es-ES --normalizar "el texto que falla"
```

and what this other one shows:

```
tiresias-cli -i es-ES --fonemas "el texto que falla"
```

The templates for reporting bugs are described in [How to contribute](../../CONTRIBUTING.md).
