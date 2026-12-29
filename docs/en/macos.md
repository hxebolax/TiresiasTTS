# Tiresias on the Mac

The "Tiresias TTS" app adds the Tiresias voices to macOS, for VoiceOver, for spoken content and for any program that uses the system voices.

Versión en español: [docs/es/macos.md](../es/macos.md).

It is the newest version and the least tested: on a server with macOS 15 the system finds the voices and speaks with them, but nobody has used it with VoiceOver yet. If you try it, tell us how it goes in [Issues](https://github.com/hxebolax/TiresiasTTS/issues).

## Requirements

- macOS 13 or later.
- Apple or Intel processor.

## Installing

1. Open `tiresias-tts-1.3.1-macos.zip`. It creates a folder with the app.
2. Copy "Tiresias TTS" to the Applications folder.
3. Open the app. macOS will warn that it does not know the developer and will not open it.
4. Go to System Settings, Privacy & Security, and press "Open Anyway". Confirm with your password.
5. Once the app has been opened, the voices are offered to the system.

## Choosing the voice

- VoiceOver: System Settings, Accessibility, VoiceOver, Speech. Also in VoiceOver Utility.
- Spoken content: System Settings, Accessibility, Spoken Content, System voice.

The voices start with "Tiresias" and are listed under their language: for example, "Tiresias Manto". Those of dialects have theirs in parentheses.

## If the voices do not appear

The app is not signed with an Apple certificate, because it costs money every year. On the test server the voices appear without that signature, but an ordinary Mac is stricter and may not offer them. Try in this order:

1. Check that the app is in Applications, open it and restart the Mac.
2. Sign the app yourself, as explained below.

The app window, with its button to try the voice, and the `tiresias-cli` tool do not depend on the signature.

### Signing the app with a free Apple account

1. Install Xcode from the App Store and open it once.
2. In Xcode, open Settings, Accounts, and add your Apple account. Press "Manage Certificates" and create one of type "Apple Development".
3. Install Rust from [rustup.rs](https://rustup.rs).
4. In the Terminal app, download the project:

```
git clone https://github.com/hxebolax/TiresiasTTS.git
```

```
cd TiresiasTTS
```

5. Build and sign:

```
apple/compilar.sh "Apple Development"
```

6. Copy the app left in `target/apple` to the Applications folder, open it and restart the Mac.

## Settings

The app window has a start tab and three more, Voice, Sound and Reading, with the same settings as on Windows, except the maximum rate and the sample rate, which macOS decides. Each control has its explanation, which VoiceOver reads as a hint. Changes are saved by themselves and are heard in the next sentence.

The rate, pitch and volume you choose in VoiceOver are added to these.

- Settings: `~/Library/Application Support/TiresiasTTS/ajustes.txt`.
- Dictionary: `diccionario.txt`, in the same folder. The "Open the dictionary" button creates it and opens it.

## The tiresias-cli tool

It is in the downloaded folder. The first time you have to remove its mark of having been downloaded from the Internet. In Terminal, inside that folder:

```
xattr -d com.apple.quarantine tiresias-cli
```

```
./tiresias-cli -i en-US "Hello, I am Tiresias"
```

It leaves the sound in `salida.wav`.

## Uninstalling

Drag "Tiresias TTS" from Applications to the Trash. To delete the settings as well, delete the folder `~/Library/Application Support/TiresiasTTS`.

## For developers

- `apple/extension/Voz.swift`: the extension, an `AVSpeechSynthesisProviderAudioUnit`.
- `apple/app/App.swift`: the app, in SwiftUI. With `--probar` it checks that macOS sees the voices and speaks with one.
- `apple/motor`: the engine as a static library, with a few C functions for Swift.
- `apple/compilar.sh`: builds and signs everything. There is no Xcode project.

The extension lives in a sandbox and may only read the settings folder. To validate the voice:

```
auval -v ausp tire Tres
```
