<h1 align="center">SHSMRe_Wii — Silent Hill: Shattered Memories Wii Recompiled</h1>

<p align="center"><img src="docs/images/cover-photo.jpg" alt="SHSMRe_Wii — Silent Hill: Shattered Memories Wii Recompiled (Windows x64, Vulkan)"></p>

<p align="center">
  <a href="README.md">English</a> · <b>Español</b>
</p>

<p align="center">
  <img alt="Plataforma" src="https://img.shields.io/badge/Plataforma-Windows%20x64-0078D6?style=flat-square&logo=windows&logoColor=white">
  <img alt="Renderizador" src="https://img.shields.io/badge/Renderizador-Vulkan-AC162C?style=flat-square&logo=vulkan&logoColor=white">
  <img alt="Objetivo" src="https://img.shields.io/badge/Objetivo-R5WEA4%20(USA)-1F6FEB?style=flat-square">
  <img alt="Licencia" src="https://img.shields.io/badge/Licencia-GPL--3.0-3DA639?style=flat-square">
  <a href="https://discord.gg/2vxny2yuc9"><img alt="Entra en el Discord" src="https://img.shields.io/badge/Discord-%C3%9Anete-5865F2?style=flat-square&logo=discord&logoColor=white"></a>
</p>

<p align="center">
  <a href="https://recomplauncher.com/game/shsmre-wii"><picture><source media="(prefers-color-scheme: dark)" srcset="https://recomplauncher.com/assets/press/launcher/badge-light.svg"><img alt="Get it on RecompLauncher" src="https://recomplauncher.com/assets/press/launcher/badge-dark.svg" height="48"></picture></a>
</p>

> **Trae tu propia copia del disco.** Necesitas tu propio volcado de *Silent Hill: Shattered Memories* para Wii, **edición USA (`R5WEA4`, revisión 0)**.
> Este repositorio **no incluye imágenes de disco, código, archivos del juego ni el juego compilado**, y tampoco facilita obtenerlos. Todo lo específico del juego se genera en tu PC a partir de tu propia copia.

## ¿Qué es esto?

La versión de Wii de *Silent Hill: Shattered Memories* recompilada estáticamente para Windows x64. DolRecomp traduce por adelantado el código PowerPC del juego a C, que se compila y corre de forma nativa. El resto de la consola (GPU, audio, sistema) lo pone ModernGekko, un runtime basado en un núcleo de Dolphin modificado, con renderizador **Vulkan**.

## Qué añade

Resumen de funciones; consulta [SETTINGS](docs/SETTINGS.md) para los controles y todas las opciones.

- **Hasta 240 FPS** a la velocidad original del juego, con panel de rendimiento (`F3`).
- **Cualquier pantalla:** `16:9`, `16:10`, `21:9` y `32:9` mostrando más escena, de 720p a 8K, con escala de renderizado del 50 al 200 %, filtrado anisotrópico 16×, MSAA, FOV y filtro de estática.
- **Teclado y ratón:** puntería 1:1 o cámara libre, teclas configurables y menús completos. Los gestos de Wii pasan a ser botones, joysticks o movimientos del ratón.
- **Mandos DualSense, Xbox y Nintendo:** los botones en pantalla cambian según lo que uses.
- **Altavoz del DualSense:** las llamadas suenan en el mando (USB) o en cualquier salida de audio, con volumen y ganancia propios.
- **Modo foto:** cámara libre, ángulos, lente, profundidad de campo, 13 filtros y marcos.
- **Estados guardados:** `F5` guarda y `F7` muestra los 50 últimos con miniatura.
- **Ajustes dentro del menú de pausa:** pestañas de Vídeo, Audio, Controles y Extras, con efecto inmediato.
- **Launcher:** comprueba tu copia, construye el juego y lo configura todo. Juego en inglés, español y francés; launcher en seis idiomas.

| ![Hasta 240 FPS, con panel de rendimiento](docs/images/240fps.jpg) | ![Imagen más nítida, hasta 8K](docs/images/gameplay.jpg) |
| :--: | :--: |
| Hasta 240 FPS, con panel de rendimiento | Imagen más nítida, hasta 8K |
| ![Ajustes dentro del menú de pausa](docs/images/pause-video.jpg) | ![Teclas configurables](docs/images/remap-keys.jpg) |
| Ajustes dentro del menú de pausa | Teclas configurables |
| ![Modo foto](docs/images/photo-mode.jpg) | ![Estados guardados](docs/images/saved-states.jpg) |
| Modo foto | Estados guardados |
| ![Llamadas por el altavoz del DualSense](docs/images/phone-call.jpg) | ![Launcher](docs/images/launcher-home.jpg) |
| Llamadas por el altavoz del DualSense | Launcher |

<p align="center"><img src="docs/images/button-prompts.jpg" alt="Botones de teclado y ratón, DualSense y Xbox"><br><sub>Botones de teclado y ratón, DualSense y Xbox</sub></p>

<p align="center"><img src="docs/images/languages.jpg" alt="Inglés, español y francés"><br><sub>Inglés, español y francés</sub></p>

<p align="center"><img src="docs/images/aspect-ratios.jpg" alt="La misma escena en 16:10, 16:9, 21:9 y 32:9"><br><sub>La misma escena en 16:10, 16:9, 21:9 y 32:9</sub></p>

## Modo foto

Hechas dentro del juego con su propio modo foto.

| ![El consultorio](docs/images/photo-kaufmann.jpg) | ![Cybil en la cafetería](docs/images/photo-cybil.jpg) | ![Un coche de policía de noche](docs/images/photo-street.jpg) |
| :--: | :--: | :--: |

| ![Primer plano](docs/images/photo-1.jpg) | ![Contrapicado](docs/images/photo-2.jpg) |
| :--: | :--: |

## Cómo empezar

1. Descarga `SHSMRe_Wii.zip` de [Releases](../../releases/latest) y extráelo entero.
2. Abre **`SHSMRe_Wii.exe`**. No hay que instalar nada más.
3. En **Configuración**, elige tu propia copia en formato **WBFS**, o arrástrala a la ventana.
4. Pulsa **Preparar y Compilar**. El launcher verifica el SHA-256 de los archivos del disco, los extrae y construye el juego.
5. Pulsa **JUGAR**.

El launcher busca versiones nuevas en GitHub al abrirse, o con **Buscar actualizaciones**, y las instala si aceptas. Tus partidas y ajustes se conservan.

Requiere Windows 10 u 11 de 64 bits, una gráfica con Vulkan y su controlador al día, y unos 7 GB libres. Se recomienda un procesador con AVX2. Los programas no llevan firma digital, así que Windows puede mostrar un aviso.

Para compilar el motor, el traductor y el launcher desde el código, consulta [BUILDING](docs/BUILDING.md).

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

[GPL-3.0](LICENSE). *Silent Hill* es una marca de Konami Digital Entertainment; el juego original lo desarrolló Climax Studios. Las capturas de esta página y las del fondo del launcher son del juego, y sus derechos pertenecen a Konami. Proyecto no oficial, sin ánimo de lucro y sin relación con ninguno de los dos.
