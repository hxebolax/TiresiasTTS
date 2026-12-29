#!/bin/sh
# Prueba el módulo con un Speech Dispatcher aparte: no toca el del equipo ni suena.
#   linux/paquete/probar.sh CARPETA
# CARPETA es la que tiene sd_tiresias. El sonido va a un fichero con ALSA y se mide.
set -eu
modulos=$(cd "$1" && pwd)
t=$(mktemp -d)
trap 'kill "$servicio" 2>/dev/null || true; rm -rf "$t"' EXIT
mkdir -p "$t/modulos" "$t/etc/modules" "$t/casa/.config/tiresias" "$t/registro"
cp "$modulos/sd_tiresias" "$t/modulos/"
chmod 755 "$t/modulos/sd_tiresias"
: > "$t/etc/modules/tiresias.conf"
cat > "$t/etc/speechd.conf" <<FIN
LogLevel 4
AudioOutputMethod "alsa"
AudioALSADevice "default"
DefaultVolume 100
DefaultModule tiresias
DefaultLanguage es
SymbolsPreproc "char"
FIN
# Salida a un fichero, sin tarjeta de sonido.
cat > "$t/casa/.asoundrc" <<FIN
pcm.!default { type file slave.pcm "null" file "$t/sonido.raw" format raw }
FIN
export HOME="$t/casa" XDG_CONFIG_HOME="$t/casa/.config" SPEECHD_ADDRESS="unix_socket:$t/s"
unset PULSE_SERVER DISPLAY || true
speech-dispatcher -s -c unix_socket -S "$t/s" -C "$t/etc" -m "$t/modulos" -L "$t/registro" -P "$t/pid" -t 0 &
servicio=$!
n=0
while [ ! -S "$t/s" ] && [ $n -lt 50 ]; do sleep 0.1; n=$((n + 1)); done

fallo() {
	echo "FALLO: $1" >&2
	tail -n 40 "$t/registro/speech-dispatcher.log" >&2
	exit 1
}
medir() { # octetos nuevos de sonido tras decir algo
	antes=$(stat -c %s "$t/sonido.raw" 2>/dev/null || echo 0)
	timeout 20 spd-say -w "$@" || fallo "spd-say $*"
	sleep 0.3
	echo $(($(stat -c %s "$t/sonido.raw" 2>/dev/null || echo 0) - antes))
}
spd-say -O | grep -q tiresias || fallo "el servicio no encuentra el módulo"
echo "bien: el servicio encuentra el módulo"
voces=$(spd-say -o tiresias -L | grep -c -- "-es-ES")
[ "$voces" -ge 10 ] || fallo "solo hay $voces voces en español de España"
echo "bien: lista de voces"
normal=$(medir -o tiresias -l es "Hola, esto es una prueba de la voz de Tiresias en Linux.")
[ "$normal" -gt 60000 ] || fallo "apenas hay sonido: $normal octetos"
rapida=$(medir -o tiresias -l es -r 100 "Hola, esto es una prueba de la voz de Tiresias en Linux.")
[ $((rapida * 2)) -lt "$normal" ] || fallo "la velocidad no cambia: $normal y $rapida octetos"
echo "bien: habla y cambia de velocidad ($normal y $rapida octetos)"
otra=$(medir -o tiresias -y Manto-en-US "Hello, this is another voice.")
[ "$otra" -gt 30000 ] || fallo "la voz elegida por su nombre no suena"
marcas=$(medir -o tiresias -x "<speak>Uno <mark name='a'/> dos &amp; tres.</speak>")
[ "$marcas" -gt 20000 ] || fallo "el SSML no suena"
echo "bien: voz por su nombre y SSML"
inicio=$(date +%s)
spd-say -o tiresias "$(yes 'Una frase larga que se va a cortar.' | head -n 200)"
sleep 0.5
spd-say -S
corta=$(medir -o tiresias "Ya está.")
[ $(($(date +%s) - inicio)) -lt 15 ] || fallo "no se calla"
[ "$corta" -gt 5000 ] || fallo "no habla después de callar"
echo "bien: se calla y vuelve a hablar"
