# Compila y enlaza la DLL del juego con Clang a partir de una salida de DolRecomp.
# Uso: .\tools-win\build-module.ps1
param(
    [string]$Generado = 'build\translated\R5WEA4_generated',
    [string]$Salida = 'build\module',
    # x86-64-v3 = AVX2/FMA (Intel Haswell o AMD Zen en adelante). Con '' vale para cualquier PC de 64 bits.
    [string]$Arquitectura = 'x86-64-v3',
    # 'medir' crea una DLL que anota que codigo se usa mas; con un .profdata, optimiza a partir de esas notas.
    [string]$Perfil = '',
    [string]$Definir = '',
    [int]$Hilos = 14,
    [string[]]$OpcionesCMake = @()
)
. "$PSScriptRoot\env.ps1" 2>$null
Set-Location $ProjectRoot
$g = (Resolve-Path $Generado).Path -replace '\\', '/'
$d = "$ProjectRoot/lib/ModernGekko/vendor/dolphin" -replace '\\', '/'
$clang = "$ProjectRoot/extern/llvm/bin/clang.exe" -replace '\\', '/'
# La plantilla del modulo espera estos nombres fijos.
if (Test-Path "$g/R5WEA4.h") { Copy-Item "$g/R5WEA4.h" "$g/generated.h" -Force }
if (Test-Path "$g/R5WEA4_smc.txt") { Copy-Item "$g/R5WEA4_smc.txt" "$g/generated_smc.txt" -Force }
$opciones = if ($Arquitectura) { "-march=$Arquitectura" } else { '' }
if ($Definir) { $opciones += " $Definir" }
$enlace = ''
if ($Perfil -eq 'medir') {
    $opciones += ' -fprofile-generate'
    $enlace = ' ' + ("$ProjectRoot/extern/llvm/lib/clang/20/lib/windows/clang_rt.profile-x86_64.lib" -replace '\\', '/')
} elseif ($Perfil) {
    # Ninja no mira el contenido de las notas: con su huella en las opciones, al cambiar se recompila.
    $opciones += ' -DPROFILE_ID=' + (Get-FileHash $Perfil).Hash.Substring(0, 12)
    $opciones += ' -fprofile-use=' + ((Resolve-Path $Perfil).Path -replace '\\', '/') + ' -Wno-profile-instr-unprofiled -Wno-profile-instr-out-of-date'
}
Copy-Item extracted\SHSM\sys\main.dol "$g/main.dol" -Force
$env:CMAKE_NINJA_FORCE_RESPONSE_FILE = '1'
cmake -S "$d/module-template" -B $Salida -G Ninja -DCMAKE_BUILD_TYPE=Release "-DCMAKE_C_COMPILER=$clang" `
    "-DCMAKE_C_FLAGS=$opciones" -DGAME_ID=R5WEA4 "-DGENERATED_DIR=$g" "-DGXRUNTIME_DIR=$d/GXRuntime" `
    "-DCHASSIS_ABI_DIR=$d/Source/Core/Core/PowerPC/StaticRecomp" `
    "-DCMAKE_SHARED_LINKER_FLAGS=-fuse-ld=lld -Wl,/debug:symtab -Wl,/lldltocache:lto-cache -Wl,/lldmap:modulo.map$enlace" @OpcionesCMake *> "$Salida-conf.log"
if ($LASTEXITCODE -ne 0) { Get-Content "$Salida-conf.log" -Tail 12; exit 1 }
$reloj = [Diagnostics.Stopwatch]::StartNew()
ninja -C $Salida -j $Hilos *> "$Salida.log"
$codigo = $LASTEXITCODE
"enlace: $codigo en $([int]$reloj.Elapsed.TotalSeconds)s"
if ($codigo -ne 0) { Select-String "$Salida.log" -Pattern 'error|FAILED' | Select-Object -First 15 -ExpandProperty Line; exit 1 }
Get-Item "$Salida\gR5WEA4_recomp.dll" | Select-Object Name, Length
