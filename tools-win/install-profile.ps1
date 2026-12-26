# Instala en una carpeta de usuario el perfil de mando, los iconos por dispositivo y los ajustes que
# necesita Silent Hill: Shattered Memories. Solo toca las claves de la lista; guarda copia de lo que cambia.
param([string]$Usuario = "$PSScriptRoot\..\user")
$ErrorActionPreference = 'Stop'
$raiz = Resolve-Path "$PSScriptRoot\.."
$Usuario = (Resolve-Path $Usuario).Path
$config = New-Item -ItemType Directory -Force "$Usuario\Config"
$copia = "$Usuario\Backup\config-$(Get-Date -Format yyyyMMdd-HHmmss)"

function Copy-Previo([string]$Ruta) {
    if (Test-Path $Ruta) { $null = New-Item -ItemType Directory -Force $copia; Copy-Item $Ruta $copia }
}
function Set-Ini([string]$Ruta, [string]$Seccion, $Valores, [switch]$SiFaltan) {
    $l = [Collections.Generic.List[string]]::new()
    if (Test-Path $Ruta) { $l.AddRange([string[]](Get-Content $Ruta)) }
    $ini = $l.FindIndex({ param($x) $x.Trim() -eq "[$Seccion]" })
    if ($ini -lt 0) { $l.Add("[$Seccion]"); $ini = $l.Count - 1 }
    foreach ($par in $Valores.PSObject.Properties) {
        $k = $par.Name
        $fin = $l.FindIndex($ini + 1, { param($x) $x.StartsWith('[') }); if ($fin -lt 0) { $fin = $l.Count }
        $pos = -1
        for ($i = $ini + 1; $i -lt $fin; $i++) { if ($l[$i] -match "^\s*$([regex]::Escape($k))\s*=") { $pos = $i } }
        $linea = "$k = $($par.Value)"
        if ($pos -ge 0) { if (-not $SiFaltan) { $l[$pos] = $linea } } else { $l.Insert($ini + 1, $linea) }
    }
    [IO.File]::WriteAllLines($Ruta, $l)
}

'WiimoteNew.ini', 'Dolphin.ini', 'GFX.ini' | ForEach-Object { Copy-Previo "$config\$_" }
Copy-Item "$raiz\profiles\WiimoteNew.ini" "$config\WiimoteNew.ini" -Force
$texturas = New-Item -ItemType Directory -Force "$Usuario\Load\Textures\R5WEA4"
# Los iconos por mando que ya no se usan taparian a los nuevos.
Get-ChildItem $texturas -File | Where-Object { $_.Name -match '@[a-z-]+\.png$' -and
    -not (Test-Path -LiteralPath "$raiz\profiles\textures\R5WEA4\$($_.Name)") } | ForEach-Object { Remove-Item -LiteralPath $_.FullName }
Copy-Item "$raiz\profiles\textures\R5WEA4\*.png" $texturas -Force
# Ni los que eran para todos y ahora van por mando.
Get-ChildItem $texturas -File -Filter '*.png' | Where-Object { $_.Name -notmatch '@' -and
    -not (Test-Path -LiteralPath "$raiz\profiles\textures\R5WEA4\$($_.Name)") -and
    (Test-Path -LiteralPath "$raiz\profiles\textures\R5WEA4\$($_.BaseName)@xbox.png") } | ForEach-Object { Remove-Item -LiteralPath $_.FullName }
$ajustes = python "$PSScriptRoot\game_settings.py" | ConvertFrom-Json
foreach ($a in $ajustes.siempre) { Set-Ini "$config\$($a[0])" $a[1] $a[2] }
foreach ($a in $ajustes.si_faltan) { Set-Ini "$config\$($a[0])" $a[1] $a[2] -SiFaltan }
# Las teclas y sus iconos los pone el launcher. Si ya se habian cambiado, se quedan como estaban.
$launcher = "$raiz\build\launcher-target\release\SHSMRe_Wii.exe"
$p = Start-Process $launcher -ArgumentList '--carpeta', "`"$raiz`"", '--teclas', "`"$Usuario`"" -Wait -PassThru -NoNewWindow
if ($p.ExitCode -ne 0) { throw 'El launcher no pudo poner las teclas' }
"Perfil instalado en $Usuario"
if (Test-Path $copia) { "Copia de lo anterior en $copia" }
