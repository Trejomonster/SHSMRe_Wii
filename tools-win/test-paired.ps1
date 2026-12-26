# Contrasta las rutas rapidas de coma flotante con el codigo original del runtime.
$raiz = Split-Path -Parent $PSScriptRoot; Set-Location $raiz
$g = 'lib\ModernGekko\vendor\dolphin\GXRuntime'; $o = 'build\paired-test\orig'
$cl = "$raiz\extern\llvm\bin\clang.exe"
$fl = '-O2', '-std=gnu11', '-ffp-contract=off', '-fno-fast-math', '-w', "-I$g\include", "-I$g\src\core"
New-Item -ItemType Directory -Force $o | Out-Null
foreach ($f in 'cpu', 'cpu_exception', 'cpu_interpreter', 'cpu_interpreter_table', 'cpu_interpreter_integer', 'cpu_interpreter_float') {
    cmd /c "git -C lib\ModernGekko\vendor\dolphin show HEAD:GXRuntime/src/core/$f.c > $o\$f.c"
    # El original guardaba en dos tablas las mitades de cada registro.
    (Get-Content "$o\$f.c" -Raw) -replace '(->|\.)(fpr|ps1)\[([^\[\]]*)\]', '$1ps[$3].$2' | Set-Content "$o\$f.c"
}
Remove-Item build\paired-test\a.exe, build\paired-test\b.exe -ErrorAction SilentlyContinue
& $cl @fl tools-win\compare\paired_test.c (Get-ChildItem "$o\*.c").FullName -o build\paired-test\a.exe
& $cl @fl '-march=x86-64-v3' tools-win\compare\paired_test.c (Get-ChildItem "$g\src\core\cpu*.c").FullName -o build\paired-test\b.exe
$p = foreach ($n in 'a', 'b') { Start-Process "build\paired-test\$n.exe" "build\paired-test\$n.bin" -PassThru -NoNewWindow }
$p | Wait-Process -Timeout 60
python tools-win\compare\diff_results.py
