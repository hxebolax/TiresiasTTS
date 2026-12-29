@echo off
rem Tiresias TTS: complemento de NVDA. Construir, probar y limpiar.
rem Copyright (C) 2026 Héctor J. Benítez Corredera. Licencia GPL-2.0-or-later.
rem Uso: compilar_nvda.bat [complemento ^| pruebas ^| todo ^| limpiar ^| ayuda]
rem Sin argumentos equivale a «complemento».
chcp 65001 >nul
setlocal EnableExtensions

set "AQUI=%~dp0"
for %%I in ("%AQUI%..") do set "RAIZ=%%~fI"
set "ENTORNO=%RAIZ%\entorno\python-nvda"
set "PY=%ENTORNO%\Scripts\python.exe"
set "PY_COMPARTIDO=%~dp0..\entorno\python-nvda\Scripts\python.exe"
set "PYTHONDONTWRITEBYTECODE=1"
set "PYTHONUTF8=1"
set "CODIGO=0"

if "%~1"=="" goto complemento
if /i "%~1"=="complemento" goto complemento
if /i "%~1"=="pruebas" goto pruebas
if /i "%~1"=="todo" goto todo
if /i "%~1"=="limpiar" goto limpiar
if /i "%~1"=="ayuda" goto ayuda
echo ERROR: orden desconocida: %~1
echo.
call :texto_ayuda
set "CODIGO=2"
goto fin

:ayuda
call :texto_ayuda
goto fin

:complemento
call :entorno
if errorlevel 1 goto fallo
call :construir
if errorlevel 1 goto fallo
goto fin

:pruebas
call :entorno
if errorlevel 1 goto fallo
call :motor
if errorlevel 1 goto fallo
call :probar
if errorlevel 1 goto fallo
goto fin

:todo
call :entorno
if errorlevel 1 goto fallo
call :motor
if errorlevel 1 goto fallo
call :probar
if errorlevel 1 goto fallo
call :construir
if errorlevel 1 goto fallo
goto fin

:limpiar
if exist "%RAIZ%\dist\tiresiasTTS-*.nvda-addon" del /q "%RAIZ%\dist\tiresiasTTS-*.nvda-addon"
for /d /r "%AQUI%" %%D in (__pycache__ .pytest_cache) do if exist "%%D" rd /s /q "%%D"
echo Limpieza terminada.
goto fin

:fallo
set "CODIGO=1"
goto fin

:fin
endlocal & exit /b %CODIGO%

rem ── Subrutinas ───────────────────────────────────────────────────────────

:texto_ayuda
echo Complemento de NVDA de Tiresias TTS
echo.
echo Uso: compilar_nvda.bat [ORDEN]
echo.
echo   complemento  Construye dist\tiresiasTTS-VERSION.nvda-addon (orden por
echo                defecto). La versión es la del Cargo.toml de la raíz. Si
echo                falta target\release\tiresias.dll, compila antes el motor
echo                con: cargo build --release -p tiresias
echo   pruebas      Ejecuta las pruebas automáticas contra la DLL real.
echo   todo         Ejecuta las pruebas y, si pasan, construye el complemento.
echo   limpiar      Borra el complemento generado y los temporales de las pruebas.
echo   ayuda        Muestra esta ayuda.
echo.
echo Usa el Python 3.13 del entorno virtual entorno\python-nvda; si no existe,
echo el entorno del proyecto (entorno\python-nvda), y si tampoco, lo crea con pytest,
echo markdown y wxPython. No instala nada en NVDA ni en el Python del sistema.
exit /b 0

:entorno
if exist "%PY%" exit /b 0
if exist "%PY_COMPARTIDO%" (
	set "PY=%PY_COMPARTIDO%"
	exit /b 0
)
echo Creando el entorno virtual en "%ENTORNO%"...
py -3.13 -m venv "%ENTORNO%" 2>nul
if not exist "%PY%" python -m venv "%ENTORNO%"
if not exist "%PY%" (
	echo ERROR: no se pudo crear el entorno virtual. Instale Python 3.13 de 64 bits.
	exit /b 1
)
"%PY%" -m pip install --disable-pip-version-check --quiet pytest markdown
if errorlevel 1 (
	echo ERROR: no se pudieron instalar pytest y markdown en el entorno virtual.
	exit /b 1
)
"%PY%" -m pip install --disable-pip-version-check --quiet wxPython
if errorlevel 1 echo AVISO: no se pudo instalar wxPython; las pruebas del panel de preferencias se omitirán.
exit /b 0

:motor
if exist "%RAIZ%\target\release\tiresias.dll" exit /b 0
echo Compilando el motor: cargo build --release -p tiresias
pushd "%RAIZ%"
cargo build --release -p tiresias
set "RESULTADO=%ERRORLEVEL%"
popd
if not "%RESULTADO%"=="0" (
	echo ERROR: no se pudo compilar el motor.
	exit /b 1
)
exit /b 0

:construir
"%PY%" "%AQUI%construir.py"
if errorlevel 1 (
	echo ERROR: no se pudo construir el complemento.
	exit /b 1
)
exit /b 0

:probar
"%PY%" -m pytest "%AQUI%pruebas" -q -p no:cacheprovider
if errorlevel 1 (
	echo ERROR: hay pruebas que fallan.
	exit /b 1
)
echo Todas las pruebas han pasado.
exit /b 0
