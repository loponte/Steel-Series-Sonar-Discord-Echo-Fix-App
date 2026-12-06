# Sonar Discord Fix

Stops the echo/feedback loop when you share your screen with audio on Discord while using **SteelSeries Sonar**.
It mutes Discord's audio sessions on the Sonar / headset devices you choose — you still hear Discord and your mic works normally.

Para-eco do Discord com o SteelSeries Sonar: silencia o Discord nos dispositivos escolhidos (microfone, fone ou os dois) durante a transmissão de tela com áudio.

## How it works / Como funciona

- **First run:** pick the language (Português do Brasil or English), then what to protect (microphone, headset or both), then finish. / **Primeira execução:** idioma, o que proteger e concluir.
- After setup the app **starts with Windows, hidden**, sits in the tray as a glowing orb (bright = protecting, dim = paused) and protects with no clicks.
- Closing the window keeps it running in the tray. Left-click the orb to open the window; right-click for *Pause / Quit*.
- Language, protected devices, startup and protection can be changed any time in **Settings**.
- Settings live in `%APPDATA%\SonarDiscordFix\config.json`.

## Build

```
build.bat
```

Produces `dist\SonarDiscordFix.exe`. Requires Python 3.10+ on Windows. The window uses Chrome or Edge in app mode (no extra runtime to install).

Dev run: `py sonar_fix.py` · diagnostics: `py sonar_fix.py --diag`

## Layout

| Path | What |
| --- | --- |
| `sonar_fix.py` | Entry point: single instance, local UI server, tray, window |
| `src/audio.py` | Windows Core Audio (COM/ctypes): finds devices, mutes Discord sessions |
| `src/engine.py` | Background monitor loop |
| `src/config.py` | Settings + Windows startup entry |
| `src/tray.py` | Tray orb icon and menu |
| `ui/index.html` | Whole UI, with the pt-BR / en strings |

Development by CodeXart Studio's.
