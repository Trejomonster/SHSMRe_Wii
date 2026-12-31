<h1 align="center">SHSMRe_Wii — Silent Hill: Shattered Memories Wii Recompiled</h1>

<p align="center"><img src="docs/images/cover-photo.jpg" alt="SHSMRe_Wii — Silent Hill: Shattered Memories Wii Recompiled (Windows x64, Vulkan)"></p>

<p align="center">
  <b>English</b> · <a href="README_ES.md">Español</a>
</p>

<p align="center">
  <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20x64-0078D6?style=flat-square&logo=windows&logoColor=white">
  <img alt="Renderer" src="https://img.shields.io/badge/Renderer-Vulkan-AC162C?style=flat-square&logo=vulkan&logoColor=white">
  <img alt="Target" src="https://img.shields.io/badge/Target-R5WEA4%20(USA)-1F6FEB?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/License-GPL--3.0-3DA639?style=flat-square">
  <a href="https://discord.gg/2vxny2yuc9"><img alt="Join the Discord" src="https://img.shields.io/badge/Discord-Join%20us-5865F2?style=flat-square&logo=discord&logoColor=white"></a>
</p>

<p align="center">
  <a href="https://recomplauncher.com/game/shsmre-wii"><picture><source media="(prefers-color-scheme: dark)" srcset="https://recomplauncher.com/assets/press/launcher/badge-light.svg"><img alt="Get it on RecompLauncher" src="https://recomplauncher.com/assets/press/launcher/badge-dark.svg" height="48"></picture></a>
</p>

> **Bring your own disc.** You need your own dump of *Silent Hill: Shattered Memories* for Wii, **USA release (`R5WEA4`, revision 0)**.
> This repository ships **no disc image, no game code, no game files and no compiled game**, and does not help you obtain them. Everything game-specific is generated on your PC from your own copy.

## What is this?

The Wii version of *Silent Hill: Shattered Memories* statically recompiled for Windows x64. DolRecomp translates the game's PowerPC code to C ahead of time, and it is compiled and run natively. The rest of the console (GPU, audio, system) is provided by ModernGekko, a runtime based on a modified Dolphin core with a **Vulkan** renderer.

## What it adds

The highlights below; see [SETTINGS](docs/SETTINGS.md) for controls and every option.

- **Up to 240 FPS** at the original game speed, with a performance overlay (`F3`).
- **Any screen:** `16:9`, `16:10`, `21:9` and `32:9` showing more of the scene, from 720p to 8K, with 50–200 % render scale, 16× anisotropic filtering, MSAA, FOV and static filter.
- **Keyboard and mouse:** 1:1 aiming or free camera, remappable keys and full menu navigation. Wii gestures became buttons, sticks or mouse movement.
- **DualSense, Xbox and Nintendo controllers:** on-screen buttons change with the device in use.
- **DualSense speaker:** phone calls play through the controller (USB), or any audio device, with its own volume and gain.
- **Photo mode:** free camera, angles, lens, depth of field, 13 filters and frames.
- **Saved states:** `F5` saves, `F7` shows the last 50 with thumbnails.
- **Settings inside the pause menu:** Video, Audio, Controls and Extras tabs, applied live.
- **Launcher:** checks your copy, builds the game and configures everything. Game in English, Spanish and French; launcher in six languages.

| ![Up to 240 FPS, with a performance overlay](docs/images/240fps.jpg) | ![Sharper picture, up to 8K](docs/images/gameplay.jpg) |
| :--: | :--: |
| Up to 240 FPS, with a performance overlay | Sharper picture, up to 8K |
| ![Settings inside the pause menu](docs/images/pause-video.jpg) | ![Remappable keys](docs/images/remap-keys.jpg) |
| Settings inside the pause menu | Remappable keys |
| ![Photo mode](docs/images/photo-mode.jpg) | ![Saved states](docs/images/saved-states.jpg) |
| Photo mode | Saved states |
| ![Calls through the DualSense speaker](docs/images/phone-call.jpg) | ![Launcher](docs/images/launcher-home.jpg) |
| Calls through the DualSense speaker | Launcher |

<p align="center"><img src="docs/images/button-prompts.jpg" alt="Buttons for keyboard and mouse, DualSense and Xbox"><br><sub>Buttons for keyboard and mouse, DualSense and Xbox</sub></p>

<p align="center"><img src="docs/images/languages.jpg" alt="English, Spanish and French"><br><sub>English, Spanish and French</sub></p>

<p align="center"><img src="docs/images/aspect-ratios.jpg" alt="The same scene at 16:10, 16:9, 21:9 and 32:9"><br><sub>The same scene at 16:10, 16:9, 21:9 and 32:9</sub></p>

## Photo mode

Taken in the game with its own photo mode.

| ![The doctor's office](docs/images/photo-kaufmann.jpg) | ![Cybil at the diner](docs/images/photo-cybil.jpg) | ![A police car at night](docs/images/photo-street.jpg) |
| :--: | :--: | :--: |

| ![Close-up](docs/images/photo-1.jpg) | ![Low angle](docs/images/photo-2.jpg) |
| :--: | :--: |

## Get playing

1. Download `SHSMRe_Wii.zip` from [Releases](../../releases/latest) and extract all of it.
2. Open **`SHSMRe_Wii.exe`**. Nothing else needs installing.
3. In **Setup**, select your own copy in **WBFS** format, or drop it on the window.
4. Press **Prepare & Build**. The launcher verifies the SHA-256 of the disc's files, extracts them and builds the game.
5. Press **PLAY**.

The launcher looks for new versions on GitHub when it opens, or with **Check for updates**, and installs them if you accept. Your saves and settings are kept.

Requires 64-bit Windows 10 or 11, a Vulkan GPU with current drivers and about 7 GB free. A CPU with AVX2 is recommended. The programs are not signed, so Windows may show a warning.

To build the engine, translator and launcher from source, see [BUILDING](docs/BUILDING.md).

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

[GPL-3.0](LICENSE). *Silent Hill* is a trademark of Konami Digital Entertainment; the original game was developed by Climax Studios. The screenshots here and in the launcher's background are from the game, and their rights belong to Konami. Unofficial, non-commercial and not affiliated with either.
