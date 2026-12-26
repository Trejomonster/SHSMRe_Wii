# Traduce main.dol a C con DolRecomp: una funcion C por cada funcion del juego.
# Uso: .\tools-win\translate.ps1   (despues: .\tools-win\build-module.ps1)
param([string]$Salida = 'build\translated')
. "$PSScriptRoot\env.ps1" 2>$null
Set-Location $ProjectRoot
$env:DOLRECOMP_C_PARTITION = 'functions'
$env:DOLRECOMP_YIELD_PCS = python "$PSScriptRoot\game_settings.py" yield
$env:DOLRECOMP_C_CHUNK_INSTRUCTIONS = '2048'
# Se genera aparte y solo se copia lo que cambia: asi no se recompila todo ni quedan trozos viejos.
$nueva = "$Salida-new"
New-Item -ItemType Directory -Force $Salida, $nueva | Out-Null
lib\DolRecomp\build\dolrecomp.exe -j14 extracted\SHSM\sys\main.dol R5WEA4 $nueva | Select-Object -Last 14
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
python "$PSScriptRoot\game_patches.py" "$nueva\R5WEA4_generated"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
# Despues de los ajustes, para que entren tambien: los registros de la consola pasan a variables de C.
lib\DolRecomp\build\dolrecomp.exe --locals "$nueva\R5WEA4_generated" -j14
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
python "$PSScriptRoot\sync.py" "$nueva\R5WEA4_generated" "$Salida\R5WEA4_generated"
exit $LASTEXITCODE
