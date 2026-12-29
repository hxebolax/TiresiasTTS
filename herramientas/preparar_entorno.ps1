# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright (C) 2026 Hector J. Benitez Corredera
#
# Prepara el entorno de compilacion de Tiresias DENTRO de la carpeta "entorno"
# del proyecto, sin instalar nada en el sistema.
#
#   - JDK 17 (Temurin)                      -> entorno\jdk
#   - Android SDK (plataforma, build-tools,
#     platform-tools con adb, NDK)          -> entorno\android-sdk
#   - Gradle                                -> entorno\gradle
#   - Cache de Gradle (solo con -Origen)    -> entorno\gradle-home
#   - Rust (solo si no hay cargo en el PATH) -> entorno\rust
#   - Destinos Android de Rust
#   - Python de pruebas (opcional)          -> entorno\python-pruebas
#
# Uso:
#   powershell -NoProfile -ExecutionPolicy Bypass -File herramientas\preparar_entorno.ps1
#   ... -Origen "D:\otro\proyecto\entorno"   copia en vez de descargar (mucho mas rapido)
#   ... -ConPruebas                          crea tambien el Python del reconocedor de voz
#   ... -SinCacheGradle                      con -Origen, no copia la cache de Gradle
#   ... -Simular                             dice lo que haria sin hacer nada
#
# Es idempotente: lo que ya existe no se vuelve a descargar.
# Al instalar el Android SDK se aceptan las licencias de Google.
# Este fichero no lleva tildes a proposito: PowerShell 5.1 lee los .ps1 sin BOM como ANSI.

param(
	[string]$Origen = "",
	[switch]$ConPruebas,
	[switch]$SinCacheGradle,
	[switch]$Simular,
	[string]$Api = "36",
	[string]$BuildTools = "36.0.0",
	[string]$Ndk = "27.0.12077973",
	[string]$GradleVersion = "8.14.3",
	[string]$JdkUrl = "https://api.adoptium.net/v3/binary/latest/17/ga/windows/x64/jdk/hotspot/normal/eclipse",
	[string]$SdkToolsUrl = "https://dl.google.com/android/repository/commandlinetools-win-11076708_latest.zip"
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$Raiz = Split-Path -Parent $PSScriptRoot
$Entorno = Join-Path $Raiz "entorno"
$Descargas = Join-Path $Entorno "descargas"

function Decir($t) { Write-Host $t }

function Descargar($Url, $Destino) {
	if (Test-Path $Destino) { return }
	if ($Simular) { Decir "  [simulacion] descargaria $Url"; return }
	New-Item -ItemType Directory -Force (Split-Path -Parent $Destino) | Out-Null
	$Parcial = "$Destino.parcial"
	for ($i = 1; $i -le 3; $i++) {
		try {
			Decir "  Descargando $Url (intento $i)..."
			Invoke-WebRequest -UseBasicParsing -Uri $Url -OutFile $Parcial -TimeoutSec 1800
			Move-Item -Force $Parcial $Destino
			return
		} catch {
			Decir "  Fallo la descarga: $($_.Exception.Message)"
			Start-Sleep -Seconds 3
		}
	}
	throw "No se pudo descargar $Url"
}

function Extraer($Zip, $Destino) {
	if ($Simular) { Decir "  [simulacion] extraeria $Zip en $Destino"; return }
	$Tmp = "$Destino.tmp"
	if (Test-Path $Tmp) { Remove-Item -Recurse -Force $Tmp }
	Expand-Archive -Path $Zip -DestinationPath $Tmp -Force
	# Si el ZIP trae una unica carpeta raiz, se usa su contenido.
	$Hijos = @(Get-ChildItem $Tmp)
	if ($Hijos.Count -eq 1 -and $Hijos[0].PSIsContainer) {
		Move-Item $Hijos[0].FullName $Destino
		Remove-Item -Recurse -Force $Tmp
	} else {
		Move-Item $Tmp $Destino
	}
}

function Copiar($Desde, $Hasta, [string[]]$SinCarpetas = @()) {
	if ($Simular) { Decir "  [simulacion] copiaria $Desde en $Hasta"; return }
	$Opciones = @($Desde, $Hasta, "/E", "/MT:16", "/NFL", "/NDL", "/NJH", "/NJS", "/NP", "/R:1", "/W:1")
	if ($SinCarpetas.Count -gt 0) { $Opciones += "/XD"; $Opciones += $SinCarpetas }
	& robocopy @Opciones | Out-Null
	if ($LASTEXITCODE -ge 8) { throw "Fallo la copia de $Desde" }
}

Decir "Preparando el entorno en $Entorno"
if (-not $Simular) { New-Item -ItemType Directory -Force $Entorno | Out-Null }

# --- JDK ---
$Jdk = Join-Path $Entorno "jdk"
if (Test-Path (Join-Path $Jdk "bin\java.exe")) {
	Decir "JDK: ya esta."
} elseif ($Origen -and (Test-Path (Join-Path $Origen "jdk\bin\java.exe"))) {
	Decir "JDK: copiando de $Origen"
	Copiar (Join-Path $Origen "jdk") $Jdk
} else {
	Decir "JDK: descargando Temurin 17"
	$Zip = Join-Path $Descargas "jdk17.zip"
	Descargar $JdkUrl $Zip
	Extraer $Zip $Jdk
}

# --- Gradle ---
$Gradle = Join-Path $Entorno "gradle"
if (Test-Path (Join-Path $Gradle "bin\gradle.bat")) {
	Decir "Gradle: ya esta."
} elseif ($Origen -and (Test-Path (Join-Path $Origen "gradle\bin\gradle.bat"))) {
	Decir "Gradle: copiando de $Origen"
	Copiar (Join-Path $Origen "gradle") $Gradle
} else {
	Decir "Gradle: descargando $GradleVersion"
	$Zip = Join-Path $Descargas "gradle-$GradleVersion.zip"
	Descargar "https://services.gradle.org/distributions/gradle-$GradleVersion-bin.zip" $Zip
	Extraer $Zip $Gradle
}

# --- Android SDK ---
$Sdk = Join-Path $Entorno "android-sdk"
$Paquetes = @("platform-tools", "platforms;android-$Api", "build-tools;$BuildTools", "ndk;$Ndk")
$Completo = (Test-Path (Join-Path $Sdk "platforms\android-$Api")) -and (Test-Path (Join-Path $Sdk "build-tools\$BuildTools")) -and (Test-Path (Join-Path $Sdk "ndk\$Ndk")) -and (Test-Path (Join-Path $Sdk "platform-tools\adb.exe"))
if ($Completo) {
	Decir "Android SDK: ya esta."
} elseif ($Origen -and (Test-Path (Join-Path $Origen "android-sdk\platforms"))) {
	Decir "Android SDK: copiando de $Origen (sin el emulador ni sus imagenes)"
	Copiar (Join-Path $Origen "android-sdk") $Sdk @("emulator", "system-images")
	$Falta = @()
	if (-not (Test-Path (Join-Path $Sdk "platforms\android-$Api"))) { $Falta += "platforms;android-$Api" }
	if (-not (Test-Path (Join-Path $Sdk "build-tools\$BuildTools"))) { $Falta += "build-tools;$BuildTools" }
	if (-not (Test-Path (Join-Path $Sdk "ndk\$Ndk"))) { $Falta += "ndk;$Ndk" }
	if ($Falta.Count -gt 0 -and -not $Simular) {
		Decir "  AVISO: el entorno copiado no trae: $($Falta -join ', '). Vuelva a ejecutar sin -Origen para descargarlo."
	}
} else {
	Decir "Android SDK: descargando las herramientas de linea de ordenes"
	$Zip = Join-Path $Descargas "cmdline-tools.zip"
	Descargar $SdkToolsUrl $Zip
	$Tools = Join-Path $Sdk "cmdline-tools\latest"
	if (-not (Test-Path (Join-Path $Tools "bin\sdkmanager.bat"))) {
		if (-not $Simular) { New-Item -ItemType Directory -Force (Join-Path $Sdk "cmdline-tools") | Out-Null }
		Extraer $Zip $Tools
	}
	if ($Simular) {
		Decir "  [simulacion] instalaria: $($Paquetes -join ', ')"
	} else {
		$env:JAVA_HOME = $Jdk
		$env:PATH = "$Jdk\bin;$env:PATH"
		$Sdkmanager = Join-Path $Tools "bin\sdkmanager.bat"
		Decir "  Aceptando las licencias del Android SDK de Google..."
		$Si = ("y`n" * 40)
		$Si | & $Sdkmanager --sdk_root="$Sdk" --licenses | Out-Null
		foreach ($P in $Paquetes) {
			Decir "  Instalando $P ..."
			$Si | & $Sdkmanager --sdk_root="$Sdk" "$P" | Out-Null
			if ($LASTEXITCODE -ne 0) { throw "No se pudo instalar $P" }
		}
	}
}

# --- Cache de Gradle (solo se copia; si no, Gradle la llena en la primera compilacion) ---
$GradleHome = Join-Path $Entorno "gradle-home"
if (Test-Path (Join-Path $GradleHome "caches")) {
	Decir "Cache de Gradle: ya esta."
} elseif ($Origen -and -not $SinCacheGradle -and (Test-Path (Join-Path $Origen "gradle-home\caches"))) {
	Decir "Cache de Gradle: copiando de $Origen"
	Copiar (Join-Path $Origen "gradle-home") $GradleHome @("daemon", "workers", "notifications")
} else {
	Decir "Cache de Gradle: se llenara en la primera compilacion (hace falta Internet)."
}

# --- Rust ---
$Cargo = Get-Command cargo -ErrorAction SilentlyContinue
$RustLocal = Join-Path $Entorno "rust"
if (Test-Path (Join-Path $RustLocal "cargo\bin\cargo.exe")) {
	$env:RUSTUP_HOME = Join-Path $RustLocal "rustup"
	$env:CARGO_HOME = Join-Path $RustLocal "cargo"
	$env:PATH = "$RustLocal\cargo\bin;$env:PATH"
	Decir "Rust: se usa el del proyecto."
} elseif ($Cargo) {
	Decir "Rust: se usa el del sistema ($($Cargo.Source))."
} else {
	Decir "Rust: instalando en $RustLocal"
	$Init = Join-Path $Descargas "rustup-init.exe"
	Descargar "https://win.rustup.rs/x86_64" $Init
	if (-not $Simular) {
		$env:RUSTUP_HOME = Join-Path $RustLocal "rustup"
		$env:CARGO_HOME = Join-Path $RustLocal "cargo"
		& $Init -y --no-modify-path --profile minimal --default-toolchain stable
		if ($LASTEXITCODE -ne 0) { throw "No se pudo instalar Rust" }
		$env:PATH = "$RustLocal\cargo\bin;$env:PATH"
		Decir "  AVISO: Rust necesita ademas el enlazador de Visual Studio (Build Tools con 'Desarrollo para el escritorio con C++')."
	}
}
if ($Simular) {
	Decir "  [simulacion] anadiria los destinos de Android, Windows y Linux de Rust"
} else {
	foreach ($D in @("aarch64-linux-android", "armv7-linux-androideabi", "x86_64-linux-android", "x86_64-pc-windows-msvc", "i686-pc-windows-msvc", "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl")) {
		& rustup target add $D | Out-Null
		if ($LASTEXITCODE -ne 0) { throw "No se pudo anadir el destino $D" }
	}
	Decir "Rust: destinos de Android, Windows y Linux listos."
}

# --- Python de pruebas (opcional) ---
if ($ConPruebas) {
	$Py = Join-Path $Entorno "python-pruebas"
	if (Test-Path (Join-Path $Py "Scripts\python.exe")) {
		Decir "Python de pruebas: ya esta."
	} elseif ($Simular) {
		Decir "  [simulacion] crearia $Py con numpy y faster-whisper"
	} else {
		Decir "Python de pruebas: creando el entorno virtual"
		& python -m venv $Py
		if ($LASTEXITCODE -ne 0) { throw "Hace falta Python 3.10 o superior en el PATH para las pruebas" }
		& (Join-Path $Py "Scripts\python.exe") -m pip install --quiet --disable-pip-version-check numpy faster-whisper
		if ($LASTEXITCODE -ne 0) { throw "No se pudieron instalar los paquetes de pruebas" }
	}
}

if (-not $Simular) {
	$Texto = @(
		"Entorno de Tiresias preparado el $(Get-Date -Format 'yyyy-MM-dd HH:mm')",
		"Android: plataforma $Api, build-tools $BuildTools, NDK $Ndk",
		"Gradle: $GradleVersion"
	)
	Set-Content -Encoding utf8 (Join-Path $Entorno "versiones.txt") $Texto
}
Decir "Entorno preparado."
exit 0
