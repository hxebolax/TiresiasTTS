# Architecture

This document explains how the Tiresias TTS engine, version 1.3.4, works inside: its layers, the path a text follows until it becomes sound, the acoustic model, the intonation, the durations, the latency and the cancellation. Everything stated here comes from reading the code in the `nucleo/src` folder.

Versión en español: [docs/es/arquitectura.md](../es/arquitectura.md).

## Why formants and not a neural voice

Tiresias is a formant and rule-based synthesizer by design decision. The decision rests on two research documents of the project, which are not part of the published repository:

- `adjuntos/valoraciones_tts_personas_ciegas.txt`, "Investigación: qué exige una persona ciega a una voz TTS" (Research: what a blind person demands of a TTS voice).
- `adjuntos/Documentacion/investigacion_sintesis_para_ciegos.md`, "Informe técnico: sintetizador por formantes y reglas para usuarios ciegos" (Technical report: formant and rule-based synthesizer for blind users).

What those documents gather, in summary:

- For someone who uses a screen reader intensively, the voice is above all a tool for accessing information. The studies they cite (among them one by Google presented at Interspeech 2016 and an NV Access survey on synthesizers) place intelligibility, also at high rates, and speed of response ahead of naturalness.
- The research on fast listening that they cite (Moos and Trouvain; Stent, Syrdal and Mishra) indicates that experienced blind people understand synthetic speech at rates far higher than sighted people do, and that under those conditions formant synthesis is understood well.
- The voice must start without waiting, fall silent as soon as it is asked to, always say the same thing the same way, not swallow the first or the last sound, and work with fragments of a single letter.
- A formant voice meets those requirements with little effort: it computes the sound much faster than real time, it is deterministic, it uses very little memory and battery, and it does not depend on the network.

The same documents warn that it must not be taken for granted that every neural voice is slow or that every traditional voice is intelligible at high speed, and that preferences vary from one person to another. The importance scores they propose are a design rubric, not the results of a survey. Tiresias does not prove that one approach is better than another: it chooses the one that fits the use it is intended for. For recreational reading of long texts, each person's priority may be different.

## Design principles

- Minimum latency: the first block of sound comes out as soon as possible and the synthesis can be canceled at any time.
- Determinism: there is nothing random that changes from one run to another. The only pseudorandom number generator, the one for the noise, is reset with the same seed at the start of each synthesis.
- Robustness: the text analyzer is total. Any sequence of characters produces sound or silence, never a failure.
- No dependencies: the core only uses the Rust standard library. The only external dependency is the `jni` crate, and only when building for Android.
- No network, no files, no telemetry: the core does not open connections and does not read or write files. The emoji tables are inside the binary itself.

## Layers of the engine

The core is a Rust crate called `tiresias`, in the `nucleo` folder. Its modules, from bottom to top:

- `sintetizador`: the glottal source and the formant filters. It generates the sound from frames of parameters.
- `fonemas`: the inventory of sounds and their general acoustic targets.
- `plantillas`: how each parameter moves during a sound according to the sounds around it, and how long the sound lasts.
- `tonos` and `melodia`: the intonation curve of each clause.
- `acustica`: turns a clause of phonemes into a plan of parameters over time.
- `idiomas`: the rules of each language. Pronunciation, numbers, dates, times, currencies, abbreviations and symbol names.
- `lectura`: from letters to sounds, with learned trees, in the languages with irregular spelling.
- `timbre`: whether the stressed "e" and "o" are open or closed, in Catalan, Galician and European Portuguese.
- `extranjerismos`: how each language says English words and brand names.
- `tipografia` and `letras`: decorative letters, joined letters or letters from other alphabets, turned into the usual ones.
- `abreviaturas`: the abbreviations of each language and what has to be next to them for them to count.
- `cantidades`, `unidades`, `romanos`, `siglas` and `genero`: money, phone numbers, dates, measures, Roman numerals, acronyms and the agreement of numbers.
- `texto`: the normalization, common to all languages. It turns the text into clauses of phonemes.
- `voces`: the voices and the configurable parameters.
- `motor`: joins everything and delivers the sound in blocks.
- `canto`: performs scores with one or several voices.
- `capi`: the C interface for other languages.
- `android`: the JNI bridge. It is only compiled for Android.

Around the core there are three programs that use it:

- `cli`: the command line tool. It uses the core as a Rust library.
- `nvda`: the NVDA add-on, in Python. It loads `tiresias.dll` and uses the C interface.
- `android`: the Android app, in Kotlin. It loads `libtiresias.so` and uses the JNI bridge.

## The path of a text to sound

Let us take the text "Hola, mundo.".

### Step 1: text analysis

The function `texto::analizar` goes through the text character by character and divides it into clauses. A clause is a group of words that ends in a punctuation mark. Each clause carries:

- Its segments: the phonemes, each one with its stress, with the word-start mark and with the indication of whether it belongs to a content word or to an unstressed word.
- Its final contour (toneme): the type of ending. Period, comma, question, partial question, exclamation, colon, ellipsis or continuation with no boundary.
- The pause that follows it, in milliseconds at normal pace.
- The index marks it contains.
- The local adjustments of pitch, rate and volume set by the commands inside the text.
- The phonetic features of the language.

During this pass, the analyzer recognizes numbers, dates, times, currencies, units, addresses, abbreviations, acronyms, emojis and signs, and converts them into words with the help of the language. Each word is passed to the `fonemas` function of the language, which converts it into segments. The language can also link each word with the previous one, for example to assimilate a nasal or to voice an s.

When the clause is complete, the analyzer assigns the strength of the small words (`fuerza.rs`). "No", "muy", "what", "is", "être" or "è" are stressed or not depending on the sentence: in "No hay red" the "no" is stressed and in "No se puede" it is not. Each language with a reference voice has a small table of decision trees, learned from how that voice stresses tens of thousands of sentences. The trees look at the neighbouring words, their class, the place in the clause and the mark it ends with.

After that the language can finish the whole clause with `Idioma::rematar`. English decides there forms such as "that" or "have to". French decides the liaisons and the final "e" that depend on what comes two words later: "il peut aussi venir" links and "il peut aussi" does not.

Our text produces two clauses. They can be seen with the command line tool:

```
tiresias-cli --fonemas "Hola, mundo."
```

The output is one line per clause: the transcription, the final contour and the pause.

```
ˈola  [Coma, pausa 147 ms]
mˈundo  [Punto, pausa 0 ms]
```

The last clause of a text has no pause after it. This way the screen reader can chain the next text without waiting.

If a text with no punctuation exceeds 600 segments, the analyzer cuts the clause so as not to accumulate memory or delay.

### Step 2: acoustic plan

For each clause, `acustica::Plan::nuevo` builds a plan: one track for each parameter of the synthesizer. A track is a list of points joined by straight lines. There are 25 tracks: the five formants and their bandwidths, the amplitudes of voicing, aspiration and frication, the six gains of the parallel branch, the nasal zero, the spectral tilt, the fundamental frequency, the opening of the glottis, the diplophonia and the consonant enhancement.

The plan is calculated in this order:

1. The context of each sound: what it has on each side, where the stress is, its place in the word and in the sentence, and how much its word stands out.
2. The duration of each sound.
3. The movements of the formants, the bandwidths and the sources, with the templates of the language or, if there are none for that sound, with the general rules.
4. The final fading of the voice.
5. The intonation curve.

### Step 3: synthesis

The engine moves through the plan in steps of 5 milliseconds in Spanish from Spain, Catalan, Galician and Basque, and of 1 millisecond in the other languages. At each step it asks the plan for the frame of parameters of that instant and the synthesizer holds it until the next one: the values change in jumps, and only the formants slide, during four samples, so that the jump is not heard as a click. This is what the classic voices did, and it is what gives them their crisp attack.

With the `transiciones` parameter at 1, the steps are 2.5 milliseconds long and all the values slide from one frame to the next. The sound is somewhat softer.

When it evaluates each frame, the plan applies the transformation of the voice: type of vocal tract, head size, spectral tilt, added aspiration, diplophonia, whisper, clarity and gain.

### Step 4: sample rate conversion and delivery

The synthesizer works at 11025 Hz. A sinc filter takes the sound to the output rate and converts it to 16 bits with a soft limiter. From an output rate of 16000 Hz up, the voice gains presence between 3 and 5 kHz and the noise of the consonants gains a band of its own above 5.5 kHz, calculated directly at the output rate. The engine accumulates the samples in blocks of about 10 milliseconds. The C interface joins them and delivers them 50 at a time, so that a busy program does not leave the speaker without sound. Computing those 50 milliseconds takes less than one, so the voice does not start later.

### Step 5: pause

After each clause, except the last one, the engine delivers its pause as explicit silence, also in blocks of 10 milliseconds, so that the pause can be canceled just like the speech. After the last clause of a text it adds no silence: whoever uses the engine decides what comes next.

How long the pause lasts depends on the punctuation mark: at normal speed, 147 milliseconds for a comma, 247 for a semicolon and 397 for a period. Before the pause the voice is not cut off sharply: it dies away in a tail whose length depends on the language, the last sound and the punctuation mark (`colas.rs` and `nucleo/datos/colas.txt`).

Some commas are much shorter. Before a tag ("right?", "please"), before a vocative ("Hello, John") or before a reporting clause ("she said") the pause drops to about 48 or 33 milliseconds. The module `coletillas.rs` recognizes those cases with the lists of each language in `nucleo/datos/coletillas.txt`: tags, verbs of saying, forms of address and, in Spanish, the pronouns that attach to the verb ("díjole", "preguntándose").

## The acoustic model

### The synthesizer

It is a source-filter synthesizer of the Klatt family, written from the equations published by D. H. Klatt in 1980 and by Klatt and Klatt in 1990. The full references are in the [NOTICE](../../NOTICE) file (in Spanish).

Its elements:

- Voiced source: the derivative of Klatt's polynomial glottal pulse. It is controlled with the open quotient of the glottis, the spectral tilt (a low-pass filter that attenuates up to 35 decibels at 3 kHz) and the diplophonia.
- Sample grid: when speaking, each glottal period lasts a whole number of samples and the error is compensated in the following period. When singing, the periods are exact so that the tuning is precise.
- Noise source: a deterministic pseudorandom generator. It feeds the aspiration and the frication. While the glottis is closed, the noise is reduced by half.
- Cascade branch: five second-order resonators in series, one per formant, preceded by a nasal pole-zero pair and a tracheal one. The voicing and the aspiration pass through it.
- Parallel branch: five resonators with their own gains and alternating sign, plus a direct path. The noise of the fricatives and of the bursts of the stops passes through it.
- Output: a filter that removes the DC component, the volume control, the bass and treble enhancement, the sample rate converter and the limiter.

Each frame of parameters contains, in hertz and decibels: the fundamental frequency, the amplitude of voicing, the open quotient, the spectral tilt, the diplophonia, the amplitudes of aspiration and of frication, the frequencies and the bandwidths of the five formants, the nasal and tracheal poles and zeros, the gains of the parallel branch and the overall gain.

### The phonemes

The inventory, in `fonemas.rs`, is common to all languages: cardinal, open, central, front rounded and nasal vowels; glides; stops; the approximants of Spanish; fricatives; affricates; nasals; liquids and several types of r; and two silences, the pause and the glottal stop.

Each phoneme is described with:

- Its articulatory class: vowel, glide, liquid, nasal, fricative, approximant, stop, affricate, tap, trill or silence.
- In vowels, the targets of the first three formants in a stressed syllable and in an unstressed syllable, and an optional second target toward which the vowel moves while it sounds.
- In consonants, the second and the third formant according to the neighboring vowel. They are given for five reference vowels ("u", "o", "a", "e", "i") and are interpolated for any other according to its second formant.
- The duration of its transitions, how much it pulls the neighboring vowel toward its place of articulation, its amplitudes of voicing and of noise, the gains of the parallel branch, and its inherent and minimum duration.

The values correspond to a male voice. Each voice transforms them afterwards. According to the [NOTICE](../../NOTICE) file (in Spanish), they start from the phonetic literature and were tuned by measuring and comparing with a reference voice, used only as a measuring instrument.

### The templates

A "g" does not sound the same in "lago" as in "la gata", nor does an "n" sound the same before "t" as between vowels. The general rules describe each class of sound; the templates replace them with values specific to each context.

Each phoneme has a decision tree for each group of parameters: formants and nasality, bandwidths, voicing, noise, and opening of the glottis and creaky voice. Another tree gives its duration. A tree looks at up to 58 features of the context (the two sounds on each side, the stress, the place in the word and in the sentence, the word that stands out, the intonation, whether the clause is a tag, the duration) and reaches a leaf with the values: where each parameter goes after the transition, halfway through and at the end, and when each source stops or starts.

The data of each language are in `nucleo/datos/plantillas_<language>.bin`, inside the program. They are generated by `pruebas/referencia/entrenar_plantillas.py` by fitting measurements of the output of the reference voice; they are not edited by hand. A phoneme without a tree, a language without templates and singing follow the general rules.

Central Catalan is measured in Reloq-C, like the others. Galician, Basque, European Portuguese and what is particular to Valencian and Balearic have no reference voice. Their templates are composed by `pruebas/referencia/donar_plantillas.py`: it takes from the measured languages the sound closest to each of theirs and moves it to the formants and durations measured in free recordings of native speakers.

### The features of each language

The `rasgos` function of each language returns a `Rasgos` structure, defined in `acustica.rs`, with what changes from one language to another:

- `plantillas` and `elegir`: the templates of the language and how the one for each sound is chosen. In `elegir`, a language states what it wants to sound better than in the reference voice.
- `tonos` and `sin_acentuar`: the learned melody of the language and how many syllables there must be between two words that stand out.
- `paso_ms`: how many milliseconds pass between changes of the values of the voice.
- `tono`: how much higher the voice speaks in that language. In French, a little.
- `ajuste`: a function that receives each phoneme and can change its general acoustic data.
- `vocal_suelta` and `vocal_final`: how long the vowel of a one-syllable word said on its own lasts ("web"), and the last unstressed vowel of the sentence ("Alcántar"), where the measured rule is worth more than the template.
- `explosion_minima` and `pico_suelto`: the least the burst of "p", "t" and "k" lasts with fast speech, and the highest pitch of a lone syllable.
- A series of values for the general rules of duration and sources: aspiration of the stops, proportion of stressed and unstressed vowels, lengthening before a pause, final releases and devoicing. They only take part in sounds without a template and in singing.

One consequence worth knowing: in some languages, certain sound variants internally use a "borrowed" phoneme of the inventory, with other acoustic data. In those cases the `--fonemas` option shows the symbol of the borrowed phoneme. It is a diagnostic output.

### Double targets and transitions

In the general rules, each sound provides two targets per formant. The first is reached after a transition of fixed duration from the previous sound. The second is reached at the end of the sound. What lies in between absorbs whatever duration it gets. Coarticulation is explicit: the beginning of a vowel shifts toward the place of articulation of the previous consonant, and its end toward that of the following one.

The templates follow the same idea with one more point, halfway through, and with the values measured for each context.

### The sources according to the class of sound

- Vowels and glides: voicing with a slight accompanying aspiration.
- Voiceless stops: closure in silence and a burst of noise at the end. In the languages that aspirate them, such as English and German, a few milliseconds of aspiration follow before the voicing of the vowel begins.
- Voiced stops: voice bar during the closure and a weak burst.
- Affricates: closure followed by a stretch of frication.
- Fricatives: noise through the parallel branch. Sibilants have an arch shape, stronger in the middle.
- Approximants, nasals and liquids: continuous voicing, with the nasal zero in the nasals.
- Single r: one brief contact. It is treated differently according to its position: between vowels, after a consonant, at the end of a syllable and at the end of a word. Trilled r: several contacts of about 20 milliseconds separated by openings.

### The voices

A voice is not a different set of data, but a transformation:

- The type of vocal tract (man, woman or child) decides how the formants are scaled. In the woman and child tracts the formants do not all rise in the same proportion, their bandwidths are widened, the voicing is slightly louder and the noise of the consonants is 6 to 8 dB weaker. The fourth and fifth formants have a ceiling that they do not exceed, however small the head. These laws were measured in Reloq-C.
- The head size scales all the formants. In a small head (up to 25 in a man's voice and up to 35 in a woman's) the fifth formant does not fit in the band and the voice is left with four. A woman's tract with a head smaller than 30 gives the child's voice.
- Brightness above its neutral value applies a treble boost at the output.
- Breathiness increases the spectral tilt and the aspiration of the vowels, and weakens the air of the consonants so that it does not mask them. At the maximum it turns the voice into a whisper.
- Roughness adds diplophonia and irregularity.
- Tremor adds a slow undulation of the pitch, made of three fixed sinusoids.
- Tension changes the open quotient of the glottis.

## Durations

The duration of each sound comes from the duration tree of its language, which looks at the same context as the templates: the neighboring sounds, the stress, the number of syllables, whether the word is unstressed, whether it comes before a pause and with which intonation.

Sounds without a tree follow general rules, with the approach of Klatt's 1979 rules cited in [NOTICE](../../NOTICE) (in Spanish): an inherent duration, a minimum one and a percentage between them that is raised or lowered by the stress, the pause and the neighboring consonants. Singing has its own distribution: the consonants last just what they need and the vowels fill the note.

At the end, everything is divided by the rate multiplier. There is no later processing that compresses the sound in time: fast speech is calculated directly with shorter durations, and the sounds, the transitions and the pauses are shortened in the same proportion. The studies on fast listening that were consulted favor that uniform compression over imitating how a person speeds up.

## Intonation

The melody of a clause is a few points joined by straight lines. Each point has a level, as a percentage of a window that depends on the pitch and the inflection of the voice. With inflection 0 the melody is flat. The rate does not change the levels: it only brings the points closer together.

The `tonos` module decides the points in three steps, with trees learned from the reference voice (`nucleo/datos/tonos_<language>.bin`):

1. How much each word stands out (not at all, halfway or fully) and with which type of tone. The trees look at the class of the word (noun, verb, article, preposition), at the words beside it and at the syllables between them. The classes are in `nucleo/datos/acentos_<language>.txt`.
2. Which figure each zone draws: the start, each accent and the final accent. The trees look at the place of the accent, the intonation of the sentence and the neighboring sounds, and choose one of the figures of the language.
3. On which sound each point falls. It is counted in sounds, not in milliseconds, so the figure shrinks with the sentence when the rate goes up.

In English, German, French and Portuguese, the first two steps are decided by a majority of twelve trees, which fail less than a single one.

Catalan has its own, learned from Reloq-C. Galician and Basque, without a reference, use the Spanish one with two changes measured in the recordings of native speakers: the pitch already rises in the stressed syllable, and not in the next one, and it falls less between one word and another. In all three, the class file, written by hand, says which Spanish word each of theirs corresponds to. European Portuguese uses the Brazilian one, with fewer words standing out.

The ending depends on the toneme: period, comma, yes-no question, question with an interrogative word, exclamation, colon, ellipsis or continuation without a boundary. The analyzer decides whether a question is a wh- question by looking at whether one of its first words is interrogative in that language. An alternative ("tea or coffee?") falls at the end.

With the `preguntas` parameter at 1, all questions rise at the end, including those with an interrogative word.

An unstressed word said alone, such as "con" or "el", is pronounced with stress, because it has no other word to lean on.

## Latency and cancellation

### Latency

What makes the first sound come out early:

- There is no loading of data when it starts to speak. The phoneme tables are constants of the program. The emoji tables are built the first time an emoji or a symbol has to be looked up.
- The text analysis is a single pass.
- The acoustic plan is computed clause by clause, not for the whole text.
- The first block is delivered as soon as there are about 2.5 milliseconds of sound.
- There is no initial silence: the first sample is already the beginning of the first sound.

The command `tiresias-cli --medir` measures the time to the first block and the synthesis speed. On the development machine (Windows 11, Intel Core i9-12900K), on November 13, 2026, twelve runs spread over the day gave a first block between 0.12 and 0.57 milliseconds, and about 5 seconds of sound in 4.5 to 9.2 milliseconds. These figures depend on the machine and measure only the engine. The latency that the user perceives also includes the screen reader and the sound system, which have not been measured.

### Cancellation

The engine has a stop signal, an atomic variable that can be set from any thread. It checks it before each clause and before delivering each block of sound or of silence. In addition, the function that receives the sound can return a value that asks to stop.

Since the blocks are about 10 milliseconds of sound and are computed hundreds of times faster than real time, the synthesis stops almost instantly. Cutting off the sound that was already delivered to the audio system is the job of whoever uses the engine.

At the start of each synthesis the memory of the filters is cleared, so that no trace of the previous text remains.

### Index marks

The index marks that the screen reader inserts in the text are delivered in order, interleaved with the sound: before notifying a mark, the engine delivers all the sound that comes before it. The marks that open the next clause are notified before the pause, so that the screen reader does not have to wait for the punctuation silence.

## Why 11025 Hz internally

The code sets the internal synthesis rate at 11025 Hz and justifies it in one sentence: it is the architecture that made the classic screen reader voices famous. What can be deduced from the code:

- At 11025 Hz the sound reaches up to 5512 Hz. The five formants of the cascade fit below that limit: the fourth and the fifth are, at rest, at 3600 and 3900 Hz, and the synthesizer does not accept formants above 5000 Hz.
- That band contains what makes speech intelligible in a five-formant model. Synthesizing at a higher rate would require adding higher formants and measuring all the sounds again.
- The computing cost is proportional to the sample rate. At 11025 Hz the engine is very cheap, which helps latency and power consumption on a phone.
- The character of the sound, which is part of the goal of the project, depends on that rate.

So that the output does not sound like 11 kHz, the sound is then taken to the requested rate with a windowed sinc filter of 64 coefficients and 128 phases, with a Kaiser window. That filter does not invent treble above 5.5 kHz: it only prevents images from appearing. The `agudos_clasicos` parameter replaces it with sample repetition, which lets those images through and gives the grainy brightness of old synthesizers. What does change from 16000 Hz up is the timbre: a high shelf of 5.3 decibels enhances the voice above about 3 kHz, and the consonants carry noise of their own above 5.5 kHz. Both have been fitted to what Reloq-C does at each rate. The `agudos_extendidos` parameter increases both.

Singing always uses 44100 Hz output, with the same internal synthesis at 11025 Hz.

## How voices are added

The voices are in the `VOCES` list of `nucleo/src/voces.rs`. To add one:

1. Add a new entry at the end of the list. Do not put it at the beginning: the first voice is the default, and the order is the one that the NVDA add-on and the Android app see.
2. Give it an identifier in lowercase and without accent marks, a visible name and a short description in Spanish and in English.
3. Choose the tract type: 0 man, 1 woman, 2 child.
4. Set the head size, the pitch, the inflection, the roughness, the breathiness and the tremor. You can take a similar voice as a starting point.
5. Build and listen to the voice with varied sentences.

```
cargo build --release
```

```
target\release\tiresias-cli.exe -v identificador "Hola, soy una voz nueva."
```

A convenient way to look for the values without rebuilding is to start from an existing voice and try the parameters `cabeza`, `tono`, `entonacion`, `aspereza`, `soplo` and `temblor`, which are added to the features of the voice. The exact correspondence is in [Parameters and voices](parametros.md#how-the-voice-and-the-parameters-combine).

Nothing else needs to be touched: the C interface, the command line tool and singing enumerate the voices from that list. The NVDA add-on and the Android app also ask the engine for them, but it is worth checking in their documentation whether they keep their own texts for each voice.

## Where everything is

- `nucleo/src/sintetizador.rs`: resonators, glottal source, sample rate converter.
- `nucleo/src/fonemas.rs`: inventory and acoustic tables.
- `nucleo/src/plantillas.rs`: movement and duration of each sound according to its context.
- `nucleo/src/tonos.rs` and `nucleo/src/melodia.rs`: the melody.
- `nucleo/src/acustica.rs`: the plan of parameters, the general rules and the transformation of each voice.
- `nucleo/src/texto.rs`: normalization, punctuation levels, commands inside the text, emojis and dictionary.
- `nucleo/src/abreviaturas.rs`, `cantidades.rs`, `unidades.rs`, `romanos.rs`, `siglas.rs`, `genero.rs`, `tipografia.rs` and `letras.rs`: the reading of what is not an ordinary word.
- `nucleo/src/lectura.rs`, `timbre.rs` and `extranjerismos.rs`: learned pronunciation and foreign words.
- `nucleo/src/fuerza.rs`: which small words are stressed in each sentence.
- `nucleo/src/colas.rs`: how long the voice takes to die away at the end of each clause, depending on the language, the last sound and the punctuation mark that closes it.
- `nucleo/src/coletillas.rs`: which commas get a short pause because what follows is a tag, a vocative or a reporting clause.
- `nucleo/src/idiomas/`: one file per language and `mod.rs` with the common interface and the list.
- `nucleo/src/voces.rs`: voices and parameters.
- `nucleo/src/motor.rs`: synthesis loop, blocks, marks and cancellation.
- `nucleo/src/canto.rs`: scores.
- `nucleo/src/capi.rs` and `nucleo/include/tiresias.h`: C interface.
- `nucleo/src/android.rs`: JNI bridge.
- `nucleo/datos/`: emoji tables from Unicode CLDR, templates, melodies, readings, vowels and word classes of each language, the table of foreign words, that of abbreviations, that of tails and that of tags.
- `nucleo/tests/`: integration tests.
