# Tiresias en Mac

La app «Tiresias TTS» añade las voces de Tiresias a macOS, para VoiceOver, para el contenido leído y para cualquier programa que use las voces del sistema.

English version: [docs/en/macos.md](../en/macos.md).

Es la versión más nueva y la menos probada: en un servidor con macOS 15 el sistema encuentra las voces y habla con ellas, pero nadie la ha usado todavía con VoiceOver. Si la prueba, cuente cómo le va en [Incidencias](https://github.com/hxebolax/TiresiasTTS/issues).

## Requisitos

- macOS 13 o posterior.
- Procesador Apple o Intel.

## Instalar

1. Abra `tiresias-tts-1.3.9-macos.zip`. Se crea una carpeta con la app.
2. Copie «Tiresias TTS» en la carpeta Aplicaciones.
3. Abra la app. macOS avisará de que no conoce al desarrollador y no la abrirá.
4. Vaya a Ajustes del Sistema, Privacidad y seguridad, y pulse «Abrir igualmente». Confirme con su contraseña.
5. Con la app abierta una vez, las voces quedan ofrecidas al sistema.

## Elegir la voz

- VoiceOver: Ajustes del Sistema, Accesibilidad, VoiceOver, Voz. También en la Utilidad VoiceOver.
- Contenido leído: Ajustes del Sistema, Accesibilidad, Contenido leído, Voz del sistema.

Las voces empiezan por «Tiresias» y están en su idioma: por ejemplo, «Tiresias Manto». Las de los dialectos llevan el suyo entre paréntesis.

## Si las voces no aparecen

La app no está firmada con un certificado de Apple, porque cuesta dinero cada año. En el servidor de prueba las voces aparecen sin esa firma, pero un Mac corriente es más estricto y puede no ofrecerlas. Pruebe por este orden:

1. Compruebe que la app está en Aplicaciones, ábrala y reinicie el Mac.
2. Firme la app usted mismo, como se explica a continuación.

La ventana de la app, con su botón para probar la voz, y la herramienta `tiresias-cli` no dependen de la firma.

### Firmar la app con una cuenta de Apple gratuita

1. Instale Xcode desde la App Store y ábralo una vez.
2. En Xcode, abra Ajustes, Cuentas, y añada su cuenta de Apple. Pulse «Manage Certificates» y cree uno de tipo «Apple Development».
3. Instale Rust desde [rustup.rs](https://rustup.rs).
4. En la app Terminal, descargue el proyecto:

```
git clone https://github.com/hxebolax/TiresiasTTS.git
```

```
cd TiresiasTTS
```

5. Compile y firme:

```
apple/compilar.sh "Apple Development"
```

6. Copie la app que queda en `target/apple` en la carpeta Aplicaciones, ábrala y reinicie el Mac.

## Ajustes

La ventana de la app tiene una pestaña de inicio y otras tres, Voz, Sonido y Lectura, con los mismos ajustes que en Windows, salvo la velocidad máxima y la frecuencia de muestreo, que decide macOS. Cada control tiene su explicación, que VoiceOver lee como indicación. Los cambios se guardan solos y se oyen en la frase siguiente.

La velocidad, el tono y el volumen que elija en VoiceOver se suman a estos.

- Ajustes: `~/Library/Application Support/TiresiasTTS/ajustes.txt`.
- Diccionario: `diccionario.txt`, en la misma carpeta. El botón «Abrir el diccionario» lo crea y lo abre.

## La herramienta tiresias-cli

Está en la carpeta descargada. La primera vez hay que quitarle la marca de descargada de Internet. En Terminal, dentro de esa carpeta:

```
xattr -d com.apple.quarantine tiresias-cli
```

```
./tiresias-cli "Hola, soy Tiresias"
```

Deja el sonido en `salida.wav`.

## Desinstalar

Arrastre «Tiresias TTS» de Aplicaciones a la papelera. Para borrar también los ajustes, borre la carpeta `~/Library/Application Support/TiresiasTTS`.

## Para quien desarrolla

- `apple/extension/Voz.swift`: la extensión, un `AVSpeechSynthesisProviderAudioUnit`.
- `apple/app/App.swift`: la app, en SwiftUI. Con `--probar` comprueba que macOS ve las voces y habla con una.
- `apple/motor`: el motor como biblioteca estática, con unas pocas funciones en C para Swift.
- `apple/compilar.sh`: compila y firma todo. No hay proyecto de Xcode.

La extensión vive en una zona aislada y solo tiene permiso para leer la carpeta de los ajustes. Para validar la voz:

```
auval -v ausp tire Tres
```
