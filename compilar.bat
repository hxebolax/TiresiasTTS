@echo off
rem ===========================================================================
rem  Tiresias TTS - compilacion de todas las versiones.
rem
rem  Uso:  compilar.bat [orden]
rem  Sin orden muestra un menu numerado. Ordenes:
rem    todo      Compila y prueba todo: nucleo, Windows, SAPI 5, NVDA, Linux y Android
rem    nucleo    Compila el motor y pasa sus pruebas
rem    pruebas   Solo pasa las pruebas del motor
rem    windows   Deja en dist\windows la DLL, la cabecera y la herramienta
rem    sapi      Compila las voces de SAPI 5 y su instalador (con Inno Setup 6)
rem    nvda      Construye el complemento de NVDA en dist
rem    linux     Compila el modulo de Speech Dispatcher (paquetes, con WSL)
rem    android   Compila el APK firmado en dist
rem    instalar  Instala el APK en el movil conectado por USB
rem    emojis    Regenera las tablas de emojis a partir de Unicode CLDR
rem    medir     Mide la inteligibilidad con el reconocedor de voz (espanol)
rem    muestras  Genera muestras de todas las voces e idiomas en dist\muestras
rem    entorno   Prepara el entorno de compilacion dentro del proyecto
rem    limpiar   Borra los ficheros generados
rem
rem  Este fichero va en CRLF y UTF-8 sin BOM. No instala nada en el sistema.
rem ===========================================================================
setlocal EnableExtensions EnableDelayedExpansion
chcp 65001 >nul
cd /d "%~dp0"

set "RAIZ=%~dp0"
set "ENTORNO=%RAIZ%entorno"
set "VERSION=1.3.0"

rem Rust propio del proyecto, si existe; si no, el del sistema.
if exist "%ENTORNO%\rust\cargo\bin\cargo.exe" (
	set "RUSTUP_HOME=%ENTORNO%\rust\rustup"
	set "CARGO_HOME=%ENTORNO%\rust\cargo"
	set "PATH=%ENTORNO%\rust\cargo\bin;%PATH%"
)

set "ORDEN=%~1"
if not "%ORDEN%"=="" goto ejecutar

:menu
echo.
echo Tiresias TTS %VERSION% - compilación
echo.
echo  1. Compilar y probar todo
echo  2. Motor: compilar y probar
echo  3. Windows: DLL y herramienta de línea de órdenes
echo  4. Voces de SAPI 5 para Windows
echo  5. Complemento de NVDA
echo  6. Módulo de voz para Linux
echo  7. APK de Android
echo  8. Instalar el APK en el móvil conectado por USB
echo  9. Regenerar las tablas de emojis
echo 10. Medir la inteligibilidad
echo 11. Generar muestras de todas las voces e idiomas
echo 12. Preparar el entorno de compilación
echo 13. Limpiar
echo  0. Salir
echo.
set "OPCION="
set /p "OPCION=Escriba el número de la opción y pulse Intro: "
if "%OPCION%"=="0" exit /b 0
if "%OPCION%"=="1" set "ORDEN=todo"
if "%OPCION%"=="2" set "ORDEN=nucleo"
if "%OPCION%"=="3" set "ORDEN=windows"
if "%OPCION%"=="4" set "ORDEN=sapi"
if "%OPCION%"=="5" set "ORDEN=nvda"
if "%OPCION%"=="6" set "ORDEN=linux"
if "%OPCION%"=="7" set "ORDEN=android"
if "%OPCION%"=="8" set "ORDEN=instalar"
if "%OPCION%"=="9" set "ORDEN=emojis"
if "%OPCION%"=="10" set "ORDEN=medir"
if "%OPCION%"=="11" set "ORDEN=muestras"
if "%OPCION%"=="12" set "ORDEN=entorno"
if "%OPCION%"=="13" set "ORDEN=limpiar"
if "%ORDEN%"=="" (
	echo Opción no válida.
	goto menu
)
call :despachar %ORDEN%
set "CODIGO=!ERRORLEVEL!"
echo.
if "!CODIGO!"=="0" (echo Terminado sin errores.) else (echo Terminado con errores. Código !CODIGO!.)
set "ORDEN="
pause
goto menu

:ejecutar
call :despachar %ORDEN%
exit /b %ERRORLEVEL%

:despachar
if /i "%~1"=="todo" goto todo
if /i "%~1"=="nucleo" goto nucleo
if /i "%~1"=="pruebas" goto pruebas
if /i "%~1"=="windows" goto windows
if /i "%~1"=="sapi" goto sapi
if /i "%~1"=="nvda" goto nvda
if /i "%~1"=="linux" goto linux
if /i "%~1"=="android" goto android
if /i "%~1"=="instalar" goto instalar
if /i "%~1"=="emojis" goto emojis
if /i "%~1"=="medir" goto medir
if /i "%~1"=="muestras" goto muestras
if /i "%~1"=="entorno" goto entorno
if /i "%~1"=="limpiar" goto limpiar
echo Orden desconocida: %~1
echo Órdenes: todo, nucleo, pruebas, windows, sapi, nvda, linux, android, instalar, emojis, medir, muestras, entorno, limpiar
exit /b 2

:comprobar_rust
where cargo >nul 2>nul
if errorlevel 1 (
	echo ERROR: no encuentro Rust ^(cargo^). Ejecute antes: compilar.bat entorno
	exit /b 1
)
exit /b 0

:nucleo
call :comprobar_rust || exit /b 1
echo Compilando el motor...
cargo build --release || exit /b 1
goto pruebas

:pruebas
call :comprobar_rust || exit /b 1
echo Pasando las pruebas del motor...
cargo test --release -p tiresias -p tiresias-comun -p tiresias-sapi -p tiresias-linux -p tiresias-apple || exit /b 1
echo Pruebas del motor superadas.
exit /b 0

:windows
call :comprobar_rust || exit /b 1
echo Compilando la biblioteca y la herramienta para Windows de 64 bits...
cargo build --release -p tiresias -p tiresias-cli || exit /b 1
if not exist "dist\windows" mkdir "dist\windows"
copy /y "target\release\tiresias.dll" "dist\windows\" >nul || exit /b 1
copy /y "target\release\tiresias.dll.lib" "dist\windows\tiresias.lib" >nul
copy /y "target\release\tiresias-cli.exe" "dist\windows\" >nul || exit /b 1
copy /y "nucleo\include\tiresias.h" "dist\windows\" >nul || exit /b 1
echo Listo: dist\windows
exit /b 0

:sapi
call :comprobar_rust || exit /b 1
echo Compilando las voces de SAPI 5 para 64 y 32 bits...
cargo build --release -p tiresias-sapi --target x86_64-pc-windows-msvc || exit /b 1
cargo build --release -p tiresias-sapi --lib --target i686-pc-windows-msvc || exit /b 1
if not exist "dist\sapi\x64" mkdir "dist\sapi\x64"
if not exist "dist\sapi\x86" mkdir "dist\sapi\x86"
copy /y "target\x86_64-pc-windows-msvc\release\TiresiasVoces.exe" "dist\sapi\" >nul || exit /b 1
copy /y "target\x86_64-pc-windows-msvc\release\tiresias_sapi.dll" "dist\sapi\x64\TiresiasSapi.dll" >nul || exit /b 1
copy /y "target\i686-pc-windows-msvc\release\tiresias_sapi.dll" "dist\sapi\x86\TiresiasSapi.dll" >nul || exit /b 1
set "ISCC="
for /f "delims=" %%i in ('where iscc 2^>nul') do if not defined ISCC set "ISCC=%%i"
if not defined ISCC if exist "%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe" set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if not defined ISCC (
	echo Listo: dist\sapi. No hay instalador porque falta Inno Setup 6: https://jrsoftware.org
	exit /b 0
)
"!ISCC!" /Q /DVersion=%VERSION% "sapi\instalador\tiresias.iss" || exit /b 1
echo Listo: dist\TiresiasTTS-%VERSION%-SAPI5.exe
exit /b 0

:nvda
call :comprobar_rust || exit /b 1
cargo build --release -p tiresias || exit /b 1
if not exist "nvda\compilar_nvda.bat" (
	echo ERROR: falta nvda\compilar_nvda.bat
	exit /b 1
)
call "nvda\compilar_nvda.bat" complemento
exit /b %ERRORLEVEL%

:linux
call :comprobar_rust || exit /b 1
echo Compilando el modulo de voz para Linux...
cargo build --release -p tiresias-linux -p tiresias-cli --target x86_64-unknown-linux-musl --target aarch64-unknown-linux-musl || exit /b 1
wsl -- sh linux/paquete/empaquetar.sh x86_64 && wsl -- sh linux/paquete/empaquetar.sh aarch64
if errorlevel 1 echo Programas en target. Los paquetes se hacen en Linux o en WSL: linux/paquete/empaquetar.sh
exit /b 0

:android
call :comprobar_rust || exit /b 1
if not exist "%ENTORNO%\android-sdk" (
	echo ERROR: falta el entorno de Android. Ejecute antes: compilar.bat entorno
	exit /b 1
)
powershell -NoProfile -ExecutionPolicy Bypass -File "herramientas\compilar_nativo_android.ps1" || exit /b 1
call "android\compilar_android.bat" apk
exit /b %ERRORLEVEL%

:instalar
call "android\compilar_android.bat" instalar
exit /b %ERRORLEVEL%

:emojis
python "herramientas\generar_emojis.py"
exit /b %ERRORLEVEL%

:medir
if not exist "%ENTORNO%\python-pruebas\Scripts\python.exe" (
	echo ERROR: falta el entorno de pruebas. Ejecute: compilar.bat entorno
	exit /b 1
)
call :comprobar_rust || exit /b 1
cargo build --release || exit /b 1
set "PYTHONUTF8=1"
set "HF_HUB_DISABLE_SYMLINKS_WARNING=1"
"%ENTORNO%\python-pruebas\Scripts\python.exe" "pruebas\inteligibilidad.py" --idioma es-ES %2 %3 %4 %5 %6 %7
exit /b %ERRORLEVEL%

:muestras
call :comprobar_rust || exit /b 1
cargo build --release || exit /b 1
python "herramientas\generar_muestras.py" || exit /b 1
exit /b 0

:entorno
powershell -NoProfile -ExecutionPolicy Bypass -File "herramientas\preparar_entorno.ps1" %2 %3 %4 %5 %6
exit /b %ERRORLEVEL%

:limpiar
echo Borrando los ficheros generados...
if exist "target" rmdir /s /q "target"
if exist "dist" rmdir /s /q "dist"
if exist "android\app\build" rmdir /s /q "android\app\build"
if exist "android\build" rmdir /s /q "android\build"
if exist "android\.gradle" rmdir /s /q "android\.gradle"
if exist "android\app\src\main\jniLibs" rmdir /s /q "android\app\src\main\jniLibs"
if exist "pruebas\audio" rmdir /s /q "pruebas\audio"
echo Limpio. La carpeta entorno y la firma no se tocan.
exit /b 0

:todo
call :nucleo || exit /b 1
call :windows || exit /b 1
call :sapi || exit /b 1
call :nvda || exit /b 1
call :linux || exit /b 1
call :android || exit /b 1
call :muestras || exit /b 1
echo.
echo Todo compilado. Resultados en la carpeta dist:
dir /b "dist"
exit /b 0
