# How to add a language

This guide explains how to add a new language or variant to the Tiresias TTS engine. It is intended for people who can program in Rust and know the pronunciation of the language they want to add well.

Versión en español: [docs/es/desarrollo/como_anadir_un_idioma.md](../../es/desarrollo/como_anadir_un_idioma.md).

## How languages are built

The text normalizer, `nucleo/src/texto.rs`, is common to all languages. It recognizes numbers, dates, times, currencies, addresses, acronyms, emojis and signs, and only asks each language for what is specific to it.

Each language is a Rust structure that implements the `Idioma` trait, defined in `nucleo/src/idiomas/mod.rs`. There is one file per language in the `nucleo/src/idiomas` folder. A single file can provide several variants: `es.rs` provides all the Spanish ones and `en.rs` provides the two English ones.

All languages share the same phoneme inventory and the same acoustic model. A new language needs no recordings: with rules it already speaks. For it to sound as good as the others, its sounds and its melody are composed as well, as explained in step 3.

## Before you start

Decide these three things:

- Whether it is a new language or a variant of an existing one. For a variant it is usually enough to add one more instance of the structure that already exists, with other options. This is how the Spanish dialects are built: they share all the rules and only change the flags of the `Dialecto` structure.
- Whether the phoneme inventory is enough for you. The list is in the `Fon` type in `nucleo/src/fonemas.rs`. If a sound is missing, the simplest thing is to use the most similar one. Adding a new phoneme requires giving it acoustic data and is a separate tuning job.
- How the pronunciation is obtained. If the spelling is regular, as in Spanish or in Basque, rules are enough. If it is not, as in English, you will also need a dictionary of exceptions written by you.

About provenance: all the rules and lists in the project were written for it. Do not copy rules or dictionaries from other synthesizers, or data with licenses incompatible with the GPL. See the [NOTICE](../../../NOTICE) file (in Spanish).

## Step 1: create the language file

Create `nucleo/src/idiomas/xx.rs`, where `xx` is the language code. The most practical approach is to start from the file of the most similar language. `eu.rs`, the Basque one, is the shortest and works as a template.

The file starts with a comment that explains how the pronunciation is obtained and what decisions have been made. The other languages do this, and it is the best documentation for whoever comes later.

Define the structure and its instance:

```rust
pub struct Occitano {
    codigo: &'static str,
    nombre: [&'static str; 2],
}

pub static OC_FR: Occitano = Occitano { codigo: "oc-FR", nombre: ["Occitano", "Occitan"] };
```

The name is given in Spanish and in English, in that order.

## Step 2: the individual words

The normalizer needs a few words in each language. They are given in a `Palabras` structure:

- `menos`: how the minus sign is said before a number.
- `decimal_dicho`: how the decimal separator is said, for example "coma" (comma).
- `decimal`: the usual decimal separator character.
- `miles`: the usual thousands separator character.
- `punto`, `barra`, `dos_puntos`, `guion`, `por_ciento`: names of those signs.
- `mayuscula`: the word that is said before a capital letter when spelling.
- `espacio`, `tabulador`, `nueva_linea`: names of those characters.
- `simbolo`: generic name for an unknown character.
- `veces`: the word for repetitions, as in "guion cinco veces" (hyphen five times).
- `muestra`: a sample sentence for the settings screens.

## Step 3: implement the Idioma trait

### What is required

- `codigo`: the BCP 47 code, for example "oc-FR".
- `nombre`: the name in Spanish and in English.
- `palabras`: the structure from the previous step.
- `emojis`: the emoji table. See step 4.
- `fonemas`: converts a word into segments. It is the heart of the language.
- `atona`: says whether a word is unstressed, like articles, prepositions and clitic pronouns.
- `cardinal`: a cardinal number in words.
- `letra`: the name of a letter when spelling.
- `fecha`: a complete date in words. It returns `None` if the day or the month is not valid.
- `hora`: a time in words.
- `moneda`: an amount of money in words. It returns `None` if it does not know the currency.

### What is optional

If they are not implemented, the trait gives a reasonable behavior:

- `rasgos`: phonetic features of the language. See below.
- `enlace`: adjustments between two consecutive words, such as French liaison or the assimilation of a final nasal.
- `interrogativa`: says whether a word opens a partial question, like "qué" or "who". It changes the melody of the question.
- `fuerza`: the table that says which small words are stressed in each sentence. See "The templates and the melody".
- `remata` and `rematar`: adjustments that need the whole clause, such as the French liaisons that depend on what comes two words later.
- `abre_con_fuerza`: unstressed words that still count as strong when they open what follows a pause. Only British English uses it: there final "p", "t" and "k" die away sooner when what follows begins with an unstressed word.
- `cardinal_ante`: the cardinal in the form that precedes a noun, like "un", "veintiún" or "una".
- `unidad`: the name of a unit of measurement that follows a number, and whether it is feminine.
- `sigla`: decides whether a word in capital letters is spelled out. By default a general rule is used.
- `ordinal` and `sufijo_ordinal`: the ordinal in words and the recognition of the suffix that marks it, like "º", "st" or "er".
- `simbolo`: the language's own name for a symbol. If it returns `None`, the CLDR name is used.
- `abreviatura`: the expansion of a one-word abbreviation, without the final period. Those with several parts ("p. ej."), those with a slash ("c/") and those that depend on what is next to them ("vol. 5") go in `nucleo/datos/abreviaturas.txt`, which explains (in Spanish) how they are written.
- `mes_primero`: whether numeric dates have the month first.
- `deletreo`: the alphabet for spelling with words. By default, the international radiotelephony alphabet.

### The fonemas function

It receives a word in lower case, which contains only letters, apostrophes or inner hyphens, and must add its segments to the output list. It must never fail, whatever the input: if it does not know what to do with a letter, the right thing is to ignore it or approximate it.

Each segment, of type `Seg`, has:

- `fon`: the phoneme.
- `acento`: 0 unstressed, 1 primary stress, 2 secondary stress. It is set on the vowels.
- `nasal`: nasalized vowel.
- `largo`: long sound, like Italian geminates or German long vowels.
- `ini_palabra`: filled in by the normalizer.
- `contenido`: content word. The normalizer turns it off in unstressed words.

A usual scheme, followed by almost all the languages in the project:

1. Look up the word in the dictionary of exceptions, if there is one.
2. Split it into syllables and decide where the stress falls.
3. Convert the letters into phonemes with contextual rules.
4. Apply the allophones and the final adjustments.

To check the result, the command line tool shows the transcription:

```
tiresias-cli -i oc-FR --fonemas "una frase de prueba"
```

### The phonetic features

The `rasgos` function returns the values that the acoustic model uses for the whole language. Two are enough to start:

- `aspirar`: voiceless stops are aspirated before a stressed vowel, as in English and in German.
- `tonos`: the learned melody that the language uses. A language with no melody of its own takes that of a similar one, as Galician does with that of Spanish.

The `Rasgos` structure, defined in `nucleo/src/acustica.rs`, also has these fields, all with a default value which is that of Spanish:

- `ajuste`: a function that receives each phoneme and can change its acoustic data for this language. See the next section.
- `vot`: milliseconds of aspiration after a voiceless stop, before a stressed vowel and before an unstressed vowel.
- `proporcion`: duration proportion of stressed vowels, vowels with secondary stress and unstressed vowels.
- `escala_dur`: general duration factor of vowels and of consonants.
- `final_tonica`: lengthening of the final stressed vowel, in an open syllable, in a closed monosyllable and in a closed syllable of a longer word.
- `final_atona`: what is added to the proportion of a final unstressed vowel.
- `final_consonante`: lengthening of the final consonant before a pause.
- `ante_sonora`: lengthening of the stressed vowel when a voiced consonant closes the syllable.
- `deslizada_final`: duration proportion of the glide after a vowel.
- `soplo_final` and `soplo_final_sonora`: milliseconds of puff when a final stop, voiceless or voiced, is released.
- `ensordecer_final`: voiced fricatives lose their voicing before a pause.
- `arco_sibilantes`: sibilants other than s also rise and fall in level.
- `caida_final_fricativa`: decibels that a fricative loses before a pause.
- `inicio_neutro`: after a pause, the consonant starts from a neutral position and moves toward the vowel.
- `cola_final`: milliseconds of the tail with which the voice dies away at the end.
- `adelanto` and `valle`: for a language that uses the melody of a neighbour. The first says how many sounds earlier than in the neighbour the pitch rises in the accents before the last one; the second, the lowest the pitch falls before the last accent. Galician and Basque use them.

You write only what changes and leave the rest at the default:

```rust
fn rasgos(&self) -> Rasgos {
    Rasgos { tonos: Some(&TONOS_ES), ajuste: Some(ajuste_oc), ..Rasgos::default() }
}
```

### The acoustic adjustment of the language

The adjustment function has the form `fn ajuste_oc(f: Fon, d: &mut DatosFon)`. It receives a phoneme and its data from the shared table, and changes whatever is needed for the language. The fields of `DatosFon` are in `nucleo/src/fonemas.rs`:

- In vowels: `f`, the first three formants in a stressed syllable; `fa`, in an unstressed syllable; `ff`, the final target if the vowel moves while it sounds (zeros if it is fixed); `av`, the amplitude; `dur` and `min`, the inherent and the minimum duration.
- In consonants: `f1`, the first formant on arrival and on departure; `f2v` and `f3v`, the second and third formants according to the neighboring vowel; `f4`, `f5` and the bandwidths `b`; `tr` and `trs`, the transitions; `coart`; `av`, `tl`, `af`, the gains `g` and `ab`; `fnz` and `tnz` in nasals; `dur` and `min`.

English, German, French, Italian and Portuguese already have their adjustment and serve as examples: `ajuste_it` in `it.rs` is the shortest.

These adjustments were tuned by measuring against an optional reference voice, which is not part of the repository. The step-by-step guide is in [pruebas/referencia/AFINAR_IDIOMA.md](../../../pruebas/referencia/AFINAR_IDIOMA.md) and the description of the tools is in [pruebas/referencia/LEEME.md](../../../pruebas/referencia/LEEME.md) (both in Spanish). A language with no reference voice, such as Galician or Basque, is tuned by ear and with the speech recognizer.

A warning: if for a sound of the language you reuse a phoneme of the inventory and change its data in the adjustment, the `--fonemas` option will show the symbol of the reused phoneme, not that of the real sound. This already happens in German and in French. Note it in the opening comment of the file.

### The templates and the melody

With the general rules a language can be understood, but the eleven that have a reference voice sound better because each sound changes with the ones around it. A language without a reference can reach the same point:

1. The melody. Put in `tonos` that of a language with a similar rhythm and write `nucleo/datos/acentos_xx_XX.txt`, which says what class each word belongs to (noun, verb, preposition...). Catalan, Galician and Basque use the Spanish one.
2. The durations and the place of the vowels. If there are free recordings of speakers, `pruebas/referencia/nativas.py` measures them.
3. The sounds. `pruebas/referencia/donar_plantillas.py` takes each sound from the language that has it best, moves it to the formants and durations of the new one and writes `plantillas_xx_XX.bin`. It needs a recipe for each phoneme: those of Catalan, Galician, Basque and European Portuguese serve as examples.
4. The test. `pruebas/comprension.py` compares two versions of the voice with the same sentences and says which one is understood better. Keep whatever wins, even if it is what the general rules give: in Catalan the vowels stayed with them.

A language with a reference voice also has its table of small words, `fuerza_xx_XX.bin`. `pruebas/referencia/comparar_frases.py --guardar` stores how the reference reads a few tens of thousands of sentences, and `entrenar_fuerza.py` learns from them when each small word is stressed. The steps are in `pruebas/referencia/LEEME.md`.

There are two more tables, plain text and shared by all languages, which are edited by hand. Each one explains its format (in Spanish) in its header:

- `nucleo/datos/colas.txt`: how long the voice takes to die away at the end of each sentence depending on the language, the last sound and the punctuation mark. `pruebas/referencia/medir_colas.py` measures it. A language that is not in it uses the general values.
- `nucleo/datos/coletillas.txt`: the tags ("isn't it?", "please"), the vocatives and the verbs of saying before which a comma is shorter. It has one section per language. `pruebas/referencia/medir_coletillas.py` checks them, and `nucleo/tests/dialogos.rs` fixes the pauses that must come out.

### Numbers, dates, times and currencies

The normalizer does the recognition and the language only supplies the words. For example, for "15,50 €" the normalizer calls `moneda` with the euro sign, the integer 15 and 50 cents.

`cardinal` must work with any unsigned 64-bit number. The robustness tests will pass it huge numbers.

To see how the reading comes out without generating sound:

```
tiresias-cli -i oc-FR --normalizar "El 12/11/2026 a las 10:30 cuesta 15,50 €."
```

## Step 4: the emoji table

The names of the emojis and of the symbols come from Unicode CLDR.

1. Add the language to the `IDIOMAS` dictionary in `herramientas/generar_emojis.py`. A regional variant can rely on its base language and store only the differences.
2. Run the script. It needs the CLDR data. See [Building](../compilacion.md#emojis).
3. Check that `nucleo/datos/emojis_xx.tsv` has been created.
4. Declare the table in `nucleo/src/idiomas/mod.rs` with the `tabla!` macro, like the others.
5. Return it from the `emojis` function of the language.

If CLDR has no data for the language, you can use the table of another language for the time being.

## Step 5: register the language

In `nucleo/src/idiomas/mod.rs`:

1. Add the line `pub mod xx;`.
2. Add the instance at the end of the list in the `lista` function. Always at the end: the indexes of the earlier languages must not change, because they are part of the C interface.
3. If necessary, add to the `buscar` function the rules that map similar codes to your language. Without rules, `buscar` already finds the language by its exact code and by its two-letter code.

## Step 6: tests

### Unit tests

Add a test module at the end of the file, like the other languages. At a minimum:

- Words with each pronunciation rule.
- Cardinals, including zero, round numbers and a very large number.
- Dates, times and currencies.
- A test that no odd input causes a failure.

The robustness test `texto_aleatorio_en_todos_los_idiomas`, in `nucleo/tests/robustez.rs`, goes through all the languages in the list, so the new language is covered as soon as it is registered.

```
cargo test --release -p tiresias
```

### Intelligibility test

Create `pruebas/frases/xx.txt` with about forty varied sentences, one per line, and measure with the speech recognizer:

```
entorno\python-pruebas\Scripts\python pruebas\inteligibilidad.py --idioma oc-FR --detalle
```

The errors point to the words that the recognizer does not understand. They usually reveal a badly chosen phoneme or a wrong rule. The method and its limits are explained in [Tests](pruebas.md). The recognizer must know the language: in languages with few resources its own errors will be many.

### Listening

No automatic test replaces the ear of a person who speaks the language. Before considering a language good, ask native speakers who use a screen reader to listen to it.

## Step 7: the NVDA add-on and the Android app

The NVDA add-on and the Android app ask the engine for the list of languages, so a new language appears in them without changing their code.

Two checks worth doing:

- On Android, the system asks for languages with three-letter codes. The conversion table is in `android/app/src/main/java/es/tiresias/tts/datos/CodigosIdioma.kt`. Check that the three-letter code of your language is in it or in the system table.
- In both, check that the documentation that lists the languages is up to date.

## Step 8: documentation

- Add the language to [Languages and variants](../idiomas.md), with its features and its known limitations, and to the Spanish original.
- Update the list in `README.md` and in `README.en.md` with the output of `tiresias-cli --idiomas`.
- Record the change in `CHANGELOG.md`.

## Checklist

- The language file has an initial comment that explains the method.
- `tiresias-cli --idiomas` shows the language, at the end of the list.
- `tiresias-cli -i xx --fonemas` gives correct transcriptions for a varied text.
- `tiresias-cli -i xx --normalizar` reads numbers, dates, times and currencies well.
- The emojis are read in the language.
- `cargo test --release -p tiresias` passes.
- The intelligibility has been measured and the errors have been reviewed.
- At least one person who speaks the language has listened to it.
- The documentation is up to date in Spanish and in English.
