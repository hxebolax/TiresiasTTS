# Instala, prueba y desinstala las voces de SAPI 5. Es para el servidor de
# compilación: necesita permiso de administrador y cambia el equipo.
param([Parameter(Mandatory)][string]$Instalador)
$ErrorActionPreference = 'Stop'
function Instalar([string]$fichero, [string[]]$mas) {
    $p = Start-Process $fichero -ArgumentList (@('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') + $mas) -Wait -PassThru
    if ($p.ExitCode -ne 0) { throw "$fichero ha terminado con el código $($p.ExitCode)" }
}
function Probar {
    foreach ($carpeta in 'System32', 'SysWOW64') {
        & "$env:WINDIR\$carpeta\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "$PSScriptRoot\probar_sapi.ps1" @args
        if ($LASTEXITCODE -ne 0) { throw "Han fallado las pruebas con el PowerShell de $carpeta" }
    }
}
function Restos {
    $ramas = 'HKLM:\SOFTWARE', 'HKLM:\SOFTWARE\WOW6432Node'
    @($ramas | ForEach-Object { Get-ChildItem "$_\Microsoft\Speech\Voices\Tokens", "$_\Classes\CLSID" -ErrorAction SilentlyContinue } |
        Where-Object { $_.PSChildName -like 'TiresiasTTS_*' -or $_.PSChildName -eq '{9AB5F0F2-6C1E-4B0C-9C55-7E2D5A1B3C40}' })
}
Instalar (Resolve-Path $Instalador).Path
$programa = "$env:ProgramFiles\Tiresias TTS\TiresiasVoces.exe"
$p = Start-Process $programa -ArgumentList '/registrar', 'es-ES,en-US', 'tiresias,manto' -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "/registrar ha terminado con el código $($p.ExitCode)" }
if ((Restos).Count -ne 10) { throw "Se esperaban cuatro voces y una clase en cada registro y hay $((Restos).Count) claves" }
Probar
'bien: instalado y hablando en 64 y en 32 bits'
# Actualizar encima conserva la selección.
Instalar (Resolve-Path $Instalador).Path
if ((Restos).Count -ne 10) { throw 'La actualización ha cambiado las voces elegidas' }
'bien: al actualizar se conservan las voces elegidas'
Instalar "$env:ProgramFiles\Tiresias TTS\unins000.exe"
Start-Sleep 2
if ((Restos).Count -ne 0) { throw "Quedan restos: $((Restos).Name -join ', ')" }
if (Test-Path 'HKLM:\SOFTWARE\TiresiasTTS') { throw 'Queda HKLM\SOFTWARE\TiresiasTTS' }
if (Test-Path $programa) { throw 'Queda el programa' }
'bien: desinstalado sin restos'
