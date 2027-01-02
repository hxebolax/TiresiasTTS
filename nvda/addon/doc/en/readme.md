# Tiresias TTS, a speech synthesizer for NVDA

Tiresias TTS is a formant speech synthesizer designed for blind people who use a screen reader. It does not try to sound like a person: it tries to respond instantly, to say the same thing the same way every time and to stay clear at very high rates.

- Add-on name: tiresiasTTS.
- NVDA versions: from 2026.1 to 2027.1 (64-bit).
- Author: Héctor J. Benítez Corredera.
- License: GNU GPL, version 2 or later, for both the add-on and the speech engine.

## What is included

- The "Tiresias TTS" synthesizer, which appears in the NVDA synthesizer list.
- Several voices and several languages and dialects, with automatic language switching. Any voice speaks any language.
- The usual voice settings of Eloquence-style synthesizers, with their same scales, in the Speech category of the settings and in the synth settings ring.
- A "Tiresias TTS" category in the NVDA settings, organised in tabs: pronunciation dictionary, voice profiles, settings for the sound, for intonation and pauses, and for reading, settings ring, updates, and the version information with the help.
- An updater that tells you about new versions of the add-on, and another one that brings new translations and user guides.

## Requirements

- NVDA 2026.1 or later, up to 2027.1. Earlier NVDA versions are 32-bit and cannot load the engine.
- 64-bit Windows.
- Nothing else needs to be installed: the engine is inside the add-on.

## Installation

1. Open the file `tiresiasTTS-1.3.9.nvda-addon` (the number changes with each version) by pressing Enter on it in File Explorer. You can also install it from the NVDA menu, Tools, Add-on Store, "Install from external source" button.
2. NVDA asks whether you want to install the add-on. Answer yes.
3. Restart NVDA when asked.

To uninstall it, go to the Add-on Store, "Installed add-ons" tab, choose Tiresias TTS and press "Remove".

## Choosing Tiresias as the synthesizer

1. Press NVDA+Control+S to open the "Select Synthesizer" dialog.
2. Choose "Tiresias TTS" in the list and press Enter.

If NVDA ever stops speaking, press NVDA+Control+S and choose another synthesizer, for example eSpeak NG.

## Voices and languages

In NVDA, the "Voice" setting of Tiresias chooses the **voice** (the character that speaks) and the "Variant" setting chooses the **language** or dialect. They are independent: any voice speaks any language.

### Voices ("Voice" setting)

- Tiresias: adult male, clear and firm. It is the default.
- Manto: adult female.
- Ícaro: child.
- Atlas: deep, low male.
- Orfeo: young male, slightly higher.
- Dafne: young female, soft.
- Hécuba: elderly female.
- Néstor: elderly male, creaky.
- Eco: whispered voice.
- Talos: monotone, fixed-pitch robot voice.

### Languages ("Variant" setting)

The list of languages comes from the engine itself: if a new version brings more languages or dialects, they appear in the list without anything else having to change. Depending on the version, you will find:

- Spanish from Spain and its dialects.
- Spanish from the Americas in several of its varieties.
- English from the United States and the United Kingdom.
- Portuguese from Brazil and Portugal.
- French from France and Canada.
- Italian, German and Finnish.
- Central, Valencian and Balearic Catalan.
- Galician and Basque.

To know exactly which ones your version brings, go through the "Variant" list.

The first time, Tiresias chooses the NVDA language if it has it.

If you turn on "Automatic language switching (when supported)" in NVDA, Tiresias changes language in the middle of a text when the document says so and then returns to the language chosen in "Variant". If the language is not in the list, it keeps speaking in the chosen language.

## Voice settings

They are in the NVDA settings, Speech category (NVDA+Control+V), and take effect at once. They are all in the synth settings ring too: NVDA+Control+Left or Right arrow to choose the setting and NVDA+Control+Up or Down arrow to change it (in the laptop layout, add Shift).

Here is what people change often. What you choose once and leave alone is in the "Sound", "Intonation and pauses" and "Reading" tabs of the "Tiresias TTS" category of the settings. Each thing is set in one place only, and what NVDA already does by itself, such as speaking symbols or announcing capitals, is chosen in NVDA.

The settings that belong to Tiresias have no access key (Alt plus a letter) in the Speech panel, so as not to repeat the ones NVDA already uses: reach them with the Tab key.

### Scales and initial values

Tiresias uses the usual scales of Eloquence-style synthesizers, so that the numbers mean the same as in them:

- The rate covers the same range and the rate boost multiplies it by 1.6.
- Pitch, inflection, head size, roughness and breathiness are absolute values. For example, a pitch of 65 is that of a normal male voice.
- When you change the voice, those five sliders move to the values of the new voice.
- The "Pauses" setting has four options, and starts at "Do not shorten".

Tiresias does not copy or import the settings of any other synthesizer. The first time, it starts with its factory values: rate 50, rate boost off, the timbre of the voice itself (for the Tiresias voice, pitch 65, inflection 30, head size 50, roughness 0 and breathiness 0), volume 92, "Do not shorten" for the pauses, 11025 Hz, numbers as quantities and text read "Like Eloquence". The initial language is that of NVDA, if the engine has it.

To return to those values at any time, use the "Reset voice to factory defaults" button of the "Profiles" tab.

### Usual settings

- **Voice**: the character that speaks. When you change it, pitch, inflection, head size, roughness and breathiness become those of the new voice.
- **Variant**: the language or dialect.
- **Rate**: from 0 to 100. The initial value is 50.
- **Rate boost**: multiplies the rate by 1.6, for people who need to go very fast.
- **Pitch**: from 0 to 100, absolute value. The Tiresias voice has 65.
- **Inflection**: how much the pitch rises and falls while speaking. At 0 the voice is monotone. The Tiresias voice has 30.
- **Volume**: from 0 to 100. The initial value, 92, is as loud as the classic synthesizers; from there to 100 it gets clearly louder, without distorting.

### Timbre

- **Head size**: absolute value; 50 is a medium-sized head. Higher, a bigger and darker voice; lower, a smaller and thinner one.
- **Roughness**: adds hoarseness to the voice. It cannot go below the roughness of the voice itself.
- **Breathiness**: adds air to the voice; at the maximum, the voice whispers. It cannot go below the breathiness of the voice itself.

### Pauses

- **Pauses**: four options.
    - "Do not shorten" (initial): the pauses of the punctuation marks have their natural length, also at the end of the text.
    - "Shorten at end of text only": natural pauses inside the text and none at the end.
    - "Shorten all pauses": inside the text only a very short gap is left and there is no pause at the end. It is the most agile choice for moving around.

    - "Custom (in the Tiresias TTS category)": they last as long as you choose, in milliseconds, in the "Intonation and pauses" tab.

Measured with the engine at normal pace, the pause after a full stop lasts about 400 ms unshortened and about 30 ms shortened; after a comma, about 150 ms and about 10 ms. At higher rates they all shrink in proportion: at rate 55, the shortened ones are about 10 ms after a full stop and under 5 ms after a comma.

### How written text is read

- **Text reading**: how much of what is written in short form is said in full.
    - "Exactly as written": nothing is expanded. You hear what is there: "5 km" is "five k m"; "Dr.", "d r", and a date, three numbers.
    - "Like Eloquence" (initial): everyday abbreviations and measures are said in full ("5 km" is "five kilometers"; "Dr.", "doctor"), and so are dates, times and Roman numerals. Technical ones are spelled: "1 GB" is "one g b"; "10 USD", "ten u s d", and "Ctrl", "c t r l".
    - "Everything in full": technical ones too. "1 GB" is "one gigabyte"; "10 USD", "ten dollars", and "Ctrl", "control".
- **Number reading**:
    - "As quantities" (initial): 1234 is read "one thousand two hundred thirty-four".
    - "Digit by digit": "one two three four".
    - "In pairs": "twelve thirty-four".
    - "Long numbers digit by digit": 2026 is still a quantity, but you hear every digit of a telephone or order number. A number is long from five digits; change it in the "Reading" tab.

With any of the options, the euro sign and the percent sign are always read.

### Sample rate

- **Sample rate**: 8000, 11025 (initial), 16000, 22050, 24000, 32000, 44100 or 48000 Hz. A higher rate gives more treble; a lower one, a duller sound. The change is heard from the next utterance.

## Tiresias TTS settings

In the NVDA menu, Preferences, Settings, there is a category called "Tiresias TTS". You can also assign a gesture to open it: NVDA menu, Preferences, Input gestures, "Tiresias TTS" category, the command that starts with "Opens the Tiresias TTS settings". It has no gesture assigned by default. The command "Changes to the next Tiresias voice profile" is in the same place.

In secure mode (sign-in screen and User Account Control prompts) this category does not appear.

The category is organised in eight tabs. With the focus on the row of tabs, the left and right arrows change tab; from any control, Control+Page Down goes to the next one and Control+Page Up to the previous one. Control+Tab belongs to NVDA and changes category.

- "Dictionary": the pronunciation dictionary.
- "Profiles": the voice profiles and the button that resets the voice.
- "Sound", "Intonation and pauses" and "Reading": what you choose once and leave alone.
- "Settings ring": which settings of the voice you go through with NVDA+Control+arrows.
- "Updates": new versions of the add-on, new translations and what is removed on uninstall.
- "About": the versions, the author, the license and the button that opens this guide.

Every control has a label and an access key (Alt plus a letter), and inside each tab you go through them with the Tab key in the order in which they are explained here. The access keys work for the tab that is in view.

### Help for each control (Control+H)

With the focus on any control of this category or of its dialogs, press Control+H and NVDA will say what it is for, what it changes and which value is recommended. It also works in the Speech category of NVDA while Tiresias is the active synthesizer.

### Pronunciation dictionary

It is in the "Dictionary" tab. It makes the engine say a word in a different way. Each entry has the word as it is written and the text that will be spoken instead. Upper and lower case do not matter.

- **Pronunciation dictionary** (Alt+P): the list of entries, with two columns: "Word" and "Spoken as".
- **Add** (Alt+D): opens a dialog with the "Word" and "Spoken as" fields.
- **Edit** (Alt+E, or Enter on an entry): changes the selected entry.
- **Remove** (Alt+R): deletes the selected entry.
- **Test** (Alt+T): speaks the selected word with the dictionary as it is in the list, even if it has not been saved yet. Tiresias must be the active synthesizer.
- **Import** (Alt+I): adds the entries of a text file. If a word already existed, it is replaced.
- **Export** (Alt+X): saves a copy of the dictionary to the file you choose.

Dictionary changes are saved when you press OK or Apply; Cancel discards them.

Limits: the word, up to 64 characters, without the equals sign and not starting with the number sign; the text, up to 256 characters.

The dictionary is stored in the user's NVDA configuration folder, in `tiresias\diccionario.txt`, outside the add-on folder: it is not lost when Tiresias is updated or reinstalled. It is a UTF-8 text file with one entry per line, in the form `word=text`. Lines starting with `#` are comments. The dictionaries of Eloquence, which separate the word and the text with a tab, can be imported too; entries with Eloquence phonemes are skipped. Example:

    nvda=en vee dee ay
    github=git hub

This dictionary belongs to the Tiresias engine and works in addition to the NVDA speech dictionaries.

### Voice profiles

They are in the "Profiles" tab. A voice profile is a named snapshot of every setting of the synthesizer: voice, language, rate, pitch, timbre, pauses and reading options. It lets you switch at once between, for example, a fast voice for working and a calmer one for reading.

- **Voice profiles** (Alt+F): the list of saved profiles.
- **Save current voice as a profile** (Alt+S): asks for a name and saves the current settings. If a profile with that name already exists, it asks before replacing it.
- **Load profile** (Alt+L): applies the chosen profile and saves the settings.
- **Delete profile** (Alt+O): deletes the chosen profile, after asking for confirmation.

To change profile without opening the settings, assign a gesture to the command "Changes to the next Tiresias voice profile" (NVDA menu, Preferences, Input gestures, "Tiresias TTS" category). It goes through them in alphabetical order and says the name of each one.

These commands act at once: they do not wait for OK and Cancel does not undo them. To save or load a profile, Tiresias must be the active synthesizer.

Profiles are stored in the user's NVDA configuration folder, in `tiresias\perfiles.json`, and are not lost when the add-on is updated either. They are independent of the NVDA configuration profiles.

### Reset voice to factory defaults

The "Reset voice to factory defaults" button (Alt+Y), in the "Profiles" tab, returns the voice, the rate, the pitch, the timbre, the pauses, the reading options and the settings of the three tabs below to their initial values. It asks for confirmation. It does not change the language, the dictionary or the saved profiles. Tiresias must be the active synthesizer.

### The "Sound", "Intonation and pauses" and "Reading" tabs

You normally do not need to touch them: they start with the values that sound like Eloquence. The settings are applied when you press OK or Apply. In those that are a number from 0 to 100, 50 is the neutral value. While NVDA uses another synthesizer, the three tabs only show an information field; the settings appear as soon as Tiresias is the synthesizer, without closing the settings.

"Sound" tab:

- **Sound character**: the general colour of the voice.
    - "Like Eloquence" (initial): the voice changes in tiny steps and has a crisp, dry attack.
    - "Grainy, as in the 1990s": brighter and rougher treble.
    - "Soft": each sound glides into the next one.
    - "Crisp, with extra treble": adds treble that the classic synthesizers did not have, for good headphones and speakers.
- **Treble (50: neutral)**: raise it if the voice sounds dull; lower it if the s sounds bother you.
- **Bass (50: neutral)**: lower it if the voice booms; raise it if it sounds thin on small speakers.
- **Consonant clarity (50: neutral)**: makes them a little longer and louder, so that speech stays clear at high rates. Between 60 and 80 is good for reading very fast.
- **Voice tension (50: neutral)**: from a relaxed voice to a tense, pressed one.

"Grainy" and "Crisp" are only noticeable with a sample rate of 16000 Hz or more.

"Intonation and pauses" tab:

- **Question intonation**: how the voice ends questions. With "As in everyday speech", those answered with yes or no go up, and those that start with words such as "who" or "when" and those that offer a choice go down. With "Every question goes up", the voice goes up at the end of all of them, in any language. With "As the classic voice", which is the initial value, they all go up in American English and German, as in the classic synthesizers, and the other languages ask as in everyday speech.
- **Emphasis (50: neutral)**: how much the stressed syllables stand out.
- **Pause at the end of a sentence, in milliseconds**: from 0 to 2000; the natural one is 400.
- **Pause after a comma, in milliseconds**: from 0 to 800; the natural one is 150. Those of the semicolon and the colon change in the same proportion.

Pauses are measured at normal rate and shorten as it goes up. When you change either of them, "Pauses", in the Speech category, is set to "Custom".

"Reading" tab:

- **A number is long from this many digits**: from 2 to 20; initially, 5. When you change it, "Number reading", in the Speech category, is set to "Long numbers digit by digit". Dates, times, amounts of money and numbers with thousands separators are always read as such.
- **Emojis**: "Do not read", "Read without the skin tone" ("waving hand" instead of "waving hand: dark skin tone") or "Read in full" (initial). What NVDA has already turned into words is always read.
- **Count repeated emojis**: several equal emojis in a row are read once, followed by how many there are.
- **Read English words and brands as people say them**: reads "YouTube", "software" or "online" as people say them in each language. If unchecked, they are read with the rules of the language, as they are written.
- **Spelling rate, as a percentage of the reading rate**: from 25 to 200; initially, 100. It applies to single letters, also when you move by characters. With 50, letters take twice as long.
- **Phonetic spelling (alfa, bravo, charlie)**: when spelling, says those words instead of the names of the letters.

### Settings ring

The ring is the group of settings you go through without opening any window: NVDA+Control+left and right arrows move from one to another, and the up and down arrows change it (on laptops, NVDA+Shift+Control+arrows).

The "Settings ring" tab has the list "Settings that appear in the ring", with a check box in each one. Space checks or unchecks it, and the change takes effect when you press OK or Apply. You can remove the ones you do not use, such as "Sample rate", and add others that are only in the tabs, such as "Emphasis" or "Bass". Those chosen from a list in those tabs, such as "Emojis", are not offered, because NVDA would say a number instead of the option. The order cannot be changed and, if you uncheck them all, "Rate" stays.

### Updates

The "Updates" tab has these controls:

- **Check for new versions of Tiresias TTS automatically** (Alt+U): checked by default. Once a day (the first time, a few seconds after NVDA starts) the add-on asks GitHub whether there is a newer version. It sends nothing about you or your computer. If there is one, it opens a dialog that offers it.
- **Update the languages and the user guide automatically** (Alt+L): checked by default. Once a day it downloads new translations of the add-on and new user guides, if there are any, without waiting for another version. They are seen after restarting NVDA. The languages in which the voice speaks are part of the engine and only change with a new version of the add-on.
- **Check for a new version now** (Alt+V): checks right away and tells you the result.
- **Check for new languages and documentation now** (Alt+D): the same for the translations and the user guides.
- **Remove every trace of Tiresias TTS when the add-on is uninstalled** (Alt+R): not checked by default. It is explained in the next section.

The checkboxes are saved when you press OK or Apply and take effect at once, without restarting NVDA. Nothing is checked in secure mode or in the Windows Store version of NVDA.

When there is a new version, the "New version of Tiresias TTS" dialog opens, with these controls:

- **Version** (Alt+V): the published version, the one you have and the size of the download.
- **What's new** (Alt+N): what changes, in a read-only field.
- **Status** (Alt+S): what the updater is doing, or the error if something fails. Below it there is a progress bar; the progress is read in this field.
- **Download and install** (Alt+D): downloads the package, checks that its size and its SHA-256 are those of the manifest signed by the author and installs it. NVDA will ask to restart.
- **Remind me later** (Alt+L, or Escape): closes the dialog; the version will be offered again another day. While downloading, it cancels the download.
- **Skip this version** (Alt+K): does not offer that version again; later ones are still offered.

Only what carries the signature of the author is installed. If there is no connection or something fails, an automatic check says nothing and writes it to the NVDA log; a check asked for with the button tells you what happened.

After a failure, the automatic check waits one hour, and twice as long with each failure in a row, up to one day. If the published version is not valid, it waits one day; if GitHub has limited the requests, as long as GitHub asks, between one hour and one day. Restarting NVDA does not shorten that wait. The buttons always check right away.

### Full removal on uninstall

If the "Remove every trace of Tiresias TTS when the add-on is uninstalled" checkbox is checked when the add-on is uninstalled, restarting NVDA also deletes everything it has left: the voice settings of Tiresias in the normal configuration and in every configuration profile, the NVDA voice dictionaries of its voices, the `tiresias` folder of the configuration (with `diccionario.txt`, `perfiles.json` and these options) and the gestures assigned to its commands. If Tiresias was the chosen synthesizer, NVDA goes back to its default synthesizer.

If it is not checked, all that is kept for a later installation. Updating the add-on never deletes anything.

### About

The "About" box (Alt+B), in the tab of the same name, is a read-only text with the add-on version, the engine version, the author and the license. The "Help" button (Alt+H) opens this guide in the browser. For the help of a single control, use Control+H.

## Troubleshooting

- **Tiresias does not appear in the synthesizer list.** Check that your NVDA is 2026.1 or later and that the add-on is enabled in the Add-on Store. If an antivirus has quarantined `tiresias.dll`, restore it and reinstall the add-on.
- **NVDA says the add-on is incompatible.** Your NVDA version is earlier than 2026.1 or later than the tested ones. Look for a newer version of Tiresias TTS.
- **There are too many pauses or full stops are too marked.** Set "Pauses" to "Shorten all pauses", in the Speech category.
- **I want the standard values of the voice.** Use the "Reset voice to factory defaults" button of the "Profiles" tab.
- **After changing the synthesizer, the Voice settings do nothing.** It is a bug of NVDA 2026.3: if the synthesizer is changed with the settings open, the Speech category may keep showing the controls of the previous synthesizer. Tiresias corrects it at once when the add-on is installed and enabled. If it still happens, close the NVDA settings and open them again.
- **It does not find new versions.** The check needs an Internet connection and access to GitHub. GitHub limits the requests per hour of each connection, adding up all the computers that share it; if the message mentions that limit, wait one hour. The exact reason is in the NVDA log, in a line that starts with "Tiresias".
- **I want to hear exactly what is written.** Set "Text reading" to "Exactly as written", in the Speech category.
- **Symbols are not spoken, or too many are.** The punctuation level of NVDA (NVDA+P) decides it.
- **Emojis sound different from what you expected.** NVDA turns many emojis into text before they reach the engine. To keep them from being read, set "Emojis" to "Do not read", in the "Reading" tab, and uncheck the Unicode Consortium data option in the Speech category of NVDA.
- **The voice sounds dull or too sharp.** Check "Sample rate" and "Head size" in the Speech category and "Treble" and "Sound character" in the "Sound" tab, or use the button to reset the voice.
- **Nothing is heard after changing the audio device.** Tiresias reopens the device on the next utterance. If it does not recover, press NVDA+Control+S and choose Tiresias TTS again.
- **A dictionary word does not change.** Check that it is written as in the text and that you pressed OK or Apply. Use the "Test" button.
- **A profile does not change some setting.** The profiles of version 1.1.0 are translated to the current settings. If one carries something this version does not know, the rest is applied and a message says how many settings could not be applied.
- **To report a bug**, set the NVDA log level to "Debug" (NVDA menu, Preferences, Settings, General), reproduce the problem and attach the log (NVDA menu, Tools, View log). The lines of this add-on start with "Tiresias".

## License

Copyright (C) 2026 Héctor J. Benítez Corredera.

- Tiresias TTS, both the add-on and the speech engine `tiresias.dll`, is free software: you can redistribute it and modify it under the terms of the GNU General Public License, version 2 or (at your option) any later version. It is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY. The text of the license is in the `COPYING.txt` file of the add-on.
- Emoji names come from Unicode CLDR, under the Unicode License v3 (Unicode-3.0).

## History

### Version 1.3.9

- NVDA add-on: if an automatic check for versions or languages fails, the wait until the next attempt is saved, and is no longer lost when NVDA restarts or when the option is cleared and checked again. It doubles with each failure in a row, from one hour up to one day. If what is published is not valid, it waits one day.
- NVDA add-on: if GitHub limits the requests, the automatic checks wait as long as it asks, between one hour and one day. A check made with the button never waits, and now says that the reason is that limit and not the connection.
- NVDA add-on: a damaged date or a change of the computer's clock can no longer stop or repeat the automatic checks.

### Version 1.3.8

- Spanish of Spain: the "sh" of "share", "show" or "sushi" has the English sound again, as before 1.3.7. Anyone who prefers it as an "s", as in Reloq-C, has to clear "Read English words and brands as people say them". The other Spanish variants always keep the English sound.
- Spanish: "audible" is read as the Spanish word, and no longer as the brand name.
- Anyone on 1.3.6 or earlier on NVDA or SAPI 5 has to install this one by hand, because of the key change in 1.3.7. From 1.3.7 it comes from the updater.

### Version 1.3.7

- NVDA add-on and SAPI 5 voices: this version must be downloaded and installed by hand, over the previous one, just once. The key that signs the updates changes, and earlier versions do not recognise it: they will say that the signature is not valid. The following ones will come from the updater again. Nothing changes on Android.
- Spanish of Spain: the "sh" of "share", "show", "flash" or "sushi" is said as an "s", as in Reloq-C. The other Spanish variants keep the English sound.
- Spanish: "camping", "parking", "marketing" and other words ending in "-ng" are no longer stressed at the end, and their "g" is silent.
- Spanish: "samurai", "Dubai", "Shanghai" and other words ending in "ai", "ei" or "oi" without an accent mark are stressed at the end.

### Version 1.3.6

- NVDA add-on: when typed words are spoken, a Spanish "y" on its own is no longer read as "i griega" but as in "pan y vino", as in Eloquence. The same goes for one-letter words in Catalan, Galician, Italian and Portuguese. Moving by character still says the name of the letter.
- Spanish "Los puritanos de todo y los": when the phrase ends in the same small word, the first one no longer takes the stress of the word after it. Improved in Spanish, French, English and Italian.
- Spanish: "la", "las", "una", "unos" and "unas" are stressed when the phrase or the line ends in them, as in Reloq-C.
- A letter or number said on its own, such as "a" when typed words are spoken, no longer rises in pitch: it falls, as in Eloquence.

### Version 1.3.5

- Spanish: words said on their own rise in pitch on the stressed syllable, as in Reloq-C. In some, such as "fácil", "azúcar", "señor" or "había", that rise was missing or the pitch fell too soon.
- Spanish: adverbs ending in "-mente" said on their own, such as "realmente" or "lentamente", rise in pitch twice, as in Reloq-C. They sounded flat.

### Version 1.3.4

- Spanish: the last vowel of names and words ending in "r" or "l", such as "Alcántar", "Héctor", "dólar" or "túnel", lasts as long as in Reloq-C. In "Alcántar" it lasted half as long and the ending sounded cut off.
- Spanish: "t", "p" and "k" are no longer lost with fast speech: "tiene" sounded like "iene", and the letter "t" like "e". Also in Galician, Basque and Catalan.
- Spanish: the final "d" of "build", "gold" or "stand" fades out softly. In the Spanish of Spain it sounded like a "p".
- Spanish: letters and one-syllable words said on their own, such as "e", "te", "web" or "plan", have the length and the pitch they have in Reloq-C.

### Version 1.3.3

- Spanish: "wxPython", however it is written, is read as a single word, and "python" is read as it is spelt, "píton".
- Spanish: the sign in "__init__" or "mi_variable" is called "guion subrayado" instead of "guion bajo".
- Spanish: a silent "h" at the end no longer moves the stress: "Sarah" sounds "sára" and not "sará"; the same with "Noah", "Deborah" or "Hannah".
- Final "t", "k" and "p", as in "init", "robot" or "clic", are released with a softer breath. Also in Catalan, Galician and Basque.

### Version 1.3.2

- Spanish: "j" after "n" sounds like a "j" and not like a "k": "Ángel", "monja", "naranja", "en general". It is also clearer at the start of a word: "jueves", "Jesús".
- In the other languages, several breathy consonants, such as "f", start at full strength, as in Eloquence.

### Version 1.3.1

- New tab, "Settings ring": choose which settings you go through with NVDA+Control+arrows.
- Words written with a capital and without their accent are read properly: "Angel", "Ultimo", "Martinez" and, in French, "Etre" or "Eglise".
- "Y", "O" and the other Spanish conjunctions with a capital in the middle of a text are no longer read as letters: "Y así. . Y este".
- Galician: "ll" sounds as in Spanish, and the "x" of "xente", like the English "sh".
- Basque: "x" also sounds like the English "sh".
- More words written entirely in capitals are read instead of spelled, above all in Catalan: "TOTS", "DELS", "TEST".

### Version 1.3.0

- Melody closer to that of Eloquence in British English, Canadian French, Catalan, French and American English.
- English, French and German: small words are strong where they are in Eloquence, above all in short sentences such as "How are you?" or "This is it". Said alone, they sound in full.
- Single letters and abbreviations with a duration closer to that of Eloquence in Brazilian Portuguese and Canadian French.
- The voices Ícaro, Dafne, Manto, Hécuba and Néstor sound more like those of Eloquence.
- Galician and Basque: the pitch rises in the stressed syllable, as in the recordings of native speakers.

### Version 1.2.0

- Fewer and clearer options: 37 settings become 29, and no two do the same thing. What was chosen in version 1.1.0 is kept.
- "Text reading": exactly as written, like Eloquence, or everything in full. By default, "1 GB" is no longer turned into "one gigabyte".
- Custom pauses, in milliseconds.
- A rate of its own for single letters and spelling.
- Command to change to the next voice profile.
- The dictionary imports those of Eloquence.
- Melody closer to that of Eloquence in English, German, French, Canadian French and Brazilian Portuguese: it departs from it between 10 and 20 % less.
- British English: questions answered with yes or no rise at the end, and those that start with "what", "where" or "who" fall, as in Eloquence.
- "R$ 15,50" and "US$ 20" are read with the name of the currency.

### Version 1.1.0

- The voice is much closer to Eloquence: timbre, rhythm and melody learned from it in the ten languages it speaks. The others sound with the same voice.
- New languages: Canadian French and Finnish.
- Control+H says what the focused setting is for and which value is recommended.
- New settings: English words and brands as people say them, extended treble, bass, question intonation, long numbers digit by digit, and smooth transitions.
- Better reading of abbreviations, units, dates, times, phone numbers and words written alike but said in two ways.
- The "Tiresias TTS" category of the settings is organised in tabs, and all its controls have an access key.
- Updater for the add-on and for its translations and user guides, with signed downloads.
- Checkbox to remove every trace of Tiresias TTS on uninstall.
- Tiresias no longer copies the settings of another synthesizer: it starts with its factory values, and the initial pause mode is "Do not shorten".
- The Speech category of NVDA is brought up to date when the synthesizer is changed with the settings open.
- The sound is delivered to the NVDA player in larger chunks, to avoid clicks when speech starts.
- The complete list is in the project changelog.

### Version 1.0.0

- First version.
