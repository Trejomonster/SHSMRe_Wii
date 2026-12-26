# Arranca la recomp y ejecuta un guion de entradas: lineas "segundo comando" (; separa campos).
# Ejemplo: .\tools-win\run-script.ps1 -Guion "58 wii_a=1;wii_b=1;frames=20","62 foto"
param([string[]]$Guion, [int]$Segundos = 60, [string]$Usuario = 'build\test-user', [switch]$SinSilencio,
    [string]$Modulo = 'build\modules\R5WEA4\gR5WEA4_recomp.dll')
$ErrorActionPreference = 'Stop'
$raiz = Split-Path -Parent $PSScriptRoot
$prueba = "$raiz\build\test-runs\$(Get-Date -Format 'yyyyMMdd-HHmmss')-guion"
New-Item -ItemType Directory -Force "$prueba\commands" | Out-Null
$env:MODERNGEKKO_VIRTUAL_INPUT_ONLY = '1'  # no leer raton, teclado ni mandos reales
$p = Start-Process "$raiz\lib\ModernGekko\build\moderngekko-run.exe" -PassThru -WorkingDirectory $raiz -ArgumentList @(
    '--game', "$raiz\extracted\SHSM", '--module', "$raiz\$Modulo",
    '--user-dir', "$raiz\$Usuario", '--graphics', 'Vulkan', '--no-mods', '--automation-dir', $prueba) `
    -RedirectStandardError "$prueba\stderr.txt" -RedirectStandardOutput "$prueba\stdout.txt"
$null = $p.Handle
$n = 0
function Enviar([string]$t) {
    $script:n++; $f = '{0:D3}' -f $script:n
    Set-Content "$prueba\$f.tmp" $t -Encoding ascii; Move-Item "$prueba\$f.tmp" "$prueba\commands\$f.txt"
}
$r = [Diagnostics.Stopwatch]::StartNew()
foreach ($l in $Guion) {
    $s, $c = $l -split ' ', 2
    while ($r.Elapsed.TotalSeconds -lt [double]$s -and -not $p.HasExited) { Start-Sleep -Milliseconds 50 }
    if ($p.HasExited) { break }
    if ($c -like 'foto*') { "[$s] $((Get-Content "$prueba\status.txt" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^(fps|vps|speed)=' }) -join ' ')"; Enviar "command=screenshot`npath=shot$s.png" }
    elseif ($c -match '^command=') { Enviar ($c -replace ';', "`n") }
    else { Enviar ("command=pad_frames`nport=0`n" + ($c -replace ';', "`n")) }
}
while ($r.Elapsed.TotalSeconds -lt $Segundos -and -not $p.HasExited) { Start-Sleep -Milliseconds 100 }
if (-not $p.HasExited) { Enviar 'command=stop'; if (-not $p.WaitForExit(10000)) { 'cierre forzado'; Stop-Process -Id $p.Id -Force } }
$p.WaitForExit(); "Codigo de salida: $($p.ExitCode)"
Get-Content "$prueba\status.txt" | Select-String 'fps|last_error'; Get-ChildItem "$prueba\failed" -ErrorAction SilentlyContinue | ForEach-Object Name
"Prueba: $prueba"
