# Arranca la recomp, hace capturas periodicas y guarda registros.
# Uso: .\tools-win\run-test.ps1 [-Segundos 45] [-Intervalo 3] [-Graficos Vulkan]
param(
    [int]$Segundos = 45,
    [int]$Intervalo = 3,
    [string]$Graficos = 'Vulkan',
    # Limita la version de Vulkan (1.0, 1.1, 1.2) para probar equipos antiguos.
    [string]$VulkanMax = '',
    [string]$Usuario = 'user',
    # DLL concreta a probar; por defecto, la mas reciente de build\modules.
    [string]$Dll = '',
    # Solo para comparar: arranca sin la DLL recompilada, con el respaldo del runtime.
    [switch]$SinModulo
)
$ErrorActionPreference = 'Stop'
$raiz = Split-Path -Parent $PSScriptRoot
$exe = "$raiz\lib\ModernGekko\build\moderngekko-run.exe"
$modulo = Get-ChildItem "$raiz\build\modules" -Recurse -Filter 'gR5WEA4_recomp.dll' |
    Where-Object FullName -notmatch 'module-build' |
    Sort-Object LastWriteTime -Descending | Select-Object -First 1 -ExpandProperty FullName
if ($Dll) { $modulo = (Resolve-Path $Dll).Path }
if (-not $modulo -and -not $SinModulo) { throw 'No hay modulo compilado del juego.' }

$prueba = "$raiz\build\test-runs\$(Get-Date -Format 'yyyyMMdd-HHmmss')$(if ($VulkanMax) { "-vk$VulkanMax" })"
$env:MODERNGEKKO_VULKAN_MAX_API = $VulkanMax
$usuario = "$raiz\$Usuario"
New-Item -ItemType Directory -Force "$prueba\commands", "$usuario\Config" | Out-Null

$logger = "$usuario\Config\Logger.ini"
if (-not (Test-Path $logger)) {
    @'
[Options]
WriteToFile = True
WriteToConsole = False
Verbosity = 3
[Logs]
BOOT = True
CORE = True
DVD = True
Host GPU = True
IOS = True
IOS_ES = True
IOS_FS = True
OSREPORT = True
OSREPORT_HLE = True
PowerPC = True
Video = True
'@ | Set-Content $logger -Encoding ascii
}
$log = "$usuario\Logs\dolphin.log"
if (Test-Path $log) { Clear-Content $log }

$origen = if ($SinModulo) { @('--allow-interpreter') } else { @('--module', $modulo) }
$argumentos = @('--game', "$raiz\extracted\SHSM") + $origen + @('--user-dir', $usuario,
    '--graphics', $Graficos, '--no-mods', '--automation-dir', $prueba)
$env:MODERNGEKKO_VIRTUAL_INPUT_ONLY = '1'  # no leer raton, teclado ni mandos reales
$p = Start-Process $exe -ArgumentList $argumentos -PassThru -WorkingDirectory $raiz `
    -RedirectStandardError "$prueba\stderr.txt" -RedirectStandardOutput "$prueba\stdout.txt"
$null = $p.Handle

function Send-Comando([string]$nombre, [string]$texto) {
    # Se escribe fuera y se mueve para que el runtime nunca lea un archivo a medias.
    Set-Content "$prueba\$nombre.tmp" $texto -Encoding ascii
    Move-Item "$prueba\$nombre.tmp" "$prueba\commands\$nombre.txt"
}

$n = 0
$reloj = [Diagnostics.Stopwatch]::StartNew()
while ($reloj.Elapsed.TotalSeconds -lt $Segundos -and -not $p.HasExited) {
    Start-Sleep -Seconds $Intervalo
    if ($p.HasExited) { break }
    $n++
    Send-Comando ('{0:D3}' -f $n) "command=screenshot`npath=shot$('{0:D3}' -f $n).png"
    if (Test-Path "$prueba\status.txt") {
        $estado = Get-Content "$prueba\status.txt" | Where-Object { $_ -match '^(state|fps|vps|speed|frame_count|last_error)=' }
        "[$([int]$reloj.Elapsed.TotalSeconds)s] $($estado -join '  ')"
    }
}
if (-not $p.HasExited) {
    Send-Comando '999' 'command=stop'
    if (-not $p.WaitForExit(10000)) { 'No se cerro solo: se fuerza el cierre.'; Stop-Process -Id $p.Id -Force }
}
$p.WaitForExit()
"Codigo de salida: $($p.ExitCode)"
'--- stderr'; Get-Content "$prueba\stderr.txt" -Tail 30
'--- capturas'; Get-ChildItem $prueba, "$usuario\ScreenShots" -Recurse -Filter *.png -ErrorAction SilentlyContinue |
    Where-Object LastWriteTime -gt $p.StartTime | Select-Object -ExpandProperty FullName
"Prueba: $prueba"
"Registro: $log"
