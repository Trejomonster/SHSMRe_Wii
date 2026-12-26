# Carga el entorno de MSVC x64 en la sesion actual de PowerShell.
# Uso: . .\tools-win\env.ps1
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vs) { throw 'No se encontro Visual Studio con las herramientas de C++ x64.' }
cmd /c "`"$vs\VC\Auxiliary\Build\vcvars64.bat`" >nul && set" | ForEach-Object {
    if ($_ -match '^([^=]+)=(.*)$') { Set-Item -Path "Env:$($Matches[1])" -Value $Matches[2] }
}
$env:CC = 'cl'
$env:CXX = 'cl'
$ProjectRoot = Split-Path -Parent $PSScriptRoot
# Ninja reconoce las cabeceras por el texto exacto que imprime cl, tildes incluidas, y ese texto
# depende de la pagina de codigos de la consola. Sin esto no recompila al cambiar una cabecera.
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
