#!/usr/bin/env bash
# Vuelca los cambios de los tres repositorios a patches/ y comprueba que cada parche corresponde al arbol.
set -e
cd "$(dirname "$0")/.."
volcar() { # carpeta, parche, rutas...
  local d=$1 p=$2; shift 2
  git -C "$d" add -N -- "$@"
  git -C "$d" diff --binary -- "$@" > "patches/$p"
  git -C "$d" apply --check -R "$PWD/patches/$p"
  local fuera; fuera=$(git -C "$d" status --porcelain --ignore-submodules=all -- . "${@/#/:!}")
  if [ -n "$fuera" ]; then echo "$p no recoge estos cambios de $d:"; echo "$fuera"; exit 1; fi
  echo "$p: $(grep -c '^diff --git' "patches/$p") archivos, $(wc -l < "patches/$p") lineas"
}
volcar lib/DolRecomp dolrecomp.patch CMakeLists.txt src
volcar lib/ModernGekko moderngekko.patch CMakeLists.txt include src tests tools
volcar lib/ModernGekko/vendor/dolphin dolphin.patch CMakeLists.txt Data Source GXRuntime module-template
