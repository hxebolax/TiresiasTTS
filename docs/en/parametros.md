# Parameters and voices

Reference for all the numeric parameters of the Tiresias TTS engine, version 1.3.8, and for its voices. The data come from `nucleo/src/voces.rs` and from the output of `tiresias-cli --parametros` and `tiresias-cli --voces`. The effects described come from reading the code of `nucleo/src/acustica.rs`, `nucleo/src/texto.rs`, `nucleo/src/motor.rs` and `nucleo/src/sintetizador.rs`.

Versión en español: [docs/es/parametros.md](../es/parametros.md).

For an explanation meant for everyday use, with the names that each setting has in NVDA and in Android, see the [User manual](manual.md#all-the-settings-one-by-one).

## General rules

- All the parameters are whole numbers.
- Each parameter has a stable numeric identifier, which is part of the C interface, and a text key, which is used on the command line and in singing scores.
- A value out of range does not give an error: it is clamped to the nearest valid value.
- The identifiers go from 1 to 36. Number 25 does not exist. There are, therefore, 35 parameters.
- Changes are applied to the next synthesis, not to the one in progress.

To set a parameter from the command line:

```
tiresias-cli -p velocidad=70 -p brillo=60 "Texto de prueba."
```

To list the parameters with their range and their initial value:

```
tiresias-cli --parametros
```

## Voice parameters

### 1. velocidad

- C constant: `TRS_VELOCIDAD`.
- Range: from 0 to 250. Initial value: 50.
- Effect: rate. It multiplies the pace of speech. The multiplier is the exponential of 0.0202 times the difference between the value and 50. Above 110 it grows a little less. At 50 the pace is the normal one, about 176 words per minute. At 0, 0.36 times. At 100, 2.7 times. At 150, about 7.2 times. The final multiplier, counting the boost and the commands inside the text, is limited to 12 times, so values above 177 do not speed up any further.
- It is the classic scale of the synthesizers of this family. The NVDA add-on and the Android app do not show it as it is: they convert their rate from 0 to 100 into the values 40 to 156 of this scale.
- The rate scales the duration of all the sounds and of the pauses equally. The transitions between sounds are shortened in the same proportion above the normal pace.

### 2. tono

- C constant: `TRS_TONO`.
- Range: from 0 to 100. Initial value: 50.
- Effect: pitch. It shifts the base pitch of the voice. It is added to the pitch of the voice itself: effective pitch = pitch of the voice + (value − 50), between 0 and 100. At 50 the pitch of the voice itself is used.

### 3. entonacion

- C constant: `TRS_ENTONACION`.
- Range: from 0 to 100. Initial value: 50.
- Effect: intonation, the range of the pitch movements. It is added to the inflection of the voice itself: effective inflection = inflection of the voice + (value − 50), between 0 and 100. With an effective inflection of 0 the voice is monotone. The result is multiplied by a factor of the language.

### 4. volumen

- C constant: `TRS_VOLUMEN`.
- Range: from 0 to 100. Initial value: 92.
- Effect: overall gain. Up to 92 it follows the scale of the classic synthesizers, so that the same number sounds equally loud: 80 is about 6 decibels below 92, and 50, about 15 below. From 92 to 100 it rises 6 decibels, twice the amplitude. At 0 it is completely silent. At the output there is a soft limiter that prevents clipping.

### 5. cabeza

- C constant: `TRS_CABEZA`.
- Range: from 0 to 100. Initial value: 50.
- Effect: head size. It is added to that of the voice: effective head = head of the voice + (value − 50), between 0 and 100. The difference between the effective head and 50 scales all the formant frequencies: half a percentage point for each point. With a bigger head the formants go down and the voice sounds bigger. With a smaller one, they go up.

### 6. aspereza

- C constant: `TRS_ASPEREZA`.
- Range: from 0 to 100. Initial value: 0.
- Effect: roughness. It is added to the roughness of the voice. It increases diplophonia (alternate glottal periods that are weaker and delayed) and adds cycle-to-cycle irregularity to the period and to the amplitude.

### 7. soplo

- C constant: `TRS_SOPLO`.
- Range: from 0 to 100. Initial value: 0.
- Effect: breathiness. It is added to the breathiness of the voice. It increases the spectral tilt of the source and the aspiration noise that accompanies the voice. If the sum reaches 100, the voice becomes a whisper: voicing is replaced by aspiration.

### 8. brillo

- C constant: `TRS_BRILLO`.
- Range: from 0 to 100. Initial value: 50.
- Effect: brightness. Below 50 it increases the spectral tilt of the source and the voice loses treble. Above 50 it reduces that tilt, if the voice has any, and it also applies a treble boost at the output, proportional to the value, which acts on every voice.

### 9. pausas

- C constant: `TRS_PAUSAS`.
- Range: from 0 to 100. Initial value: 50.
- Effect: it scales all the punctuation pauses. At 50, factor 1. At 100, factor 2. At 0, no pauses.

### 10. claridad

- C constant: `TRS_CLARIDAD`.
- Range: from 0 to 100. Initial value: 50.
- Effect: clarity. It reinforces the consonants. At 100, consonants last 15 percent longer and get louder: 6 decibels for the friction of the fricatives, 10 for the burst of the stops and 3 for nasals and liquids. At 0, they last 15 percent less and drop by up to 6 decibels. Values in between are proportional.

### 11. temblor

- C constant: `TRS_TEMBLOR`.
- Range: from 0 to 100. Initial value: 50.
- Effect: tremor. A slow, deterministic undulation of the pitch. It is added to the tremor of the voice: 50 changes nothing, 100 adds one unit and 0 removes one unit. The result does not go below zero. In the voices with no tremor of their own, the values from 0 to 50 give a completely steady voice.

### 28. tension

- C constant: `TRS_TENSION`.
- Range: from 0 to 100. Initial value: 50.
- Effect: tension of the voice. It changes the open quotient of the glottis: with more tension the glottis is open for less time in each cycle and the voice sounds more pressed. With less, more relaxed.

### 24. enfasis

- C constant: `TRS_ENFASIS`.
- Range: from 0 to 100. Initial value: 50.
- Effect: emphasis. It highlights the stressed syllables. It lengthens or shortens the stressed vowels compared with the others.

### 33. preguntas

- C constant: `TRS_PREGUNTAS`.
- Range: from 0 to 2. Initial value: 2.
- Effect: intonation of questions. At 2, as in Reloq-C: in American English and German the end of every question goes up, and the other languages ask in their own way. At 1, the end of every question goes up in every language. At 0, the original intonation of each language, English and German included: the end goes up in questions answered with yes or no, and down in those that start with a question word and in those that offer a choice.

### 35. transiciones

- C constant: `TRS_TRANSICIONES`.
- Range: 0 or 1. Initial value: 0.
- Effect: transitions, that is, how the voice moves from one set of values to the next. At 0, every value of the vocal tract and of the source is renewed at once every 5 milliseconds and stays still until the next time, as in the classic voices; only the formants take a third of a millisecond to jump, so that they do not click. That is so in Spanish from Spain, Catalan, Galician and Basque; in the other languages they are renewed every millisecond, which is how the reference voice does it. At 1, the values glide without steps.

## Rhythm and pause parameters

### 12. acelerar

- C constant: `TRS_ACELERAR`.
- Range: 0 or 1. Initial value: 0.
- Effect: it adds 60 points to the rate before the multiplier is calculated. At rate 100 the pace reaches about 8.7 times the normal one. The NVDA add-on and the Android app do not use it: their boost multiplies the value of `velocidad` by 1.6.

### 21. pausa_frase

- C constant: `TRS_PAUSA_FRASE`.
- Range: from 0 to 300. Initial value: 50.
- Effect: it scales the pause after a full stop, a question mark and an exclamation mark (397 milliseconds as a base). The factor is the value divided by 50: at 50, 1; at 100, 2; at 300, 6.

### 22. pausa_coma

- C constant: `TRS_PAUSA_COMA`.
- Range: from 0 to 300. Initial value: 50.
- Effect: it scales, with the same factor, the pause after a comma and an ellipsis (147 milliseconds as a base), after a semicolon (247) and after a colon (397).

The base durations are at the normal pace. The actual pause is the base one, multiplied by the factor of the parameter and by that of `pausas`, and divided by the rate multiplier.

## Sound parameters

### 17. frecuencia_muestreo

- C constant: `TRS_FRECUENCIA_MUESTREO`.
- Range: from 8000 to 48000. Initial value: 22050.
- Effect: sample rate of the sound that is delivered. The accepted ones are 8000, 11025, 16000, 22050, 24000, 32000, 44100 and 48000 Hz. If another one is requested, the nearest accepted one is used. The internal synthesis is always at 11025 Hz. From 16000 Hz up the voice gains about 4 decibels between 3 and 5 kHz, and fricatives gain air above 5.5 kHz, as in Eloquence 6.1. Between 22050 and 48000 Hz there is hardly any difference.

### 29. agudos_clasicos

- C constant: `TRS_AGUDOS_CLASICOS`.
- Range: 0 or 1. Initial value: 0.
- Effect: it replaces the sinc filter of the sample rate conversion with a repetition of samples. It lets the high-frequency images of the signal through and gives a brighter, grainier sound. It has no effect if the output rate is 11025 Hz.

### 31. agudos_extendidos

- C constant: `TRS_AGUDOS_EXTENDIDOS`.
- Range: from 0 to 100. Initial value: 0.
- Effect: extended treble. It adds high frequencies that the classic voice does not have. It boosts the voice above about 3 kHz, by up to 3 decibels, and strengthens the noise of fricatives and bursts and extends it up to about 9500 Hz. That second part needs an output rate of 16000 Hz or more. At 0, from 16000 Hz up the voice already has the presence and the air that Eloquence 6.1 has at those rates.

### 32. graves

- C constant: `TRS_GRAVES`.
- Range: from 0 to 100. Initial value: 50.
- Effect: bass. Low-frequency filter below about 260 Hz. At 50 it does nothing. At 0 it removes up to 10 decibels and at 100 it adds up to 6.

## Text reading parameters

### 13. puntuacion

- C constant: `TRS_PUNTUACION`.
- Range: from 0 to 3. Initial value: 1.
- Effect: punctuation level. 0 none, 1 some, 2 most, 3 all. The list of signs of each level is in the [User manual](manual.md#punctuation-levels).

### 14. emojis

- C constant: `TRS_EMOJIS`.
- Range: 0 or 1. Initial value: 1.
- Effect: it says the name of the emojis. At 0 they are skipped.

### 20. tonos_piel

- C constant: `TRS_TONOS_PIEL`.
- Range: 0 or 1. Initial value: 1.
- Effect: it says the skin tone of the emojis that have one.

### 23. repeticiones

- C constant: `TRS_REPETICIONES`.
- Range: 0 or 1. Initial value: 1.
- Effect: it groups repeated symbols and emojis: it says the name once, the number and the word "veces" (times).

### 15. numeros

- C constant: `TRS_NUMEROS`.
- Range: from 0 to 2. Initial value: 0.
- Effect: reading mode for whole numbers. 0 as quantities, 1 digit by digit, 2 in pairs. In the pairs mode, if the number of digits is odd the first one goes alone.

### 34. cifras_desde

- C constant: `TRS_CIFRAS_DESDE`.
- Range: from 0 to 20. Initial value: 0.
- Effect: digits from. Numbers with this many digits or more are read digit by digit, even if `numeros` is 0. At 0, never. It does not affect numbers written with thousands separators.

### 18. abreviaturas

- C constant: `TRS_ABREVIATURAS`.
- Range: from 0 to 2. Initial value: 1.
- Effect: how much of what is written in short form is said in full.
    - At 0, exactly as written: abbreviations, units, dates, times and Roman numerals are not expanded.
    - At 1, like the classic voice: everyday things are said in full ("km", "Dr.", dates, times, months, weekdays and Roman numerals) and technical things are spelled ("GB", "MHz", "W", "USD", "Ctrl", "RRHH").
    - At 2, everything in full: also technical units, currency codes, the names of keys, some acronyms and single-letter days, such as "L-V".

### 27. siglas

- C constant: `TRS_SIGLAS`.
- Range: 0 or 1. Initial value: 1.
- Effect: it spells the words in capital letters that the language considers unpronounceable.

### 30. extranjerismos

- C constant: `TRS_EXTRANJERISMOS`.
- Range: 0 or 1. Initial value: 1.
- Effect: it reads about 650 common English words and brands ("YouTube", "software", "online") as people say them in each language. With 0 they are read with the spelling rules of the language. It does not affect English. In the Spanish of Spain it also decides the "sh" of "share" or "sushi": with the setting on it has the English sound, and with it off it sounds like an "s".

## Spelling parameters

### 36. velocidad_deletreo

- C constant: `TRS_VELOCIDAD_DELETREO`.
- Range: from 25 to 200. Initial value: 100.
- Effect: spelling rate. The rate of single letters and of spelling, as a percentage of the reading rate. At 50, letters last twice as long. It does not change ordinary reading.

### 19. deletreo_fonetico

- C constant: `TRS_DELETREO_FONETICO`.
- Range: 0 or 1. Initial value: 0.
- Effect: while spelling, it uses an alphabet of words ("alfa", "bravo", "charlie") instead of the letter names.

### 26. decir_mayuscula

- C constant: `TRS_DECIR_MAYUSCULA`.
- Range: 0 or 1. Initial value: 0.
- Effect: while spelling, it says the word "mayúscula" (capital), in the corresponding language, before each capital letter.

### 16. mayusculas_tono

- C constant: `TRS_MAYUSCULAS_TONO`.
- Range: from 0 to 100. Initial value: 0.
- Effect: while spelling, it raises the pitch of capital letters by that percentage.

## Summary list

The same information, in the order of the identifiers, for quick reference. Each line gives the identifier, the key, the range and the initial value.

- 1, `velocidad`, from 0 to 250, initial 50.
- 2, `tono`, from 0 to 100, initial 50.
- 3, `entonacion`, from 0 to 100, initial 50.
- 4, `volumen`, from 0 to 100, initial 92.
- 5, `cabeza`, from 0 to 100, initial 50.
- 6, `aspereza`, from 0 to 100, initial 0.
- 7, `soplo`, from 0 to 100, initial 0.
- 8, `brillo`, from 0 to 100, initial 50.
- 9, `pausas`, from 0 to 100, initial 50.
- 10, `claridad`, from 0 to 100, initial 50.
- 11, `temblor`, from 0 to 100, initial 50.
- 12, `acelerar`, from 0 to 1, initial 0.
- 13, `puntuacion`, from 0 to 3, initial 1.
- 14, `emojis`, from 0 to 1, initial 1.
- 15, `numeros`, from 0 to 2, initial 0.
- 16, `mayusculas_tono`, from 0 to 100, initial 0.
- 17, `frecuencia_muestreo`, from 8000 to 48000, initial 22050.
- 18, `abreviaturas`, from 0 to 2, initial 1.
- 19, `deletreo_fonetico`, from 0 to 1, initial 0.
- 20, `tonos_piel`, from 0 to 1, initial 1.
- 21, `pausa_frase`, from 0 to 300, initial 50.
- 22, `pausa_coma`, from 0 to 300, initial 50.
- 23, `repeticiones`, from 0 to 1, initial 1.
- 24, `enfasis`, from 0 to 100, initial 50.
- 26, `decir_mayuscula`, from 0 to 1, initial 0.
- 27, `siglas`, from 0 to 1, initial 1.
- 28, `tension`, from 0 to 100, initial 50.
- 29, `agudos_clasicos`, from 0 to 1, initial 0.
- 30, `extranjerismos`, from 0 to 1, initial 1.
- 31, `agudos_extendidos`, from 0 to 100, initial 0.
- 32, `graves`, from 0 to 100, initial 50.
- 33, `preguntas`, from 0 to 2, initial 2.
- 34, `cifras_desde`, from 0 to 20, initial 0.
- 35, `transiciones`, from 0 to 1, initial 0.
- 36, `velocidad_deletreo`, from 25 to 200, initial 100.

## Settings that are not numeric parameters

Besides the parameters, the configuration of the engine has:

- The voice, which is chosen by its identifier.
- The language, which is chosen by its code.
- The user's pronunciation dictionary.
- The character mode, which spells the whole text.

In the C interface each one has its own function. See [C interface](api_c.md).

## Voices

Each voice is a set of fixed traits of the speaker, on the same scale from 0 to 100 as the parameters. The user's parameters are combined with them.

The traits are:

- Vocal tract: a man's, a woman's or a child's. It decides how the formants are transformed and the starting open quotient of the glottis.
- Head: head size. 50 is the normal one. More is a deeper voice.
- Pitch: base pitch. The value 65 corresponds to about 118 Hz and 81, to about 205 Hz.
- Inflection: range of the intonation. 0 is a monotone voice.
- Roughness: creaky voice.
- Breathiness: veiled voice. 100 is a whisper.
- Tremor: slow undulation of the pitch, from 0 to 1.

### tiresias

- Name: Tiresias. It is the default voice.
- Description: adult man, clear and firm voice.
- Man's tract, head 50, pitch 65, inflection 30, roughness 0, breathiness 0, tremor 0.

### manto

- Name: Manto.
- Description: adult woman.
- Woman's tract, head 50, pitch 81, inflection 30, roughness 0, breathiness 50, tremor 0.

### icaro

- Name: Ícaro.
- Description: child.
- Child's tract, head 22, pitch 93, inflection 35, roughness 0, breathiness 0, tremor 0.

### atlas

- Name: Atlas.
- Description: man with a low, deep voice.
- Man's tract, head 86, pitch 56, inflection 47, roughness 0, breathiness 0, tremor 0.

### orfeo

- Name: Orfeo.
- Description: young man, slightly higher.
- Man's tract, head 50, pitch 69, inflection 34, roughness 0, breathiness 0, tremor 0.

### dafne

- Name: Dafne.
- Description: young woman, soft voice.
- Woman's tract, head 56, pitch 89, inflection 35, roughness 0, breathiness 40, tremor 0.

### hecuba

- Name: Hécuba.
- Description: elderly woman.
- Woman's tract, head 45, pitch 68, inflection 30, roughness 3, breathiness 40, tremor 0.

### nestor

- Name: Néstor.
- Description: elderly man, creaky voice.
- Man's tract, head 30, pitch 61, inflection 44, roughness 18, breathiness 20, tremor 0.

### eco

- Name: Eco.
- Description: whispered voice, without voicing.
- Man's tract, head 46, pitch 65, inflection 30, roughness 0, breathiness 100, tremor 0.

### talos

- Name: Talos.
- Description: monotone voice with a fixed pitch, robot style.
- Man's tract, head 55, pitch 62, inflection 0, roughness 0, breathiness 0, tremor 0.

## How the voice and the parameters combine

- Effective head: that of the voice plus the `cabeza` parameter minus 50, between 0 and 100.
- Effective pitch: that of the voice plus the `tono` parameter minus 50, between 0 and 100.
- Effective breathiness: that of the voice plus the `soplo` parameter, with a maximum of 100.
- Effective roughness: that of the voice plus the `aspereza` parameter, with a maximum of 100.
- Effective tremor: that of the voice plus the difference between the `temblor` parameter and 50, divided by 50, between 0 and 2.
- Effective inflection: that of the voice plus the `entonacion` parameter minus 50, between 0 and 100. The range of the intonation is that inflection divided by 30 and multiplied by the language factor.

That is why, for example, the Eco voice whispers with any value of the `soplo` parameter, and the Talos voice is monotone as long as `entonacion` does not go above 50.

As the sums are exact, a program can offer absolute values, as the NVDA add-on and the Android app do: for the effective pitch to be 65 with a voice whose pitch is 81, it sets `tono` to 50 + 65 − 81 = 34. The traits of each voice are read with the `trs_voz_rasgo` function of the [C interface](api_c.md).

To add a new voice, see [Architecture](arquitectura.md#how-voices-are-added).
