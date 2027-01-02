# Registro de cambios

Todos los cambios importantes de Tiresias TTS se anotan en este fichero. La versión más reciente va primero. Cada versión está en español y, a continuación, en inglés.

English: every version below has an English section after the Spanish one.

Los números de versión tienen tres partes: mayor, menor y revisión. Los cambios de pronunciación se anotan siempre, aunque sean correcciones, porque quien usa un lector de pantalla aprende cómo suena cada palabra y nota cualquier cambio.

## 1.3.9 - 2027-01-02

Complemento de NVDA: esperas más prudentes al buscar actualizaciones.

### Español

- Complemento de NVDA: si falla una búsqueda automática de versiones o de idiomas, la espera hasta el intento siguiente se guarda y ya no se pierde al reiniciar NVDA ni al quitar y volver a poner la opción. Con cada fallo seguido se dobla, de una hora hasta un día. Si lo publicado no es válido, se espera un día.
- Complemento de NVDA: si GitHub limita las consultas, las búsquedas automáticas esperan lo que pida, entre una hora y un día. La búsqueda hecha con el botón no espera nunca, y ahora dice que el motivo es ese límite y no la conexión.
- Complemento de NVDA: una fecha dañada o un cambio de la hora del equipo ya no pueden parar ni repetir las búsquedas automáticas.
- En Android, SAPI 5, Linux y Mac no cambia nada respecto a la 1.3.8.

### English

NVDA add-on: more careful waits when checking for updates.

- NVDA add-on: if an automatic check for versions or languages fails, the wait until the next attempt is saved, and is no longer lost when NVDA restarts or when the option is cleared and checked again. It doubles with each failure in a row, from one hour up to one day. If what is published is not valid, it waits one day.
- NVDA add-on: if GitHub limits the requests, the automatic checks wait as long as it asks, between one hour and one day. A check made with the button never waits, and now says that the reason is that limit and not the connection.
- NVDA add-on: a damaged date or a change of the computer's clock can no longer stop or repeat the automatic checks.
- Nothing changes on Android, SAPI 5, Linux and Mac since 1.3.8.

## 1.3.8 - 2027-01-02

La «sh» inglesa vuelve al español de España, y se puede quitar.

### Español

- Español de España: la «sh» de «share», «show» o «sushi» vuelve a decirse con el sonido inglés, como antes de la 1.3.7. Quien la prefiera como una «s», igual que en Reloq-C, tiene que quitar la marca de «Leer las palabras inglesas y las marcas como se dicen». En las demás variantes se dice siempre con el sonido inglés.
- «Audible» se lee como la palabra española, y no «ódibol» como la marca.
- Quien tenga la 1.3.6 o una anterior en NVDA o en SAPI 5 tiene que instalar esta a mano, por el cambio de clave de la 1.3.7. Desde la 1.3.7 llega con el actualizador.

### English

The English "sh" is back in the Spanish of Spain, and it can be turned off.

- Spanish of Spain: the "sh" of "share", "show" or "sushi" has the English sound again, as before 1.3.7. Anyone who prefers it as an "s", as in Reloq-C, has to clear "Read English words and brands as people say them". The other Spanish variants always keep the English sound.
- Spanish: "audible" is read as the Spanish word, and no longer as the brand name.
- Anyone on 1.3.6 or earlier on NVDA or SAPI 5 has to install this one by hand, because of the key change in 1.3.7. From 1.3.7 it comes from the updater.

## 1.3.7 - 2027-01-01

En NVDA y en SAPI 5 hay que instalarla a mano, una sola vez. Además, palabras inglesas en español.

### Español

- Complemento de NVDA y voces SAPI 5: esta versión hay que descargarla e instalarla a mano, encima de la anterior, una sola vez. Cambia la clave con la que se firman las actualizaciones, y las versiones anteriores no la reconocen: dirán que la firma no es válida. Las siguientes volverán a llegar desde el actualizador. En Android no cambia nada.
- Español de España: la «sh» de «share», «show», «flash» o «sushi» se dice como una «s», igual que en Reloq-C. En las demás variantes sigue con el sonido inglés.
- «Camping», «parking», «marketing» y las demás palabras acabadas en «-ng» ya no llevan el acento al final ni se les oye la «g»: «cámpin», «párkin», «márketin».
- «Samurai», «Dubai», «Shanghai» y las demás acabadas en «ai», «ei» u «oi» sin tilde llevan el acento al final.

### English

On NVDA and SAPI 5 it must be installed by hand, just once. Besides, English words in Spanish.

- NVDA add-on and SAPI 5 voices: this version must be downloaded and installed by hand, over the previous one, just once. The key that signs the updates changes, and earlier versions do not recognise it: they will say that the signature is not valid. The following ones will come from the updater again. Nothing changes on Android.
- Spanish of Spain: the "sh" of "share", "show", "flash" or "sushi" is said as an "s", as in Reloq-C. The other Spanish variants keep the English sound.
- Spanish: "camping", "parking", "marketing" and other words ending in "-ng" are no longer stressed at the end, and their "g" is silent.
- Spanish: "samurai", "Dubai", "Shanghai" and other words ending in "ai", "ei" or "oi" without an accent mark are stressed at the end.

## 1.3.6 - 2026-12-30

Letras y palabras pequeñas sueltas, y el tono de las frases que acaban en ellas.

### Español

- Complemento de NVDA: al escribir por palabras, la «y» suelta ya no se dice «i griega», sino como en «pan y vino», igual que en IBMTTS. Lo mismo con las palabras de una letra en catalán, gallego, italiano y portugués. Al moverse por caracteres se sigue diciendo su nombre.
- «Los puritanos de todo y los»: cuando la frase termina en la misma palabra pequeña, la primera ya no se lleva el acento de la que va detrás. Mejora en español, francés, inglés e italiano.
- Español: «la», «las», «una», «unos» y «unas» llevan acento cuando la frase o el renglón acaba en ellas, como en Reloq-C.
- Una letra o un número que se dice solo, como la «a» al escribir por palabras, ya no sube de tono: baja como en IBMTTS.

### English

Single letters and small words, and the pitch of phrases that end in them.

- NVDA add-on: when typed words are spoken, a Spanish "y" on its own is no longer read as "i griega" but as in "pan y vino", as in IBMTTS. The same goes for one-letter words in Catalan, Galician, Italian and Portuguese. Moving by character still says the name of the letter.
- Spanish "Los puritanos de todo y los": when the phrase ends in the same small word, the first one no longer takes the stress of the word after it. Improved in Spanish, French, English and Italian.
- Spanish: "la", "las", "una", "unos" and "unas" are stressed when the phrase or the line ends in them, as in Reloq-C.
- A letter or number said on its own, such as "a" when typed words are spoken, no longer rises in pitch: it falls, as in IBMTTS.

## 1.3.5 - 2026-12-30

El tono de las palabras sueltas en español.

### Español

- Las palabras que se dicen solas suben de tono en la sílaba acentuada, como en Reloq-C. En algunas, como «azúcar», «fácil», «montañas» o «trabajé», faltaba esa subida o el tono bajaba demasiado pronto.
- Los adverbios en «-mente» dichos solos, como «realmente» o «lentamente», suben de tono dos veces, la primera más alto, como en Reloq-C. Sonaban planos.

### English

The pitch of single words in Spanish.

- Words said on their own rise in pitch on the stressed syllable, as in Reloq-C. In some, such as "azúcar", "fácil", "montañas" or "trabajé", that rise was missing or the pitch fell too soon.
- Adverbs ending in "-mente" said on their own, such as "realmente" or "lentamente", rise in pitch twice, the first time higher, as in Reloq-C. They sounded flat.

## 1.3.4 - 2026-12-30

Correcciones de la voz en español, casi todas pedidas por quienes usan Tiresias.

### Español

- La última vocal de los apellidos y palabras acabados en «r» o «l», como «Alcántar», «Héctor», «dólar» o «túnel», dura lo que en Reloq-C, en España y en América, con cualquier signo detrás. En «Alcántar» duraba la mitad y el final sonaba cortado.
- La «d» final tras «l» o «n», como en «build», «gold» o «stand», se apaga suave como la de «verdad». En el español de España acababa en una explosión con aire que la hacía sonar a «p».
- Las palabras de una sílaba dichas solas, como «build», «web», «red», «test», «plan» o «club», duran lo que en Reloq-C, en España y en América. Dentro de una frase no cambia nada.
- En español, gallego, euskera y catalán, la «p», la «t» y la «k» conservan su explosión a cualquier velocidad, como en Reloq-C. Con la voz rápida se perdía la del principio: «tiene» sonaba a «iene», y la letra «t», a «e».
- Las letras y las palabras de una sílaba acabadas en vocal que se dicen solas, como «e», «te», «ya», «tú» o «hoy», suben y bajan de tono como en Reloq-C. En el español de América salían planas, y las vocales, muy graves.

### English

Fixes to the Spanish voice, most of them requested by those who use Tiresias.

- The last vowel of names and words ending in "r" or "l", such as "Alcántar", "Héctor", "dólar" or "túnel", lasts as long as in Reloq-C, in Spain and in America, whatever sign follows. In "Alcántar" it lasted half as long and the ending sounded cut off.
- The final "d" after "l" or "n", as in "build", "gold" or "stand", fades out softly like the one in "verdad". In the Spanish of Spain it ended in a breathy burst that made it sound like a "p".
- One-syllable words said on their own, such as "build", "web", "red", "test", "plan" or "club", last as long as in Reloq-C, in Spain and in America. Nothing changes inside a sentence.
- In Spanish, Galician, Basque and Catalan, "p", "t" and "k" keep their burst at any speed, as in Reloq-C. With fast speech the initial one was lost: "tiene" sounded like "iene", and the letter "t" like "e".
- Letters and one-syllable words ending in a vowel said on their own, such as "e", "te", "ya", "tú" or "hoy", rise and fall in pitch as in Reloq-C. In the Spanish of America they came out flat, and the vowels very low.

## 1.3.3 - 2026-12-29

Las voces SAPI 5 y la aplicación de Android se actualizan desde el propio programa, como ya hacía el complemento de NVDA. Quien tenga una versión anterior de cualquiera de las dos debe descargar esta a mano; las siguientes ya le avisarán. Además, varias palabras en español suenan como en Reloq-C.

### Español

- «wxPython», escrito de cualquier manera, se lee como una sola palabra, y «python» se lee como se escribe, «píton».
- El signo de «__init__» o «mi_variable» se llama «guion subrayado» y no «guion bajo».
- La hache muda del final ya no se lleva el acento: «Sarah» suena «sára» y no «sará»; igual «Noah», «Deborah» o «Hannah».
- La «t», la «k» y la «p» finales, como en «init», «robot» o «clic», se sueltan con un soplo más flojo. También en catalán, gallego y euskera.

### Aplicación de Android

- Botón «Actualizaciones» en la pantalla principal: busca en GitHub si hay una versión nueva, dice qué cambia, la descarga con su progreso y abre el instalador de Android. Si se corta la conexión, sigue donde estaba.
- Al abrir la app también busca, como mucho cada seis horas. Se puede desactivar, y se puede omitir una versión.
- Antes de instalar comprueba que el fichero es el publicado y que lleva la misma firma que la app instalada.
- Por eso la app pide ahora dos permisos: Internet e instalar aplicaciones. La voz sigue funcionando sin conexión, y no se envía ningún dato de la persona.

### Voces SAPI 5 para Windows

- Botón «Buscar actualizaciones» y casilla «Buscar al abrir esta ventana» en la pestaña Voces de los ajustes. Descarga el instalador, comprueba la firma del autor y lo abre. Conserva los ajustes y las voces elegidas.

### Limitaciones conocidas

- Linux y macOS no tienen actualizador: se instala el paquete nuevo encima.
- Las demás son las mismas que en la 1.3.0.

---

## 1.3.3 - 2026-12-29 (English)

The SAPI 5 voices and the Android app are updated from the program itself, as the NVDA add-on already did. Those who have an earlier version of either of them must download this one by hand; the following ones will be offered. Besides, several Spanish words sound as in Reloq-C.

### Spanish

- "wxPython", however it is written, is read as a single word, and "python" is read as it is spelt, "píton".
- The sign in "__init__" or "mi_variable" is called "guion subrayado" instead of "guion bajo".
- A silent "h" at the end no longer moves the stress: "Sarah" sounds "sára" and not "sará"; the same with "Noah", "Deborah" or "Hannah".
- Final "t", "k" and "p", as in "init", "robot" or "clic", are released with a softer breath. Also in Catalan, Galician and Basque.

### Android app

- "Updates" button on the main screen: it looks on GitHub for a new version, says what changes, downloads it showing the progress and opens the Android installer. If the connection drops, it continues where it was.
- It also looks when the app opens, every six hours at most. This can be turned off, and a version can be skipped.
- Before installing, it checks that the file is the published one and that it has the same signature as the installed app.
- That is why the app now asks for two permissions: Internet and installing apps. The voice still works offline, and no personal data is sent.

### SAPI 5 voices for Windows

- "Check for updates" button and "Check when this window opens" check box in the Voices tab of the settings. It downloads the installer, checks the signature of the author and opens it. It keeps the settings and the chosen voices.

### Known limitations

- Linux and macOS have no updater: the new package is installed on top.
- The others are the same as in 1.3.0.

---

## 1.3.2 - 2026-12-29

Dos correcciones pedidas por quienes usan Tiresias.

### Voz

- Español, gallego y las demás lenguas con ese sonido: la jota tras ene («Ángel», «monja», «naranja», «en general», «urgente») empezaba casi muda y parecía una «k». Ahora entra de golpe, como en Reloq-C.
- El mismo arreglo hace más claras otras consonantes con soplo cuando no van detrás de otra igual, sobre todo al empezar palabra: «jueves» o «gerente» en español, «false» en inglés, «schafft» en alemán, «fondation» en francés. Lo que se aparta de Reloq-C el comienzo del soplo baja en los once idiomas medidos; en francés, de 3,14 a 1,78 decibelios, y en alemán, de 2,92 a 1,76.

### Aplicación de Android

- La variante elegida en la app se usa siempre que se lea ese idioma, también con TalkBack. Antes, con el teléfono en español de México y «Español (España)» elegido en la app, TalkBack seguía hablando con la de México. Los textos en otros idiomas se leen en el suyo, y una voz con nombre elegida en TalkBack («es-MX-atlas») se respeta.

### Limitaciones conocidas

- Son las mismas que en la 1.3.0.

---

## 1.3.2 - 2026-12-29 (English)

Two fixes requested by those who use Tiresias.

### Voice

- Spanish, Galician and the other languages with that sound: "j" after "n" ("Ángel", "monja", "naranja", "en general", "urgente") started almost silent and resembled a "k". Now it starts at once, as in Reloq-C.
- The same fix makes other breathy consonants clearer when they do not follow another one, above all at the start of a word: "jueves" or "gerente" in Spanish, "false" in English, "schafft" in German, "fondation" in French. The deviation from Reloq-C at the start of the breath is lower in the eleven languages measured; in French, from 3.14 to 1.78 decibels, and in German, from 2.92 to 1.76.

### Android app

- The variant chosen in the app is used whenever that language is read, also with TalkBack. Before, with the phone in Mexican Spanish and "Spanish (Spain)" chosen in the app, TalkBack kept speaking with the Mexican one. Texts in other languages are read in their own, and a voice with a name chosen in TalkBack ("es-MX-atlas") is respected.

### Known limitations

- They are the same as in 1.3.0.

---

## 1.3.1 - 2026-12-29

Correcciones pedidas por quienes han probado la 1.3.0. Cambia cómo se leen algunas palabras en español, gallego, euskera, catalán, francés y portugués.

### Lectura y pronunciación

- Palabras con mayúscula y sin su tilde: «Angel» se lee como «Ángel», igual que en Reloq-C, y también «Ultimo», «Africa» o «Area». Además, como nombres, «Martinez», «Jose» o «Maria». Lo mismo en francés («Etre», «Eglise», «Etude»), portugués («Ultimo»), catalán («Avia») y gallego. Solo se corrigen palabras que sin la tilde no son otra: «Este» sigue igual. «angel», «angela» y «angeles» se corrigen también en minúscula.
- Español: la «Y» y las demás conjunciones con mayúscula en medio de un texto se leen como conjunción y no como letra, como en Reloq-C: «Y así. . Y este es un ejemplo». «Pulse Y» y «la letra Y» siguen diciendo el nombre de la letra. En inglés pasa lo mismo con «A» tras un punto suelto.
- Gallego: la elle suena como en castellano, con yeísmo, y no lateral. La equis de «xente» o «traxe» suena como la «sh» inglesa; antes era tan corta que parecía una che.
- Euskera: la equis suena también como la «sh» inglesa.
- Palabras cortas en mayúsculas que se deletreaban y ahora se leen: casi trescientas en catalán («TOTS», «DELS», «ULLS») y algunas en español («TEST», «GOLF», «SHOW»), francés («FILM»), italiano, portugués («LHES») y gallego («LLES»).

### Complemento de NVDA

- Pestaña nueva, «Anillo de opciones», en la categoría «Tiresias TTS»: se elige qué ajustes de la voz se recorren con NVDA+Control+flechas.

### Limitaciones conocidas

- Son las mismas que en la 1.3.0. Los cambios se han comprobado con pruebas automáticas y con medidas, no de oído.

---

## 1.3.1 - 2026-12-29 (English)

Fixes requested by those who have tried 1.3.0. Some words are read differently in Spanish, Galician, Basque, Catalan, French and Portuguese.

### Reading and pronunciation

- Words with a capital and without their accent: "Angel" is read as "Ángel", as in Reloq-C, and also "Ultimo", "Africa" or "Area". Names too: "Martinez", "Jose" or "Maria". The same in French ("Etre", "Eglise", "Etude"), Portuguese ("Ultimo"), Catalan ("Avia") and Galician. Only words that are not another word without the accent are corrected: "Este" does not change. "angel", "angela" and "angeles" are also corrected in lower case.
- Spanish: "Y" and the other conjunctions with a capital in the middle of a text are read as a conjunction and not as a letter, as in Reloq-C: "Y así. . Y este es un ejemplo". "Pulse Y" and "la letra Y" still say the name of the letter. In English the same happens with "A" after a lone dot.
- Galician: "ll" sounds as in Spanish, with yeísmo, and not lateral. The "x" of "xente" or "traxe" sounds like the English "sh"; before, it was so short that it resembled "ch".
- Basque: "x" also sounds like the English "sh".
- Short words in capitals that were spelled and are now read: almost three hundred in Catalan ("TOTS", "DELS", "ULLS") and some in Spanish ("TEST", "GOLF", "SHOW"), French ("FILM"), Italian, Portuguese ("LHES") and Galician ("LLES").

### NVDA add-on

- New tab, "Settings ring", in the "Tiresias TTS" category: choose which settings of the voice you go through with NVDA+Control+arrows.

### Known limitations

- They are the same as in 1.3.0. The changes have been checked with automatic tests and measurements, not by ear.

---

## 1.3.0 - 2026-12-29

La melodía se acerca más a la de Reloq-C en los idiomas que más se apartaban, y cambian las letras sueltas, varias voces, el gallego y el euskera. Los ajustes son los mismos que en la 1.2.0. Es la primera versión que se publica y la primera con voces para todo Windows, para Linux y para Mac.

### Plataformas nuevas

- Voces SAPI 5 para Windows, de 64 y 32 bits, para JAWS y los demás programas, con instalador y un programa de ajustes accesible. Véase [Voces SAPI 5](docs/es/windows_sapi.md).
- Módulo para Speech Dispatcher, el servicio de voz de Linux que usa Orca, para PC y ARM de 64 bits, en paquetes .deb y .tar.gz. Véase [Linux](docs/es/linux.md).
- App para macOS 13 o posterior, con las voces para VoiceOver y una ventana de ajustes. Véase [Mac](docs/es/macos.md).

### Aplicación de Android

- Ofrece ya los ajustes de la 1.2.0: lectura del texto, carácter del sonido, números largos cifra a cifra, pausas en milisegundos, velocidad del deletreo y entonación de las preguntas en una lista.
- Se retiran los dos avisos de mayúsculas, que ya da TalkBack, y los ajustes de temblor, siglas y duración de todas las pausas.
- Los ajustes, los perfiles y las copias de seguridad anteriores se convierten solos.

### Voz

- Melodía más cercana a la de Reloq-C. Diferencia media en frases que no se usaron para aprender: inglés británico, de 0,53 a 0,45 semitonos; francés de Canadá, de 0,56 a 0,49; catalán, de 0,53 a 0,48; francés, de 0,54 a 0,46; inglés de Estados Unidos, de 0,41 a 0,39.
- Inglés, francés, francés de Canadá y alemán: se ha vuelto a aprender qué palabras pequeñas llevan fuerza y cuáles se dicen de pasada, esta vez de Reloq-C y con miles de frases cortas de las que más se oyen, como «How are you?», «This is it» o «Pas encore». De las frases que no se usaron para aprender, se leen igual que en Reloq-C 98,2 de cada cien en inglés de Estados Unidos (antes, 88,4); 99,0 en inglés británico (86,8), y 96,3 en francés de Canadá (90,4).
- Una palabra pequeña dicha sola, como al leer palabra a palabra, lleva siempre la vocal entera: «them», «was», «an», «según», «jusqu'où».
- Letras sueltas, siglas y signos: su duración se aparta menos de la de Reloq-C. Portugués de Brasil, de 2,76 a 1,44 milisegundos de media por sonido; francés de Canadá, de 3,93 a 1,78.
- Las voces Ícaro, Dafne, Manto, Hécuba y Néstor tienen un reparto de graves y agudos más parecido al de Reloq-C. A 11 025 Hz, la diferencia media por banda baja en Ícaro de 2,0 a 1,3 decibelios; en Dafne, de 1,0 a 0,5; en Manto y Néstor, de 0,6 a 0,4. Tiresias, Atlas y Orfeo no cambian.
- Gallego y euskera: el tono sube en la sílaba acentuada, como en las grabaciones de hablantes nativos, y no en la siguiente, como en español.
- Las duraciones de los idiomas con cambios se han vuelto a aprender.

### Limitaciones conocidas

- La aplicación de Android no se ha probado en un teléfono, la app de Mac no se ha probado con VoiceOver, las voces SAPI 5 no se han probado con JAWS y el módulo de Linux no se ha probado con Orca.
- La app de Mac no lleva firma de Apple: macOS puede no ofrecer sus voces.
- El complemento se ha comprobado con pruebas automáticas, fuera de NVDA. Ningún grupo de oyentes ha valorado los cambios.

---

## 1.3.0 - 2026-12-29 (English)

The melody is closer to that of Reloq-C in the languages that deviated most, and there are changes in single letters, several voices, Galician and Basque. The settings are the same as in 1.2.0. It is the first published version and the first with voices for the whole of Windows, for Linux and for the Mac.

### New platforms

- SAPI 5 voices for Windows, 64 and 32 bits, for JAWS and other programs, with an installer and an accessible settings program. See [SAPI 5 voices](docs/en/windows_sapi.md).
- Module for Speech Dispatcher, the Linux speech service used by Orca, for 64-bit PC and ARM, as .deb and .tar.gz packages. See [Linux](docs/en/linux.md).
- App for macOS 13 or later, with the voices for VoiceOver and a settings window. See [Mac](docs/en/macos.md).

### Android app

- It now offers the settings of 1.2.0: text reading, sound character, long numbers digit by digit, pauses in milliseconds, spelling rate and question intonation as a list.
- The two capital letter notices, which TalkBack already gives, and the settings for tremor, abbreviations and length of all pauses are removed.
- Earlier settings, profiles and backups are converted by themselves.

### Voice

- Melody closer to that of Reloq-C. Mean difference in sentences that were not used for learning: British English, from 0.53 to 0.45 semitones; Canadian French, from 0.56 to 0.49; Catalan, from 0.53 to 0.48; French, from 0.54 to 0.46; American English, from 0.41 to 0.39.
- English, French, Canadian French and German: which small words are strong and which are said in passing has been learned again, this time from Reloq-C and with thousands of the short sentences heard most often, such as "How are you?", "This is it" or "Pas encore". Of the sentences that were not used for learning, 98.2 in every hundred are read as in Reloq-C in American English (before, 88.4); 99.0 in British English (86.8), and 96.3 in Canadian French (90.4).
- A small word said alone, as when reading word by word, always has its full vowel: "them", "was", "an", "según", "jusqu'où".
- Single letters, abbreviations and signs: their duration deviates less from that of Reloq-C. Brazilian Portuguese, from 2.76 to 1.44 milliseconds on average per sound; Canadian French, from 3.93 to 1.78.
- The voices Ícaro, Dafne, Manto, Hécuba and Néstor have a balance of bass and treble more like that of Reloq-C. At 11,025 Hz, the mean difference per band falls in Ícaro from 2.0 to 1.3 decibels; in Dafne, from 1.0 to 0.5; in Manto and Néstor, from 0.6 to 0.4. Tiresias, Atlas and Orfeo do not change.
- Galician and Basque: the pitch rises in the stressed syllable, as in the recordings of native speakers, and not in the next one, as in Spanish.
- The durations of the languages with changes have been learned again.

### Known limitations

- The Android app has not been tested on a phone, the Mac app has not been tested with VoiceOver, the SAPI 5 voices have not been tested with JAWS and the Linux module has not been tested with Orca.
- The Mac app has no Apple signature: macOS may not offer its voices.
- The add-on has been checked with automatic tests, outside NVDA. No group of listeners has assessed the changes.

---

## 1.2.0 - 2026-12-29

Menos opciones y más claras, la posibilidad de oír exactamente lo que está escrito y una melodía más cercana a la de Reloq-C.

### Voz

- La melodía de seis idiomas se acerca más a la de Reloq-C. Diferencia media en frases que no se usaron para aprender: inglés británico, de 0,62 a 0,53 semitonos; francés, de 0,60 a 0,54; francés de Canadá, de 0,63 a 0,56; portugués de Brasil, de 0,52 a 0,42; inglés de Estados Unidos, de 0,44 a 0,41; alemán, de 0,30 a 0,26. Qué palabras destacan lo deciden ahora varios árboles por mayoría, que fallan menos que uno solo.
- Inglés británico: las preguntas de sí o no suben al final y las que empiezan por palabra interrogativa bajan, como en Reloq-C. Antes se trataban como las de Estados Unidos, donde suben todas, y algunas de sí o no acababan bajando.
- «Suben todas», en «Entonación de las preguntas», sube también en inglés británico y en finés, y en las preguntas que dan a elegir. Antes ahí no hacía nada.
- Las duraciones de esos seis idiomas se han vuelto a aprender con la melodía nueva.
- La «y» rioplatense («yo», «calle») tiene su propia duración.

### Ajustes

- «Lectura del texto» (`abreviaturas`) tiene tres valores. Tal como está escrito: «5 km» es «cinco ka eme». Como Eloquence, el valor de fábrica: «5 km» son cinco kilómetros y «Dr.», doctor, pero «1 GB» es «uno ge be» y «Ctrl» se deletrea. Todo desarrollado: «1 GB» es «un gigabyte»; «10 USD», «diez dólares».
- Las pausas de frase y de coma llegan a seis veces la natural.
- Parámetro nuevo, `velocidad_deletreo`: la velocidad de las letras sueltas y del deletreo respecto a la de lectura. Son ya 35 parámetros.

### Lectura del texto

- «R$ 15,50», «US$ 20» y «20 US$» se leen con el nombre de la moneda en los tres modos.
- «Avda.» y «s/n» ya no se desarrollan cuando se pide oír el texto tal como está escrito.

### Complemento de NVDA

- De 37 ajustes se pasa a 29, sin dos que hagan lo mismo: 14 en la categoría Voz y en el anillo de ajustes, y 15 en la categoría Tiresias TTS. Lo elegido en la versión 1.1.0 se traduce solo.
- Los ajustes finos de la voz se reparten en tres pestañas: «Sonido», «Entonación y pausas» y «Lectura».
- Pausas personalizadas, en milisegundos.
- Orden para pasar al siguiente perfil de voz. No trae tecla: se asigna en el diálogo Gestos de entrada.
- El diccionario importa los de Eloquence.
- La ayuda de Control+H explica los ajustes nuevos.

### Interno

- Retiradas unas nueve mil líneas de tablas antiguas de ritmo y de entonación que ningún idioma usaba ya, y los guiones que las generaban.
- La opción `--silabas` de `tiresias-cli` desaparece con ellas.

### Limitaciones conocidas

- La aplicación de Android todavía no ofrece los ajustes de esta versión.
- El complemento se ha comprobado con pruebas automáticas, fuera de NVDA.

---

## 1.2.0 - 2026-12-29 (English)

Fewer and clearer options, the possibility of hearing exactly what is written, and a melody closer to that of Reloq-C.

### Voice

- The melody of six languages is closer to that of Reloq-C. Mean difference in sentences that were not used for learning: British English, from 0.62 to 0.53 semitones; French, from 0.60 to 0.54; Canadian French, from 0.63 to 0.56; Brazilian Portuguese, from 0.52 to 0.42; American English, from 0.44 to 0.41; German, from 0.30 to 0.26. Which words stand out is now decided by a majority of several trees, which fail less than a single one.
- British English: questions answered with yes or no rise at the end and those that start with a question word fall, as in Reloq-C. Before, they were treated like those of the United States, where all of them rise, and some yes-or-no questions ended up falling.
- "Every question goes up", in "Question intonation", also works in British English, in Finnish and in questions that offer a choice. Before, it did nothing there.
- The durations of those six languages have been learned again with the new melody.
- The "y" of the River Plate ("yo", "calle") has its own duration.

### Settings

- "Text reading" (`abreviaturas`) has three values. Exactly as written: "5 km" is "five k m". Like Eloquence, the factory value: "5 km" is five kilometers and "Dr.", doctor, but "1 GB" is "one g b" and "Ctrl" is spelled out. Everything in full: "1 GB" is "one gigabyte"; "10 USD", "ten dollars".
- The sentence and comma pauses go up to six times the natural one.
- New parameter, `velocidad_deletreo`: the rate of single letters and spelling relative to the reading rate. There are now 35 parameters.

### Text reading

- "R$ 15,50", "US$ 20" and "20 US$" are read with the name of the currency in the three modes.
- In Spanish, "avda." and "s/n" are no longer expanded when the text is read exactly as written.

### NVDA add-on

- From 37 settings to 29, and no two do the same: 14 in the Speech category and in the settings ring, and 15 in the Tiresias TTS category. What was chosen in version 1.1.0 is converted automatically.
- The fine settings of the voice are in three tabs: "Sound", "Intonation and pauses" and "Reading".
- Custom pauses, in milliseconds.
- Command for the next voice profile. It has no key: assign one in the Input gestures dialog.
- The dictionary imports those of Eloquence.
- The Control+H help explains the new settings.

### Internal

- About nine thousand lines of old rhythm and intonation tables that no language used any more have been removed, together with the scripts that generated them.
- The `--silabas` option of `tiresias-cli` goes with them.

### Known limitations

- The Android application does not offer the settings of this version yet.
- The add-on has been checked with automatic tests, outside NVDA.

---

## 1.1.0 - 2026-12-29

La voz se acerca todo lo posible a Eloquence en los diez idiomas que Eloquence habla, y los demás idiomas suenan con esa misma voz. Hay dos idiomas nuevos, francés de Canadá y finés, y seis ajustes nuevos.

### Voz

- Cada sonido tiene ahora su forma y su duración según los que lo rodean, su acento y su sitio en la frase. Las tablas se han aprendido midiendo la versión 6.1 de Eloquence, la que lleva Reloq-C. Antes había unos pocos valores por sonido.
- La «s» y las demás consonantes de ruido tienen la fuerza y el color de Reloq-C, y la voz de fondo de «b», «d» y «g», su cuerpo.
- Las voces de mujer, de niño y de mayores suenan como las de Reloq-C: los mismos formantes, el mismo soplo y el mismo equilibrio entre voz y consonantes. A Ícaro le sobraban unos 20 decibelios de agudos y a Manto, unos 10.
- Sin chasquidos al empezar ni al callar: la voz llega sola a cero, sin cortes, y las pausas son silencio exacto a cualquier frecuencia de muestreo.
- La frecuencia de muestreo cambia el sonido como en Reloq-C: desde 16 000 Hz la voz gana presencia y las consonantes, aire. Antes, entre 11 025 y 48 000 Hz no se notaba nada.
- En inglés de Estados Unidos y en alemán suben al final todas las preguntas, como en Reloq-C. Se puede cambiar.
- Los valores cambian a pasos de 5 milisegundos, como en Eloquence, o de 1 milisegundo en los idiomas en que ella lo hace así. Con los mismos parámetros, la onda que dibuja Tiresias coincide casi del todo con la suya. Quien prefiera cambios graduales tiene un ajuste para ello.
- Melodía nueva: aprende de la frase qué palabras destacan y cuáles se dicen de pasada. Tiene formas propias para preguntas con y sin palabra interrogativa, preguntas que dan a elegir, exclamaciones, enumeraciones, vocativos y puntos suspensivos.
- El tono inicial, la entonación, la velocidad y el volumen siguen las mismas escalas y las mismas leyes que Eloquence. El volumen llega más alto que el suyo.
- El final de cada frase se apaga como en Eloquence: lo que tarda la voz en callar depende del idioma, del último sonido y del signo. En francés, por ejemplo, una «i» final tarda 150 milisegundos ante punto y 60 ante coma o en una pregunta; en finés, 30 tras una vocal corta y 75 tras una larga. Antes era casi igual en todos los idiomas.
- En español, la «t» y la «k» finales («robot», «clic») se sueltan con un soplo breve.
- Las pausas dentro de la frase son las de Eloquence. Una coma dura 147 milisegundos a velocidad normal, pero es mucho más breve ante una coletilla («¿verdad?», «por favor»), ante un vocativo («Abre la ventana, María») y ante quien habla («—dijo ella», «she said», «dit-il»). Cada idioma tiene sus fórmulas, sus vocativos y sus verbos de decir. En español cuentan también los verbos con pronombre pegado («anunciarlo», «preguntándole») y el verbo de decir con un complemento corriente («dijo a todos», «dijo con calma», «dijo en voz alta»), pero no con un nombre propio o un pronombre («dijo a Juan», «dijo a ella»), como hace Eloquence.
- La coletilla y lo que la precede se dicen con su propia duración y su propia melodía, aprendidas con frases de ese tipo en los diez idiomas.
- Tras una interrogación o una exclamación en medio de la frase («¿Vienes? —preguntó»), tras unas comillas de cierre, una raya, un paréntesis o unos puntos suspensivos, la pausa es la de Eloquence en cada idioma. Un signo que va tras un paréntesis de cierre conserva su entonación: «¿Vienes (hoy)?» acaba subiendo.
- Inglés británico: la «p», la «t» y la «k» finales se apagan antes si lo que sigue empieza por una palabra sin acento («Stop, and go»).
- Las vocales nasales del francés y del portugués se apagan con su propia duración.
- Entre los grupos de un teléfono la pausa es mínima: 25 milisegundos.
- El catalán central se ha medido en Reloq-C, que lo habla: sonidos, duraciones y melodía. Gallego, euskera y portugués de Portugal se componen con sonidos de la misma voz. Sus vocales y sus duraciones se han colocado con grabaciones de hablantes.
- «Claridad» refuerza los roces y las explosiones de las consonantes sin cambiar el resto.
- El francés tiene el mismo tono que los demás idiomas, como en Reloq-C, y «un» se dice con la vocal de «vin».

### Idiomas

- Francés de Canadá (`fr-CA`), con sus rasgos propios: «tu dis» [tsy dzi], vocales relajadas y vocales largas.
- Finés (`fi-FI`), con las palabras compuestas, las consonantes largas y los números y las unidades declinados.

### Lectura del texto

- Inglés, alemán, francés, italiano, portugués de Brasil y finés leen las palabras con tablas aprendidas. En inglés y en alemán incluyen las correcciones de los propios usuarios de Eloquence.
- Palabras que se escriben igual y se leen de dos maneras: «I read» y «I will read», «the record» y «to record», «les poules du couvent» y «elles couvent», «la legge» y «legge», «o jogo» y «eu jogo», «der Weg» y «weg».
- Enlaces y formas débiles entre palabras: la «r» de enlace británica («law and order»), «to» según lo que sigue, las «liaisons» del francés, la «s» portuguesa.
- Las palabras pequeñas llevan acento o no según la frase, como en Eloquence: «No hay red» y «No se puede», «What is it?» y «I know what it is», «Was ist das?», «Cos'è?», «Tämä on hyvä». Se ha aprendido de cómo dice Eloquence decenas de miles de frases en sus diez idiomas.
- Español: «no», «muy», «uno» y «dentro» pierden el acento donde Eloquence se lo quita. La «y» inicial es suave tras vocal («una yegua», «puedo ya») y fuerte tras pausa o consonante («con yeso»).
- Francés: enlaces que dependen de la frase entera («il peut aussi venir» enlaza y «il peut aussi» no; «plus annoncé», «les gestes effectués sur...») y la «e» final tras dos consonantes («il reste dix», «le texte lu»).
- Francés de Canadá: las palabras sin acento de frase pierden la vocal larga («pas encore» frente a «il est encore là»), la «e» final solo se oye entre «l» y «r» («il parle lentement») y los plurales se enlazan sin vocal («les fenêtres ouvertes»).
- Francés de Canadá: «t'y» lleva la «ts» de «tu»; «jusqu'à», la «a» de la preposición; «jusqu'» y «puisqu'», la vocal relajada de «jusque» y «puisque», y los compuestos con guion guardan la «e» («garde-robe», «couvre-feu»).
- Italiano: las formas con apóstrofo llevan acento o no según la frase. «L'ho visto», «c'era nessuno» y «cos'hai fatto» van sin acento ante otra palabra; «dov'eri» y «quand'era» son esdrújulas.
- Italiano: «altro» tras apóstrofo va sin acento ante la palabra a la que acompaña («dell'altro giorno», «un'altra cosa») y con él ante una palabra átona o tras más de una sílaba («l'una dall'altra per sempre», «nessun'altra cosa»).
- Alemán: el acento de más de quinientas palabras («Amerika», «Kilometer», «entweder», «außerdem») y los compuestos de «Braille» («Braillezeile»), corregidos.
- Alemán: la «I» interior no parte la palabra («LehrerInnen» se lee «Lehrerinnen»). «Handy» lleva la vocal larga de «Handys» e «ID», en mayúsculas, se dice a la inglesa.
- Alemán: la primera palabra de una frase que acaba en puntos suspensivos lleva su acento, como en Eloquence («Ich weiß nicht...»).
- Las siglas que se dicen como una palabra se leen también en plural o con un caso pegado: «los PINs», «las APIs», «die PINs» y, en finés, «WASAPIn» y «NATOn».
- Inglés: «the 737s», «two 5s» y «404s» son el plural del número. «Wait 300s» y «it took 5s» siguen siendo segundos.
- Portugués: la «s» final se sonoriza también ante una palabra de fuera («outros apps»).
- Euskera: «50 %» se lee «ehuneko berrogeita hamar». Finés: «Kello on 10.30» se lee como hora. Catalán: «2/4 de 6» se lee «dos quarts de sis».
- Euskera: las horas con el caso pegado se leen enteras: «10:30ean», «hamar eta hogeita hamarrean»; «8:00etan», «zortzietan».
- Vocales abiertas y cerradas del catalán, el gallego y el portugués de Portugal, aprendidas de diccionarios.
- Unas mil abreviaturas en diez idiomas, que se leen según lo que tienen al lado: «c/ Mayor», «pág. 5», «St. John» y «Main St.», «z. B.».
- Unidades de medida en singular y en plural, compuestas y con exponentes: «80 m²», «90 km/h», «1.200 €/mes».
- Fechas, horas, horarios, días de la semana abreviados, teléfonos, coordenadas, grados y ordinales, importes con céntimos y rangos.
- Palabras inglesas y marcas corrientes dichas como se dicen en cada idioma: «Windows», «online», «software».
- Letras de otros alfabetos y letras con marcas («Čapek», «Łódź», «Привет»), ligaduras, letras de adorno, guiones invisibles y acentos sueltos.
- Las etiquetas SSML y HTML que se cuelan en el texto no se leen.
- Tras decir un carácter suelto ya no se añade «espacio». «D:» es la unidad de disco, no un emoticono.

### Ajustes

- 34 parámetros. Son nuevos:
  - «Leer las palabras inglesas y las marcas como se dicen»: desactivado, se leen con las reglas del idioma.
  - «Agudos extendidos»: añade más agudos de los que da Eloquence.
  - «Graves»: más o menos cuerpo en la voz.
  - «Entonación de las preguntas»: como en Reloq-C, todas suben o la original de cada idioma.
  - «Decir cifra a cifra los números de tantas cifras o más».
  - «Transiciones suaves entre los sonidos»: cambios graduales, en lugar de a pasos.

### Complemento de NVDA

- Control+H dice para qué sirve el ajuste enfocado, qué cambia y qué valor se aconseja. Funciona en la categoría Tiresias TTS, en sus diálogos y en la categoría Voz de NVDA.
- Los ajustes nuevos, en los ajustes avanzados de la categoría Tiresias TTS.
- La categoría Tiresias TTS se reparte en siete pestañas: Diccionario, Perfiles, Timbre, Entonación, Lectura, Actualizaciones y Acerca de.
- Actualizador del complemento, y otro de sus traducciones y su manual. Solo instalan lo que lleva la firma del autor.
- Una casilla para borrar todo rastro de Tiresias TTS al desinstalar el complemento.
- Valores iniciales estándar, los que trae Reloq-C. Ya no se copia nada de IBMTTS.
- Resuelto: al cambiar a Tiresias con las opciones de NVDA abiertas, los ajustes de la categoría Voz no hacían nada. Es un fallo de NVDA, y el complemento lo corrige.
- El sonido se entrega a NVDA en trozos de 50 milisegundos, para que no se corte al empezar a hablar.

### Aplicación de Android

- Los ajustes nuevos, con su explicación, y los dos idiomas nuevos.

### Limitaciones conocidas

- El parecido con Eloquence se ha medido, y la comprensión se ha comparado con un reconocedor de voz. Ninguna de las dos cosas sustituye a la opinión de quien la usa.
- Ningún idioma lo ha revisado un grupo de hablantes. Hace falta sobre todo en catalán, gallego, euskera, portugués de Portugal y finés.
- El complemento se ha comprobado con pruebas automáticas, fuera de NVDA. La aplicación de Android no se ha probado en un teléfono ni con TalkBack.

---

## 1.1.0 - 2026-12-29 (English)

The voice gets as close as possible to Eloquence in the ten languages Eloquence speaks, and the other languages sound with that same voice. There are two new languages, Canadian French and Finnish, and six new settings.

### Voice

- Each sound now has its own shape and duration depending on its neighbours, its stress and its place in the sentence. The tables were learned by measuring version 6.1 of Eloquence, the one in Reloq-C. Before, there were only a few values per sound.
- "S" and the other noisy consonants have the strength and colour of Reloq-C, and the voicing of "b", "d" and "g" has its body.
- The voices of women, the child and the elderly sound like those of Reloq-C: the same formants, the same breathiness and the same balance between voicing and consonants. Ícaro had some 20 decibels too much treble and Manto, some 10.
- No clicks when starting or falling silent: the voice reaches zero by itself, without cuts, and pauses are exact silence at any sample rate.
- The sample rate changes the sound as in Reloq-C: from 16,000 Hz up the voice gains presence and the consonants gain air. Before, there was no audible difference between 11,025 and 48,000 Hz.
- In English and German every question goes up at the end, as in Reloq-C. This can be changed.
- Values change in steps of 5 milliseconds, as in Eloquence, or of 1 millisecond in the languages in which it does so. With the same parameters, the waveform Tiresias draws is almost the same as that of Eloquence. There is a setting for those who prefer gradual changes.
- New melody: it learns from the sentence which words stand out and which are said in passing. It has shapes of its own for wh- and yes-no questions, either-or questions, exclamations, lists, vocatives and ellipses.
- The initial pitch, the intonation, the rate and the volume follow the same scales and the same laws as Eloquence. The volume goes higher.
- The end of each sentence dies away as in Eloquence: how long the voice takes to fall silent depends on the language, the last sound and the punctuation mark. In French, for example, a final "i" takes 150 milliseconds before a full stop and 60 before a comma or in a question; in Finnish, 30 after a short vowel and 75 after a long one. Before, it was almost the same in every language.
- In Spanish, final "t" and "k" ("robot", "clic") are released with a short puff of air.
- Pauses inside the sentence are those of Eloquence. A comma lasts 147 milliseconds at normal rate, but it is much shorter before a tag ("isn't it?", "please"), before a vocative ("Open the window, Mary") and before the words that say who is speaking ("she said", "dit-il", "—dijo ella"). Each language has its own tags, vocatives and verbs of saying. In Spanish, verbs with an attached pronoun ("anunciarlo", "preguntándole") count as well, and so does the verb of saying with an ordinary complement ("dijo a todos", "dijo con calma", "dijo en voz alta"), but not with a proper name or a pronoun ("dijo a Juan", "dijo a ella"), as Eloquence does.
- The tag and what comes before it are said with their own duration and their own melody, learned from sentences of that kind in the ten languages.
- After a question mark or an exclamation mark in the middle of a sentence ("Are you coming? she asked"), after a closing quotation mark, a dash, a bracket or an ellipsis, the pause is that of Eloquence in each language. A mark that follows a closing bracket keeps its intonation: "Are you coming (today)?" ends rising.
- British English: final "p", "t" and "k" die away sooner when what follows begins with an unstressed word ("Stop, and go").
- French and Portuguese nasal vowels die away with their own duration.
- Between the groups of a phone number the pause is minimal: 25 milliseconds.
- Central Catalan was measured in Reloq-C, which speaks it: sounds, durations and melody. Galician, Basque and European Portuguese are built with sounds of the same voice. Their vowels and durations were placed with recordings of speakers.
- "Clarity" strengthens the friction and the bursts of consonants without changing the rest.
- French has the same pitch as the other languages, as in Reloq-C, and "un" is said with the vowel of "vin".

### Languages

- Canadian French (`fr-CA`), with its own traits: "tu dis" [tsy dzi], relaxed vowels and long vowels.
- Finnish (`fi-FI`), with compound words, long consonants, and declined numbers and units.

### Text reading

- English, German, French, Italian, Brazilian Portuguese and Finnish read words with learned tables. In English and German these include the corrections made by Eloquence users themselves.
- Words written alike and read in two ways: "I read" and "I will read", "the record" and "to record", "les poules du couvent" and "elles couvent", "la legge" and "legge", "o jogo" and "eu jogo", "der Weg" and "weg".
- Links and weak forms between words: the British linking "r" ("law and order"), "to" depending on what follows, French liaisons, the Portuguese "s".
- Small words are stressed or not depending on the sentence, as in Eloquence: "No hay red" and "No se puede", "What is it?" and "I know what it is", "Was ist das?", "Cos'è?", "Tämä on hyvä". This was learned from how Eloquence says tens of thousands of sentences in its ten languages.
- Spanish: "no", "muy", "uno" and "dentro" lose their stress where Eloquence removes it. Initial "y" is soft after a vowel ("una yegua", "puedo ya") and strong after a pause or a consonant ("con yeso").
- French: liaisons that depend on the whole sentence ("il peut aussi venir" links and "il peut aussi" does not; "plus annoncé", "les gestes effectués sur...") and the final "e" after two consonants ("il reste dix", "le texte lu").
- Canadian French: words without sentence stress lose their long vowel ("pas encore" versus "il est encore là"), the final "e" is only heard between "l" and "r" ("il parle lentement") and plurals link without a vowel ("les fenêtres ouvertes").
- Canadian French: "t'y" has the "ts" of "tu"; "jusqu'à" has the "a" of the preposition; "jusqu'" and "puisqu'" have the relaxed vowel of "jusque" and "puisque", and hyphenated compounds keep their "e" ("garde-robe", "couvre-feu").
- Italian: forms with an apostrophe are stressed or not depending on the sentence. "L'ho visto", "c'era nessuno" and "cos'hai fatto" are unstressed before another word; "dov'eri" and "quand'era" are stressed on the third syllable from the end.
- Italian: "altro" after an apostrophe is unstressed before the word it goes with ("dell'altro giorno", "un'altra cosa") and stressed before an unstressed word or after more than one syllable ("l'una dall'altra per sempre", "nessun'altra cosa").
- German: the stress of over five hundred words ("Amerika", "Kilometer", "entweder", "außerdem") and the compounds of "Braille" ("Braillezeile"), corrected.
- German: an inner capital "I" does not split the word ("LehrerInnen" is read "Lehrerinnen"). "Handy" has the long vowel of "Handys" and "ID", in capitals, is said the English way.
- German: the first word of a sentence that ends in an ellipsis keeps its stress, as in Eloquence ("Ich weiß nicht...").
- Acronyms that are said as a word are also read in the plural or with a case ending attached: "los PINs", "las APIs", "die PINs" and, in Finnish, "WASAPIn" and "NATOn".
- English: "the 737s", "two 5s" and "404s" are the plural of the number. "Wait 300s" and "it took 5s" are still seconds.
- Portuguese: final "s" is also voiced before a foreign word ("outros apps").
- Basque: "50 %" is read "ehuneko berrogeita hamar". Finnish: "Kello on 10.30" is read as a time. Catalan: "2/4 de 6" is read "dos quarts de sis".
- Basque: times with an attached case ending are read in full: "10:30ean", "hamar eta hogeita hamarrean"; "8:00etan", "zortzietan".
- Open and closed vowels of Catalan, Galician and European Portuguese, learned from dictionaries.
- About a thousand abbreviations in ten languages, read according to what is next to them: "c/ Mayor", "pág. 5", "St. John" and "Main St.", "z. B.".
- Units of measurement in singular and plural, compound and with exponents: "80 m²", "90 km/h", "$20/month".
- Dates, times, opening hours, abbreviated days of the week, phone numbers, coordinates, degrees and ordinals, amounts with cents and ranges.
- English words and common brands said as they are said in each language: "Windows", "online", "software".
- Letters of other alphabets and letters with marks ("Čapek", "Łódź", "Привет"), ligatures, fancy letters, invisible hyphens and loose accents.
- SSML and HTML tags that slip into the text are not read.
- "Space" is no longer added after saying a single character. "D:" is the disk drive, not an emoticon.

### Settings

- 34 parameters. The new ones are:
  - "Read English words and brands as people say them": when off, they are read with the rules of the language.
  - "Extended treble": adds more treble than Eloquence gives.
  - "Bass": more or less body in the voice.
  - "Intonation of questions": as in Reloq-C, they all go up, or the original one of each language.
  - "Read digit by digit numbers of this many digits or more".
  - "Smooth transitions between sounds": gradual changes instead of steps.

### NVDA add-on

- Control+H says what the focused setting is for, what it changes and which value is recommended. It works in the Tiresias TTS category, in its dialogs and in the NVDA Voice category.
- The new settings, in the advanced settings of the Tiresias TTS category.
- The Tiresias TTS category is split into seven tabs: Dictionary, Profiles, Timbre, Intonation, Reading, Updates and About.
- An updater for the add-on, and another for its translations and manual. They only install what carries the author's signature.
- A checkbox to remove every trace of Tiresias TTS when the add-on is uninstalled.
- Standard initial values, those Reloq-C comes with. Nothing is copied from IBMTTS any more.
- Fixed: after switching to Tiresias with the NVDA settings open, the settings in the Voice category did nothing. It is a bug in NVDA, and the add-on corrects it.
- Audio is delivered to NVDA in 50-millisecond chunks, so that it does not break up when speech starts.

### Android app

- The new settings, with their explanation, and the two new languages.

### Known limitations

- The likeness to Eloquence has been measured, and comprehension has been compared with a speech recognizer. Neither replaces the opinion of the people who use it.
- No language has been reviewed by a group of speakers. This is needed above all in Catalan, Galician, Basque, European Portuguese and Finnish.
- The add-on has been checked with automated tests, outside NVDA. The Android app has not been tested on a phone or with TalkBack.

---

## 1.0.0 - 2026-11-13

Primera versión pública.

### Motor

- Sintetizador por formantes de la familia Klatt, escrito en Rust: cascada de cinco formantes a 11 025 Hz internos, fuente glotal polinómica, rama paralela para la fricación, parejas polo-cero nasal y traqueal, y conversión a la frecuencia de salida con un filtro sinc.
- Reglas acústicas por fonema, con dos objetivos por formante, transiciones y coarticulación con la vocal vecina.
- Duraciones por reglas y entonación por acentos, con declinación en las frases largas y contornos distintos para enunciados, continuaciones, preguntas totales y parciales, exclamaciones y suspensiones.
- Modelo acústico ajustable por idioma. El inglés, el alemán, el francés, el italiano y el portugués tienen su propio ajuste.
- Entrega del sonido en bloques de unos 10 milisegundos, con un primer bloque más corto, sin silencio añadido tras la última frase, y cancelación desde cualquier hilo.
- Salida determinista: el mismo texto con los mismos ajustes da las mismas muestras.
- Sin red, sin telemetría y sin dependencias externas en Windows.

### Voces

- Diez voces: Tiresias, Manto, Ícaro, Atlas, Orfeo, Dafne, Hécuba, Néstor, Eco y Talos.

### Idiomas

- Español de España, Andalucía, Canarias, México, Estados Unidos, Río de la Plata, Colombia, Caribe, Chile, Perú y Andes, y Latinoamérica.
- Inglés de Estados Unidos y del Reino Unido.
- Portugués de Brasil y de Portugal.
- Francés, italiano, alemán y gallego.
- Catalán central, valenciano y balear.
- Euskera.

### Lectura del texto

- Números, decimales, millares, fechas, horas, monedas, unidades, ordinales, abreviaturas, siglas, palabras compuestas, y direcciones de Internet y de correo.
- Cuatro niveles de puntuación.
- Emojis y símbolos con los nombres de Unicode CLDR, con tonos de piel, banderas y secuencias compuestas. Los emoticonos de texto se leen como su emoji.
- Deletreo de las palabras impronunciables, también en minúsculas y dentro de las direcciones.
- Tres modos de lectura de números, deletreo, deletreo fonético y aviso de mayúsculas.
- Diccionario de pronunciación del usuario.
- Órdenes dentro del texto: marcas de índice, tono, velocidad, volumen, idioma, pausas y deletreo.

### Parámetros

- 28 parámetros configurables: velocidad, acelerador, tono, entonación, énfasis, volumen, tamaño de cabeza, aspereza, soplo, brillo, tensión, claridad, temblor, pausas, frecuencia de muestreo, agudos clásicos y opciones de lectura.
- La velocidad usa la escala clásica de 0 a 250, con el ritmo normal en 50. El tono, la entonación y el tamaño de cabeza se suman al rasgo propio de la voz.

### Canto

- Interpretación de partituras de texto con varias voces, coro, vibrato, transporte y mezcla estéreo.
- «Canción de la comunidad nvda.es», canción original a capela para siete voces.

### Programas

- Biblioteca con interfaz C (`tiresias.dll`, `tiresias.h`), con la función `trs_voz_rasgo` para leer los rasgos de cada voz.
- Herramienta de línea de órdenes `tiresias-cli`.
- Complemento para NVDA de 64 bits, de la versión 2026.1 a la 2027.1, con las mismas escalas de ajustes que el complemento IBMTTS, botón para copiar los ajustes de IBMTTS, modo de pausas, ajustes avanzados, diccionario de pronunciación y perfiles de voz.
- Aplicación para Android 7.0 o posterior, como motor de texto a voz del sistema, sin ningún permiso, con las mismas escalas que el complemento de NVDA, diccionario, perfiles y copia de seguridad.

### Documentación

- Documentación completa en español y en inglés: manual de usuario, parámetros, idiomas, canto, arquitectura, interfaz C, compilación y guías de desarrollo.

### Limitaciones conocidas

- La aplicación de Android no tiene pruebas instrumentadas y no se ha probado en un dispositivo ni con TalkBack.
- El complemento de NVDA solo se ha comprobado de forma sistemática con pruebas automáticas, fuera de NVDA. El autor lo ha instalado en su NVDA.
- Ningún idioma ha sido validado por un grupo de hablantes nativos. No se han hecho pruebas con usuarios.
- En alemán y en francés, la opción `--fonemas` de la herramienta muestra en algunos sonidos el símbolo de un fonema prestado del inventario. Es solo diagnóstico.
- La inteligibilidad solo se ha medido con un reconocedor de voz, y solo en español y en inglés con el motor actual.

---

## 1.0.0 - 2026-11-13 (English)

First public release.

### Engine

- Klatt-family formant synthesizer written in Rust: a cascade of five formants at an internal rate of 11,025 Hz, a polynomial glottal source, a parallel branch for frication, nasal and tracheal pole-zero pairs, and conversion to the output rate with a sinc filter.
- Per-phoneme acoustic rules, with two targets per formant, transitions and coarticulation with the neighbouring vowel.
- Rule-based durations and accent-based intonation, with declination in long sentences and different contours for statements, continuations, yes-no and wh- questions, exclamations and suspensions.
- Acoustic model adjustable per language. English, German, French, Italian and Portuguese have their own adjustment.
- Audio delivered in blocks of about 10 milliseconds, with a shorter first block, with no silence added after the last sentence, and cancellation from any thread.
- Deterministic output: the same text with the same settings gives the same samples.
- No network, no telemetry and no external dependencies on Windows.

### Voices

- Ten voices: Tiresias, Manto, Ícaro, Atlas, Orfeo, Dafne, Hécuba, Néstor, Eco and Talos.

### Languages

- Spanish of Spain, Andalusia, the Canary Islands, Mexico, the United States, the River Plate, Colombia, the Caribbean, Chile, Peru and the Andes, and Latin America.
- English of the United States and of the United Kingdom.
- Portuguese of Brazil and of Portugal.
- French, Italian, German and Galician.
- Central Catalan, Valencian and Balearic.
- Basque.

### Text reading

- Numbers, decimals, thousands, dates, times, currencies, units, ordinals, abbreviations, acronyms, compound words, and Internet and e-mail addresses.
- Four punctuation levels.
- Emojis and symbols with the Unicode CLDR names, with skin tones, flags and compound sequences. Text emoticons are read as their emoji.
- Spelling of unpronounceable words, also in lower case and inside addresses.
- Three number reading modes, spelling, phonetic spelling and capital letter announcement.
- User pronunciation dictionary.
- Commands inside the text: index marks, pitch, rate, volume, language, pauses and spelling.

### Parameters

- 28 configurable parameters: rate, rate boost, pitch, intonation, emphasis, volume, head size, roughness, breathiness, brightness, tension, clarity, tremor, pauses, sample rate, classic treble and reading options.
- The rate uses the classic scale from 0 to 250, with the normal pace at 50. Pitch, intonation and head size are added to the trait of the voice itself.

### Singing

- Performance of text scores with several voices, choir, vibrato, transposition and stereo mixing.
- "Canción de la comunidad nvda.es", an original a cappella song for seven voices.

### Programs

- Library with a C interface (`tiresias.dll`, `tiresias.h`), with the `trs_voz_rasgo` function to read the traits of each voice.
- Command line tool `tiresias-cli`.
- Add-on for 64-bit NVDA, from version 2026.1 to 2027.1, with the same setting scales as the IBMTTS add-on, a button to copy the IBMTTS settings, a pause mode, advanced settings, a pronunciation dictionary and voice profiles.
- App for Android 7.0 or later, as a system text-to-speech engine, with no permissions, with the same scales as the NVDA add-on, a dictionary, profiles and backup.

### Documentation

- Complete documentation in Spanish and in English: user manual, parameters, languages, singing, architecture, C interface, building and development guides.

### Known limitations

- The Android app has no instrumented tests and has not been tested on a device or with TalkBack.
- The NVDA add-on has only been checked systematically with automated tests, outside NVDA. The author has installed it in his NVDA.
- No language has been validated by a group of native speakers. No user testing has been done.
- In German and in French, the `--fonemas` option of the tool shows, for some sounds, the symbol of a phoneme borrowed from the inventory. It is diagnostic only.
- Intelligibility has only been measured with a speech recognizer, and only in Spanish and in English with the current engine.
