# Lanza varias instancias bajo minidbg y muestra la pila de cualquier fallo.
# Uso: .\tools-win\debug.ps1 [-Versiones '1.0','','',''] [-Segundos 20]
param(
    [string[]]$Versiones = @('1.0', '', '', '', ''),
    [int]$Segundos = 20
)
$raiz = Split-Path -Parent $PSScriptRoot
$sesion = "$raiz\build\dbg\$(Get-Date -Format 'yyyyMMdd-HHmmss')"
$casos = for ($i = 0; $i -lt $Versiones.Count; $i++) {
    $dir = "$sesion\$i"
    New-Item -ItemType Directory -Force "$dir\commands" | Out-Null
    $env:MODERNGEKKO_VULKAN_MAX_API = $Versiones[$i]
    $env:MODERNGEKKO_VIRTUAL_INPUT_ONLY = '1'  # no leer raton, teclado ni mandos reales
    $p = Start-Process "$raiz\build\minidbg.exe" -PassThru -NoNewWindow `
        -RedirectStandardOutput "$dir\dbg.txt" -RedirectStandardError "$dir\err.txt" -ArgumentList @(
            "$raiz\lib\ModernGekko\build\moderngekko-run.exe", '--game', "$raiz\extracted\SHSM",
            '--module', "$raiz\build\modules\R5WEA4\gR5WEA4_recomp.dll",
            '--user-dir', "$raiz\build\test-users\dbg$i", '--graphics', 'Vulkan', '--no-mods',
            '--automation-dir', $dir)
    [pscustomobject]@{ Dir = $dir; P = $p; V = $Versiones[$i] }
}
Start-Sleep $Segundos
foreach ($c in $casos) {
    if (Test-Path "$($c.Dir)\status.txt") { $c | Add-Member Estado ((Get-Content "$($c.Dir)\status.txt" | Where-Object { $_ -match '^(fps|frame_count)=' }) -join ' ') }
    Set-Content "$($c.Dir)\stop.tmp" 'command=stop'
    Move-Item "$($c.Dir)\stop.tmp" "$($c.Dir)\commands\stop.txt"
}
$casos.P | Wait-Process -Timeout 20 -ErrorAction SilentlyContinue
foreach ($c in $casos) {
    "=== Vulkan max: $(if ($c.V) { $c.V } else { '1.3' })  $($c.Estado)"
    Select-String "$($c.Dir)\dbg.txt" -Pattern '\[dbg\]' | Select-Object -ExpandProperty Line
    if (-not $c.P.HasExited) { 'No se cerro: se fuerza el cierre.'; $c.P.Kill($true) }
}
