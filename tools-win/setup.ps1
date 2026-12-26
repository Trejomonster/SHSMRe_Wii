# Deja lista una copia recien clonada: baja las bibliotecas, les aplica patches/ y las configura.
# Uso: .\tools-win\setup.ps1   (despues: .\tools-win\package.ps1)
$ErrorActionPreference = 'Stop'
$raiz = (Resolve-Path "$PSScriptRoot\..").Path
Set-Location $raiz
function Correr([string]$Que, [scriptblock]$Orden) {
    "== $Que"; $global:LASTEXITCODE = 0
    & $Orden
    if ($LASTEXITCODE -ne 0) { throw "Fallo: $Que" }
}
# Para esta ejecucion: los parches llevan saltos de linea de Unix y las bibliotecas se bajan igual, sin
# convertirlos; y algunas tienen rutas mas largas de lo que Windows admite de fabrica.
$env:GIT_CONFIG_COUNT = '2'
$env:GIT_CONFIG_KEY_0 = 'core.autocrlf'; $env:GIT_CONFIG_VALUE_0 = 'false'
$env:GIT_CONFIG_KEY_1 = 'core.longpaths'; $env:GIT_CONFIG_VALUE_1 = 'true'
function Get-Biblioteca([string]$Padre, [string]$Ruta) {
    git -C $Padre submodule update --init --depth 1 $Ruta
    if ($LASTEXITCODE -ne 0) { return }
    git -C "$Padre\$Ruta" config core.autocrlf false
    git -C "$Padre\$Ruta" config core.longpaths true
}
Correr 'DolRecomp' { Get-Biblioteca . 'lib/DolRecomp' }
Correr 'ModernGekko' { Get-Biblioteca . 'lib/ModernGekko' }
Correr 'Dolphin (RecompCore)' { Get-Biblioteca 'lib\ModernGekko' 'vendor/dolphin' }
Correr 'dependencias de Dolphin' { git -C lib\ModernGekko\vendor\dolphin submodule update --init --recursive --depth 1 --jobs 8 }
foreach ($p in @(('lib\DolRecomp', 'dolrecomp'), ('lib\ModernGekko', 'moderngekko'), ('lib\ModernGekko\vendor\dolphin', 'dolphin'))) {
    $parche = "$raiz\patches\$($p[1]).patch"
    git -C $p[0] apply --check -R $parche 2>$null
    if ($LASTEXITCODE -eq 0) { "== $($p[1]).patch ya estaba"; continue }
    Correr "$($p[1]).patch" { git -C $p[0] apply --whitespace=nowarn $parche }
}
. "$PSScriptRoot\env.ps1" 2>$null
Correr 'configurar DolRecomp' { cmake -S lib/DolRecomp -B lib/DolRecomp/build -G Ninja -DCMAKE_BUILD_TYPE=Release | Select-Object -Last 2 }
Correr 'configurar el motor' { cmake -S lib/ModernGekko -B lib/ModernGekko/build -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=OFF | Select-Object -Last 2 }
'Listo. Ahora: .\tools-win\package.ps1'
