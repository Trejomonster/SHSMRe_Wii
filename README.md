<h1 align="center">SHSMRe_Wii</h1>
<p align="center"><b>Silent Hill: Shattered Memories (Wii), statically recompiled for PC</b></p>

<p align="center"><img src="docs/images/ultrawide-32x9.jpg" alt="The diner at 32:9"></p>

<p align="center"><b>English</b> · <a href="README_ES.md">Español</a></p>

<p align="center">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D6?style=flat-square">
  <img alt="Vulkan" src="https://img.shields.io/badge/Vulkan-AC162C?style=flat-square&logo=vulkan&logoColor=white">
  <img alt="R5WEA4" src="https://img.shields.io/badge/R5WEA4-Wii%20USA-1F6FEB?style=flat-square">
  <img alt="GPL-3.0" src="https://img.shields.io/badge/GPL--3.0-3DA639?style=flat-square">
</p>

The Wii version of *Silent Hill: Shattered Memories* running on Windows as a native program, with keyboard and mouse, any controller, ultrawide and up to 240 FPS.

> **Bring your own copy.** This repository and its releases contain no game files. You need your own dump of the US Wii disc (`R5WEA4`, revision 0). The launcher checks it and builds the game on your PC.

## Features

- **Up to 240 FPS** at the original game speed.
- **16:9, 16:10, 21:9 and 32:9**, showing more of the scene instead of stretching it. From 720p to 8K, with 50–200 % render scale.
- **Keyboard and mouse** with 1:1 aiming and remappable keys, plus **DualSense, Xbox and Nintendo** controllers. On-screen buttons match what you are using.
- **Motion controls replaced** by buttons, sticks or the mouse: doors, ledges, objects, throwing off enemies.
- **Phone calls through the DualSense speaker** (USB), or any other audio device.
- **Photo mode**: free camera, angles, lens, depth of field, 13 filters, frames.
- **Saved states** with thumbnails: `F5` saves, `F7` loads. The last 20 are kept.
- **Video, Audio and Controls tabs inside the game's own menus**, applied live.
- FOV, static filter, anisotropic filtering, MSAA, performance overlay (`F3`), skippable cutscenes and intros.
- Game in English, Spanish and French. Launcher also in Portuguese, German and Japanese.

## Screenshots

| ![Up to 240 FPS, with a performance overlay](docs/images/240fps.jpg) | ![Sharper picture, up to 8K](docs/images/gameplay.jpg) |
| :--: | :--: |
| Up to 240 FPS, with a performance overlay | Sharper picture, up to 8K |
| ![Settings inside the pause menu](docs/images/pause-video.jpg) | ![Remappable keys](docs/images/remap-keys.jpg) |
| Settings inside the pause menu | Remappable keys |
| ![Photo mode](docs/images/photo-mode.jpg) | ![Saved states](docs/images/saved-states.jpg) |
| Photo mode | Saved states |
| ![Calls through the DualSense speaker](docs/images/phone-call.jpg) | ![Launcher](docs/images/launcher-home.jpg) |
| Calls through the DualSense speaker | Launcher |
| ![Shot in photo mode](docs/images/photo-1.jpg) | ![Shot in photo mode](docs/images/photo-2.jpg) |
| Shot in photo mode | Shot in photo mode |

<p align="center"><img src="docs/images/button-prompts.jpg" alt="Buttons for keyboard and mouse, DualSense and Xbox"><br><sub>Buttons for keyboard and mouse, DualSense and Xbox</sub></p>

<p align="center"><img src="docs/images/languages.jpg" alt="English, Spanish and French"><br><sub>English, Spanish and French</sub></p>

## Play

1. Download `SHSMRe_Wii.zip` from [Releases](../../releases/latest) and extract all of it.
2. Open `SHSMRe_Wii.exe`. In **Setup**, select your copy: ISO, WBFS, RVZ, WIA, CISO, GCZ or an extracted folder.
3. Press **Prepare & Build**, then **PLAY**.

Requires 64-bit Windows 10 or 11, a Vulkan GPU with current drivers and about 7 GB free. A CPU with AVX2 is recommended. The first build downloads its compiler (171 MB). The programs are not signed, so Windows may show a warning.

Controls and every setting: [SETTINGS](docs/SETTINGS.md).

## How it works

```text
your disc ─► launcher: SHA-256 check + extraction
                 │ main.dol (PowerPC)
                 ▼
             DolRecomp ─► C, one function per game function (10,200)
                 │ + 31 game patches + register promotion
                 ▼
             Clang, PGO ─► gR5WEA4_recomp.dll
                 │
                 ▼
             moderngekko-run.exe: ModernGekko + Dolphin-derived runtime (Vulkan, audio, IOS)
```

The game's PowerPC code is translated ahead of time and runs natively; an interpreter covers what the translator leaves out. The console's hardware (GPU, DSP, IOS, Wii Remote) is still provided by a modified Dolphin core, so this is a recompiled CPU on an emulated machine, not a decompilation or a rewrite.

| | |
| --- | --- |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | Translation, runtime changes, and where each feature lives |
| [BUILDING](docs/BUILDING.md) | Building the engine, translator and launcher from source |
| [SETTINGS](docs/SETTINGS.md) | Controls and configuration files |

## Status

- Only `R5WEA4` revision 0 is supported. Other regions are rejected.
- Windows x64 only.
- Saved states may stop loading between versions. Use the game's own saves for real progress.

When reporting a bug, attach `game.log` and your hardware. **Never** attach game files, `module\` or `game\`.

## Contributors

- **[Trejomonster](https://github.com/Trejomonster)**: project direction, design and play testing.
- **Claude** (Anthropic): code and documentation, as an AI coding assistant.

## Built on

[DolRecomp](https://github.com/ExpansionPak/DolRecomp) and [ModernGekko](https://github.com/ExpansionPak/ModernGekko) by ExpansionPak, [Dolphin](https://github.com/dolphin-emu/dolphin), and the projects in [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md). The PS2 version of this project is [SHSMRe](https://github.com/Trejomonster/SHSMRe).

[GPL-3.0](LICENSE). *Silent Hill* is a trademark of Konami Digital Entertainment; the original game was developed by Climax Studios. Unofficial, non-commercial and not affiliated with either.
