# Sonar Discord Fix

🇺🇸 [English](#english) · 🇧🇷 [Português (Brasil)](#português-brasil)

**[⬇ Download the installer / Baixar o instalador](https://github.com/loponte/Steel-Series-Sonar-Discord-Echo-Fix-App/releases/latest)**

---

## English

Stops the echo/feedback loop when you share your screen with audio on Discord while using **SteelSeries Sonar**.
It mutes Discord's audio sessions on the Sonar microphone and on your original sound output. You still hear Discord and your mic works normally.

A small native Windows app written in Rust: **~4 MB installer, ~4 MB of RAM while running in the tray**, no Edge/WebView/Chrome and no runtime to install.

### How it works

- The installer starts with a **language picker** (English / Português do Brasil). No administrator rights needed.
- **First run:** language → finish. There is nothing to configure about devices.
- After setup the app **starts with Windows, hidden**, sits in the tray as a glowing orb (bright = protecting, dim = paused) and protects without any click.
- Closing the window keeps it running in the tray. Left-click the orb to open the window; right-click for *Pause / Quit*.
- **Settings:** language, which original outputs are protected, start with Windows, protection on/off.

### What gets muted

While protection is on, Discord is muted on **SteelSeries Sonar - Microphone** and on your **original sound output** (your real speakers/headset: every output that is not a Sonar virtual device) — the same two things you would mute by hand in the Windows volume mixer. Discord is **never** muted on Sonar's Chat/Gaming/Media/Aux outputs, so you keep hearing it.

By default every original output is protected, including new ones (a USB headset, a 3.5 mm jack...). In **Settings** you can turn individual outputs on or off, and go back to *automatic* at any time.

### FAQ

**Why does Windows SmartScreen warn me?** SmartScreen flags any program that is not code-signed and has no download reputation yet. It is not about what the app does, and it is not specific to Rust. The installer and the exe are not signed (a certificate costs money). Click *More info → Run anyway*. The source code is in this repository and releases include a SHA-256 hash.

**Do I need Edge or Chrome?** No. The window is drawn natively (egui/OpenGL).

### Build

Requires Rust (MSVC toolchain) and, for the installer, [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`).

```powershell
./build.ps1                  # dist\SonarDiscordFix.exe + dist\SonarDiscordFix-Setup-<version>.exe
./build.ps1 -SkipInstaller   # only the exe
cargo test                   # unit tests
```

Developer tools: `SonarDiscordFix.exe --state` prints the service state; set `SONARFIX_DIR` to use a throw-away data directory (it also keeps the startup registry entry untouched).

### Architecture

Two roles in one executable, so the idle footprint stays tiny:

- **Service** (`--background`, started by Windows): tray icon, protection engine, settings. Never loads the GUI stack.
- **Window** (`--ui`): the egui app, opened on demand. It is a thin client that talks to the service over a token-protected loopback socket and exits when closed.

| Path | What |
| --- | --- |
| `src/main.rs` | Entry point: picks the role from the arguments |
| `src/daemon/` | Tray service: tray icon + menu, Win32 message loop, IPC handler, memory trimming |
| `src/audio/` | WASAPI: device enumeration, audio sessions, Discord process detection, name matching |
| `src/engine.rs` | Background protection loop |
| `src/ipc/` | Protocol, server (service) and client (window) |
| `src/ui/` | The window: `screens/`, `widgets/`, `theme.rs`, `schematic.rs`, `backend.rs` |
| `src/config.rs`, `src/autostart.rs`, `src/i18n.rs`, `src/icons.rs` | Settings, startup entry, translations, orb icon |
| `locales/` | `en.json`, `pt-BR.json` — all user-facing strings |
| `assets/` | Fonts (Inter, Manrope — OFL) and the app icon; regenerate with `tools/gen_assets.py` |
| `installer/` | Inno Setup script |

To add a language: add `locales/<code>.json` with the same keys (a test checks key and placeholder parity), a variant in `Lang`, and a card in the first-run screen.

---

## Português (Brasil)

Acaba com o eco/microfonia quando você transmite a tela com áudio no Discord usando o **SteelSeries Sonar**.
O app silencia o Discord no microfone do Sonar e na sua saída de som original. Você continua ouvindo o Discord e seu microfone funciona normalmente.

App nativo para Windows escrito em Rust: **instalador de ~4 MB, ~4 MB de RAM rodando na bandeja**, sem Edge/WebView/Chrome e sem runtime para instalar.

### Como funciona

- O instalador começa com a **escolha do idioma** (English / Português do Brasil). Não precisa de administrador.
- **Primeira execução:** idioma → concluir. Não há nada para configurar sobre dispositivos.
- Depois da configuração o app **inicia com o Windows, oculto**, fica na bandeja como uma bolinha luminosa (brilhante = protegendo, apagada = pausado) e protege sem você clicar em nada.
- Fechar a janela mantém o app rodando na bandeja. Clique na bolinha para abrir a janela; botão direito para *Pausar / Sair*.
- **Ajustes:** idioma, quais saídas originais são protegidas, iniciar com o Windows, proteção ligada/desligada.

### O que é silenciado

Com a proteção ligada, o Discord é silenciado no **SteelSeries Sonar - Microphone** e na sua **saída de som original** (seus alto-falantes/fone de verdade: toda saída que não é um dispositivo virtual do Sonar) — as mesmas duas coisas que você silenciaria na mão no mixer de volume do Windows. O Discord **nunca** é silenciado nas saídas Chat/Gaming/Media/Aux do Sonar, então você continua ouvindo.

Por padrão toda saída original é protegida, inclusive as novas (um fone USB, uma saída P2...). Em **Ajustes** dá para ligar ou desligar cada saída e voltar ao modo *automático* quando quiser.

### Perguntas frequentes

**Por que o Windows SmartScreen avisa?** O SmartScreen sinaliza qualquer programa sem assinatura digital e sem reputação de downloads. Não tem a ver com o que o app faz, nem com Rust. O instalador e o exe não são assinados (certificado custa dinheiro). Clique em *Mais informações → Executar assim mesmo*. O código-fonte está neste repositório e as releases trazem o hash SHA-256.

**Preciso do Edge ou do Chrome?** Não. A janela é desenhada de forma nativa (egui/OpenGL).

### Compilar

Requer Rust (toolchain MSVC) e, para o instalador, o [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`).

```powershell
./build.ps1                  # dist\SonarDiscordFix.exe + dist\SonarDiscordFix-Setup-<versão>.exe
./build.ps1 -SkipInstaller   # só o exe
cargo test                   # testes unitários
```

Ferramentas de desenvolvimento: `SonarDiscordFix.exe --state` mostra o estado do serviço; defina `SONARFIX_DIR` para usar uma pasta de dados descartável (isso também não mexe na entrada de inicialização do registro).

### Arquitetura

Dois papéis no mesmo executável, para o consumo em repouso ficar mínimo:

- **Serviço** (`--background`, iniciado pelo Windows): ícone da bandeja, motor de proteção, configurações. Nunca carrega a parte gráfica.
- **Janela** (`--ui`): o app egui, aberto sob demanda. É um cliente fino que conversa com o serviço por um socket local protegido por token e encerra ao fechar.

A tabela de pastas acima (em inglês) vale para os dois idiomas. Para adicionar um idioma: crie `locales/<código>.json` com as mesmas chaves (um teste confere chaves e placeholders), uma variante em `Lang` e um cartão na tela inicial.

---

Development by CodeXart Studio's. Fonts: Inter and Manrope under the SIL Open Font License.
