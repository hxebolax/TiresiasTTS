@echo off
rem ============================================================================
rem  compilar_android.bat - Compila, prueba e instala la app Android Tiresias TTS.
rem
rem  SPDX-License-Identifier: GPL-2.0-or-later
rem  Copyright (C) 2026 Héctor J. Benítez Corredera
rem
rem  Todo el entorno (JDK, Android SDK, Gradle y su caché) vive en la carpeta
rem  "entorno" de la raíz del proyecto: no se instala ni se toca nada del sistema.
rem
rem  Uso con menú:  compilar_android.bat
rem  Uso sin menú:  compilar_android.bat apk ^| instalar ^| todo ^| pruebas ^| lint ^| nativo ^| depuracion ^| limpiar ^| entorno ^| ayuda
rem
rem  Devuelve 0 si todo va bien y 1 si algo falla.
rem  Este fichero se guarda con finales de línea CRLF y en UTF-8 sin BOM.
rem ============================================================================
setlocal EnableExtensions EnableDelayedExpansion
chcp 65001 >nul

set "ANDROID_DIR=%~dp0"
set "ANDROID_DIR=%ANDROID_DIR:~0,-1%"
for %%i in ("%ANDROID_DIR%\..") do set "RAIZ=%%~fi"

set "NOMBRE_APP=TiresiasTTS"
set "PAQUETE=es.tiresias.tts"
set "ENTORNO=%RAIZ%\entorno"
set "JAVA_HOME=%ENTORNO%\jdk"
set "ANDROID_HOME=%ENTORNO%\android-sdk"
set "ANDROID_SDK_ROOT=%ANDROID_HOME%"
set "GRADLE_USER_HOME=%ENTORNO%\gradle-home"
set "PATH=%JAVA_HOME%\bin;%ANDROID_HOME%\platform-tools;%PATH%"
set "GRADLE=%ENTORNO%\gradle\bin\gradle.bat"
set "ADB=%ANDROID_HOME%\platform-tools\adb.exe"
set "HERRAMIENTAS=%ANDROID_HOME%\build-tools\36.0.0"
set "FIRMA=%RAIZ%\firma"
set "DIST=%RAIZ%\dist"
set "JNILIBS=%ANDROID_DIR%\app\src\main\jniLibs"

rem Rust propio del proyecto, si existe; si no, el del sistema.
if exist "%ENTORNO%\rust\cargo\bin\cargo.exe" (
	set "RUSTUP_HOME=%ENTORNO%\rust\rustup"
	set "CARGO_HOME=%ENTORNO%\rust\cargo"
	set "PATH=%ENTORNO%\rust\cargo\bin;!PATH!"
)

rem La versión es la del proyecto: la primera línea "version = ..." del Cargo.toml de la raíz.
set "VERSION="
if exist "%RAIZ%\Cargo.toml" (
	for /f "usebackq tokens=1,2 delims== " %%a in ("%RAIZ%\Cargo.toml") do (
		if not defined VERSION if "%%a"=="version" set "VERSION=%%~b"
	)
)
if not defined VERSION (
	for /f "usebackq tokens=1,* delims==" %%a in ("%ANDROID_DIR%\gradle.properties") do (
		if "%%a"=="versionTiresias" set "VERSION=%%b"
	)
)
if not defined VERSION set "VERSION=0.0.0"
set "APK=%DIST%\%NOMBRE_APP%-%VERSION%.apk"

if "%~1"=="" goto :menu
if /i "%~1"=="ayuda" goto :ayuda
if /i "%~1"=="apk" call :apk & exit /b !errorlevel!
if /i "%~1"=="depuracion" call :depuracion & exit /b !errorlevel!
if /i "%~1"=="instalar" call :instalar & exit /b !errorlevel!
if /i "%~1"=="todo" goto :todo
if /i "%~1"=="pruebas" call :pruebas & exit /b !errorlevel!
if /i "%~1"=="lint" call :lint & exit /b !errorlevel!
if /i "%~1"=="nativo" call :nativo & exit /b !errorlevel!
if /i "%~1"=="limpiar" call :limpiar & exit /b !errorlevel!
if /i "%~1"=="entorno" call :preparar & exit /b !errorlevel!
echo [ERROR] Orden desconocida: %~1
echo.
call :textoayuda
exit /b 1

:ayuda
call :textoayuda
exit /b 0

:textoayuda
echo Tiresias TTS para Android, versión %VERSION%
echo.
echo Uso: compilar_android.bat ORDEN    (sin orden, muestra el menú)
echo.
echo   apk         Compila el APK firmado y lo copia a dist\%NOMBRE_APP%-%VERSION%.apk
echo   instalar    Instala el APK firmado en el móvil conectado por USB
echo   todo        Compila el APK firmado y lo instala
echo   pruebas     Pasa las pruebas unitarias
echo   lint        Revisa el código con lint
echo   nativo      Compila las bibliotecas nativas (el núcleo, en Rust) para Android
echo   depuracion  Compila el APK de depuración
echo   limpiar     Borra lo compilado
echo   entorno     Prepara o repara el entorno de compilación
echo.
echo La primera compilación descarga las dependencias y tarda varios minutos.
exit /b 0

rem -----------------------------------------------------------------------------
:menu
echo.
echo Tiresias TTS para Android, versión %VERSION%
echo.
echo  1. Compilar el APK firmado
echo  2. Compilar el APK firmado e instalarlo en el móvil conectado
echo  3. Instalar el APK ya compilado
echo  4. Pasar las pruebas unitarias
echo  5. Revisar el código con lint
echo  6. Compilar las bibliotecas nativas
echo  7. Borrar lo compilado
echo  8. Preparar o reparar el entorno
echo  0. Salir
echo.
set "OPCION="
set /p "OPCION=Escribe el número de la opción y pulsa Intro: "
if "%OPCION%"=="1" call :apk & goto :pausa
if "%OPCION%"=="2" (
	call :apk && call :instalar
	goto :pausa
)
if "%OPCION%"=="3" call :instalar & goto :pausa
if "%OPCION%"=="4" call :pruebas & goto :pausa
if "%OPCION%"=="5" call :lint & goto :pausa
if "%OPCION%"=="6" call :nativo & goto :pausa
if "%OPCION%"=="7" call :limpiar & goto :pausa
if "%OPCION%"=="8" call :preparar & goto :pausa
if "%OPCION%"=="0" exit /b 0
echo Opción no válida.
goto :menu

:pausa
echo.
pause
goto :menu

:todo
call :apk || exit /b 1
call :instalar
exit /b %errorlevel%

rem -----------------------------------------------------------------------------
rem Comprueba que el entorno portátil está completo.
:entorno
if not exist "%JAVA_HOME%\bin\java.exe" goto :faltaentorno
if not exist "%GRADLE%" goto :faltaentorno
if not exist "%ANDROID_HOME%\platforms" goto :faltaentorno
if not exist "%HERRAMIENTAS%\apksigner.bat" goto :faltaentorno
exit /b 0

:faltaentorno
echo [ERROR] Falta el entorno de compilación en "%ENTORNO%" o está incompleto
echo         (JDK 17, Android SDK con build-tools 36.0.0 y Gradle).
echo         Prepáralo con: compilar_android.bat entorno
exit /b 1

rem -----------------------------------------------------------------------------
rem Prepara el entorno: lo descarga o, mucho más rápido, lo copia de otro proyecto.
:preparar
echo.
echo [Entorno] Se preparará en "%ENTORNO%": JDK 17, Android SDK, NDK y Gradle.
echo           Lo que ya esté no se toca. Al instalar el Android SDK se aceptan
echo           las licencias de Google.
set "ORIGEN="
set /p "ORIGEN=Carpeta entorno de otro proyecto para copiarla (Intro = descargar): "
if defined ORIGEN (
	powershell -NoProfile -ExecutionPolicy Bypass -File "%RAIZ%\herramientas\preparar_entorno.ps1" -Origen "!ORIGEN!"
) else (
	powershell -NoProfile -ExecutionPolicy Bypass -File "%RAIZ%\herramientas\preparar_entorno.ps1"
)
if errorlevel 1 (
	echo [ERROR] No se pudo preparar el entorno.
	exit /b 1
)
echo [OK] Entorno preparado.
exit /b 0

rem -----------------------------------------------------------------------------
rem Bibliotecas nativas: compila el núcleo (Rust) para las tres arquitecturas.
:nativo
echo.
echo [Nativo] Compilando el núcleo para Android (arm64-v8a, armeabi-v7a, x86_64)...
powershell -NoProfile -ExecutionPolicy Bypass -File "%RAIZ%\herramientas\compilar_nativo_android.ps1"
if errorlevel 1 (
	echo [ERROR] No se pudieron compilar las bibliotecas nativas.
	exit /b 1
)
call :hay_nativo
if errorlevel 1 (
	echo [ERROR] Falta alguna libtiresias.so después de compilar.
	exit /b 1
)
echo [OK] Bibliotecas nativas listas en "%JNILIBS%".
exit /b 0

rem Devuelve 0 si están las tres bibliotecas.
:hay_nativo
for %%a in (arm64-v8a armeabi-v7a x86_64) do (
	if not exist "%JNILIBS%\%%a\libtiresias.so" exit /b 1
)
exit /b 0

rem Antes de empaquetar: con Rust a mano se recompila (si nada ha cambiado tarda
rem segundos); sin Rust valen las bibliotecas que ya estén.
:nativo_al_dia
where cargo >nul 2>&1
if not errorlevel 1 (
	call :nativo
	exit /b !errorlevel!
)
call :hay_nativo
if errorlevel 1 (
	echo [ERROR] Faltan las bibliotecas nativas y no hay Rust para compilarlas.
	echo         Instala Rust o ejecuta: compilar_android.bat entorno
	exit /b 1
)
echo [AVISO] No hay Rust en este equipo: se usan las bibliotecas nativas ya compiladas.
exit /b 0

rem -----------------------------------------------------------------------------
rem Firma propia: sin ella no se puede actualizar la app sin desinstalarla.
:firma
if exist "%FIRMA%\firma.properties" if exist "%FIRMA%\tiresias.jks" exit /b 0
echo.
echo [Firma] Creando la firma propia de la aplicación en "%FIRMA%".
echo         GUÁRDALA APARTE: sin ella no se podrá actualizar la app sin desinstalarla.
if not exist "%FIRMA%" mkdir "%FIRMA%"
if exist "%FIRMA%\tiresias.jks" del /q "%FIRMA%\tiresias.jks"
set "CLAVE="
for /f %%c in ('powershell -NoProfile -Command "$g=[Security.Cryptography.RandomNumberGenerator]::Create(); $b=New-Object byte[] 32; $g.GetBytes($b); $a=(50..57)+(65..72)+(74..78)+(80..90)+(97..107)+(109..122); -join ($b | ForEach-Object { [char]$a[$_ %% $a.Count] })"') do set "CLAVE=%%c"
if not defined CLAVE (
	echo [ERROR] No se pudo generar la clave de la firma.
	exit /b 1
)
"%JAVA_HOME%\bin\keytool.exe" -genkeypair -keystore "%FIRMA%\tiresias.jks" -storetype PKCS12 -alias tiresias -keyalg RSA -keysize 4096 -sigalg SHA256withRSA -validity 18250 -storepass !CLAVE! -keypass !CLAVE! -dname "CN=Tiresias TTS, O=Hector J. Benitez Corredera" >nul 2>&1
if errorlevel 1 (
	echo [ERROR] No se pudo crear la firma con keytool.
	exit /b 1
)
rem La ruta del almacén es relativa a la carpeta del proyecto Gradle (android)
(
	echo archivo=../firma/tiresias.jks
	echo alias=tiresias
	echo clave=!CLAVE!
) > "%FIRMA%\firma.properties"
set "CLAVE="
echo [OK] Firma creada. No la subas a ningún repositorio.
exit /b 0

rem -----------------------------------------------------------------------------
:apk
call :entorno || exit /b 1
call :nativo_al_dia || exit /b 1
call :firma || exit /b 1
echo.
echo [Compilar] Compilando el APK firmado...
call "%GRADLE%" --no-daemon -p "%ANDROID_DIR%" assembleRelease
if errorlevel 1 (
	echo [ERROR] La compilación ha fallado. Revisa los mensajes de arriba.
	exit /b 1
)
if not exist "%DIST%" mkdir "%DIST%"
copy /y "%ANDROID_DIR%\app\build\outputs\apk\release\app-release.apk" "%APK%" >nul
if errorlevel 1 (
	echo [ERROR] No se pudo copiar el APK a "%DIST%".
	exit /b 1
)
call "%HERRAMIENTAS%\apksigner.bat" verify "%APK%"
if errorlevel 1 (
	echo [ERROR] La firma del APK no es válida.
	exit /b 1
)
"%HERRAMIENTAS%\zipalign.exe" -c -P 16 4 "%APK%"
if errorlevel 1 (
	echo [ERROR] El APK no está alineado a páginas de 16 KB.
	exit /b 1
)
echo [OK] APK firmado y alineado a 16 KB: %APK%
exit /b 0

:depuracion
call :entorno || exit /b 1
call :nativo_al_dia || exit /b 1
call "%GRADLE%" --no-daemon -p "%ANDROID_DIR%" assembleDebug
if errorlevel 1 (
	echo [ERROR] La compilación de depuración ha fallado.
	exit /b 1
)
echo [OK] APK de depuración en %ANDROID_DIR%\app\build\outputs\apk\debug
exit /b 0

:pruebas
call :entorno || exit /b 1
call "%GRADLE%" --no-daemon -p "%ANDROID_DIR%" testReleaseUnitTest
if errorlevel 1 (
	echo [ERROR] Alguna prueba ha fallado. Informe en app\build\reports\tests.
	exit /b 1
)
echo [OK] Pruebas unitarias superadas.
exit /b 0

:lint
call :entorno || exit /b 1
call "%GRADLE%" --no-daemon -p "%ANDROID_DIR%" lintRelease
if errorlevel 1 (
	echo [ERROR] Lint ha encontrado errores. Informe en app\build\reports.
	exit /b 1
)
echo [OK] Lint sin errores. Informe en app\build\reports\lint-results-release.html
exit /b 0

:limpiar
call :entorno || exit /b 1
call "%GRADLE%" --no-daemon -p "%ANDROID_DIR%" clean
if errorlevel 1 exit /b 1
echo [OK] Limpio.
exit /b 0

rem -----------------------------------------------------------------------------
:instalar
if not exist "%APK%" (
	echo [ERROR] No existe "%APK%". Compila primero con: compilar_android.bat apk
	exit /b 1
)
if not exist "%ADB%" (
	echo [ERROR] Falta adb en "%ANDROID_HOME%\platform-tools".
	exit /b 1
)
"%ADB%" start-server >nul 2>&1
set "DISPOSITIVOS=0"
for /f "skip=1 tokens=1,2" %%a in ('call "%ADB%" devices') do (
	if "%%b"=="device" set /a DISPOSITIVOS+=1
	if "%%b"=="unauthorized" echo [AVISO] El móvil %%a no ha autorizado la depuración USB: acepta el aviso en su pantalla.
)
if "%DISPOSITIVOS%"=="0" (
	echo [AVISO] No hay ningún móvil conectado y autorizado.
	echo         1. Activa las Opciones de desarrollador y la Depuración USB.
	echo         2. Conecta el móvil por USB y acepta el aviso de depuración.
	echo         También puedes copiar %NOMBRE_APP%-%VERSION%.apk al móvil e instalarlo a mano.
	exit /b 1
)
echo [Instalar] Instalando Tiresias TTS %VERSION% en el móvil conectado por USB...
"%ADB%" -d install -r "%APK%"
if errorlevel 1 (
	echo [ERROR] No se pudo instalar. Si ya hay una Tiresias TTS firmada con otra
	echo         clave, desinstálala antes ^(se pierden sus ajustes: expórtalos primero^).
	exit /b 1
)
echo [OK] Instalada. Abre Tiresias TTS y pulsa "Establecer Tiresias como voz del sistema".
exit /b 0
