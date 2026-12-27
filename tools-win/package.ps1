# Pasa al launcher todo lo que haya cambiado, en el juego o en el propio launcher, y monta el paquete:
# recompila el motor y DolRecomp, recoge parches, ajustes, controles e iconos, y compila el .exe.
# No entra nada del juego: eso lo construye cada cual con su copia. Uso: .\tools-win\package.ps1
param([string]$Salida = 'dist\SHSMRe_Wii')
$ErrorActionPreference = 'Stop'
$raiz = (Resolve-Path "$PSScriptRoot\..").Path
Set-Location $raiz
$cargo = if (Get-Command cargo -ErrorAction SilentlyContinue) { 'cargo' } else { "$env:USERPROFILE\.cargo\bin\cargo.exe" }
function Correr([string]$Que, [scriptblock]$Orden) {
    $s = & $Orden 2>&1
    if ($LASTEXITCODE -ne 0) { $s | Select-Object -Last 15 | Out-Host; throw "Fallo: $Que" }
}
# En otro proceso: el entorno de Visual Studio no hace falta para lo demas.
Correr 'DolRecomp y el motor' { pwsh -NoProfile -Command ". '$PSScriptRoot\env.ps1' 2>`$null; ninja -C lib/DolRecomp/build dolrecomp; if (`$LASTEXITCODE) { exit 1 }; & '$PSScriptRoot\build-engine.ps1'; exit `$LASTEXITCODE" }
# El motor solo recoge sus datos al enlazarse.
Copy-Item -Recurse -Force lib\ModernGekko\vendor\dolphin\Data\Sys\* lib\ModernGekko\build-release\Sys
Correr 'textos' { python -X utf8 tools-win\launcher-texts.py }
Correr 'dibujos del movil' { python tools-win\phone-overlays.py }
Correr 'parches del juego' { python tools-win\export-patches.py }
Correr 'notas de rendimiento' { python tools-win\launcher-profile.py }
Correr 'parches de las bibliotecas' { & "$(git --exec-path)\..\..\..\usr\bin\bash.exe" -l tools-win/export-diffs.sh }
# Los mensajes de error de Rust llevan rutas de este PC: se cambian por otras neutras.
$env:CARGO_ENCODED_RUSTFLAGS = @('-C', 'target-feature=+crt-static', "--remap-path-prefix=$env:USERPROFILE\.cargo=cargo", "--remap-path-prefix=$raiz=shsm") -join [char]0x1f
Push-Location launcher; & $cargo build --release --quiet; $ok = $LASTEXITCODE; Pop-Location
Remove-Item Env:CARGO_ENCODED_RUSTFLAGS
if ($ok -ne 0) { exit $ok }

$h = "$Salida\tools"
# Solo se rehacen las herramientas: si ya se uso esta carpeta, lo construido y las partidas se quedan.
if (Test-Path $h) { Remove-Item -Recurse -Force $h }
New-Item -ItemType Directory -Force "$h\template\module-template", "$h\template\StaticRecomp", "$h\template\GXRuntime\src\core", "$h\profile\textures\R5WEA4", "$h\licenses" | Out-Null
Copy-Item build\launcher-target\release\SHSMRe_Wii.exe $Salida -Force
Copy-Item launcher\README.txt, recomplauncher.json $Salida -Force
Correr 'compilador' { & "$PSScriptRoot\toolchain.ps1" -Destino "$Salida\toolchain" }
# El de la carpeta del proyecto, que juega con las partidas de siempre.
try { Copy-Item build\launcher-target\release\SHSMRe_Wii.exe . -Force } catch { Write-Warning 'El launcher del proyecto esta abierto: cierralo y repite para actualizarlo.' }
Copy-Item lib\DolRecomp\build\dolrecomp.exe, lib\ModernGekko\build-release\moderngekko-run.exe $h
Copy-Item -Recurse lib\ModernGekko\build-release\Sys "$h\Sys"
$vc = Get-ChildItem "$env:ProgramFiles\Microsoft Visual Studio\2022\*\VC\Redist\MSVC\*\x64\Microsoft.VC143.CRT" | Sort-Object FullName | Select-Object -Last 1
'msvcp140.dll', 'msvcp140_atomic_wait.dll', 'vcruntime140.dll', 'vcruntime140_1.dll' | ForEach-Object { Copy-Item "$vc\$_" $h }
$d = 'lib\ModernGekko\vendor\dolphin'
Copy-Item "$d\module-template\module_export.c" "$h\template\module-template"
Copy-Item "$d\Source\Core\Core\PowerPC\StaticRecomp\StaticRecompABI.h" "$h\template\StaticRecomp"
Copy-Item -Recurse "$d\GXRuntime\include" "$h\template\GXRuntime\include"
Copy-Item "$d\GXRuntime\src\core\cpu*.c", "$d\GXRuntime\src\core\cpu*.inc", "$d\GXRuntime\src\core\*.h" "$h\template\GXRuntime\src\core" -ErrorAction SilentlyContinue
Copy-Item profiles\launcher.profdata, profiles\module.res, profiles\WiimoteNew.ini "$h\profile"
Copy-Item -Recurse profiles\phone "$h\profile\phone"
# Las dos texturas del movil llevan debajo la del juego: las hace el launcher con el disco de cada cual.
Get-ChildItem profiles\textures\R5WEA4\*.png | Where-Object Name -NotMatch '0404fe5ada49e31e|e76869278882aaf9' | Copy-Item -Destination "$h\profile\textures\R5WEA4"
Copy-Item lib\DolRecomp\LICENSE "$h\licenses\DolRecomp.txt"
Copy-Item lib\ModernGekko\LICENSE "$h\licenses\ModernGekko.txt"
Copy-Item "$d\COPYING" "$h\licenses\Dolphin.txt"
Copy-Item "$d\GXRuntime\LICENSE" "$h\licenses\GXRuntime.txt"
Copy-Item "$d\LICENSES\*.txt" "$h\licenses"
Copy-Item launcher\LICENSES-RUST.txt "$h\licenses\Rust-crates.txt"

python tools-win\strip-paths.py $Salida\tools
if ($LASTEXITCODE -ne 0) { throw 'Quedan rutas personales en el paquete' }

# Nada de esto puede salir de aqui.
$malo = Get-ChildItem -Recurse -File $h | Where-Object { $_.Name -match '\.(dol|arc|wbfs|iso|rvz|bnr|sav)$|^gR5WEA4|^R5WEA4\.|^chunk_|^tex1_(256x256_m_0404|128x128_m_e768).*(?<!@(ps|xbox|nintendo))\.png$' -or $_.Length -gt 40MB }
if ($malo) { $malo.FullName; throw 'Hay archivos del juego en el paquete' }
$m = Get-ChildItem -Recurse -File $h, "$Salida\SHSMRe_Wii.exe" | Measure-Object Length -Sum
"{0}: {1} archivos, {2:N1} MB" -f $Salida, $m.Count, ($m.Sum / 1MB)

# El .zip lleva solo lo que se reparte: si se ha jugado desde esa carpeta, ni juego ni partidas entran.
$zip = "$Salida.zip"; $carpeta = Split-Path -Leaf $Salida
if (Test-Path "$zip.new") { Remove-Item "$zip.new" }
& "$env:SystemRoot\System32\tar.exe" --format zip -cf "$zip.new" -C (Split-Path $Salida) "$carpeta/SHSMRe_Wii.exe" "$carpeta/README.txt" "$carpeta/recomplauncher.json" "$carpeta/tools" "$carpeta/toolchain"
if ($LASTEXITCODE -ne 0) { throw 'No se pudo crear el .zip' }
Move-Item -Force "$zip.new" $zip
"{0}: {1:N1} MB" -f $zip, ((Get-Item $zip).Length / 1MB)
