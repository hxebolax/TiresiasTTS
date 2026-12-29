#!/bin/sh
# Compila la app de macOS con sus voces, para Intel y Apple Silicon.
#
#   apple/compilar.sh                       firma local, sin identidad
#   apple/compilar.sh "Apple Development"   con un certificado del llavero
#
# Hacen falta Rust y las herramientas de Xcode (xcode-select --install). Deja en dist/
# la app comprimida, con la herramienta tiresias-cli. No usa ningún proyecto de Xcode.
set -eu
cd "$(dirname "$0")/.."
identidad=${1:--}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
numero=$(echo "$version" | awk -F. '{ print $1 * 65536 + $2 * 256 + $3 }')
export MACOSX_DEPLOYMENT_TARGET=13.0
trabajo=target/apple
app="$trabajo/Tiresias TTS.app"
ext="$app/Contents/PlugIns/VozTiresias.appex"
rm -rf "$trabajo"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$ext/Contents/MacOS" dist

for arq in aarch64 x86_64; do
	rustup target add $arq-apple-darwin
	cargo build --release --locked --target $arq-apple-darwin -p tiresias-apple -p tiresias-cli
done
sdk=$(xcrun --sdk macosx --show-sdk-path)
for arq in aarch64 x86_64; do
	swift=$arq
	[ $arq = aarch64 ] && swift=arm64
	comunes="-O -sdk $sdk -target $swift-apple-macosx13.0 -import-objc-header apple/motor/tiresias_apple.h target/$arq-apple-darwin/release/libtiresias_apple.a"
	# shellcheck disable=SC2086
	swiftc $comunes -parse-as-library -module-name TiresiasTTS apple/Motor.swift apple/app/App.swift -o "$trabajo/app-$arq"
	# El programa de una extensión no tiene «main»: empieza en NSExtensionMain.
	# shellcheck disable=SC2086
	swiftc $comunes -parse-as-library -application-extension -module-name VozTiresias -Xlinker -e -Xlinker _NSExtensionMain \
		-framework Foundation -framework AVFoundation -framework AudioToolbox apple/Motor.swift apple/extension/Voz.swift -o "$trabajo/voz-$arq"
done
lipo -create "$trabajo/app-aarch64" "$trabajo/app-x86_64" -output "$app/Contents/MacOS/TiresiasTTS"
lipo -create "$trabajo/voz-aarch64" "$trabajo/voz-x86_64" -output "$ext/Contents/MacOS/VozTiresias"
lipo -create target/aarch64-apple-darwin/release/tiresias-cli target/x86_64-apple-darwin/release/tiresias-cli -output "$trabajo/tiresias-cli"
strip -x "$app/Contents/MacOS/TiresiasTTS" "$ext/Contents/MacOS/VozTiresias" "$trabajo/tiresias-cli"
sed "s/VERSION/$version/; s/NUMERO/$numero/" apple/app/Info.plist > "$app/Contents/Info.plist"
sed "s/VERSION/$version/; s/NUMERO/$numero/" apple/extension/Info.plist > "$ext/Contents/Info.plist"
cp LICENSE NOTICE "$app/Contents/Resources/"
plutil -lint "$app/Contents/Info.plist" "$ext/Contents/Info.plist"

codesign --force --sign "$identidad" --options runtime "$trabajo/tiresias-cli"
codesign --force --sign "$identidad" --options runtime --entitlements apple/extension/permisos.plist "$ext"
codesign --force --sign "$identidad" --options runtime "$app"
codesign --verify --deep --strict "$app"

nombre=tiresias-tts-$version-macos
mkdir -p "$trabajo/$nombre"
cp -R "$app" "$trabajo/tiresias-cli" apple/LEEME.txt LICENSE NOTICE "$trabajo/$nombre/"
rm -f "dist/$nombre.zip"
(cd "$trabajo" && ditto -c -k --keepParent "$nombre" "../../dist/$nombre.zip")
echo "Listo: dist/$nombre.zip"
