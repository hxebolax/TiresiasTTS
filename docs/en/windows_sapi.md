# SAPI 5 voices for Windows

SAPI 5 is the Windows voice system used by JAWS, Balabolka, book readers and many other programs. This package adds the Tiresias voices to that system.

If you use NVDA, the add-on is a better choice: it has more settings and responds sooner. You can have both installed.

Versión en español: [docs/es/windows_sapi.md](../es/windows_sapi.md).

## Requirements

- 64-bit Windows 10 or 11.
- Administrator permission to install and to change the list of voices.

The voices work in 64-bit and 32-bit programs. On Windows for ARM they are only offered to emulated PC programs.

## Installing

1. Open `TiresiasTTS-1.3.5-SAPI5.exe`.
2. If a SmartScreen warning appears, press "More info" and then "Run anyway". It appears because the program has no commercial signature.
3. Accept the administrator permission.
4. At the end, leave the box to open the settings checked if you want to choose languages and voices.

The installer never closes other programs. If you update while a program is speaking with these voices, the part in use is replaced when you restart.

Installation without windows, for administrators:

```
TiresiasTTS-1.3.5-SAPI5.exe /VERYSILENT /SUPPRESSMSGBOXES
```

## Using the voices

In the voice list of each program they appear with the name of the character and the language, for example "Tiresias TTS Manto - English (United States)".

- JAWS: add the SAPI 5 voices in the voice or voice profile manager.
- Programs in general: look for the voice list in their options.
- Windows Narrator does not accept SAPI 5 voices from other makers.

If a program was already open when you installed, close it and open it again.

## Tiresias voice settings

The program is in the Start menu. It is a window with tabs, made of standard Windows controls. F1 or Control+H explains the control that has the focus.

Changes are saved when you press OK or Apply and are heard from the next sentence. The sample rate is the exception: it changes when the program selects the voice again.

### Voices tab

- Languages of the voices: check the languages you want with the space bar.
- Voices: check the characters.

Programs will find each character in each checked language. Windows asks for administrator permission only if you change this list. At first, the language of Windows, American English and the ten voices are checked.

- Check for updates: asks GitHub whether there is a new version. If there is one, it says what changes and, if you accept, downloads it, checks that it has the signature of the author, closes this window and opens the installer. The settings and the chosen voices are kept.
- Check when this window opens: does the same on its own, every six hours at most. At first it is checked.

### Voice tab

- Normal rate: how fast it speaks when the program asks for its normal rate. 50 is the natural pace.
- Maximum rate: how many times faster than normal it speaks with the rate of the program at its highest. From 3 to 12; at first, 6.
- Pitch, inflection and head size: 50 is the own value of each voice.
- Volume, roughness and breathiness.

### Sound tab

Sound character, sample rate, treble, bass, consonant clarity, tension and emphasis.

### Reading tab

Text reading, number reading, question intonation, pauses in milliseconds, emojis, spelling rate, repeated emojis, English words and phonetic spelling.

### Buttons

- Try the voice: speaks a sentence with the settings on the screen, without saving them. It uses the language and the character selected in the Voices tab.
- Open the dictionary: opens a text file with one word per line, an equals sign and how it should sound. For example, `nvda=en vee dee ay`.
- Factory values: returns all the settings to their initial value, after asking. It does not change the languages, the voices or the dictionary.

## Where everything is stored

- Settings: `%APPDATA%\TiresiasTTS\ajustes.txt`. It is a text file with `key=value` lines. The keys are in [Parameters and voices](parametros.md).
- Dictionary: `%APPDATA%\TiresiasTTS\diccionario.txt`.
- Search for new versions: `%APPDATA%\TiresiasTTS\actualizaciones.txt`.
- Program: `C:\Program Files\Tiresias TTS`.

## Uninstalling

From Settings, Apps, "Tiresias TTS SAPI 5". The uninstaller removes the voices from Windows and asks whether you also want to delete your settings and your dictionary.

## Troubleshooting

- The voices do not appear in a program: open "Tiresias voice settings", change a box in the Voices tab, set it back if you want, and press OK each time. Then restart the program.
- The program shows voices in a language you do not want: uncheck it in the Voices tab.
- The voice is too fast or too slow with the rate of the program at its highest: change the maximum rate.
- Your settings differ from those a program uses: settings belong to each Windows user. A program that runs as another user uses those of that user.

## For developers

- `sapi/src/com.rs`: the types and function tables of COM and SAPI, written by hand. There are no dependencies.
- `sapi/src/voz.rs`: the object that speaks, with `ISpTTSEngine` and `ISpObjectWithToken`.
- `sapi/src/registro.rs`: registering and unregistering the voices.
- `sapi/src/ventana.rs`: the settings window. The options come from the table in `comun/src/opciones.rs`.
- `sapi/src/actualizador.rs`: the new versions. It uses WinHTTP and the cryptography of Windows.
- `sapi/instalador/tiresias.iss`: the installer, for Inno Setup 6.

`TiresiasVoces.exe` accepts these commands, with administrator permission:

- `/registrar`: registers the saved voices, or the initial ones.
- `/registrar es-ES,en-US manto,eco`: changes the selection to these languages and characters.
- `/desregistrar`: removes them all.

The SAPI rate, from -10 to 10, becomes a multiplier: 0 is the configured pace, 10 the maximum rate and -10 a third. The SAPI pitch rises one octave every 24 steps.

To test without administrator permission, the `registrar_usuario` example registers a few voices only for your user and `sapi\pruebas\probar_sapi.ps1 -Usuario` speaks with them:

```
cargo run --release -p tiresias-sapi --example registrar_usuario -- C:\path\x64\TiresiasSapi.dll C:\path\x86\TiresiasSapi.dll
```

```
cargo run --release -p tiresias-sapi --example registrar_usuario -- quitar
```
