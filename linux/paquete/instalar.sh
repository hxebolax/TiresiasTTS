#!/bin/sh
# Instala Tiresias TTS en Speech Dispatcher. Con «quitar», lo desinstala.
# Installs Tiresias TTS in Speech Dispatcher. With "quitar", it removes it.
#
#   sudo ./instalar.sh
#   sudo ./instalar.sh quitar
#
# DESTDIR sirve para preparar un paquete sin tocar el sistema.
set -eu
cd "$(dirname "$0")"

if [ -z "${DESTDIR:-}" ] && [ "$(id -u)" -ne 0 ]; then
	echo "Hace falta ser administrador: sudo ./instalar.sh" >&2
	echo "Administrator rights are needed: sudo ./instalar.sh" >&2
	exit 1
fi

# Cada distribución guarda los módulos en un sitio distinto.
modulos="${MODULOS:-}"
if [ -z "$modulos" ] && command -v pkg-config >/dev/null 2>&1; then
	modulos=$(pkg-config --variable=modulebindir speech-dispatcher 2>/dev/null || true)
fi
if [ -z "$modulos" ]; then
	for d in /usr/lib/speech-dispatcher-modules /usr/libexec/speech-dispatcher-modules \
		/usr/lib64/speech-dispatcher-modules /usr/lib/*/speech-dispatcher-modules \
		/usr/local/libexec/speech-dispatcher-modules; do
		if [ -d "$d" ]; then
			modulos=$d
			break
		fi
	done
fi
if [ -z "$modulos" ]; then
	echo "No se encuentra Speech Dispatcher. Instálelo primero (paquete speech-dispatcher)." >&2
	echo "Speech Dispatcher was not found. Install it first (package speech-dispatcher)." >&2
	exit 1
fi

raiz="${DESTDIR:-}"
if [ "${1:-}" = quitar ]; then
	rm -f "$raiz$modulos/sd_tiresias" "$raiz/usr/bin/tiresias-cli" "$raiz/etc/speech-dispatcher/modules/tiresias.conf"
	echo "Tiresias TTS se ha quitado. Los ajustes siguen en /etc/tiresias y ~/.config/tiresias."
	echo "Tiresias TTS was removed. The settings are still in /etc/tiresias and ~/.config/tiresias."
	exit 0
fi

mkdir -p "$raiz$modulos" "$raiz/usr/bin" "$raiz/etc/speech-dispatcher/modules" "$raiz/etc/tiresias"
install -m 755 sd_tiresias "$raiz$modulos/sd_tiresias"
install -m 755 tiresias-cli "$raiz/usr/bin/tiresias-cli"
install -m 644 tiresias.conf "$raiz/etc/speech-dispatcher/modules/tiresias.conf"
# Los ajustes de una instalación anterior se respetan.
[ -e "$raiz/etc/tiresias/ajustes.txt" ] || install -m 644 ajustes.txt "$raiz/etc/tiresias/ajustes.txt"

[ -n "$raiz" ] && exit 0
echo "Tiresias TTS está instalado. Cierre la sesión y vuelva a entrar, o ejecute: killall speech-dispatcher"
echo "Para probarlo: spd-say -o tiresias -l es \"Hola, soy Tiresias\""
echo "Tiresias TTS is installed. Log out and in again, or run: killall speech-dispatcher"
echo "To try it: spd-say -o tiresias -l en \"Hello, I am Tiresias\""
if grep -qs '^[[:space:]]*AddModule' /etc/speech-dispatcher/speechd.conf; then
	echo
	echo "Su speechd.conf enumera los módulos a mano. Añada esta línea a /etc/speech-dispatcher/speechd.conf:"
	echo "Your speechd.conf lists its modules by hand. Add this line to /etc/speech-dispatcher/speechd.conf:"
	echo 'AddModule "tiresias" "sd_tiresias" "tiresias.conf"'
fi
