# Habla con las voces de Tiresias a través de SAPI 5, como un programa cualquiera,
# y comprueba el sonido que sale. Hay que pasarlo dos veces, con el PowerShell de
# 64 bits y con el de 32 (C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe).
# -Usuario usa las voces dadas de alta con el ejemplo registrar_usuario.
param([switch]$Usuario, [string]$Cual = 'es-ES_tiresias')
$ErrorActionPreference = 'Stop'
$raiz = if ($Usuario) { 'HKEY_CURRENT_USER' } else { 'HKEY_LOCAL_MACHINE' }
$bits = [IntPtr]::Size * 8
$voz = New-Object -ComObject SAPI.SpVoice
if (-not $Usuario) {
    $todas = @($voz.GetVoices('Vendor=Tiresias TTS'))
    if ($todas.Count -eq 0) { throw 'SAPI no encuentra ninguna voz de Tiresias.' }
    "$($todas.Count) voces en $bits bits; la primera: $($todas[0].GetDescription())"
}
$ficha = New-Object -ComObject SAPI.SpObjectToken
$ficha.SetId("$raiz\SOFTWARE\Microsoft\Speech\Voices\Tokens\TiresiasTTS_$Cual")
$voz.Voice = $ficha
if ($voz.Voice.GetAttribute('Vendor') -ne 'Tiresias TTS') { throw 'SAPI ha puesto otra voz.' }

# Segundos de sonido de un texto y su volumen máximo.
function Medir([string]$texto, [int]$velocidad = 0, [int]$volumen = 100, [int]$modo = 0) {
    $memoria = New-Object -ComObject SAPI.SpMemoryStream
    $memoria.Format.Type = 22  # 22050 Hz, 16 bits, mono
    $voz.AudioOutputStream = $memoria
    $voz.Rate = $velocidad
    $voz.Volume = $volumen
    [void]$voz.Speak($texto, $modo)
    $datos = [byte[]]$memoria.GetData()
    $maximo = 0
    for ($i = 0; $i -lt $datos.Length - 1; $i += 2) {
        $x = [Math]::Abs([int][BitConverter]::ToInt16($datos, $i))
        if ($x -gt $maximo) { $maximo = $x }
    }
    [pscustomobject]@{ Segundos = $datos.Length / 44100; Maximo = $maximo }
}
function Comprobar([bool]$bien, [string]$que) {
    if (-not $bien) { throw "FALLO ($bits bits): $que" }
    "bien ($bits bits): $que"
}

$frase = 'Hola, esto es una prueba de la voz. Aquí hay otra frase.'
$normal = Medir $frase
Comprobar ($normal.Segundos -gt 2 -and $normal.Segundos -lt 6 -and $normal.Maximo -gt 5000) "habla: $($normal.Segundos.ToString('0.00')) s, máximo $($normal.Maximo)"
$rapida = Medir $frase 10
Comprobar ($rapida.Segundos -lt $normal.Segundos / 4) "a velocidad 10: $($rapida.Segundos.ToString('0.00')) s"
$lenta = Medir $frase -10
Comprobar ($lenta.Segundos -gt $normal.Segundos * 2) "a velocidad -10: $($lenta.Segundos.ToString('0.00')) s"
$baja = Medir $frase 0 50
Comprobar ([Math]::Abs($baja.Maximo / $normal.Maximo - 0.5) -lt 0.02) "a la mitad de volumen: máximo $($baja.Maximo)"
$pausa = Medir "<sapi>Hola,<silence msec='2000'/> esto es una prueba de la voz. <bookmark mark='7'/>Aquí hay otra frase.</sapi>" 0 100 8
Comprobar ([Math]::Abs($pausa.Segundos - $normal.Segundos - 2) -lt 0.3) "con dos segundos de silencio: $($pausa.Segundos.ToString('0.00')) s"
$letras = Medir '<spell>nvda</spell>' 0 100 8
$palabra = Medir 'nada'
Comprobar ($letras.Segundos -gt $palabra.Segundos * 1.5) "deletrea: $($letras.Segundos.ToString('0.00')) s"
$vacia = Medir ''
Comprobar ($vacia.Segundos -lt 0.1) 'un texto vacío no suena'
