# Tiresias on Linux

On Linux, programs speak through Speech Dispatcher, the speech service used by Orca, browsers and many others. This package adds the Tiresias voices to it.

Versión en español: [docs/es/linux.md](../es/linux.md).

## Requirements

- Speech Dispatcher 0.11 or later. To find out your version: `speech-dispatcher --version`.
- A 64-bit PC (x86_64) or 64-bit ARM (aarch64).

The programs do not depend on any system library, so they work on any distribution.

## Installing

### Debian, Ubuntu and derivatives

```
sudo apt install ./tiresias-tts_1.3.6_amd64.deb
```

On ARM, the file is `tiresias-tts_1.3.6_arm64.deb`.

### Fedora, Arch, openSUSE and the rest

```
tar xzf tiresias-tts-1.3.6-linux-x86_64.tar.gz
```

```
cd tiresias-tts-1.3.6-linux-x86_64
```

```
sudo ./instalar.sh
```

The script looks for the module folder of your distribution. If it does not find it, state it like this:

```
sudo MODULOS=/path/to/the/modules ./instalar.sh
```

### After installing

Log out and in again, or restart the service:

```
killall speech-dispatcher
```

Check that it speaks:

```
spd-say -o tiresias -l en "Hello, I am Tiresias"
```

## Using it in Orca

1. Open the Orca preferences with Insert+Space.
2. Go to the "Voice" tab.
3. Under "Speech synthesizer", choose "tiresias".
4. Under "Person", choose the voice.

Voices are named with the character and the language, for example `Manto-en-US`.

## Making it the voice of the whole system

In `/etc/speech-dispatcher/speechd.conf`, or in `~/.config/speech-dispatcher/speechd.conf` for one person only:

```
DefaultModule tiresias
```

If that file has `AddModule` lines with no number sign in front, the service does not look for modules by itself. Add this one:

```
AddModule "tiresias" "sd_tiresias" "tiresias.conf"
```

## Settings

There is no settings window: they are written in a text file.

- For one person: `~/.config/tiresias/ajustes.txt`.
- For the whole computer: `/etc/tiresias/ajustes.txt`. Those of each person take precedence.

Each line is `key=value`. Example:

```
velocidad_maxima=8
brillo=60
claridad=70
abreviaturas=0
```

- `velocidad_maxima`: how many times faster than normal it speaks with the Orca rate at its highest. From 3 to 12; at first, 6.
- `voz` and `idioma`: the voice and language used if the program does not ask for others.
- The other keys are in [Parameters and voices](parametros.md) and are listed by `tiresias-cli --parametros`.

Changes are heard in the next sentence, without restarting anything.

The dictionary is `~/.config/tiresias/diccionario.txt`, with lines such as `nvda=en vee dee ay`.

## Uninstalling

With the .deb package:

```
sudo apt remove tiresias-tts
```

With the script:

```
sudo ./instalar.sh quitar
```

## Troubleshooting

- `spd-say -O` does not show "tiresias": restart the service with `killall speech-dispatcher` and check whether your `speechd.conf` has `AddModule` lines.
- It appears but there is no sound: your Speech Dispatcher may be older than 0.11. The module hands the sound to the service, and old versions cannot receive it.
- Another voice speaks instead of Tiresias: the service switches modules when one fails. Look at the log in `~/.cache/speech-dispatcher/log`, or in `$XDG_RUNTIME_DIR/speech-dispatcher/log`.

## For developers

- `linux/src/main.rs`: the `sd_tiresias` module. It speaks the Speech Dispatcher protocol over standard input and output and hands the sound to the service.
- `linux/src/mensaje.rs`: how what the service asks for becomes engine settings.
- `linux/paquete/empaquetar.sh`: makes the .deb and the .tar.gz.
- `linux/paquete/probar.sh`: tests the module with a separate service, which makes no sound and does not touch that of the computer.

The rate, from -100 to 100, becomes a multiplier: 0 is the configured pace, 100 the maximum rate and -100 a third. The pitch rises one octave at 100 and falls one at -100.

How to build it: [Building](compilacion.md#building-the-linux-module).
