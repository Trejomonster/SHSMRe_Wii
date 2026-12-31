# Controls and settings

## Controls

| Action | Keyboard and mouse | Xbox | DualSense |
| --- | --- | --- | --- |
| Move | `W` `A` `S` `D` | Left stick | Left stick |
| Look, aim | Mouse | Right stick | Right stick |
| Run | `Shift` | LT | L2 |
| Walk slowly | `Ctrl` | Left stick | Left stick |
| Action | `E` | A | Cross |
| Flashlight | `Q` | Y | Triangle |
| Zoom | Right click | RT | R2 |
| Look back | `C` | RB | R1 |
| Flare | `R` | LB | L1 |
| Phone | `Tab` | B | Circle |
| Dial / GPS / Camera | `↑` / `←` / `→` | D-pad | D-pad |
| Throw off enemies | Move the mouse | Right stick | Right stick |
| Skip cutscene | `Esc`, then **Skip scene** | View | Create |
| Pause | `Esc` | Menu | Options |

Keys can be changed in the launcher or in **Pause › Options › Controls**. Profile names and passwords are typed with the keyboard.

| Key | |
| --- | --- |
| `F3` | Performance overlay (can be changed) |
| `F5` / `F7` | Save a state / open saved states |
| `F11` | Fullscreen |

## Files

Everything is under `user\`. The launcher and the in-game tabs write the same files.

### `config.ini`

| Key | Values | |
| --- | --- | --- |
| `resolution` | `WxH` | Up to 7680x4800, render scale included |
| `aspect` | `16:9` `16:10` `21:9` `32:9` | |
| `render_scale` | `50`–`200` | Percent |
| `fps_limit` | `60`–`240` | |
| `fov` | `-40`–`60` | Degrees added to the original |
| `static` | `0`–`100` | Percent of the original grain |
| `black_bars` | `true` `false` | The bars above and below the cutscenes, as in the original. On by default |
| `monitor`, `fullscreen` | | |
| `language` | `en` `es` `fr` | |
| `hide_cursor_keyboard`, `hide_cursor_gamepad` | `true` `false` | The aiming circle |
| `intro_nintendo`, `intro_warnings`, `intro_developers` | `true` `false` | Startup screens to show |
| `mouse_camera` | `true` `false` | `[Input]`. Off: the mouse aims like the Wii Remote. On: it turns the view, and the flashlight goes with it |
| `mouse_sensitivity` | `1`–`10` | `[Input]`. How fast the view turns with `mouse_camera` |
| `lightbar` | `true` `false` | `[Input]`. DualSense light: white flashlight, blue phone and frozen world, green dialing, flickering red flare, warm orange in the doctor's office, blinking red when grabbed. Off by default |

### Others

| File | |
| --- | --- |
| `Config\Keyboard.ini` | Keys |
| `Config\GFX.ini` | `MaxAnisotropy`, `MSAA`, VSync |
| `Config\Dolphin.ini`, `[DSP]` | `OutputDevice`, `Volume`, `WiimoteDevice`, `WiimoteVolume`, `WiimoteGain` (0–800 %) |
| `StateSaves\` | Saved states and their thumbnails |

Photos go to `Pictures\SHSM_Wii`.

## DualSense speaker

Connect it by USB and choose it as **Wiimote audio output**. Windows does not expose the speaker over Bluetooth. If calls are too quiet, raise **Wiimote audio gain**.
