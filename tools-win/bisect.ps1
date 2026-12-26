# Biseca fallos de la DLL: ejecuta cada rango de direcciones con el JIT y dice cual arranca.
# Uso: .\tools-win\bisect.ps1 -Dll x.dll -Rangos '80003000-80100000','80100000-80200000' [-Segundos 10]
param([string]$Dll, [string[]]$Rangos, [int]$Segundos = 10)
$raiz = Split-Path -Parent $PSScriptRoot
$sesion = "$raiz\build\bis\$(Get-Date -Format 'yyyyMMdd-HHmmss')"
$casos = for ($i = 0; $i -lt $Rangos.Count; $i++) {
    $dir = "$sesion\$i"; New-Item -ItemType Directory -Force "$dir\commands" | Out-Null
    $u = "$raiz\build\test-users\bis$i"; if (-not (Test-Path $u)) { New-Item -ItemType Directory -Force "$raiz\build\test-users" | Out-Null; Copy-Item "$raiz\build\test-user" $u -Recurse }
    if ($Rangos[$i] -eq 'nada') { Remove-Item Env:STATICRECOMP_FALLBACK_RANGES -ErrorAction SilentlyContinue } else { $env:STATICRECOMP_FALLBACK_RANGES = $Rangos[$i] }
    $env:MODERNGEKKO_VIRTUAL_INPUT_ONLY = '1'  # no leer raton, teclado ni mandos reales
    $p = Start-Process "$raiz\lib\ModernGekko\build\moderngekko-run.exe" -PassThru -WindowStyle Minimized -RedirectStandardOutput "$dir\out.txt" -RedirectStandardError "$dir\err.txt" -ArgumentList @('--game', "$raiz\extracted\SHSM", '--module', (Resolve-Path $Dll).Path, '--user-dir', $u, '--graphics', 'Vulkan', '--no-mods', '--automation-dir', $dir)
    $null = $p.Handle; [pscustomobject]@{ D = $dir; P = $p; R = $Rangos[$i] }
}
Remove-Item Env:STATICRECOMP_FALLBACK_RANGES -ErrorAction SilentlyContinue
Start-Sleep $Segundos
foreach ($c in $casos) {
    $c.P.Refresh(); $vivo = -not $c.P.HasExited
    $e = if (Test-Path "$($c.D)\status.txt") { (Get-Content "$($c.D)\status.txt" | Where-Object { $_ -match '^(fps|frame_count)=' }) -join ' ' }
    "$(if ($vivo) { 'VIVO  ' } else { 'CAIDO ' }) $($c.R)  $e"
    if ($vivo) { Set-Content "$($c.D)\s.tmp" 'command=stop'; Move-Item "$($c.D)\s.tmp" "$($c.D)\commands\stop.txt" }
}
foreach ($c in $casos) { if (-not $c.P.WaitForExit(6000)) { $c.P.Kill($true) } }
