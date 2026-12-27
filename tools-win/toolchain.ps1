# Deja en -Destino el compilador que usa el launcher, reducido a lo que hace falta para el juego.
# La version, la direccion y la huella son las de launcher\src\construir.rs. Solo se descarga si no esta ya
# en build\llvm-mingw.zip. Uso: .\tools-win\toolchain.ps1 -Destino dist\SHSMRe_Wii\toolchain
param([Parameter(Mandatory)][string]$Destino)
$ErrorActionPreference = 'Stop'
$raiz = (Resolve-Path "$PSScriptRoot\..").Path
$rs = Get-Content "$raiz\launcher\src\construir.rs" -Raw
function Dato([string]$n) { if ($rs -match "const ${n}: &str = `"([^`"]+)`"") { $Matches[1] } else { throw "Falta $n en construir.rs" } }
$url, $carpeta, $huella, $llvm = (Dato LLVM_URL), (Dato LLVM_CARPETA), (Dato LLVM_SHA256), (Dato LLVM).Split('.')[0]
$zip = "$raiz\build\llvm-mingw.zip"
if (-not (Test-Path $zip)) {
    New-Item -ItemType Directory -Force "$raiz\build" | Out-Null
    & "$env:SystemRoot\System32\curl.exe" --fail --location --silent --show-error --proto '=https' --output "$zip.part" $url
    if ($LASTEXITCODE -ne 0) { throw 'No se pudo descargar el compilador' }
    Move-Item -Force "$zip.part" $zip
}
if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne $huella) { throw "La huella de $zip no es la esperada" }
$x86 = 'x86_64-w64-mingw32'
$lo = @('LICENSE.TXT', "$x86/share/mingw32/*") +
    ('clang.exe', "clang-$llvm.exe", 'ld.lld.exe', "libLLVM-$llvm.dll", 'libclang-cpp.dll', 'libc++.dll', 'libunwind.dll', 'libwinpthread-1.dll', 'x86_64-w64-windows-gnu.cfg', 'mingw32-common.cfg' | ForEach-Object { "bin/$_" }) +
    ('_mingw*.h', 'corecrt*.h', 'crtdefs.h', 'limits.h', 'malloc.h', 'math.h', 'stddef.h', 'stdint.h', 'stdio.h', 'stdlib.h', 'string.h', 'swprintf.inl', 'vadefs.h', 'sdks/*', 'sec_api/*' | ForEach-Object { "include/$_" }) +
    ("include/*", "lib/windows/libclang_rt.builtins-x86_64.a" | ForEach-Object { "lib/clang/$llvm/$_" }) +
    ('crtbegin.o', 'crtend.o', 'dllcrt2.o', 'libmingw32.a', 'libmoldname.a', 'libmingwex.a', 'libmsvcrt.a', 'libadvapi32.a', 'libshell32.a', 'libuser32.a', 'libkernel32.a', 'libunwind.a', 'libunwind.dll.a' | ForEach-Object { "$x86/lib/$_" })
if (Test-Path $Destino) { Remove-Item -Recurse -Force $Destino }
New-Item -ItemType Directory -Force $Destino | Out-Null
& "$env:SystemRoot\System32\tar.exe" -xf $zip -C $Destino --strip-components 1 ($lo | ForEach-Object { "$carpeta/$_" })
if ($LASTEXITCODE -ne 0) { throw 'No se pudo sacar el compilador' }
