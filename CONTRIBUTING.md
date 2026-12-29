# Cómo colaborar con Tiresias TTS

Gracias por su interés en Tiresias TTS. Este documento explica cómo informar de un fallo, cómo pedir una mejora y cómo enviar cambios. Está primero en español y después en inglés.

English: the [English version](#contributing-to-tiresias-tts) is in the second half of this document.

## Antes de nada

- Tiresias es software libre bajo la licencia GNU GPL, versión 2 o posterior. Al enviar un cambio acepta que se publique bajo esa misma licencia.
- Las personas que usan este proyecto son, sobre todo, personas ciegas que trabajan con un lector de pantalla. Todo lo que se escriba para ellas, sea documentación, mensajes o interfaces, debe poder leerse bien con un lector de pantalla.
- Trate a los demás con respeto. No se admiten insultos ni descalificaciones.

## Informar de un fallo

Use la plantilla «Informe de error» al crear una incidencia en GitHub. Lo que más ayuda:

- La versión de Tiresias y dónde lo usa: NVDA, SAPI 5, Android, Linux, Mac o línea de órdenes.
- La versión de NVDA y de Windows, o el modelo de teléfono y la versión de Android.
- El idioma, la voz y los ajustes que haya cambiado.
- El texto exacto que provoca el fallo.
- Qué esperaba oír y qué oyó en realidad.

Si el fallo es de pronunciación o de lectura y puede usar la herramienta de línea de órdenes, adjunte la salida de estas dos órdenes con el texto que falla:

```
tiresias-cli -i es-ES --normalizar "el texto que falla"
```

```
tiresias-cli -i es-ES --fonemas "el texto que falla"
```

En NVDA, adjunte el registro: ponga el nivel de registro en «Depuración», repita el problema y copie el registro desde el menú de NVDA, Herramientas, Ver registro. Antes de adjuntarlo, revíselo y borre cualquier dato personal: el registro puede contener el texto que se estaba leyendo.

No hace falta saber de fonética para informar de una palabra mal pronunciada. Basta con decir qué palabra es, en qué idioma y cómo debería sonar, escrita como suena.

## Pedir una mejora

Use la plantilla «Petición». Explique qué necesita y para qué, antes que cómo debería hacerse. Las peticiones que más encajan con el proyecto son las que mejoran la respuesta, la claridad a alta velocidad, la lectura correcta del texto y la accesibilidad.

Tiresias es una voz por formantes por decisión de diseño. Las peticiones de hacerla sonar como una voz humana quedan fuera de sus objetivos.

## Enviar cambios

1. Cree una bifurcación del repositorio y una rama para su cambio.
2. Haga cambios pequeños y de un solo asunto.
3. Compile y pase las pruebas del motor:

```
compilar.bat nucleo
```

4. Si su cambio afecta al complemento de NVDA o a la aplicación de Android, pase también sus pruebas:

```
nvda\compilar_nvda.bat pruebas
```

```
android\compilar_android.bat pruebas
```

5. Abra una petición de cambios y rellene la plantilla.

### Normas del código

- El código, los comentarios y los nombres están en español. Mantenga el estilo de cada fichero.
- El núcleo no tiene dependencias externas en Windows. No añada cajas sin hablarlo antes.
- El analizador de texto no puede fallar con ninguna entrada. Todo cambio en la lectura del texto debe mantener esa propiedad.
- La salida debe seguir siendo determinista.
- Los identificadores de los parámetros, el orden de las voces y de los idiomas y la interfaz C son estables. Los elementos nuevos se añaden al final.
- Añada pruebas para lo que cambie.

### Cambios de pronunciación

Quien usa un lector de pantalla aprende cómo suena cada palabra, y un cambio de pronunciación le afecta aunque sea una corrección. Por eso:

- Explique en la petición qué palabras cambian y por qué.
- Añada una prueba que fije el comportamiento nuevo.
- Si puede, mida la inteligibilidad antes y después. Véase [Pruebas](docs/es/desarrollo/pruebas.md).
- Anote el cambio en `CHANGELOG.md`.

### Procedencia del código y de los datos

Todo el código y todas las reglas de Tiresias están escritos para este proyecto. Para que siga siendo así:

- No copie código, reglas, diccionarios ni tablas de otros sintetizadores, sean libres o no.
- No aporte datos con licencias incompatibles con la GPL.
- Si se basa en una publicación científica, cítela en el comentario del código.
- Los nombres de los emojis proceden solo de Unicode CLDR, a través de `herramientas/generar_emojis.py`.

Lea el fichero [NOTICE](NOTICE) para conocer la procedencia del motor.

### Añadir un idioma

Siga la guía [Cómo añadir un idioma](docs/es/desarrollo/como_anadir_un_idioma.md). Es muy valioso que quien añade o corrige un idioma lo hable y, mejor aún, que use un lector de pantalla en él.

### Documentación

- La documentación está en español, que es el idioma principal, y en inglés. Un cambio en una debe llevarse a la otra.
- Escriba Markdown limpio y lineal: encabezados en orden jerárquico, listas en lugar de tablas, frases completas y cada orden en su propio bloque de código.
- No use dibujos hechos con caracteres, diagramas ni emojis decorativos. No dependa del color ni de la posición para dar información.
- No afirme nada que no haya comprobado. Si algo no se ha probado, dígalo.

## Seguridad y privacidad

Tiresias no usa la red y no recoge datos. Cualquier cambio que añada acceso a la red, telemetría o permisos nuevos en Android será rechazado.

Si encuentra un problema de seguridad, por ejemplo un texto que cuelga el motor, comuníquelo con una incidencia. Un texto que cuelga la voz deja a una persona ciega sin acceso a su equipo, así que estos fallos tienen la máxima prioridad.

---

# Contributing to Tiresias TTS

Thank you for your interest in Tiresias TTS. This document explains how to report a bug, how to request an improvement and how to send changes.

## First of all

- Tiresias is free software under the GNU GPL, version 2 or later. By sending a change you agree to it being published under that same license.
- The people who use this project are, above all, blind people who work with a screen reader. Everything written for them, whether documentation, messages or interfaces, must read well with a screen reader.
- Treat others with respect. Insults and personal attacks are not accepted.

## Reporting a bug

Use the "Informe de error / Bug report" template when you create an issue on GitHub. What helps most:

- The version of Tiresias and where you use it: NVDA, SAPI 5, Android, Linux, Mac or the command line.
- The version of NVDA and Windows, or the phone model and the Android version.
- The language, the voice and the settings you have changed.
- The exact text that triggers the bug.
- What you expected to hear and what you actually heard.

If it is a pronunciation or reading bug and you can use the command line tool, attach the output of these two commands with the failing text:

```
tiresias-cli -i en-US --normalizar "the failing text"
```

```
tiresias-cli -i en-US --fonemas "the failing text"
```

In NVDA, attach the log: set the log level to "Debug", reproduce the problem and copy the log from the NVDA menu, Tools, View log. Before attaching it, review it and remove any personal data: the log may contain the text that was being read.

You do not need to know phonetics to report a mispronounced word. It is enough to say which word it is, in which language and how it should sound, written as it sounds.

## Requesting an improvement

Use the "Petición / Feature request" template. Explain what you need and what for, rather than how it should be done. The requests that fit the project best are those that improve responsiveness, clarity at high rates, correct reading of text and accessibility.

Tiresias is a formant voice by design. Requests to make it sound like a human voice are outside its goals.

## Sending changes

1. Fork the repository and create a branch for your change.
2. Keep changes small and about a single subject.
3. Build and run the engine tests:

```
compilar.bat nucleo
```

4. If your change affects the NVDA add-on or the Android app, run their tests too:

```
nvda\compilar_nvda.bat pruebas
```

```
android\compilar_android.bat pruebas
```

5. Open a pull request and fill in the template.

### Code rules

- The code, the comments and the names are in Spanish. Keep the style of each file.
- The core has no external dependencies on Windows. Do not add crates without discussing it first.
- The text analyzer must not fail on any input. Every change to text reading must keep that property.
- The output must remain deterministic.
- The parameter identifiers, the order of the voices and of the languages, and the C interface are stable. New items are added at the end.
- Add tests for what you change.

### Pronunciation changes

Screen reader users learn how each word sounds, and a pronunciation change affects them even when it is a fix. Therefore:

- Explain in the pull request which words change and why.
- Add a test that fixes the new behaviour.
- If you can, measure intelligibility before and after. See [Testing](docs/en/desarrollo/pruebas.md).
- Record the change in `CHANGELOG.md`.

### Provenance of code and data

All the code and all the rules of Tiresias are written for this project. To keep it that way:

- Do not copy code, rules, dictionaries or tables from other synthesizers, whether free or not.
- Do not contribute data under licenses incompatible with the GPL.
- If you rely on a scientific publication, cite it in the code comment.
- Emoji names come only from Unicode CLDR, through `herramientas/generar_emojis.py`.

Read the [NOTICE](NOTICE) file to learn about the provenance of the engine. It is written in Spanish.

### Adding a language

Follow the guide [How to add a language](docs/en/desarrollo/como_anadir_un_idioma.md). It is very valuable that whoever adds or fixes a language speaks it and, better still, uses a screen reader in it.

### Documentation

- The documentation is in Spanish, which is the main language, and in English. A change in one must be carried over to the other.
- Write clean, linear Markdown: headings in hierarchical order, lists instead of tables, complete sentences and each command in its own code block.
- Do not use drawings made of characters, diagrams or decorative emojis. Do not rely on colour or position to convey information.
- Do not state anything you have not checked. If something has not been tested, say so.

## Security and privacy

Tiresias does not use the network and does not collect data. Any change that adds network access, telemetry or new Android permissions will be rejected.

If you find a security problem, for example a text that hangs the engine, report it with an issue. A text that hangs the voice leaves a blind person without access to their computer, so these bugs have the highest priority.
