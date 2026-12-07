# Sonar Discord Fix

🇺🇸 [English](#english) · 🇧🇷 [Português (Brasil)](#português-brasil)

**[⬇ Download the installer / Baixar o instalador](https://github.com/loponte/Steel-Series-Sonar-Discord-Echo-Fix-App/releases/latest)**

---

## English

Stops the echo/feedback loop when you share your screen with audio on Discord while using **SteelSeries Sonar**.
It mutes Discord's audio sessions on the Sonar / headset devices you choose. You still hear Discord and your mic works normally.

A small native Windows app written in Rust: **~4 MB installer, ~4 MB of RAM while running in the tray**, no Edge/WebView/Chrome and no runtime to install.

### How it works

- The installer starts with a **language picker** (English / Português do Brasil). No administrator rights needed.
- **First run:** language → what to protect (microphone, headset or both) → finish.
- After setup the app **starts with Windows, hidden**, sits in the tray as a glowing orb (bright = protecting, dim = paused) and protects without any click.
- Closing the window keeps it running in the tray. Left-click the orb to open the window; right-click for *Pause / Quit*.
- **Settings:** language, protected devices, start with Windows, protection on/off, automatic updates.

### Which devices get muted

- **Microphone** — Discord is muted only on *SteelSeries Sonar - Microphone*. Sonar Chat, where you hear Discord, is left alone. Start here.
- **Headset** — Discord is muted on Sonar Gaming / Media / Aux and on Arctis devices.
- **Both** — everything above plus Sonar Chat. For setups where you hear Discord through another output.

If you stop hearing Discord, pick a lighter option. Switching mode gives Discord its sound back on the devices the new mode leaves alone.

### Updates

The app checks this repository's latest release every few hours (and on demand in *Settings*), downloads the installer in the background and **verifies its SHA-256** against the release's `SHA256SUMS.txt`. You then choose when to install: *Update now* in the window or in the tray menu. The installer replaces the app and starts it again. Turn it off in *Settings → Updates*. The only request it makes is a plain HTTPS download from github.com; nothing about you is sent.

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
| `src/update/` | Self-update: latest release lookup, WinHTTP download, SHA-256 check |
| `src/ui/` | The window: `screens/`, `widgets/`, `theme.rs`, `schematic.rs`, `backend.rs` |
| `src/config.rs`, `src/autostart.rs`, `src/i18n.rs`, `src/icons.rs` | Settings, startup entry, translations, orb icon |
| `locales/` | `en.json`, `pt-BR.json` — all user-facing strings |
| `assets/` | Fonts (Inter, Manrope — OFL) and the app icon; regenerate with `tools/gen_assets.py` |
| `installer/` | Inno Setup script |

To add a language: add `locales/<code>.json` with the same keys (a test checks key and placeholder parity), a variant in `Lang`, and a card in the first-run screen.

---

## Português (Brasil)

Acaba com o eco/microfonia quando você transmite a tela com áudio no Discord usando o **SteelSeries Sonar**.
O app silencia o Discord nos dispositivos Sonar / fone que você escolher. Você continua ouvindo o Discord e seu microfone funciona normalmente.

App nativo para Windows escrito em Rust: **instalador de ~4 MB, ~4 MB de RAM rodando na bandeja**, sem Edge/WebView/Chrome e sem runtime para instalar.

### Como funciona

- O instalador começa com a **escolha do idioma** (English / Português do Brasil). Não precisa de administrador.
- **Primeira execução:** idioma → o que proteger (microfone, fone ou os dois) → concluir.
- Depois da configuração o app **inicia com o Windows, oculto**, fica na bandeja como uma bolinha luminosa (brilhante = protegendo, apagada = pausado) e protege sem você clicar em nada.
- Fechar a janela mantém o app rodando na bandeja. Clique na bolinha para abrir a janela; botão direito para *Pausar / Sair*.
- **Ajustes:** idioma, dispositivos protegidos, iniciar com o Windows, proteção ligada/desligada, atualizações automáticas.

### Quais dispositivos são silenciados

- **Microfone** — o Discord é silenciado só no *SteelSeries Sonar - Microphone*. O Sonar Chat, onde você ouve o Discord, fica intacto. Comece por aqui.
- **Fone** — o Discord é silenciado no Sonar Gaming / Media / Aux e nos dispositivos Arctis.
- **Os dois** — tudo isso mais o Sonar Chat. Para quem ouve o Discord por outra saída.

Se você parar de ouvir o Discord, escolha uma opção mais leve. Ao trocar de modo, o Discord volta a tocar nos dispositivos que o novo modo não toca.

### Atualizações

O app consulta a última release deste repositório a cada poucas horas (e sob demanda em *Ajustes*), baixa o instalador em segundo plano e **confere o SHA-256** com o `SHA256SUMS.txt` da release. Depois é você quem escolhe quando instalar: *Atualizar agora* na janela ou no menu da bandeja. O instalador substitui o app e o abre de novo. Dá para desligar em *Ajustes → Atualizações*. A única requisição é um download HTTPS comum do github.com; nada sobre você é enviado.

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
