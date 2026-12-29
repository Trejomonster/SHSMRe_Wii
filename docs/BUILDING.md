# Building from source

To play, use the launcher from [Releases](../../../releases/latest). This is for changing the engine, the translator or the launcher.

## Requirements

- Windows x64, PowerShell 7, Git for Windows
- Visual Studio 2022 with C++ x64 tools
- CMake, Ninja
- Rust (MSVC toolchain)
- Python 3 with `numpy` and `pillow`

## Build

```powershell
git clone https://github.com/Trejomonster/SHSMRe_Wii.git
cd SHSMRe_Wii
.\tools-win\setup.ps1
.\tools-win\package.ps1
```

`setup.ps1` fetches the pinned submodules, applies `patches/` and configures both builds. Do not use `git clone --recursive`: the script sets the line endings the patches expect and enables long paths, which some dependencies need.

`package.ps1` builds everything and leaves the distributable in `dist\SHSMRe_Wii` and `dist\SHSMRe_Wii.zip`. It stops if anything from the game or a personal path ends up inside.

The release engine is also optimised with a PGO profile (`profiles/engine.pgd`) that is too large for GitHub. Without it the build works, somewhat slower. To make your own: `build-engine.ps1 -Medir`, play, `build-engine.ps1 -Juntar`.

## Working on it

| Change | Then run |
| --- | --- |
| Engine (`lib/ModernGekko`) | `ninja -C lib/ModernGekko/build moderngekko-run` for a quick build |
| Game patches | `translate.ps1`, `build-module.ps1` |
| Translator (`lib/DolRecomp`) | `ninja -C lib/DolRecomp/build dolrecomp`, then as above |
| Launcher texts | `launcher-texts.py` |
| Options of the launcher | also `recomplauncher.json`, which describes the same keys |
| Launcher | `cargo test` and `cargo build --release` in `launcher/` |

`translate.ps1` and `build-module.ps1` expect the extracted disc in `extracted\SHSM`, and LLVM 20 in `extern\llvm`.

Edits under `lib/` are saved by regenerating `patches/`, which `package.ps1` does through `export-diffs.sh`.

Set `MODERNGEKKO_VIRTUAL_INPUT_ONLY=1` in automated runs so the game ignores the real mouse, keyboard and controllers.

## Publishing a version

The launcher offers a release to everyone with an older version, so:

- Raise the version in `PUBLICADA` (`launcher/src/actualizar.rs`), `launcher/Cargo.toml`, `Cargo.lock`, `launcher/assets/launcher.manifest` and `launcher.rc` (then rebuild `launcher.res`) and `lib/ModernGekko/tools/moderngekko-run.rc`.
- Tag it `vX.Y.Z`, or `vX.Y.Z.N` for small fixes (`Cargo.toml` and `Cargo.lock` stay at `X.Y.Z`; launchers up to 0.9.2 only see three numbers), and attach the package as `SHSMRe_Wii.zip`.
- The first list in the notes is what the launcher shows. Other languages go in comments, which GitHub hides:

```markdown
- What changed, in English.

<!-- es
- Lo que cambia, en español.
-->
```

Languages: `es`, `en`, `pt`, `fr`, `de` and `ja`. Without its own list, a language shows the English one.
