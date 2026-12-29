# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright (C) 2026 Hector J. Benitez Corredera
#
# Compila el nucleo de Tiresias (Rust) para Android con el clang del NDK y deja
# las bibliotecas en android\app\src\main\jniLibs\<abi>\libtiresias.so
# Al terminar comprueba que cada una esta alineada a paginas de 16 KB.
#
# Uso:  powershell -NoProfile -ExecutionPolicy Bypass -File herramientas\compilar_nativo_android.ps1 [-Abis arm64-v8a,armeabi-v7a,x86_64] [-Api 24]
#
# Este fichero no lleva tildes a proposito: PowerShell 5.1 lee los .ps1 sin BOM como ANSI.

param(
	[string[]]$Abis = @("arm64-v8a", "armeabi-v7a", "x86_64"),
	[int]$Api = 24
)

$ErrorActionPreference = "Stop"
$Raiz = Split-Path -Parent $PSScriptRoot
$Sdk = Join-Path $Raiz "entorno\android-sdk"
$CarpetaNdk = Join-Path $Sdk "ndk"

if (-not (Test-Path $CarpetaNdk)) {
	Write-Host "ERROR: no encuentro el NDK en $CarpetaNdk. Ejecute antes: android\compilar_android.bat entorno"
	exit 1
}
$Ndk = Get-ChildItem $CarpetaNdk -Directory | Sort-Object Name -Descending | Select-Object -First 1
$Bin = Join-Path $Ndk.FullName "toolchains\llvm\prebuilt\windows-x86_64\bin"
if (-not (Test-Path $Bin)) {
	Write-Host "ERROR: el NDK de $($Ndk.FullName) no tiene las herramientas de Windows."
	exit 1
}

# Rust propio del proyecto, si existe; si no, el del sistema.
$RustLocal = Join-Path $Raiz "entorno\rust"
if (Test-Path (Join-Path $RustLocal "cargo\bin\cargo.exe")) {
	$env:RUSTUP_HOME = Join-Path $RustLocal "rustup"
	$env:CARGO_HOME = Join-Path $RustLocal "cargo"
	$env:PATH = "$RustLocal\cargo\bin;$env:PATH"
}
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
	Write-Host "ERROR: no encuentro cargo (Rust). Ejecute antes: android\compilar_android.bat entorno"
	exit 1
}
$Readelf = Join-Path $Bin "llvm-readelf.exe"

$Tabla = @{
	"arm64-v8a"   = @{ Destino = "aarch64-linux-android";   Clang = "aarch64-linux-android$Api-clang.cmd" }
	"armeabi-v7a" = @{ Destino = "armv7-linux-androideabi"; Clang = "armv7a-linux-androideabi$Api-clang.cmd" }
	"x86_64"      = @{ Destino = "x86_64-linux-android";    Clang = "x86_64-linux-android$Api-clang.cmd" }
}

$Instalados = (& rustup target list --installed) -join " "
$Abis = $Abis | ForEach-Object { $_.Split(",") } | ForEach-Object { $_.Trim() } | Where-Object { $_ }

foreach ($Abi in $Abis) {
	if (-not $Tabla.ContainsKey($Abi)) {
		Write-Host "ERROR: arquitectura desconocida: $Abi"
		exit 1
	}
	$Destino = $Tabla[$Abi].Destino
	$Enlazador = Join-Path $Bin $Tabla[$Abi].Clang
	if (-not (Test-Path $Enlazador)) {
		Write-Host "ERROR: no encuentro $Enlazador"
		exit 1
	}
	if ($Instalados -notmatch [regex]::Escape($Destino)) {
		Write-Host "Instalando el destino de Rust $Destino..."
		& rustup target add $Destino
		if ($LASTEXITCODE -ne 0) { exit 1 }
	}
	$Variable = "CARGO_TARGET_" + $Destino.ToUpper().Replace("-", "_") + "_LINKER"
	Set-Item -Path "Env:$Variable" -Value $Enlazador
	$env:CC = $Enlazador
	$env:AR = Join-Path $Bin "llvm-ar.exe"
	Write-Host "Compilando el nucleo para $Abi ($Destino)..."
	Push-Location $Raiz
	& cargo build --release -p tiresias --target $Destino
	$Codigo = $LASTEXITCODE
	Pop-Location
	if ($Codigo -ne 0) {
		Write-Host "ERROR: fallo la compilacion para $Abi"
		exit 1
	}
	$Salida = Join-Path $Raiz "android\app\src\main\jniLibs\$Abi"
	New-Item -ItemType Directory -Force $Salida | Out-Null
	$Biblioteca = Join-Path $Salida "libtiresias.so"
	Copy-Item (Join-Path $Raiz "target\$Destino\release\libtiresias.so") $Biblioteca -Force
	# Paginas de 16 KB (Android 15 y posteriores): todos los segmentos LOAD alineados a 0x4000 o mas
	if (Test-Path $Readelf) {
		$Cargas = @(& $Readelf -lW $Biblioteca | Where-Object { $_ -match "^\s*LOAD\s" })
		$Mal = @($Cargas | Where-Object { [Convert]::ToInt64(($_.Trim() -split "\s+")[-1], 16) -lt 0x4000 })
		if ($Cargas.Count -eq 0 -or $Mal.Count -gt 0) {
			Write-Host "ERROR: $Biblioteca no esta alineada a paginas de 16 KB. Revise .cargo\config.toml"
			exit 1
		}
	}
	Write-Host "Listo: $Biblioteca (alineada a 16 KB)"
}
Write-Host "Nucleo para Android compilado."
exit 0
