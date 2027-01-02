# Languages and variants

This document describes the languages and variants of Tiresias TTS, version 1.3.9: their codes, their pronunciation traits, how they read numbers, dates, money and abbreviations, and their known limitations.

Versión en español: [docs/es/idiomas.md](../es/idiomas.md).

Everything stated here comes from the code in the `nucleo/src/idiomas` folder and from examples obtained with the command line tool. Anything that could not be checked is said to be so.

The reading examples are copied as the `--normalizar` option of the tool shows them: in lower case and, for numbers, with the words apart or joined by a middle dot, even if the spelling of the language joins them or uses capital letters. In French, a number that links to the next word appears with an internal mark: "dix'v heures" is "dix heures" said with the liaison.

## What to know first

- There are 25 languages and variants. Any voice speaks any of them.
- Eleven have been adjusted sound by sound with a reference voice, the classic voice many blind people use, as Reloq-C gives it: Spanish of Spain and of Mexico, English of the United States and of the United Kingdom, French of France and of Canada, German, Italian, Brazilian Portuguese, Finnish and Central Catalan. The other variants of Spanish share sounds and melody with the first two.
- That voice does not speak Galician, Basque or European Portuguese, and Valencian and Balearic lack the sounds they do not share with Central Catalan. Those sounds have been built from those of the closest languages and with measurements of free recordings of native speakers. See [How the voice of each language was made](#how-the-voice-of-each-language-was-made).
- No language has yet been validated by a group of native speakers. During development, intelligibility is measured with an automatic speech recognizer, which finds gross errors but does not replace a person's ear. See [Tests](desarrollo/pruebas.md).

## List of languages

List obtained with this command:

```
tiresias-cli --idiomas
```

The order is that of the engine. New languages are always added at the end.

- `es-ES`: Spanish (Spain). It is the default.
- `es-MX`: Spanish (Mexico).
- `en-US`: English (United States).
- `en-GB`: English (United Kingdom).
- `pt-BR`: Portuguese (Brazil).
- `pt-PT`: Portuguese (Portugal).
- `fr-FR`: French.
- `it-IT`: Italian.
- `de-DE`: German.
- `ca-ES`: Catalan.
- `gl-ES`: Galician.
- `es-ES-andaluz`: Spanish (Andalusia).
- `es-IC`: Spanish (Canary Islands).
- `es-US`: Spanish (United States).
- `es-AR`: Spanish (River Plate).
- `es-CO`: Spanish (Colombia).
- `es-CU`: Spanish (Caribbean).
- `es-CL`: Spanish (Chile).
- `es-PE`: Spanish (Peru and the Andes).
- `es-419`: Spanish (Latin America).
- `ca-ES-valencia`: Catalan (Valencian).
- `ca-ES-balear`: Catalan (Balearic).
- `eu-ES`: Basque.
- `fr-CA`: Canadian French.
- `fi-FI`: Finnish.

## How a language is chosen from a code

The engine accepts codes with a hyphen or an underscore, in upper or lower case. If the code does not match one in the list exactly, it looks for the closest one:

- A language-only code chooses the first variant of that language: "es" chooses `es-ES`, "en" chooses `en-US`, "pt" chooses `pt-BR`, "fr" chooses `fr-FR` and "ca" chooses `ca-ES`.
- In Spanish, each country is assigned to the closest variant. See [Country assignment](#country-assignment).
- In Portuguese, Brazil chooses `pt-BR` and any other country, `pt-PT`.
- In French, Canada chooses `fr-CA` and any other country, `fr-FR`.
- In English, the United Kingdom, Australia, New Zealand, Ireland, South Africa and India choose `en-GB`. The others, `en-US`.
- In Catalan, the subcodes "valencia" and "balear" choose those variants.
- If the language does not exist in Tiresias, the code is rejected. The NVDA add-on and the Android app then stay in the configured language.

## What is common to all languages

Numbers, dates, times, money, measurements, abbreviations, addresses, acronyms, symbols and emojis are recognized by a part of the engine common to all languages. Each language provides the words and its way of saying them. The examples in this section are from `es-ES`.

### Numbers

- Cardinals, ordinals, decimals, negatives, fractions and percentages: "-3,5 %" is read "menos tres coma cinco por ciento" and "½ kg", "medio kilogramo".
- The thousands separator can be that of the language or a space: "1.234,56" and "1 234,56".
- Ranges: "3-4 días" is read "tres a cuatro días".
- Roman numerals when they really are: "el siglo XXI", "Felipe VI", "siglos XVI-XVIII" (read "siglos dieciséis a dieciocho").
- Phone numbers, in groups: "912 345 678" is read "novecientos doce trescientos cuarenta y cinco seiscientos setenta y ocho".
- There is a setting to read numbers digit by digit, in pairs, or digit by digit only from a certain number of digits. See [Parameters](parametros.md).

### Dates, days and times

- Dates with slashes, hyphens or dots, and with the year first. The order of day and month is that of the language.
- Times with and without seconds, with "h", and in English with "am" and "pm".
- Opening hours: "lun-vie 9:00-14:00" is read "lunes a viernes de las nueve a las catorce". The ten main languages understand this, with their abbreviated days: "Mon-Fri", "Mo-Fr", "lun-ven", "seg-sex", "dl-dv", "al-or", "ma-pe". Single-letter days, such as "L-V", are only said in full with `abreviaturas` at 2.
- Durations: "2h 15min" is read "dos horas quince minutos".

### Money and measurements

- The signs of the euro, the dollar, the pound and the yen, before or after the amount and with the cents said as in each language.
- The real, "R$", and the other compound signs, such as "US$", are always read with the name of the currency. The codes, such as "EUR" or "USD", only with `abreviaturas` at 2; otherwise they are spelled out.
- Measurements with their full name and in the singular or plural according to the number: "5 km/h, 20 °C y 3 m²" is read "cinco kilómetros por hora, veinte grados centígrados y tres metros cuadrados". Technical units are spelled with the initial value, and with `abreviaturas` at 2 they are read with their name: "250 GB" is "doscientos cincuenta gigabytes".
- The "°" sign is understood by what surrounds it: "5° piso" is "quinto piso"; "a 5° bajo cero", "a cinco grados bajo cero"; and "40° 26′ 46″ N", "cuarenta grados veintiséis minutos cuarenta y seis segundos norte".

### Abbreviations

There is an in-house table with about a thousand abbreviations across all languages: titles, addresses, books and pages, loose units, days and expressions such as "e.g." or "etc.". Each one is read according to what surrounds it:

- "Compró pan, leche, etc. Luego se fue." is read with an end-of-sentence pause after "etcétera". "Compró pan, etc. y se fue.", without it.
- "el Dr. Pérez" is "doctor"; "n° 5", "número cinco"; "JJ. OO.", "juegos olímpicos".
- An abbreviation that is also a word is only expanded where it cannot be the word.

How much is said in full is decided by the `abreviaturas` parameter, called "Text reading" in NVDA:

- 0, exactly as written: "5 km" is read "cinco ka eme".
- 1, like the classic voice. It is the initial value, and that of the examples in this document unless stated otherwise. Everyday things are said in full and technical things are spelled: "1 GB" is read "uno ge be".
- 2, everything in full: "1 GB" is read "un gigabyte"; "10 USD", "diez dólares"; "Ctrl", "control", and "RRHH", "recursos humanos".

### Letters, symbols and emojis

- Acronyms: those that can be read as a word are read, such as "OTAN", and the others are spelled, such as "NVDA" or "PDF".
- Internet addresses and file paths, with each symbol by its name.
- Decorated letters ("𝐇𝐨𝐥𝐚"), superscripts, subscripts, ligatures, full-width letters and other typography are read as the text they stand for.
- Words in other alphabets, such as Cyrillic or Greek, are read by their approximate sound instead of being silent. "Москва" is read "moskva".
- Emojis, with the Unicode CLDR names in each language.

### Foreign words

An in-house list of some 650 words frequent in technology, almost all English, says how they are pronounced in each language: "Bluetooth", "streaming" or "Facebook" in Spanish sound [blˈutuθ], [estɾˈimin] and [fˈejzβuk]. It can be turned off with the "Read English words and brands as people say them" setting; they are then read with the rules of the language. In the Spanish of Spain it also decides the "sh" of "share" or "sushi": with the setting on it has the English sound, and with it off it sounds like an "s".

## How the voice of each language was made

The classic voice that many blind people have used for decades has served as a model. What it does has been measured, with thousands of sentences per language, and from those measurements Tiresias has built its own data for its synthesizer. These are the pieces:

- The sounds: where each formant goes, how much noise there is, when the voice starts and how all of it changes with the neighbouring sounds, the stress and the place in the sentence.
- The duration of each sound.
- The melody: which words stand out, what figure the pitch draws on each one and how the sentence ends.
- The reading of words, in the languages whose spelling does not tell it: English, German, French, Italian, Portuguese and Finnish. In-house rules and lists are added to what was learned, and correct what the model read wrongly.

Central Catalan has been measured like the others. Its reading is in-house, by rules, because it tells open and closed vowels apart better; the sounds, the durations and the melody come from the reference voice.

Galician, Basque and European Portuguese have no model, and Valencian and Balearic lack part of it. For them:

- Each sound starts from the closest one in the measured languages. For example, the Galician and Basque "x", from the English "sh".
- The formants of the vowels and the consonants of their own have been moved to what was measured in free recordings of native speakers, from the [OpenSLR](https://openslr.org) project: 69 for Catalan, 77 for Galician and 76 for Basque.
- The melody is that learned from the closest language, with the question endings adjusted to those recordings and to published studies of intonation. In Galician and Basque, moreover, the pitch rises in the stressed syllable, as in the recordings, and not in the next one, as in Spanish.

Rate, pitch, volume and the other settings act the same way in all languages.

### How close it is to the reference

Measured against the voice of Reloq-C, with sentences that were not used for learning. The durations are those of version 1.1.0; the melody, that of 1.3.0. First comes the average deviation of the duration of each sound, in milliseconds, and then the deviation of the melody, in semitones:

- Spanish (Spain): 0.42 ms and 0.20 semitones.
- Spanish (Mexico): 0.43 ms and 0.28 semitones.
- English (United States): 0.57 ms and 0.39 semitones.
- English (United Kingdom): 0.53 ms and 0.45 semitones.
- German: 0.56 ms and 0.26 semitones.
- Italian: 0.47 ms and 0.18 semitones.
- French (France): 0.84 ms and 0.46 semitones.
- French (Canada): 1.42 ms and 0.49 semitones.
- Portuguese (Brazil): 1.24 ms and 0.42 semitones.
- Finnish: 0.74 ms and 0.46 semitones.
- Central Catalan: 1.39 ms and 0.48 semitones.

The published tables are then learned with those duration sentences too, except for a few kept as a control, so the error in them is lower still. The sound level of the Tiresias voice, at 11,025 Hz, matches to within 1 dB in almost all bands, allowing for ours being about 2 dB quieter. In the other voices the mean difference is usually under 1 dB too, and slightly exceeds 2 in the highest treble of Ícaro.

What deviates most: the melody of Canadian French, Catalan, French and British English, about half a semitone on average. These are engineering measurements; no group of listeners has checked them.

## Spanish

File: `nucleo/src/idiomas/es.rs`.

Spanish spelling is almost phonemic, so pronunciation is obtained by rules alone: division into syllables, stress according to the written accent rules, and allophones. Among them:

- Soft "b", "d" and "g" between vowels.
- Nasals that assimilate to the following consonant, also between words: "un beso" sounds with an "m".
- Single tap and multiple trill "r".
- Diphthongs and hiatuses.
- Voiced "s" before a voiced consonant.

All the variants share the same rules. A few traits tell them apart:

- Seseo: "z", and "c" before "e" or "i", sound like "s".
- Aspiration of the "s" at the end of a syllable, which sounds like an aspirated "h".
- Aspirated "j": a soft aspiration and not the strong velar sound of Castilian.
- Fricative yeísmo: "ll" and "y" sound like the French "j".
- Final velar "n": the "n" at the end of a word sounds like that of "tengo".
- Loss of the "d" in "-ado" and of the final "d": "cansado" sounds "cansao".
- Distinction between "ll" and "y".

### Spanish of Spain, `es-ES`

- It distinguishes "s" and "z". No aspiration. Velar "j". Yeísta: "ll" and "y" have the same sound, but "ll" is pronounced firmer and longer.
- The word "muy" is stressed on the "u".
- Decimal comma and thousands point: "1.234,56" is read "mil doscientos treinta y cuatro coma cincuenta y seis".
- Dates with the day first: "12/11/2026" is read "doce de noviembre de dos mil veintiséis". Day 1 is read "uno".
- The "$" sign is read "dólares". "15,50 €" is read "quince euros con cincuenta céntimos".
- The slash is called "barra" and the "#" sign, "almohadilla".
- Sample sentence: "¿Qué tal me oyes?".

### Spanish of Andalusia, `es-ES-andaluz`

- Seseo.
- Aspiration of the "s" in every syllable-final position: "los amigos" sounds "loh amigoh".
- Aspirated "j".
- Loss of the "d": "cansado" sounds "cansao".
- Numbers, dates and currencies as in `es-ES`.
- It stands for a general Andalusian with seseo. It does not include ceceo, the open vowels of eastern Andalusian or other internal differences.

### Spanish of the Canary Islands, `es-IC`

- Seseo.
- Aspiration of the "s" before a consonant and before a pause, but it is kept before the vowel of the next word: "los amigos" sounds "los amigoh" and "las casas", "lah casah".
- Aspirated "j".
- Numbers, dates and currencies as in `es-ES`.

### Common traits of the American variants

All the variants of the Americas have seseo. They also use the American names: the "#" sign is called "numeral", day 1 of a date is read "primero" and the sample sentence asks "¿Qué tal me escuchas?". The names of the emojis are those of CLDR for Latin America.

### Spanish of Mexico, `es-MX`

- Seseo and firm "s", with no aspiration. Velar "j".
- The "x" of "México" sounds like "j".
- Decimal point and thousands comma: "1,234.56" is read "mil doscientos treinta y cuatro punto cincuenta y seis".
- The "$" sign is read "pesos".
- The slash is called "diagonal".
- Emojis with the CLDR names for Mexico.
- It is also used for Guatemala, El Salvador, Honduras, Nicaragua, Costa Rica and Belize.

### Spanish of the United States, `es-US`

- Like that of Mexico in pronunciation, the decimal point and the "diagonal".
- The "$" sign is read "dólares".

### Spanish of the River Plate, `es-AR`

- Seseo.
- Fricative yeísmo: "calle" and "yo" sound with the French "j".
- Aspiration of the "s" only before a consonant: "los pastos" sounds "loh pahtos".
- Decimal comma and thousands point.
- The "$" sign is read "pesos".
- It is also used for Uruguay and Paraguay.
- It does not include River Plate intonation.

### Spanish of Colombia, `es-CO`

- Seseo, firm "s" and aspirated "j".
- Decimal comma and thousands point.
- The "$" sign is read "pesos".

### Spanish of the Caribbean, `es-CU`

- Seseo.
- Aspiration of the "s" in every syllable-final position.
- Aspirated "j".
- Final velar "n": "pan" and "jamón" end with the "n" of "tengo".
- Decimal point and thousands comma.
- The "$" sign is read "pesos".
- It is also used for the Dominican Republic, Puerto Rico, Venezuela and Panama.

### Spanish of Chile, `es-CL`

- Seseo.
- Aspiration of the "s" before a consonant and before a pause; it is kept before a vowel.
- Decimal comma and thousands point.
- The "$" sign is read "pesos".

### Spanish of Peru and the Andes, `es-PE`

- Seseo and firm "s".
- It distinguishes "ll" from "y": "calle" sounds with a lateral "ll".
- Decimal point and thousands comma.
- The "$" sign is read "dólares".
- It is also used for Bolivia and Ecuador.

### Spanish of Latin America, `es-419`

- A neutral American Spanish: seseo, firm "s", velar "j" and yeísmo.
- Decimal point and thousands comma.
- The "$" sign is read "dólares".
- It is the variant used for any country not in the list below.

### Country assignment

When the system or a document asks for a Spanish with a country code, the engine chooses as follows:

- Spain, Ceuta and Melilla, Equatorial Guinea, the Philippines and Andorra: `es-ES`.
- Canary Islands (code "IC"): `es-IC`.
- Mexico, Guatemala, El Salvador, Honduras, Nicaragua, Costa Rica and Belize: `es-MX`.
- United States and Canada: `es-US`.
- Argentina, Uruguay and Paraguay: `es-AR`.
- Colombia: `es-CO`.
- Cuba, Dominican Republic, Puerto Rico, Venezuela and Panama: `es-CU`.
- Chile: `es-CL`.
- Peru, Bolivia and Ecuador: `es-PE`.
- Any other country: `es-419`.

There is no country code for Andalusia. It is chosen with the full code `es-ES-andaluz`.

### Known limitations of Spanish

- Each variant is a general approximation. It includes the most characteristic traits of the pronunciation, not every nuance of each country, and it does not change the intonation: all of them have that of Spain or that of Mexico.
- The variants do not change the vocabulary of the expressions the engine generates, except where stated.
- Foreign words that are not in the engine's dictionary are read with the rules of Spanish. Use the pronunciation dictionary for those you need.

## English

File: `nucleo/src/idiomas/en.rs`. Data: `nucleo/datos/lectura_en_US.bin` and `lectura_en_GB.bin`.

English spelling is very irregular. Reading is obtained as follows:

1. A list of exceptions with the words that depart from the usual, the vocabulary of screen readers and some 57,000 corrections made by users of the classic voice, who released them into the public domain.
2. For the other words, trees that decide the sound of each letter from the neighbouring letters. In a test with words they had not seen, they read 91 % correctly in American English and 94 % in British English.
3. The sentence: short words are weakened ("to", "that", "have"), the "t" between vowels is softened in the United States and the final "r" sounds again before a vowel in the United Kingdom. There, an "r" that is not written also links words, as in "law and order".
4. Words written alike that sound different: "record" (noun) and "to record" (verb), "live region" and "they live", "mark as read" and "read more", "lead paint" and "lead the way", "take a bow" and "a bow and arrow", "your resume" and "resume".

States and abbreviations in addresses, amounts, phone numbers, dates, times and durations are read with the customs of each country.

### English of the United States, `en-US`

- Rhotic: the "r" after a vowel is pronounced. "car" ends in "r".
- Decimal point and thousands comma.
- Dates with the month first: "12/11/2026" is read "december eleventh twenty twenty six".
- "$5.20" is read "five dollars and twenty cents".

### English of the United Kingdom, `en-GB`

- Non-rhotic: the "r" after a vowel is not pronounced and lengthens the vowel.
- Its own vowels in words such as "lot" and "bath".
- Dates with the day first: "12/11/2026" is read "the twelfth of november twenty twenty six".
- "£5.20" is read "five pounds and twenty pence".
- Numbers take "and": "one thousand two hundred and thirty four".

### Known limitations of English

- A proper name or a rare word that is not in the list may have the wrong stress or a wrong vowel.
- Words with two readings are decided by the words next to them, not by the meaning of the sentence.
- There are only two variants. The other countries are assigned to one of the two.

## Portuguese

File: `nucleo/src/idiomas/pt.rs`. Data: `nucleo/datos/lectura_pt_BR.bin` and `timbre_pt_PT.bin`.

In Brazil reading is learned as in English. In Portugal it is obtained by rules: nasal vowels, digraphs, values of the "x", diphthongs and hiatuses, and stress according to the spelling rules. The open or closed timbre of the stressed vowels, which the spelling does not tell, is decided by trees learned from the free pronunciation dictionary [WikiPron](https://github.com/CUNY-CL/wikipron), which are right in 89 % of the words they have not seen, and by the list of those the dictionary has.

In both, some words change their vowel depending on whether they are a noun or a verb: "o jogo" and "eu jogo", "o gosto" and "eu gosto". Between words, the final "s" is voiced before a vowel or a voiced consonant.

Numbers and currencies: decimal comma and thousands point in both variants. "12/11/2026" is read "doze de novembro de dois mil e vinte e seis".

### Portuguese of Brazil, `pt-BR`

- Syllabic rhythm, without the strong vowel reduction of Portugal. "Tia" and "dia" sound [tʃˈia] and [dʒˈia].
- "R$ 15,50" is read "quinze reais e cinquenta centavos", and "15,50 €", "quinze euros e cinquenta centavos".
- Brazilian vocabulary in the expressions of the engine, such as "quilômetros".

### Portuguese of Portugal, `pt-PT`

- Stress-timed rhythm, with very reduced unstressed vowels: "pequeno" sounds [pɨkˈenu].
- The syllable-final "s" sounds like English "sh", and like French "j" before a voiced consonant: "os meninos" sounds [uʒ mɨnˈinuʃ].
- The first elements of compound words keep their open vowels, as WikiPron records: "telemóvel" sounds [tɛlɛmˈɔvɛɫ].
- The reference voice does not speak this variant. Its sounds were built from those of the Brazilian voice and of the neighbouring languages.
- "15,50 €" is read "quinze euros e cinquenta cêntimos".
- European numerals, such as "dezasseis".

### Known limitations of Portuguese

- In Portugal, the timbre of "e" and "o" may be wrong in one out of ten words that are not in the list.
- In Portugal "ei" is not pronounced the Lisbon way, and the strong "r" is the alveolar trill, the traditional variant, and not the uvular one that is the most widespread today.
- The voice of Portugal could not be compared with a model: the reference voice only speaks Brazilian Portuguese.

## French

File: `nucleo/src/idiomas/fr.rs`. Data: `nucleo/datos/lectura_fr_FR.bin` and `lectura_fr_CA.bin`.

The reading of each word is learned as in English: the trees read correctly 99 % of the words they have not seen. The rules of the sentence work on top of it: liaison ("les amis" sounds with the linking "s" and "sont ici", with the "t"), the mute "e", the postponed pronouns ("faut-il", "est-ce que") and the words that change with what is next to them: "plus", "tous", "dix", "les os" and "un os", "le sens" and "je sens", "le président" and "ils président", "Jean" and "un jean".

Traits: no aspiration, syllabic rhythm, stress on the last syllable and uvular "r".

- Decimal comma: "15,50 €" is read "quinze euros cinquante".
- Dates with the day first: "12/11/2026" is read "douze novembre deux mille vingt six". "1er mai" is read "premier mai".
- Times: "10:30" and "10h30" are read "dix heures trente".
- "Mme", "M.", "Mlle", "Me" and "Dr" are read in full.

### French of France, `fr-FR`

- Numerals in base twenty: "75 et 92" is read "soixante quinze et quatre vingt douze".
- Phonetic spelling uses the traditional French alphabet of proper names, which starts with "Anatole" and "Berthe".

### Canadian French, `fr-CA`

- "t" and "d" before "i" and "u" sound with a puff of "s": "tu dis" is [tsy dzi].
- "i", "u" and "ou" are relaxed in a closed syllable: "petite", "route", "vite".
- It keeps long vowels: "maître" and "fête" sound with a long vowel.
- Numbers and money are those of Canada: "15,50 $" is read "quinze dollars cinquante".

### Known limitations of French

- Liaison is made where it is compulsory or usual. Where it is optional it does not always match what a person would do.
- The numerals of Belgium and Switzerland ("septante", "nonante") are not included.
- The `--fonemas` option may show approximate symbols for some sound variants. It is a diagnostic output and does not affect what is heard.

## Italian

File: `nucleo/src/idiomas/it.rs`. Code: `it-IT`. Data: `nucleo/datos/lectura_it_IT.bin`.

Italian spelling is regular in the consonants, but it does not mark the place of the stress, except in words stressed on the last syllable, or the open or closed timbre of "e" and "o", or whether "s" and "z" are voiced. All of that is learned: the trees read correctly 98 % of the words they have not seen. If the accent is written, it rules: "àncora" and "ancora", "prìncipi" and "principi".

Traits: no aspiration, syllabic rhythm and lengthened double consonants.

- Decimal comma: "3,14" is read "tre virgola quattordici" and "15,50 €", "quindici euro e cinquanta centesimi".
- "12/11/2026" is read "dodici novembre duemila ventisei".
- "p.zza Roma", "v.le Italia" and "f.lli Rossi" are read "piazza roma", "viale italia" and "fratelli rossi".

### Known limitations of Italian

- An infrequent word may have the stress on the wrong syllable if it is not written.
- The timbre of "e" and "o" and the voicing of "s" and "z" may not match the standard in rare words.

## German

File: `nucleo/src/idiomas/de.rs`. Code: `de-DE`. Data: `nucleo/datos/lectura_de_DE.bin`.

In German, vowel length, stress and final devoicing depend on the structure of the word. Reading is learned, with 97 % right in unseen words, and is completed with in-house rules for compound words, loanwords and those that change with the sentence ("weg" and "Weg").

Traits: aspirated voiceless stops, stress-timed rhythm, glottal stop before an initial vowel and vocalized final "r".

- Decimal comma: "3,5" is read "drei komma fünf".
- Dates with dots: "12.11.2026" is read "zwölfter november zwei tausend sechs und zwanzig". "1. Mai" is "erster mai" and "am 1. Mai", "am ersten mai".
- Times: "10:30" is read "zehn uhr dreißig".
- "15,50 €" is read "fünfzehn euro fünfzig".
- Abbreviations: "z. B." is "zum beispiel", "Hauptstr. 5", "hauptstraße fünf" and "die franz. Küche", "die französische küche".

### Known limitations of German

- A long compound word whose parts are uncommon may be divided wrongly, and that changes the vowel length and the stress.
- As in French, the `--fonemas` option may show approximate symbols. It is diagnostic only.

## Finnish

File: `nucleo/src/idiomas/fi.rs`. Code: `fi-FI`. Data: `nucleo/datos/lectura_fi_FI.bin`.

Finnish spelling is almost phonemic. The stress falls on the first syllable, with secondary stresses in compound words, and long vowels and consonants are distinguished from short ones.

The most delicate part is numbers, which are declined with the word they go with:

- "3 päivän" is read "kolmen päivän" and "25 oppilasta", with the number in the nominative.
- Numbers and acronyms with an ending are declined as a whole: "WC:ssä" is "tupla vee seessä"; "50 €:n lasku", "viiden kymmenen euron lasku".
- "12.11.2026" is read "kahdes toista marraskuuta kaksi tuhatta kaksi kymmentä kuusi" and "klo 10.30", "kello kymmenen kolme kymmentä".
- "15,50 €" is read "viisi toista euroa viisi kymmentä senttiä".

### Known limitations of Finnish

- The case of the number is deduced from the neighbouring words. In sentences with another order it may choose the wrong one.
- It has not been checked with speakers.

## Catalan

File: `nucleo/src/idiomas/ca.rs`. Data: `nucleo/datos/plantillas_ca_ES.bin`, `nucleo/datos/tonos_ca_ES.bin` and `nucleo/datos/timbre_ca_ES.bin`, the last one per variant.

Catalan spelling marks the stress and, when there is a written accent, the timbre of the stressed vowel. The rest is obtained by rules: division into syllables with hiatuses, reduction of unstressed vowels, final devoicing, silent final consonants, voicing between words and digraphs. The geminate "l·l" is recognized as a single word.

The timbre of stressed "e" and "o" without a written accent is decided by trees learned from the pronunciation notes of the [Viccionari](https://ca.wiktionary.org), which are right in about 95 % of the words they have not seen, and by the list of the words that dictionary has.

The words of the sentence are linked as in speech: "la casa és gran" sounds [lʌ kˈazʌ ˈez ɣɾˈan]; "vint-i-una", "fer-ho" and "anar-hi" are read as a single word.

Numbers and currencies, in the three variants: decimal comma and thousands point. "15,50 €" is read "quinze euros amb cinquanta cèntims" and "12/11/2026", "dotze de novembre de dos mil vinti sis".

### Central Catalan, `ca-ES`

- Complete vowel reduction: unstressed "a" and "e" sound as a neutral vowel and unstressed "o", as "u".
- Silent final "r" in words such as "cantar" and "carrer", and silent final stops in words such as "pont" and "camp".

### Valencian, `ca-ES-valencia`

- No reduction of unstressed vowels.
- The final "r" and the final stops are pronounced.
- Affricates where Central Catalan has fricatives, in words such as "jove", "gent" and "xiquet".
- Valencian numerals: 8 is read "huit" and 19, "dènou", where Central Catalan says "vuit" and "dinou".

### Balearic, `ca-ES-balear`

- Unstressed "a" and "e" are reduced to a neutral vowel, but unstressed "o" is kept.
- It distinguishes the labiodental "v" from the "b".

### Known limitations of Catalan

- The pronunciation has not been checked with speakers. The reference voice only speaks Central Catalan.
- Valencian and Balearic change the points listed over the rules of Central Catalan. They do not include the differences of each county or island, or the stressed neutral vowel of Majorcan.

## Galician

File: `nucleo/src/idiomas/gl.rs`. Code: `gl-ES`. Data: `nucleo/datos/timbre_gl_ES.bin`.

It follows the standard of the Real Academia Galega. Syllable division and stress are almost those of Spanish, with these differences:

- Seven stressed vowels: "e" and "o" can be open or closed, which the spelling does not distinguish. It is decided with the rules of grammar for verbs and with trees learned from the [Galizionario](https://gl.wiktionary.org) and from the pronunciation dictionary of the [Instituto da Lingua Galega](https://ilg.usc.gal/pronuncia/).
- "x" sounds like the English "sh", except in learned words: "exame" sounds with [ks].
- The digraph "nh" and the final "n" are velar: "ten unha" sounds [tˈɛŋ uŋa].
- "ll" sounds as in the Spanish of Spain, with yeísmo: it is what a speaker who tried it asked for. Up to version 1.3.0 it was lateral.
- Falling diphthongs of its own, as in "partiu" and "moito".
- There is no gheada or seseo.

Numbers and currencies: decimal comma and thousands point. "15,50 €" is read "quince euros con cincuenta céntimos" and "12/11/2026", "doce de novembro de dous mil vinte e seis".

### Known limitations of Galician

- The timbre of stressed "e" and "o" may be wrong in words that are not in those lists.
- There are no dialect variants. "ll" and "x" were corrected with what one speaker reported; the rest has not been checked.

## Basque

File: `nucleo/src/idiomas/eu.rs`. Code: `eu-ES`.

It follows standard Basque (batua) and [rule 87 of Euskaltzaindia](https://www.euskaltzaindia.eus/dok/arauak/Araua_0087.pdf) on careful pronunciation. Basque spelling is very regular: each letter or digraph has a single sound, "h" is silent in the peninsular standard pronunciation and the vowels are the five of Spanish. After "i", "l" and "n" before a vowel are palatalized.

It distinguishes the three sibilants and the three affricates: "z" and "tz", with the tip of the tongue down; "s" and "ts", with the tip up; and "x" and "tx". They have been adjusted to what was measured in 23 native speakers.

- The stress is not written and varies a lot from one dialect to another. Tiresias uses a simple and stable rule: stress on the second syllable from the beginning, with a secondary stress on the last one in words of four or more syllables. Two-syllable words are stressed on the first.
- Numbers follow the vigesimal system and are declined in dates and opening hours: "9:00-14:00" is read "bederatzietatik hamalauretara".
- Decimal comma and thousands point.
- "15,50 €" is read "hamabost euro eta berrogeita hamar zentimo", "10:30" is read "hamar eta hogeita hamar" and "5 km", "bost kilometro".
- "12/11/2026" is read "bi mila eta hogeita seiko azaroaren hamabia".

### Known limitations of Basque

- There is no reference voice to compare it with, and it has not been checked with speakers.
- The stress rule is a simplification. It does not follow the stresses of any particular dialect.
- The speech recognizer used in the tests knows Basque less well than the major languages, so the automatic measurement is less reliable.

## Changing language inside a text

A screen reader can ask the engine to change language in the middle of a text, for example when a web page marks a paragraph as English. The engine then changes the pronunciation rules, the sounds, the melody and the reading of numbers and symbols, and keeps the voice. When the fragment ends it returns to the configured language.

All the languages are in the same engine and use the same synthesizer, so the change loads nothing and adds no delay.

## Why there are no other languages

For a new language to be as good as the others, it needs a model to measure or, at least, free recordings, reliable reading rules and a person who speaks it and listens to it. These have been studied and have not been added:

- Polish and Greek: the free voices of the same family as the reference one read them with the sounds of Italian and Spanish. Copying them would give a voice with a foreign accent.
- Aragonese: it is feasible with the sounds of Castilian and rules of its own, but there is no speaker to check it.
- Japanese, Korean and Mandarin Chinese: they first need an analyser of their writing, and nobody in the project can judge the result.

## How to check the pronunciation

To see how a text will be read in a language:

```
tiresias-cli -i fr-FR --normalizar "Il est 10:30."
```

To see the phonetic transcription, in the International Phonetic Alphabet:

```
tiresias-cli -i es-AR --fonemas "calle"
```

If you find a mispronounced word, please report it, stating the language, the word and how it should sound. See [How to contribute](../../CONTRIBUTING.md).

To add a new language, see [How to add a language](desarrollo/como_anadir_un_idioma.md).
