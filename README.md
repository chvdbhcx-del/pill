<div align="center">

# Pill

**A tiny "dynamic island" for the top of your Windows screen.**
Music, timers, downloads, AI-agent status and notifications live in a small black capsule; hover it and it grows into a panel with clipboard history, notes, weather, an AI chat and a command bar.

[![Latest release](https://img.shields.io/github/v/release/chvdbhcx-del/pill?style=flat-square&color=7c8cff)](../../releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-3ddc97?style=flat-square)](LICENSE)
[![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4?style=flat-square&logo=windows&logoColor=white)](#install)
[![Tauri v2](https://img.shields.io/badge/built%20with-Tauri%20v2-ffc131?style=flat-square&logo=tauri&logoColor=white)](https://tauri.app)

<img src="docs/images/island.png" alt="The folded island on the top edge of the screen: an AI agent is working, a pet sits in the capsule" width="560">

<img src="docs/images/panel-home.png" alt="The expanded island: player, quick tools, volume and launcher" width="760">

[Live events](#live-events) · [Command bar](#command-bar) · [Panel](#the-panel) · [Pets](#pets-and-the-edge) · [Hotkeys](#hotkeys) · [Privacy](#privacy) · [Install](#install) · [Build](#build-from-source)

</div>

*По-русски: небольшой «остров» в верхней части экрана Windows: музыка, часы, уведомления, статус ИИ-агентов; раскрывается в панель с историей буфера, заметками, погодой, ИИ-чатом и командной строкой.*

> Pill is an independent, clean-room project. It is not affiliated with, endorsed by or derived from the code or artwork of any commercial app; it only follows the general idea of a notch-style widget.

Project page: <https://chvdbhcx-del.github.io/pill/> (source in `docs/index.html`).

## Highlights

- **A living edge.** The bottom edge of the island is liquid: it leans towards the cursor, takes the colour of what is happening and spikes to the music.
- **Live events** instead of pop-ups: music, timers, downloads, Steam, agents, USB, battery, calendar, mail, OBS, Windows notifications and more.
- **Command bar** for apps, files, folders, maths, unit conversion, system actions and questions to your own AI model.
- **Panel** with clipboard history, a file shelf, text tools, AI chat, notes with reminders and a timer, weather and quick system controls.
- **Pets and characters** that live in the capsule and react to the island.
- **Private by default.** Network features are opt-in; clipboard history stays on your machine.
- **Small and quiet.** Rust only: native Direct2D windows, no web view, no browser engine, no telemetry.

## Live events

The folded island shows the most important thing that is going on and falls back to the clock (with weather and battery) when nothing is. Each event has its own switch in *Settings → Events*.

<div align="center">
<img src="docs/images/live-chips.png" alt="Island chips: clock and weather, music, agent working, agent needs input, Steam download, browser download, timer, OBS recording" width="860">
</div>

Chips and cards available today:

| Event | What you see |
| --- | --- |
| Music | Track title (or a mini player with cover and buttons); the edge spikes to the real spectrum of the player itself (its own sound, so it also works behind Sonar / Voicemeeter; AIMP and Winamp are shown too) |
| Music | Track title, a mini player with cover and buttons, or the line being sung (synced lyrics from the open database lrclib.net, off by default); the edge spikes to the real spectrum of what is playing |
| Music | Track title (or a mini player with cover and buttons); the edge spikes to the real spectrum of what is playing |
| Timer and reminders | A running-timer chip; a card when a reminder or timer goes off |
| AI coding agents | "Agent working" / "Needs your input" chips and an "Agent finished" card; hooks for **Claude Code** and **Codex**, a plugin for **opencode** (the app never edits your config, *Settings* shows the snippet to paste). Optional *Answer agents from the island* (off by default): a Claude Code permission request or a question with options arrives as a card (Allow / Deny / pick an answer) through a local 127.0.0.1 bridge with a per-session token; with no answer in 120 s Claude Code asks in the terminal as usual |
| Downloads | Progress chip for browser downloads and a card with *Show in folder* when a file lands in Downloads |
| Steam | A progress ring with game, percent and speed; a card when the download finishes |
| USB drives | A card when a drive is connected or removed |
| Battery | Warnings at 20 % and 10 %, "Charging" and "Fully charged" (laptops) |
| Calendar | "In 10 min: title" from a local `.ics` file or an `https://` / `webcal://` subscription (off by default) |
| Mail | "New mail: sender - subject" over IMAP, headers only (off by default) |
| OBS | A red REC / LIVE chip with a timer and a card with the saved recording (off by default; needs OBS's WebSocket server) |
| Windows notifications | Shown as cards instead of toasts |
| Pill Phone | Your Android phone's notifications as cards (avatar, sender, text; hover to Hide, Mark read or Reply from the island) and files both ways; off until you switch *Settings → Phone → Phone link* on |
| Screen recording, microphone and camera use, volume, keyboard layout, copy, GPU/CPU too hot | Small chips and reactions of the edge |

<div align="center">
<img src="docs/images/live-cards.png" alt="Island cards: agent finished, notification, Steam finished, file downloaded, USB drive, battery, calendar, mail" width="760">
</div>

## Command bar

Press **`Alt+Shift+Space`** (the default; change it in *Settings → Hotkeys*). The bar hangs just under the island instead of covering it and has a liquid bottom edge of its own.

- Type to find **applications, folders and files** with their real icons. File search uses [Everything](https://www.voidtools.com/) when it is installed.
- **Calculator and unit converter** work offline: `5*8+12`, `5 km in mi`.
- **System actions** (lock, sleep, restart, shut down; destructive ones ask twice), also on a timer: `shut down in 30 minutes`, `restart at 23:00`, `cancel shutdown` (or `выключи компьютер через час`); the island shows a countdown with a cancel button while one is armed. `vpn` switches your own VPN client. `> command` runs a shell command, anything else can be searched in your browser.
- **Filters:** `c` clipboard, `n` notes, `f` files, `a` apps, `s` settings.
- **Ask your AI:** start with `? `, `ai ` or `ии `. The answer is formatted (lists, task lists, tables, **bold**, ~~strikethrough~~, code blocks with a copy button), the next line you type continues the conversation (Esc ends it). Needs an AI endpoint in *Settings → AI*.
- **Dictate** with the microphone button or `F4`.
- A selected row has buttons and a right-click menu: open, show in folder, copy the path (`Ctrl+Shift+C`), run as administrator (`Ctrl+Shift+Enter`).

| Apps, folders and files | Calculator | File search (`f` filter) |
| --- | --- | --- |
| ![Apps, folders and files](docs/images/bar-apps.png) | ![Calculator](docs/images/bar-calc.png) | ![File search](docs/images/bar-files.png) |

<div align="center">
<img src="docs/images/bar-ai.png" alt="Asking the AI from the command bar: a formatted answer with a follow-up prompt" width="560">
</div>

## The panel

Hover the island (or press `Ctrl+Alt+I`) and it expands into a panel. Every tab is a module that can be switched off in *Settings → Modules*, where you also choose what is on Home (player, recently copied, volume, each tile, shortcuts: Home lays itself out for what is left) and which tabs leave the tab strip (a hidden tab still opens by its hotkey and from the command bar).

| Tab | What it does |
| --- | --- |
| **Home** | Player for whatever is playing (cover, seek, volume for the computer or just for the player, output device), quick tools (area / full-screen screenshot, screen text OCR, QR reader, colour picker, screen recording, command bar) and a launcher strip: drop programs, folders or files on it |
| **Home** | Player for whatever is playing in one of three styles (soft mirror, fill, compact; an optional lyrics column; cover, seek, volume, output device), quick tools (area / full-screen screenshot, screen text OCR, QR reader, colour picker, screen recording, command bar) and a launcher strip: drop programs, folders or files on it |
| **Clipboard** | History of text, images and files with search, pinning, paste as plain text, AI actions on text and a "wipe everything" button |
| **Shelf** | Drag a file towards the island and drop it to keep it on the shelf; drag it out again later |
| **Text** | Text tools (case, RU/EN layout fix, transliteration, JSON, Base64, URL, sort, dedupe, word count, QR) and, with an AI endpoint, translate / fix errors / shorten / summarise / formal or friendly tone; dictation |
| **Chat** | AI chat with threads and attachments: local models (Ollama, LM Studio, llama.cpp, FreeLLMAPI) or a cloud provider; answers stream in |
| **Notes** | Notes, reminders and a timer |
| **Weather** | Current conditions, hourly slots, a 7-day forecast and tiles for wind, humidity, UV index, pressure, sun and precipitation with a one-sentence summary (MET Norway, off until you switch it on) |
| **Controls** | Wi-Fi (with a network list: connect, password for a new network, disconnect), Ethernet, Bluetooth (with the device list), dark theme, a VPN tile for your own client (Settings → Modules → VPN), CPU / RAM, and lock / sleep / restart / shut down (press twice) |

| Clipboard | Chat | Controls |
| --- | --- | --- |
| ![Clipboard history](docs/images/panel-clipboard.png) | ![AI chat](docs/images/panel-chat.png) | ![Quick controls](docs/images/panel-controls.png) |

Also built in: a first-run **AI setup** wizard (installs a local Ollama or Whisper if you want one), **voice to text** with any OpenAI-compatible Whisper endpoint (local or cloud), screen capture and recording, auto-hide, hide-in-fullscreen, a pass-through mode, Russian and English UI, light / dark / auto theme and size from 80 % to 200 %.

## Pets and the edge

The island can wear a **notch** (the default) or a floating **capsule**, and its edge can be a **liquid** line (default), a **tail**, **legs**, a soft **glow** or plain. Choose one of **28 small pets** that live inside the capsule and follow what the island does: they wake for music, think while an agent works, cheer when it finishes and fall asleep after five idle minutes. Pets come in S, M, L and a big XL (the capsule grows to hold it); the tail and legs stand on the liquid edge (switch it off with *Liquid edge under the character*), and a pet can step aside while music plays (*Stay while music plays*).

<div align="center">
<img src="docs/images/settings-pets.png" alt="Settings, Appearance page: the pet picker" width="560">
</div>

## Hotkeys

All of these are defaults and can be changed or cleared in *Settings → Hotkeys*.

| Action | Default |
| --- | --- |
| Open / close the island | `Ctrl+Alt+I` |
| **Keyboard control** of the island card (then the music widget, then off) | `Win+Alt+J` |
| **Command bar** | `Alt+Shift+Space` |
| Clipboard history | `Ctrl+Alt+V` |
| Paste without formatting | `Ctrl+Alt+Shift+V` |
| AI chat | `Ctrl+Alt+A` |
| Voice to text | `Ctrl+Alt+D` |
| Screenshot of an area / of the screen | `Ctrl+Alt+S` / `Ctrl+Alt+Shift+S` |
| Screen recording | `Ctrl+Alt+R` |
| Text from the screen (OCR) | `Ctrl+Alt+O` |
| Colour picker / QR code from the screen | `Ctrl+Alt+C` / `Ctrl+Alt+Shift+Q` |
| Mute / unmute the microphone | `Ctrl+Alt+M` |
| Island theme dark / light, cycle the music view of the pill (silent, while music plays) | not assigned by default |
| Quit (fixed) | `Ctrl+Alt+Q` |

## Pill Pro

Everything in Pill is free except two extras: 20 of the 28 pets (8 stay free: Cat, Ghost, Bunny, Robot, Slime, Eyes, Kitty, Drop) and
the XL pet size. Buy a key on [Gumroad](https://chvdbox.gumroad.com/l/widgets-pro) (one key also unlocks Glass Widgets Pro) and paste it
in *Settings → Edge and character → Pill Pro*. The key is checked once at `api.gumroad.com` and re-checked every 30 days in the background;
a network error never turns Pro off. A pet you already chose keeps working without a key.

## Privacy

Network features are **off by default**. Nothing is sent anywhere until you switch a feature on (weather, AI, voice, a calendar subscription link, new-mail notifications). *Settings → AI* and *Settings → Sound and voice* show the hosts those features talk to and how many calls they made. Mail notifications connect only to the IMAP server you type in (TLS on port 993), read only the sender and subject of new messages, never mark anything as read and keep the password encrypted with Windows DPAPI; the calendar link is downloaded every 30 minutes and its address is never logged.

**The one exception is the update check, which is on by default:** about 20 seconds after launch Pill asks GitHub whether a newer release exists. It only checks; installing is always your click, and every update is signed and verified. Turn it off in *Settings → Updates → Check on start*.

The AI setup wizard downloads Ollama or Whisper only when you press its buttons. The microphone is used only while you dictate. Clipboard history stays on your machine and skips password managers and secret-looking text by default. A Pill Pro key is sent only to `api.gumroad.com`, when you press Activate and once every 30 days after that. There is no telemetry.

**Pill Phone** (Android) talks to the PC over your local network only, and only while *Settings → Phone → Phone link* is on. The link has **no encryption (no TLS)**: it is meant for a home or office network you trust, each phone is paired by a one-time QR code (valid 5 minutes) and gets its own secret token (the PC keeps only a hash of it); peers outside private address ranges are refused, wrong tokens are rate-limited, a phone can be revoked at any time, file names from the phone are sanitised and programs are never started by a click. Message texts stay in memory and are never logged or written to disk. The protocol is in `docs/phone-protocol.md`.

## Install

Download `Pill_<version>_x64-setup.exe` from the [latest release](../../releases/latest) and run it (English and Russian installer pages). Updates are optional: *Settings → Updates → Check now*. Every update is signed and verified before it is installed.

The installer is not code-signed yet, so Windows SmartScreen warns on first run: see [docs/SIGNING.md](docs/SIGNING.md). Requires Windows 10 or 11 (no WebView2 needed).

What changed in each version is in [CHANGELOG.md](CHANGELOG.md); the notes of every release are also on the [releases page](../../releases).

## Build from source

Requirements: Windows 10/11, [Rust](https://rustup.rs/), Node.js 18+ (only for the Tauri CLI that builds the installer).

```powershell
npm install
npm run tauri dev                 # run the app
npm run tauri build -- --bundles nsis
```

### Publishing a release (maintainers)

`tools/release.ps1` builds the installer, signs it with the updater key and uploads the installer, its signature and `latest.json` to a GitHub release:

```powershell
pwsh tools/release.ps1 -Notes "What is new"   # add -NoPublish to only build
```

The signing key is generated once (`npx tauri signer generate -w %USERPROFILE%\.tauri\pill-updater.key`); its public half is in `src-tauri/tauri.conf.json`. Keep the private key out of the repository and back it up: without it installed copies cannot update.

### Releasing via CI

The workflow files in `ci-templates/` are meant to be copied to `.github/workflows/` (GitHub only accepts a push there from a token with the `workflow` scope: `gh auth refresh -s workflow`). `release.yml` does the same on GitHub: bump `version` in `src-tauri/tauri.conf.json`, update `CHANGELOG.md`, then push a tag `v<version>` (or run the workflow by hand). It builds the NSIS installer and uploads it with its `.sig` and `latest.json` to the release of that tag. The repository owner must first add the secret `TAURI_SIGNING_PRIVATE_KEY` (the content of the updater key file; plus `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` if it has a password); without it the workflow stops at the first step. `ci-templates/ci.yml` runs `cargo check`, `cargo test` on every push and pull request to `main`.

### Packaging

`packaging/winget` and `packaging/scoop` hold winget and Scoop manifest templates; `pwsh tools/update-manifests.ps1 -Version <v>` fills them in from a published release (see [docs/DISTRIBUTION.md](docs/DISTRIBUTION.md): what is signed, how to sign, how to submit). Submitting them to [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) is a manual step, see [packaging/winget/README.md](packaging/winget/README.md).

### Development tools

`tools/dev` has a memory report (`mem.ps1`) and a screen-based sideways-jump detector (`jump-detect.ps1`): see [tools/dev/README.md](tools/dev/README.md).

## License

[MIT](LICENSE)
