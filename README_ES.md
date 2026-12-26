<h1 align="center">SHSMRe_Wii</h1>
<p align="center"><b>Silent Hill: Shattered Memories (Wii), recompilado estáticamente para PC</b></p>

<p align="center"><img src="docs/images/ultrawide-32x9.jpg" alt="La cafetería en 32:9"></p>

<p align="center"><a href="README.md">English</a> · <b>Español</b></p>

<p align="center">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D6?style=flat-square">
  <img alt="Vulkan" src="https://img.shields.io/badge/Vulkan-AC162C?style=flat-square&logo=vulkan&logoColor=white">
  <img alt="R5WEA4" src="https://img.shields.io/badge/R5WEA4-Wii%20USA-1F6FEB?style=flat-square">
  <img alt="GPL-3.0" src="https://img.shields.io/badge/GPL--3.0-3DA639?style=flat-square">
</p>

La versión de Wii de *Silent Hill: Shattered Memories* funcionando en Windows como programa nativo, con teclado y ratón, cualquier mando, pantallas ultrapanorámicas y hasta 240 FPS.

> **Pon tu propia copia.** Ni este repositorio ni sus descargas traen archivos del juego. Necesitas tu propio volcado del disco de Wii de Estados Unidos (`R5WEA4`, revisión 0). El launcher lo comprueba y construye el juego en tu PC.

## Qué añade

- **Hasta 240 FPS** a la velocidad original del juego.
- **16:9, 16:10, 21:9 y 32:9**, mostrando más escena en vez de estirarla. De 720p a 8K, con escala de renderizado del 50 al 200 %.
- **Teclado y ratón** con puntería 1:1 y teclas configurables, además de mandos **DualSense, Xbox y Nintendo**. Los botones en pantalla son los de lo que estés usando.
- **Movimientos del mando de Wii sustituidos** por botones, joysticks o el ratón: puertas, repisas, objetos, zafarse de enemigos.
- **Llamadas por el altavoz del DualSense** (USB) o por cualquier otra salida de audio.
- **Modo foto**: cámara libre, ángulos, lente, profundidad de campo, 13 filtros y marcos.
- **Estados guardados** con miniatura: `F5` guarda y `F7` carga. Se conservan los 20 últimos.
- **Pestañas de Vídeo, Audio y Controles dentro de los menús del juego**, con efecto inmediato.
- FOV, filtro de estática, filtrado anisotrópico, MSAA, panel de rendimiento (`F3`), escenas e intros que se pueden omitir.
- Juego en inglés, español y francés. El launcher, también en portugués, alemán y japonés.

## Capturas

| ![Hasta 240 FPS, con panel de rendimiento](docs/images/240fps.jpg) | ![Imagen más nítida, hasta 8K](docs/images/gameplay.jpg) |
| :--: | :--: |
| Hasta 240 FPS, con panel de rendimiento | Imagen más nítida, hasta 8K |
| ![Ajustes dentro del menú de pausa](docs/images/pause-video.jpg) | ![Teclas configurables](docs/images/remap-keys.jpg) |
| Ajustes dentro del menú de pausa | Teclas configurables |
| ![Modo foto](docs/images/photo-mode.jpg) | ![Estados guardados](docs/images/saved-states.jpg) |
| Modo foto | Estados guardados |
| ![Llamadas por el altavoz del DualSense](docs/images/phone-call.jpg) | ![Launcher](docs/images/launcher-home.jpg) |
| Llamadas por el altavoz del DualSense | Launcher |
| ![Hecha con el modo foto](docs/images/photo-1.jpg) | ![Hecha con el modo foto](docs/images/photo-2.jpg) |
| Hecha con el modo foto | Hecha con el modo foto |

<p align="center"><img src="docs/images/button-prompts.jpg" alt="Botones de teclado y ratón, DualSense y Xbox"><br><sub>Botones de teclado y ratón, DualSense y Xbox</sub></p>

<p align="center"><img src="docs/images/languages.jpg" alt="Inglés, español y francés"><br><sub>Inglés, español y francés</sub></p>

## Jugar

1. Descarga `SHSMRe_Wii.zip` de [Releases](../../releases/latest) y extráelo entero.
2. Abre `SHSMRe_Wii.exe`. En **Configuración**, elige tu copia: ISO, WBFS, RVZ, WIA, CISO, GCZ o una carpeta ya extraída.
3. Pulsa **Preparar y Compilar** y después **JUGAR**.

Requiere Windows 10 u 11 de 64 bits, una gráfica con Vulkan y su controlador al día, y unos 7 GB libres. Se recomienda un procesador con AVX2. La primera vez descarga el compilador (171 MB). Los programas no llevan firma digital, así que Windows puede mostrar un aviso.

Controles y todos los ajustes: [SETTINGS](docs/SETTINGS.md) (en inglés).

## Cómo funciona

```text
tu disco ─► launcher: comprobación SHA-256 + extracción
                 │ main.dol (PowerPC)
                 ▼
             DolRecomp ─► C, una función por cada función del juego (10 200)
                 │ + 31 parches del juego + registros en variables
                 ▼
             Clang, PGO ─► gR5WEA4_recomp.dll
                 │
                 ▼
             moderngekko-run.exe: ModernGekko + runtime derivado de Dolphin (Vulkan, audio, IOS)
```

El código PowerPC del juego se traduce por adelantado y corre de forma nativa; un intérprete cubre lo que el traductor deja fuera. El hardware de la consola (GPU, DSP, IOS, mando de Wii) lo sigue poniendo un núcleo de Dolphin modificado: es una CPU recompilada sobre una máquina emulada, no una decompilación ni una reescritura.

| | |
| --- | --- |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | Traducción, cambios en el runtime y dónde está cada función |
| [BUILDING](docs/BUILDING.md) | Compilar motor, traductor y launcher desde el código |
| [SETTINGS](docs/SETTINGS.md) | Controles y archivos de configuración |

## Estado

- Solo admite `R5WEA4` revisión 0. Rechaza las demás regiones.
- Solo Windows x64.
- Los estados guardados pueden dejar de cargar entre versiones. Para el progreso de verdad, usa las partidas del propio juego.

Al informar de un fallo, adjunta `game.log` y tu hardware. **Nunca** adjuntes archivos del juego, `module\` ni `game\`.

## Contribuidores

- **[Trejomonster](https://github.com/Trejomonster)**: dirección del proyecto, diseño y pruebas jugando.
- **Claude** (Anthropic): código y documentación, como asistente de IA.

## Basado en

[DolRecomp](https://github.com/ExpansionPak/DolRecomp) y [ModernGekko](https://github.com/ExpansionPak/ModernGekko), de ExpansionPak, [Dolphin](https://github.com/dolphin-emu/dolphin) y los proyectos de [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md). La versión de PS2 de este proyecto es [SHSMRe](https://github.com/Trejomonster/SHSMRe).

[GPL-3.0](LICENSE). *Silent Hill* es una marca de Konami Digital Entertainment; el juego original lo desarrolló Climax Studios. Proyecto no oficial, sin ánimo de lucro y sin relación con ninguno de los dos.
