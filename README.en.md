<p align="right"><a href="README.md">Русский</a> · <b>English</b></p>

<h1 align="center">Pill</h1>

<p align="center"><b>A tiny "dynamic island" for the top of your Windows screen.</b><br>
Music, timers, downloads, AI-agent status and notifications live in a small black capsule. Hover it and it grows into a panel with clipboard history, notes, weather, an AI chat and a command bar.</p>

<p align="center">
<a href="https://github.com/chvdbhcx-del/pill/releases/latest"><img src="https://img.shields.io/github/v/release/chvdbhcx-del/pill?label=version&color=7c8cff&labelColor=3a3f47" alt="Version"></a>
<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4?labelColor=3a3f47" alt="Windows 10 and 11">
<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-6e7681?labelColor=3a3f47" alt="License: MIT"></a>
</p>

<p align="center">
<a href="#download"><b>Download: Windows</b></a>
</p>

<p align="center">
<a href="#features">Features</a> · <a href="#limitations">Limitations</a> · <a href="#license">License</a>
</p>

## Download

The installer has English and Russian pages. Updates are optional: "Settings → Updates → Check now". Every update is signed and verified before it is installed.

| | What | File | Version |
|---|---|---|---|
| **Windows** | Installer `Pill_<version>_x64-setup.exe`, Windows 10/11, no WebView2 needed | [Download](https://github.com/chvdbhcx-del/pill/releases/latest) | ![version](https://img.shields.io/github/v/release/chvdbhcx-del/pill?label=&color=7c8cff) |

- **Windows** — the installer is not code-signed yet, so SmartScreen may warn on first run: "More info" → "Run anyway".

Older builds: [all releases](https://github.com/chvdbhcx-del/pill/releases). What changed in each version is in [CHANGELOG.md](CHANGELOG.md) and in the release notes. Project page: <https://chvdbhcx-del.github.io/pill/>.

<p align="center"><img src="docs/images/island.png" width="100%" alt="The folded island on the top edge of the screen: an AI agent is working, a pet sits in the capsule"></p>

<p align="center"><img src="docs/images/panel-home.png" width="100%" alt="The expanded island: player, quick tools, volume and launcher"></p>

<sub>Screenshots are in demo mode, the data is made up.</sub>

## Who it is for

For anyone who works on a Windows PC and wants to see music, timers, downloads and notifications without switching windows. Pill gathers all of it in a small capsule at the top of the screen.

It is handy if you run AI coding agents: their status shows right on the island. The expanded panel adds clipboard history, notes, weather, an AI chat and a command bar.

## Features

| A living edge | Live events | Command bar |
|---|---|---|
| The bottom edge of the island is liquid: it leans towards the cursor, takes the colour of what is happening and spikes to the music | Instead of pop-ups: music, timers, downloads, Steam, agents, USB, battery, calendar, mail, OBS, Windows notifications and more | Apps, files, folders, maths, unit conversion, system actions and questions to your own AI model |

| Panel | Pets and characters | Quiet and private |
|---|---|---|
| Clipboard history, a file shelf, text tools, AI chat, notes with reminders and a timer, weather and quick system controls | They live in the capsule and react to what the island does | Network features are opt-in, clipboard history stays on your machine. Rust only: native Direct2D windows, no web view, no browser engine, no telemetry |

### Live events

The folded island shows the most important thing that is going on. When nothing is, it falls back to the clock (with weather and battery). Each event has its own switch in "Settings → Events".

<p align="center"><img src="docs/images/live-chips.png" width="100%" alt="Island chips: clock and weather, music, agent working, agent needs input, Steam download, browser download, timer, OBS recording"></p>

<details>
<summary>All chips and cards</summary>

| Event | What you see |
|---|---|
| Music | Track title, a mini player with cover and buttons, or the line being sung (synced lyrics from the open database lrclib.net, off by default). The edge spikes to the real spectrum of what is playing. The spectrum comes from the player's own sound, so it also works behind Sonar / Voicemeeter; AIMP and Winamp are shown too |
| Timer and reminders | A running-timer chip; a card when a reminder or timer goes off |
| AI coding agents | "Agent working" and "Needs your input" chips and an "Agent finished" card. Hooks for **Claude Code** and **Codex**, a plugin for **opencode** (the app never edits your config, "Settings" shows the snippet to paste). Optional "Answer agents from the island" (off by default): a Claude Code permission request or a question with options arrives as a card (Allow / Deny / pick an answer) through a local 127.0.0.1 bridge with a per-session token. With no answer in 120 s, Claude Code asks in the terminal as usual |
| Downloads | Progress chip for browser downloads and a card with "Show in folder" when a file lands in Downloads |
| Steam | A progress ring with game, percent and speed; a card when the download finishes |
| USB drives | A card when a drive is connected or removed |
| Battery | Warnings at 20 % and 10 %, "Charging" and "Fully charged" (laptops) |
| Calendar | "In 10 min: title" from a local `.ics` file or an `https://` / `webcal://` subscription (off by default) |
| Mail | "New mail: sender - subject" over IMAP, headers only (off by default) |
| OBS | A red REC / LIVE chip with a timer and a card with the saved recording (off by default; needs OBS's WebSocket server) |
| Windows notifications | Shown as cards instead of toasts |
| Pill Phone | Your Android phone's notifications as cards (avatar, sender, text; hover to Hide, Mark read or Reply from the island) and files both ways. Off until you switch "Settings → Phone → Phone link" on |
| Screen recording, microphone and camera use, volume, keyboard layout, copy, GPU/CPU too hot | Small chips and reactions of the edge |

</details>

<p align="center"><img src="docs/images/live-cards.png" width="100%" alt="Island cards: agent finished, notification, Steam finished, file downloaded, USB drive, battery, calendar, mail"></p>

<sub>Screenshots are in demo mode, the data is made up.</sub>

### Command bar

Press **`Alt+Shift+Space`** (the default; change it in "Settings → Hotkeys"). The bar hangs just under the island instead of covering it and has a liquid bottom edge of its own.

- **Applications, folders and files** are found with their real icons. File search uses [Everything](https://www.voidtools.com/) when it is installed.
- **Calculator and unit converter** work offline: `5*8+12`, `5 km in mi`.
- **System actions:** lock, sleep, restart, shut down (destructive ones ask twice). They also work on a timer: `shut down in 30 minutes`, `restart at 23:00`, `cancel shutdown` (or `выключи компьютер через час`). While one is armed, the island shows a countdown with a cancel button. `vpn` switches your own VPN client. `> command` runs a shell command, anything else can be searched in your browser.
- **Filters:** `c` clipboard, `n` notes, `f` files, `a` apps, `s` settings.
- **Ask your AI:** start with `? `, `ai ` or `ии `. The answer is formatted (lists, task lists, tables, **bold**, ~~strikethrough~~, code blocks with a copy button). The next line you type continues the conversation (Esc ends it). Needs an AI endpoint in "Settings → AI".
- **Dictate** with the microphone button or `F4`.
- A selected row has buttons and a right-click menu: open, show in folder, copy the path (`Ctrl+Shift+C`), run as administrator (`Ctrl+Shift+Enter`).

<p align="center"><img src="docs/images/grid-bar.en.png" width="100%" alt="Command bar: apps, calculator, file search"></p>

<p align="center"><img src="docs/images/bar-ai.png" width="100%" alt="Asking the AI from the command bar: a formatted answer with a follow-up prompt"></p>

<sub>Screenshots are in demo mode, the data is made up.</sub>

### Panel

Hover the island (or press `Ctrl+Alt+I`) and it expands into a panel. Every tab is a module that can be switched off in "Settings → Modules". There you also choose what is on Home (player, recently copied, volume, each tile, shortcuts; Home lays itself out for what is left) and which tabs leave the tab strip (a hidden tab still opens by its hotkey and from the command bar).

<details>
<summary>All tabs</summary>

| Tab | What it does |
|---|---|
| **Home** | Player for whatever is playing in one of three styles (soft mirror, fill, compact; an optional lyrics column): cover, seek, volume for the computer or just for the player, output device. Quick tools: area / full-screen screenshot, screen text OCR, QR reader, colour picker, screen recording, command bar. A launcher strip: drop programs, folders or files on it |
| **Clipboard** | History of text, images and files with search, pinning, paste as plain text, AI actions on text and a "wipe everything" button |
| **Shelf** | Drag a file towards the island and drop it to keep it on the shelf; drag it out again later |
| **Text** | Text tools (case, RU/EN layout fix, transliteration, JSON, Base64, URL, sort, dedupe, word count, QR) and, with an AI endpoint, translate / fix errors / shorten / summarise / formal or friendly tone; dictation |
| **Chat** | AI chat with threads and attachments: local models (Ollama, LM Studio, llama.cpp, FreeLLMAPI) or a cloud provider; answers stream in |
| **Notes** | Notes, reminders and a timer |
| **Weather** | Current conditions, hourly slots, a 7-day forecast and tiles for wind, humidity, UV index, pressure, sun and precipitation with a one-sentence summary (MET Norway, off until you switch it on) |
| **Controls** | Wi-Fi (with a network list: connect, password for a new network, disconnect), Ethernet, Bluetooth (with the device list), dark theme, a VPN tile for your own client ("Settings → Modules → VPN"), CPU / RAM, and lock / sleep / restart / shut down (press twice) |

</details>

<p align="center"><img src="docs/images/grid-panel.en.png" width="100%" alt="Panel: clipboard, AI chat, controls"></p>

<sub>Screenshots are in demo mode, the data is made up.</sub>

Also built in: a first-run **AI setup** wizard (installs a local Ollama or Whisper if you want one), **voice to text** with any OpenAI-compatible Whisper endpoint (local or cloud), screen capture and recording, auto-hide, hide-in-fullscreen, a pass-through mode, Russian and English UI, light / dark / auto theme and size from 80 % to 200 %.

### Pets and the edge

The island can wear a **notch** (the default) or a floating **capsule**. Its edge can be a **liquid** line (default), a **tail**, **legs**, a soft **glow** or plain. Choose one of **28 small pets** that live inside the capsule and follow what the island does: they wake for music, think while an agent works, cheer when it finishes and fall asleep after five idle minutes. Pets come in S, M, L and a big XL (the capsule grows to hold it). The tail and legs stand on the liquid edge (switch it off with "Liquid edge under the character"), and a pet can step aside while music plays ("Stay while music plays").

<p align="center"><img src="docs/images/settings-pets.png" width="100%" alt="Settings, Appearance page: the pet picker"></p>

<sub>Screenshots are in demo mode, the data is made up.</sub>

### Hotkeys

All of these are defaults and can be changed or cleared in "Settings → Hotkeys".

<details>
<summary>All shortcuts</summary>

| Action | Default |
|---|---|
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

</details>

### Pill Pro

Everything in Pill is free except two extras: 20 of the 28 pets (8 stay free: Cat, Ghost, Bunny, Robot, Slime, Eyes, Kitty, Drop) and the XL pet size. The key is sold on [Gumroad](https://chvdbox.gumroad.com/l/widgets-pro) (one key also unlocks Glass Widgets Pro) and entered in "Settings → Edge and character → Pill Pro". The key is checked once at `api.gumroad.com` and re-checked every 30 days in the background. A network error never turns Pro off. A pet you already chose keeps working without a key.

## Limitations

<details>
<summary>What to know before you start</summary>

- **Independent project.** Pill is a clean-room project. It is not affiliated with, endorsed by or derived from the code or artwork of any commercial app. It only follows the general idea of a notch-style widget.
- **Windows 10 and 11 only.** The installer is not code-signed yet, so SmartScreen warns on first run.
- **Privacy.** Network features are **off by default**. Nothing is sent anywhere until you switch a feature on: weather, AI, voice, a calendar subscription link, new-mail notifications. "Settings → AI" and "Settings → Sound and voice" show the hosts those features talk to and how many calls they made.
- **Mail.** Notifications connect only to the IMAP server you type in (TLS on port 993), read only the sender and subject of new messages and never mark anything as read. The password is kept encrypted with Windows DPAPI. The calendar link is downloaded every 30 minutes and its address is never logged.
- **The one exception is the update check, which is on by default.** About 20 seconds after launch Pill asks GitHub whether a newer release exists. It only checks. Installing is always your click, and every update is signed and verified. Turn it off in "Settings → Updates → Check on start".
- **The AI setup wizard** downloads Ollama or Whisper only when you press its buttons. The microphone is used only while you dictate. Clipboard history stays on your machine and skips password managers and secret-looking text by default. A Pill Pro key is sent only to `api.gumroad.com`, when you press Activate and once every 30 days after that. There is no telemetry.
- **Pill Phone (Android)** talks to the PC over your local network only, and only while "Settings → Phone → Phone link" is on. The link has **no encryption (no TLS)**: it is meant for a home or office network you trust. Each phone is paired by a one-time QR code (valid 5 minutes) and gets its own secret token (the PC keeps only a hash of it). Peers outside private address ranges are refused, wrong tokens are rate-limited, a phone can be revoked at any time, file names from the phone are sanitised and programs are never started by a click. Message texts stay in memory and are never logged or written to disk. The protocol is in [docs/phone-protocol.md](docs/phone-protocol.md).

</details>

## License

[MIT](LICENSE)
