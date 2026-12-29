#!/bin/sh
# Hace los paquetes de Linux con los programas ya compilados:
#   linux/paquete/empaquetar.sh x86_64    (o aarch64)
# Deja en dist/ un .deb y un .tar.gz. Necesita dpkg-deb.
set -eu
cd "$(dirname "$0")/../.."
arq=$1
case $arq in
	x86_64) deb=amd64 ;;
	aarch64) deb=arm64 ;;
	*) echo "Arquitectura desconocida: $arq" >&2; exit 1 ;;
esac
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
compilado=target/$arq-unknown-linux-musl/release
trabajo=$(mktemp -d)
trap 'rm -rf "$trabajo"' EXIT

nombre=tiresias-tts-$version-linux-$arq
mkdir -p "$trabajo/$nombre" dist
cp "$compilado/sd_tiresias" "$compilado/tiresias-cli" linux/paquete/instalar.sh linux/paquete/tiresias.conf \
	linux/paquete/ajustes.txt linux/paquete/LEEME.txt LICENSE NOTICE CHANGELOG.md "$trabajo/$nombre/"
chmod 644 "$trabajo/$nombre"/*
chmod 755 "$trabajo/$nombre" "$trabajo/$nombre/sd_tiresias" "$trabajo/$nombre/tiresias-cli" "$trabajo/$nombre/instalar.sh"
tar -C "$trabajo" --owner=0 --group=0 --numeric-owner -czf "dist/$nombre.tar.gz" "$nombre"

raiz=$trabajo/deb
mkdir -p "$raiz/DEBIAN" "$raiz/usr/share/doc/tiresias-tts"
chmod 755 "$raiz"
DESTDIR=$raiz MODULOS=/usr/lib/speech-dispatcher-modules "$trabajo/$nombre/instalar.sh"
cp linux/paquete/LEEME.txt NOTICE "$raiz/usr/share/doc/tiresias-tts/"
cp LICENSE "$raiz/usr/share/doc/tiresias-tts/copyright"
gzip -9nc CHANGELOG.md > "$raiz/usr/share/doc/tiresias-tts/changelog.gz"
cat > "$raiz/DEBIAN/control" <<FIN
Package: tiresias-tts
Version: $version
Architecture: $deb
Maintainer: Héctor J. Benítez Corredera <hxebolax@users.noreply.github.com>
Section: sound
Priority: optional
Installed-Size: $(du -sk "$raiz" | cut -f1)
Depends: speech-dispatcher (>= 0.11)
Homepage: https://github.com/hxebolax/TiresiasTTS
Description: Voz por formantes clara y rápida para lectores de pantalla
 Módulo de Speech Dispatcher para que Orca y los demás programas hablen con las
 voces de Tiresias: diez voces en veinticinco idiomas y dialectos, sin conexión.
FIN
printf '%s\n' /etc/speech-dispatcher/modules/tiresias.conf /etc/tiresias/ajustes.txt > "$raiz/DEBIAN/conffiles"
chmod 644 "$raiz/usr/share/doc/tiresias-tts"/*
find "$raiz" -type d -exec chmod 755 {} +
dpkg-deb --root-owner-group -Zxz --build "$raiz" "dist/tiresias-tts_${version}_$deb.deb"
