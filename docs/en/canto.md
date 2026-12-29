# Singing

Tiresias TTS can sing. You give it a score written as text, with one or several voices, and it returns a stereo WAV file with all the voices mixed. This document explains the score format, gives examples and shows how to create your own songs.

Versión en español: [docs/es/canto.md](../es/canto.md).

Singing is available in the command line tool and in the Rust library (module `canto`). It is not in the C interface, or in the NVDA add-on, or in the Android app, or in the voices for Windows, Linux and macOS.

## Singing a score

```
tiresias-cli --cantar partitura.txt -o cancion.wav
```

If the output file is not given, `salida.wav` is written. The result is always stereo, 16 bits, at 44100 Hz. When it finishes, the tool says the duration. If the score has an error, it says which line it is on and what is wrong, and it writes nothing.

## Score format

The score is a text file in UTF-8. It is read line by line.

### Comments and empty lines

Empty lines are ignored. Lines that begin with a hash sign (#) are comments.

### Tempo

A `tempo=` line sets the tempo in quarter notes per minute:

```
tempo=96
```

The initial tempo, if it is not written, is 100. Values from 20 to 400 are accepted. The line can be repeated to change the tempo: the new value applies to the notes written after it, in any part.

### Parts

Each voice of the song is a part. A part begins with a `[parte]` line, followed by its options, and contains all the lines of notes up to the next `[parte]` line.

```
[parte] voz=manto idioma=es-ES volumen=80 pan=-30
```

All the parts start at the same time, at instant zero, and are mixed. For a voice to come in later, you have to write rests at its beginning.

The options are written `key=value`, separated by spaces. They are all optional:

- `voz`: identifier of the voice. If it is missing, the default voice, `tiresias`.
- `idioma`: code of the language with which the syllables are pronounced. If it is missing, the default, `es-ES`.
- `volumen`: from 0 to 100. If it is missing, 80. Values up to 150 are accepted.
- `pan`: position in the stereo field, from −100 (left) to 100 (right). If it is missing, 0, the center.
- `transporte`: semitones added to all the notes of the part, from −36 to 36. A value of −12 lowers the part one octave.
- `coro`: number of singers in unison, from 1 to 8. With more than one, each singer is slightly out of tune, shifted in time and spread across the stereo field, to give the feeling of a group.
- `vibrato`: depth of the vibrato, from 0 to 100. If it is missing, 50. With 0 the note is straight.
- Any engine parameter by its key, for example `brillo=70`, `soplo=10` or `claridad=80`. The list is in [Parameters and voices](parametros.md).

An unknown option is an error.

### Notes

Each note is written as `pitch/duration`, followed by a space and by the syllable sung on it.

```
la3/1 Ho  si3/1 la
```

The pitch is the name of the note, an optional accidental and the octave number:

- Name: `do`, `re`, `mi`, `fa`, `sol`, `la`, `si`. Letter notation is also accepted: `c`, `d`, `e`, `f`, `g`, `a`, `b`.
- Accidental: `#` for the sharp or `b` for the flat, attached to the name. For example, `do#4` and `sib3`.
- Octave: from 0 to 8. `do4` is middle C and `la4` is the A at 440 Hz.

Be careful with letter notation: since `b` is also the flat sign, the note B flat is written `bb3` and the note B natural is written `b3`. With the names `do`, `re`, `mi` there is no ambiguity.

The duration is given in beats, with a decimal point:

- `1` is a quarter note.
- `0.5` is an eighth note.
- `0.25` is a sixteenth note.
- `2` is a half note.
- `4` is a whole note.
- `1.5` is a dotted quarter note.

Any value greater than zero is accepted, up to 64.

### Rests

A rest is written with a hyphen in place of the pitch, and it has no syllable:

```
-/1
```

### Syllables

- The syllable is written after its note. It is pronounced with the rules of the language of the part.
- A syllable ending in a hyphen is joined to the next one to form a word. This way each syllable is pronounced as it is inside the word. For example, `co-` followed by `ro` sounds like "coro", with a soft r, and not like "co" plus "ro" with a strong r.
- A syllable that is only an underscore, or a note with no syllable, holds the previous vowel on the new note. This is used for melismas, in which one syllable lasts several notes.
- For the syllables joined by hyphens to be distributed well among the notes, the number of syllables written must match the number of vowels in the word. If it does not match, each syllable is pronounced separately.
- Capital letters and punctuation marks in the syllables are ignored.

A word that is itself a single syllable is written without a hyphen: `voz`, `es`, `y`.

### Bar lines

The vertical bar, written on its own between spaces, separates bars. It only serves to organize the score: the engine ignores it and does not check that the bars add up.

## Examples

### A scale in two voices

This example was tested with version 1.1.0 and produces 6.08 seconds of sound.

```
# A scale in two voices.
tempo=100

[parte] voz=tiresias idioma=es-ES pan=-30
do4/1 do  re4/1 re  mi4/1 mi  fa4/1 fa  | sol4/1 sol  la4/1 la  si4/1 si  do5/2 do  -/1

[parte] voz=atlas idioma=es-ES pan=30 volumen=70
do3/2 do  mi3/2 mi  | sol3/2 sol  do3/3 do  -/1
```

### A word spread over several notes

The word "comunidad" has four syllables and is sung on four notes:

```
[parte] voz=manto
sol4/0.5 co- sol4/0.5 mu- la4/0.5 ni- do5/1.5 dad -/1
```

### A melisma

The syllable "la" is held for three notes:

```
[parte] voz=dafne
do4/1 la re4/1 _ mi4/2 _
```

### A choir

Three singers in unison, one octave below what is written, with no vibrato:

```
[parte] voz=atlas coro=3 transporte=-12 vibrato=0 volumen=60
do4/4 u | sol3/4 u | do4/4 u
```

## How the engine sings

These details help you write scores that sound good:

- Consonants last just as long as needed and vowels fill the rest of the note. Consonants never take up more than 62 percent of a note.
- Between two consecutive notes there is a brief slur, of about 45 milliseconds, from the pitch of one to the pitch of the other.
- The vibrato comes in gradually: it starts about 160 milliseconds after the beginning of the note. In short notes it is not heard at all.
- When the note is very high, the first formant of the vowel rises with it, as singers do, so that the voice does not lose strength.
- At the end of the mix the volume is normalized so that the peak is close to the maximum without clipping.
- Each voice keeps its timbre, but the pitch is set by the note. For a male voice to sing a melody written in the female register, lower it one octave with `transporte=-12`.

Formant voices are easier to understand when they sing in a middle register. On very high notes the vowels sound more alike.

## Creating your own songs

### By hand

For a short song it is enough to write the score directly:

1. Decide the tempo and write the `tempo=` line.
2. Write a `[parte]` line for the melody, with its voice.
3. Write the melody note by note, each one with its syllable. Separate words of several syllables with hyphens.
4. Sing it and listen to the result.
5. Add more parts for the second voices, the bass or a choir.

Check that all the parts add up to the same number of beats. The engine does not check it: if a part is shorter, it simply ends earlier.

### With a program

For a long song, with choruses that repeat and several voices, it is more convenient to generate the score with a program, for example a Python script. These ideas help:

- Write each phrase as a list of syllable, note and duration, and then convert it into score text.
- Check with a sum that each phrase has the beats it should, before writing the file.
- Reuse the same phrase in several parts, transforming the notes. For example, raise the melody a third to create the harmony.
- Generate the bass and the vocal pad from the list of chords, instead of writing them by hand. The bass can sing the root and the fifth of each chord, and the pad, the third and the fifth on the vowel "u".

The program only has to write a UTF-8 text file with the format in this document.

### Tips

- Start with a single voice and with the vibrato at 0, to hear the tuning and the lyrics well.
- Use `claridad=80` on the lead voice if the lyrics cannot be understood.
- Give the lead voice more volume than the accompaniment. For example, 85 for the lead voice and 20 for the vocal pad.
- Spread the voices across the stereo field with `pan` so that they do not cover each other.
- Simple syllables work well for the accompaniment, such as "dum", "ba" or the vowel "u".
- If a foreign word is sung wrongly, write it as it sounds.

## Common errors

- "hay notas antes de la primera línea [parte]" (there are notes before the first [parte] line): the `[parte]` line is missing at the beginning.
- "la partitura no tiene ninguna línea [parte]" (the score has no [parte] line): the file does not contain any part.
- "no es una nota (altura/duración)" (it is not a note, pitch/duration): there is a word where a note was expected. It usually happens when two syllables in a row are written for a single note.
- "altura no válida" (invalid pitch): the name of the note or the octave is misspelled.
- "duración no válida" (invalid duration) or "duración fuera de rango" (duration out of range): the duration is not a number, or it is not between 0 and 64.
- "no existe la voz" (the voice does not exist) or "no existe el idioma" (the language does not exist): check the identifiers with `tiresias-cli --voces` and `tiresias-cli --idiomas`.
- "opción desconocida" (unknown option): the key of a `[parte]` option is not one of those described and is not an engine parameter.
