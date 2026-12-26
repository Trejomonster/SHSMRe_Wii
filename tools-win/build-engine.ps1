# Compila el motor. Uso:
#   .\tools-win\build-engine.ps1          el que se reparte: enlazado entero y con las notas de profiles\engine.pgd
#   .\tools-win\build-engine.ps1 -Medir   uno muy lento que anota que codigo se usa mas (build-measure)
#   .\tools-win\build-engine.ps1 -Juntar  pasa a profiles\engine.pgd lo anotado por ese al jugar
# Para probar cambios basta con el normal: ninja -C lib/ModernGekko/build moderngekko-run.
# Un cambio en el motor no estropea las notas: solo pierde las suyas la funcion que cambia.
param([switch]$Medir, [switch]$Juntar, [int]$Hilos = 14)
. "$PSScriptRoot\env.ps1" 2>$null
$raiz = $ProjectRoot -replace '\\', '/'
$m = "$raiz/lib/ModernGekko"
$notas = "$raiz/profiles/engine.pgd"
if ($Juntar) {
    Copy-Item "$m/build-measure/engine.pgd" $notas -Force
    Get-ChildItem "$m/build-measure/engine!*.pgc" | ForEach-Object { pgomgr /merge $_.FullName $notas | Select-Object -Last 1 }
    exit $LASTEXITCODE
}
# Las notas no estan en el repositorio (pesan mas de lo que admite GitHub): sin ellas compila igual, algo menos rapido.
$usar = if (Test-Path $notas) { "/USEPROFILE:PGD=$notas" } else { '' }
$destino, $enlace = if ($Medir) { "$m/build-measure", "/GENPROFILE:EXACT,PGD=$m/build-measure/engine.pgd" } else { "$m/build-release", $usar }
# Las mismas opciones que el normal, que es donde se eligen.
$opciones = Get-Content "$m/build/CMakeCache.txt" | Where-Object { $_ -match '^(BUILD_|ENABLE_|MODERNGEKKO_|USE_|SDL_|DOLPHIN_|WITH_)[A-Za-z0-9_]*:(BOOL|STRING|PATH|FILEPATH)=' -and $_ -notmatch '^ENABLE_LTO:' } | ForEach-Object { "-D$_" }
# Ninja reconoce las cabeceras por el texto exacto que imprime cl (ver env.ps1). Segun desde donde se lance,
# CMake lo apunta con las tildes rotas: entonces no se recompila lo que usa una cabecera cambiada, se
# mezclan piezas viejas y nuevas y el motor se cierra al abrirlo.
$reglas = "$destino/CMakeFiles/rules.ninja"
function Test-Cabeceras { Select-String $reglas -Pattern 'msvc_deps_prefix = [\x20-\x7eáéíóúñ]+$' -Quiet }
if ((Test-Path $reglas) -and -not (Test-Cabeceras)) { Remove-Item $destino -Recurse -Force }
$null = New-Item -ItemType Directory -Force $destino
function Set-Motor {
    cmake -S $m -B $destino -G Ninja -DCMAKE_BUILD_TYPE=Release @opciones -DENABLE_LTO=ON "-DCMAKE_EXE_LINKER_FLAGS_RELEASE=/INCREMENTAL:NO /LTCG $enlace" *> "$destino/build.log"
    if ($LASTEXITCODE -ne 0) { Get-Content "$destino/build.log" -Tail 12; exit 1 }
}
Set-Motor
if (-not (Test-Cabeceras)) {
    Get-ChildItem "$destino/CMakeFiles/*/CMake*Compiler.cmake" | ForEach-Object {
        $x = [IO.File]::ReadAllText($_.FullName)
        [IO.File]::WriteAllText($_.FullName, $x.Replace('inclusi├│n', 'inclusión'))
    }
    Set-Motor
    if (-not (Test-Cabeceras)) { 'No se reconoce el aviso de cabeceras de cl'; exit 1 }
}
ninja -C $destino -j $Hilos moderngekko-run *>> "$destino/build.log"
if ($LASTEXITCODE -ne 0) { Select-String "$destino/build.log" -Pattern 'error (C|LNK)|FAILED' | Select-Object -First 10 -ExpandProperty Line; exit 1 }
# Lo que necesita para anotar.
if ($Medir) { Copy-Item "$(Split-Path (Get-Command cl).Source)\pgort140.dll" $destino -Force }
Get-Item "$destino/moderngekko-run.exe" | Select-Object Name, Length
