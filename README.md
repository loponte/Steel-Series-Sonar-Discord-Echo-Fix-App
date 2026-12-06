# Sonar Discord Fix

🇺🇸 [English](#english) · 🇧🇷 [Português (Brasil)](#português-brasil)

**[⬇ Download / Baixar — latest release / última versão](https://github.com/loponte/Steel-Series-Sonar-Discord-Echo-Fix-App/releases/latest)**

---

## English

Stops the echo/feedback loop when you share your screen with audio on Discord while using **SteelSeries Sonar**.
It mutes Discord's audio sessions on the Sonar / headset devices you choose. You still hear Discord and your mic works normally.

### How it works

- **First run:** pick the language (Português do Brasil or English), then what to protect (microphone, headset or both), then finish.
- After setup the app **starts with Windows, hidden**, sits in the tray as a glowing orb (bright = protecting, dim = paused) and protects with no clicks.
- Closing the window keeps it running in the tray. Left-click the orb to open the window; right-click for *Pause / Quit*.
- In **Settings** you can change, at any time: language, protected devices, app icon (light / dark), start with Windows, and protection on/off.
- Settings are stored in `%APPDATA%\SonarDiscordFix\config.json`.

### Requirements

Windows 10/11 and Chrome or Edge installed (the window runs in app mode). No other runtime is needed.
The `.exe` is not code-signed, so Windows SmartScreen may warn on first run (*More info → Run anyway*).

### Build

```
build.bat
```

Produces `dist\SonarDiscordFix.exe`. Requires Python 3.10+ on Windows.
Dev run: `py sonar_fix.py` · diagnostics: `py sonar_fix.py --diag`

---

## Português (Brasil)

Acaba com o eco/microfonia quando você transmite a tela com áudio no Discord usando o **SteelSeries Sonar**.
O app silencia o Discord nos dispositivos Sonar / fone que você escolher. Você continua ouvindo o Discord e seu microfone funciona normalmente.

### Como funciona

- **Primeira execução:** escolha o idioma (Português do Brasil ou English), depois o que proteger (microfone, fone ou os dois) e conclua.
- Depois da configuração o app **inicia com o Windows, oculto**, fica na bandeja como uma bolinha luminosa (brilhante = protegendo, apagada = pausado) e protege sem você clicar em nada.
- Fechar a janela mantém o app rodando na bandeja. Clique na bolinha para abrir a janela; botão direito para *Pausar / Sair*.
- Em **Ajustes** dá para mudar a qualquer momento: idioma, dispositivos protegidos, ícone do app (claro / escuro), iniciar com o Windows e proteção ligada/desligada.
- As configurações ficam em `%APPDATA%\SonarDiscordFix\config.json`.

### Requisitos

Windows 10/11 e Chrome ou Edge instalado (a janela roda em modo app). Nenhum outro runtime é necessário.
O `.exe` não é assinado, então o Windows SmartScreen pode avisar na primeira execução (*Mais informações → Executar assim mesmo*).

### Compilar

```
build.bat
```

Gera `dist\SonarDiscordFix.exe`. Requer Python 3.10+ no Windows.
Rodar em desenvolvimento: `py sonar_fix.py` · diagnóstico: `py sonar_fix.py --diag`

---

## Project layout / Estrutura

| Path | EN | PT-BR |
| --- | --- | --- |
| `sonar_fix.py` | Entry point: single instance, local UI server, tray, window | Ponto de entrada: instância única, servidor local da UI, bandeja, janela |
| `src/audio.py` | Windows Core Audio (COM/ctypes): finds devices, mutes Discord sessions | Windows Core Audio (COM/ctypes): encontra dispositivos e silencia o Discord |
| `src/engine.py` | Background monitor loop | Loop de monitoramento em segundo plano |
| `src/config.py` | Settings + Windows startup entry | Configurações + entrada de inicialização do Windows |
| `src/tray.py` | Tray orb icon (light/dark) and menu | Ícone da bandeja (claro/escuro) e menu |
| `ui/index.html` | Whole UI, with the pt-BR / en strings | Toda a interface, com os textos pt-BR / en |

Development by CodeXart Studio's.
