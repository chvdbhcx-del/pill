# Changelog

All notable changes to Pill. The `## [x.y.z]` sections are used as release notes by `ci-templates/release.yml`.

## [Unreleased]

## [0.14.0] - 2026-12-04

### Highlights
- Pill Pro: a $4 key on Gumroad unlocks all 28 pets and the XL size; everything else stays free.

### Added
- Pill Pro: 20 of the 28 pets and the XL pet size need a Gumroad license key (Settings → Edge and character → Pill Pro); 8 pets and everything else stay free. The key is checked once at `api.gumroad.com` (network feature `license`, only on the Activate click and a 30-day re-check) and stored in `%APPDATA%\pill\pro.json`; a key activated in Glass Widgets counts too. A pet or size you already use keeps working.

## [0.13.4] - 2026-11-23

### Highlights
- The Text tab takes your typing and paste again, and the small music widget in the taskbar strip no longer has progress bars: the title and artist get their room.

### Fixed
- The Text tab (the text area and the AI ask line) takes the keyboard while it has the caret, and when you open the tab on purpose (a tab click, the hotkey, the command bar) the caret goes into the text area at once. Before, keys and Ctrl+V went to the app behind the island. Opening by hovering still leaves your keyboard alone.

### Changed
- Music widget capsule in the taskbar strip: no progress bars any more, the title and artist take their room; the full-height capsule keeps its bars.

## [0.13.3] - 2026-11-18

### Highlights
- Answering Claude Code from the island now shows the whole question and every option, however long, and the Notes tab takes your typing when you open it on purpose. The small music widget got its taskbar look reworked: crisp frequency bars, a body that fades from the cover's colour into black.

### Fixed
- The Notes tab (and Chat) take the keyboard when you open them on purpose (a tab click, the hotkey, the command bar): after the island had been folded once it ignored keys, so typing went to the app behind it. Opening by hovering still leaves your keyboard alone, and when Windows refuses to hand over the foreground the island retries.
- The island's "Claude Code asks" card (answering from the island) shows the whole question and every option, however long: the question wraps over as many lines as it needs, the options sit side by side while each fits one line and otherwise stack one full-width button per option with its label wrapped, and the island and its window grow to the card (up to 60 % of the screen's height, then the text is cut with an ellipsis). Questions with 4 options are answered from the island too, and the answer goes back with Claude Code's own question and option text. The card is laid out for the window it has (a tall card is painted shorter, never cut off, while its window is still growing) and asks for its taller window before its first frame.

### Changed
- Music widget capsule in the taskbar strip: softer text (medium title, regular artist, a touch under full white), a bigger cover with a smaller, more even set of buttons, every glyph on whole pixels (previous and next look the same), the progress a few crisp frequency bars (a calm dim pattern while the track is not measured yet) with the title centred between the cover and the bars, and the body fades from a clean deep tone of the cover's colour into black a little past the middle, like the open card's (a yellow cover is amber, a pale one grey, never muddy; the light text always reads on it).
- The island's cards (the "Claude Code asks" card, notifications, activity) use lighter type: the title in medium weight, the second line regular, the buttons medium.

## [0.13.2] - 2026-11-17

### Highlights
- The small music widget is redone: one line of text, a round cover, big buttons, the progress as a mini waveform of the track and a body in the cover's colour.

### Changed
- Music widget: the folded capsule is more minimal. The body takes the colour of the cover (a calm, soft gradient of the cover's tint, whatever the Home player style is, with the text turning light or dark to stay readable) and eases into the card's own look as it opens; the title and the artist are one line (the artist muted, a cut line fades out), the cover is a circle that turns into the card's cover shape as it opens, the progress is a mini waveform of the track's loudness (the played bars bright, the rest dim) instead of the hairline, and the buttons are big (previous / next 33, the round play disc 43 at 56 px, scaled with the taskbar height). Also fixes the size test's stale capsule width.

## [0.13.1] - 2026-11-17

### Highlights
- Fixed a crash that started in 0.13.0: Pill could close by itself every few minutes (a Windows "heap corruption" error). Two parts of Pill read the clipboard at the same moment, which Windows does not allow inside one process; all clipboard access now goes through one lock.

### Changed
- Settings: the "Phone link" page is now called "Phone and other PCs" (it holds the pairing of your other PCs too).
- The phone panel on the island shows the unread count inside the Notifications chip, after its name, so it is no longer read as belonging to the next tab.
- Covers: a round avatar saved as a square picture with black corners (a chat's photo, for example) now has transparent corners instead of black wedges.
- The PC link code is shorter (the PCs list reuses the phone device list; one clipboard intake for phones and PCs). Nothing changes for you.
- Pill Phone 1.3.0: a new Home and navigation. Home is the title with the gear, a hero card (the PC's name, how it is reached and a Connected / Connecting / Offline pill), four quick actions (Send file, Send clip, History, Apps with the number of mirrored apps on its corner), a "Recent" list (the newest clipboard text and file) and one slim strip with the phone's battery, free storage, free memory and temperature. A bottom bar switches between Home, Files (send files and the transfers list), Clipboard and Apps; Settings stays behind the gear. Every screen now shares one look (22 dp cards, flat neutral surfaces, the same top bar), the QR scanner frame is neutral, and the transitions between tabs, the status pill and the count badge are animated.
- Pill Phone 1.2.0: the app is neutral black and white now (white accent on black, near black on white; the periwinkle/violet is gone from the screens and the launcher icon), and it keeps a clipboard history: a new Clipboard screen on Home lists the texts received from your PC, sent from the phone or added from the current clipboard (tap to copy, send to a PC, delete, search, clear all), with a "Keep clipboard history" switch in Settings.

## [0.13.0] - 2026-11-16

### Highlights
- PC link: your own PCs can pair once and then share copied text. On one PC open Settings > Phone > My other PCs and press "Show a token", paste the token on the other PC and press "Pair"; the first PC shows a card (on the island and in Settings) asking you to allow it. After that text you copy on one PC appears on the other in both directions, each direction can be switched off per PC, a PC can be unpaired from either side (an absent one is told when it comes back), copies from password managers are never sent and the text that arrives is kept out of the Windows clipboard history. Everything goes through the same encrypted relay as the phone link (the relay sees only that two PCs talk), nothing is sent until a PC is paired, and the phone's own clipboard switch stays off by default. See `docs/pc-link.md`.

### Changed
- The folded music widget now has the same look as the open card: the cover-tinted body with the blurred cover reflections, the same cover shape, the title over the artist (or on one line when both fit, with a faded end instead of a cut), the smoked play disc, and a thin progress line in the cover's accent; it grows into the card as one piece.
- Pill Phone (Android) checks for updates and installs them from inside the app: it reads a small version file from the `phone-latest` release on GitHub (on start at most every 12 hours, or "Check now" in Settings > Updates; switchable), shows an "Update available" card on Home and downloads, verifies (size, SHA-256, same signing certificate) and installs the new APK through Android's installer. The manual first install of this version (1.1.0) is still needed on phones that have 1.0.0, which cannot update itself. See `docs/phone-updates.md`.

## [0.12.0] - 2026-11-16

### Changed
- Music widget: it now looks like the island's own player. The open card is the Home player card (the cover-tinted background, the blurred reflections of the cover at its sides, the centred title and the "artist - album" line, the source label, the times, the previous / pause / next buttons) in the style set in Home player (mirror, compact or fill), and the folded capsule is the island's music strip (cover, name, three plain buttons), all with the island's theme, accent, corners and fonts; the folded-to-open motion, the track change, the keyboard control and the taskbar fit are unchanged. The card's progress line is now the real loudness of the track, drawn as thin rounded bars: Pill reads the peak level of the playing app about 8 times a second while the widget is on screen and a track with a known length plays, puts it in the bar of the part of the track it is in, and remembers the result per track (500 tracks, a small file next to the settings), so from the second listen the whole shape is there from the first second; parts not heard yet are short flat dim bars that fill in as they play, and clicking or dragging on the bars still seeks. Only peak levels are used, nothing is recorded or stored of the audio; if the player has no audio session of its own that can be matched, the level of the default output device is read instead, so other sounds playing at the same time are measured too.

## [0.11.0] - 2026-11-16

### Highlights
- Music widget: proper motion. The folded capsule now morphs into the card instead of swapping: the cover grows, the buttons and the progress bar travel, the corners round off, only the album and the times fade in, and a click or hover that reverses it turns it around smoothly from where it is. A new track fades the old title and artist away, brings the new ones in one after the other, cross-fades the cover and eases the accent colour; skipping tracks quickly no longer flashes old text. The widget lands softly when it appears and leaves without a bounce, slightly scaled; when its place changes (another monitor, new placement settings, turning it off) it slides out before the window goes. Play/pause icons shrink and grow while they cross-fade, previous / next nudge their way, the progress knob grows under the pointer and again while dragging, and the bar follows the pointer closely. A size change glides without an elastic overshoot. Reduce motion still lands everything at once, and nothing moves while nothing animates.

### Changed
- The player is back on the island while the separate player widget is on: the title strip, the music reaction at the edge and the player on Home work as before, and the widget is a second view of the same player (it used to take the player off the island). Each part is still governed by its own switches (Media module, live music, Home player).
- Pill Phone (Android): Pill's own look instead of violet, a black body with neutral greys and the periwinkle accent (light theme included) and a matching launcher icon; Inter is bundled with real regular / semibold / bold weights and a clearer size ladder, headings wrap evenly; the count badge on action buttons is no longer clipped.

## [0.10.0] - 2026-11-16

### Highlights
- Settings: fewer duplicate switches and a shorter Look page. Weather is one switch (the forecast from the internet, still off by default; the separate "Weather tab" switch only hid the tab and blocked the same traffic), the Phone tab is hidden on the Tabs page instead of by its own switch, and the notification centre is one switch ("Keep history" is gone: off now means no tab and no history). A settings file from 0.9.0 or earlier loads with the same behaviour: if either old switch was off, the one switch is off, and nothing that was off turns on. Frame rate, GPU and Power moved from Look > Advanced to a new Performance page (Look had 29 rows, now 20; the sidebar has 17 pages).
- New Settings > Performance > Power: the island is capped at 30 frames a second while Windows Energy Saver is on (and, if you choose, on battery), and draws nothing while the session is locked, the display is off or a minimised Remote Desktop client hides it. Each rule is its own switch; coming back fades the island in. A line under the switches shows what a frame costs now and why the rate is capped, for example "30 fps: Energy Saver".
- The fullscreen guard reacts at once: it hides the island the moment a window covers the screen (and when a window goes fullscreen with F11, or the display changes), instead of up to half a second later, and shows it again 0.4 s after the fullscreen app is gone. It wakes only on those events; the timer is a 1 s safety net.
- Taskbar mode checks the bar before using it: if the strip at the bottom is not a real Windows taskbar (a floating or inset bar, a shell replacement, a bar that is sliding), the island and the music widget take the plain bottom edge and one line says why in the log. New guide: docs/taskbar-compat.md.
- Settings > Updates > Report a bug: shows exactly what will be included (versions, monitor count and scale, placement settings; no names, paths or window titles), then opens a prefilled GitHub issue in your browser. Nothing is sent by Pill.
- Packaging: Scoop manifest and one script (tools/update-manifests.ps1) for winget and Scoop; docs/DISTRIBUTION.md says what is signed and how to sign.
- Share your look (Look > Share your look): save the island's appearance as a small `.pilllook` file or copy it as one line of text (`pill-look:...`) for a chat, and open one from a file or the clipboard. A look is shown in the live preview first; Apply writes it, Cancel leaves everything as it was, and a toast offers Undo. Four built-in looks (Midnight, Paper, Neon, Quiet) go through the same door. Only appearance travels: theme, colours, size, transparency, place, clock and date, edge style, pet, the player widget's place. No module or privacy switches, hotkeys, accounts, addresses or paths.
- The island can follow you between monitors (Look > Screen edge > Follow the active window). It moves to the monitor that holds the active window when it is quiet (never while open, showing a card, recording or dragging): it slides off its edge, stands there with that monitor's own taskbar and scale, and slides in. The music widget goes along.
- Keyboard control: `Win+Alt+J` (Settings > Hotkeys) opens the island card for the keyboard. Tab and the arrows move an animated focus ring, Enter and Space press, Left / Right switch tabs, Alt+1..9 jump to a tab, Esc closes the card and gives the focus back to your window. A second press hands the keys to the music widget (Space play / pause, arrows seek, Shift+arrows previous / next), a third ends it.
- Screen readers: the island's tabs, header buttons, card buttons and the Home tab's player, volume and tiles, and the music widget's buttons and position bar are exposed to UI Automation (names, roles, values; invoke, toggle, select and set-value).
- High contrast: the island follows the Windows contrast themes (opaque body, system colours, solid 2 px outline); Look > Animation and contrast has Auto / On / Off.
- Command bar: your own prefixes and bookmarks (Settings > Hotkeys > Command bar prefixes): `g = https://www.google.com/search?q={query}` makes `g cats` open that page.
- Windows Focus Assist (opt-in, off by default): Settings > General > Quiet hours > "Respect Windows Focus Assist". While Windows says do not disturb (Focus Assist, a fullscreen app, a presentation), event cards are held quietly, a small "Focus · 3" chip counts them beside the time, and they appear when it ends. Timers, reminders and anything urgent show at once. Your own quiet hours still win and drop cards instead of holding them. Pill reads that one Windows state, only while the switch is on, and only when something changed (a window change, unlock, wake-up, display change); while cards are held it also looks every 15 s.
- Small indicators (Settings > Notifications and cards > Indicators, all off by default): a chip when Caps Lock or Num Lock is switched, and when a paired Bluetooth device connects (with its battery when Windows knows it), plus a card when that battery falls to 15 % or less. Only paired devices are read, no scanning. The chips stay out in quiet hours and while Focus Assist is respected.
- No brightness indicator: Windows has no brightness event for desktop monitors, and polling is against Pill's rules.
- Live activities from your own programs (Settings > Calendar and mail > Live activities, off by default): a script or an app can show one ongoing task on the island, such as a build or an export, with a title, a progress bar, a short chip and up to two buttons. It talks to a local named pipe that only you can open, or through `pill.exe live start|update|end`. Up to three at once; you can close any of them with the x on the capsule, and a closed one stays closed until its program ends it. Every activity ends by itself after its time-out (10 minutes by default, one hour at most). The schema, rules and PowerShell and Python examples are in `docs/live-activities.md`.

## [0.9.0] - 2026-11-16

### Highlights
- The island can sit at the bottom of the screen, or inside the taskbar itself (Look > Screen edge). At the bottom it opens upward. It can be shifted to the left or right corner like a widget, and can stay above the bar or go over it.
- The music player can be a separate widget (Media and sound > Player as a separate widget): at the top, at the bottom or inside the taskbar, left, centre or right. While it is on, the island does not show the player a second time, and Home re-flows without a blank hole.
- The music widget follows the island size setting. Inside the taskbar the capsule fits the bar, the buttons work in place, and a click on the cover or title opens the card upward. The open card is even: equal padding, one corner radius, a concentric cover.
- Weather: the UV index now comes from the full MET forecast, so the tile shows a value instead of staying empty.

## [0.8.10] - 2026-11-13

### Highlights
- Weather: the UV index tile now ends the first row of the tile grid (third tile instead of sixth), so one scroll notch shows it. The UV chip on the island's weather card is unchanged.
- The settings preview shows the UV chip and tile with sample data.

## [0.8.9] - 2026-11-13

### Highlights
- Settings sidebar is shorter: 16 pages under four headings instead of 35, and no page holds a single row. Each function is a titled section inside its page: Look (island, clock and date, animation), Media and sound, Screen capture, Tools, Notifications and cards, Calendar and mail and more.
- The live preview follows the section you are working in, and old page names and search still open the right place.
- The pet gallery no longer shows its caption twice, and the long Russian name of Notifications fits the sidebar.

## [0.8.8] - 2026-11-13

### Highlights
- Every page in the Settings sidebar now has its own icon.
- The general settings are one page, General: start and language, hiding the pill, quiet hours, command bar search and the settings window (live preview, backup, first run). Old links and search still find them.

## [0.8.7] - 2026-11-13

### Highlights
- Settings are rebuilt around functions: the sidebar is a list of 38 short pages (Weather, Media player, Clipboard, Phone, Notifications and more) under group headings, each with its switch first, then its events and options, and a collapsed Advanced part at the bottom.
- The edge and character picker is a compact list instead of huge tiles, spacing is even, and the search box follows the language.
- The live preview on the right opens the scene that matches the page you are on.

## [0.8.6] - 2026-11-12

### Highlights
- Settings are easier to find: 10 pages, and inside them everything about one feature (Weather, Media player, Clipboard, Phone and more) sits in one section with its switch, its events and its options. Rare options are in a collapsed Advanced part, and search opens it for you.
- Live preview: a mini island on the right of the Settings window shows the change as you make it, on sample data only. Switch it off in General.
- Fix: the Click a clipboard entry to paste it switch now works.

## [0.8.5] - 2026-11-12

### Highlights
- UV index in the weather: the tile now takes the colour of its WHO band and the word always matches the number shown, and the sky card on the island has a small UV chip.
- Pill no longer shows the Windows administrator prompt on every start: if you decline the firewall rule for the phone link it asks again only after you switch Phone link off and on.

## [0.8.4] - 2026-11-12

### Highlights
- Clipboard sync between the PC and your phone (Settings, Phone, Clipboard; off by default): copy text on one device and paste on the other. Android sends from the app, a Quick Settings tile, a notification action or Share; the iPhone page has Send and Copy cards. Password managers are skipped.
- Virtual desktops: the island flashes the desktop name or number when you switch, and a click or the mouse wheel on the desktop chip switches desktops. It no longer polls, Windows tells Pill when the desktop changes.
- Fixes: the Updates page in Settings no longer stays washed out, the Steam download percent follows the real speed on big updates.

## [0.8.3] - 2026-11-11

### Highlights
- Pill Phone on iPhone: open the QR code with the camera, choose Open in browser and add the page to the Home Screen. It pairs with the same code, sends files both ways and text to the PC, on the home network only.
- iPhone cannot mirror notifications or run in the background, so the page says to keep it open.

## [0.8.2] - 2026-11-11

### Highlights
- Pill Phone works out of the box: the internet link uses Pill's own relay by default, no address to type. Settings, Phone still lets you point it at a relay of your own.
- One phone can be paired with several PCs at once; with two or more the app asks which PC to send files to.
- The Phone tab is rebuilt as two tiles when a phone is paired, with the QR code sliding in only when you ask for it.
- The weather card has an animated sky.
- Fixes: the Pill Phone app no longer crashes while pairing, clearer relay wording in Settings.

## [0.8.1] - 2026-11-11

### Highlights
- Pill Phone over the internet: an end-to-end encrypted relay (opt-in: put your own Cloudflare relay address in Settings, Phone), a route indicator per phone and files sent in chunks.
- The Phone tab shows much more about the phone: battery, storage, memory, network, modes and session counters.
- Phone link: Pill asks once to allow itself on your local network in Windows Firewall (a Public network blocked the phone).
- The VPN chip switches the VPN adapter even without an own client; the Notifications and Agents tabs can be hidden.
- Fixes: header icons no longer overlap, Reply sent is not cut off, a softer empty-shelf icon, the app download link points at this repository.

### Also
- Pill Phone app: own QR scanner, route badge, device card, relay switch (download from the QR page or the phone-latest release).
- CI skips the GPU pixel tests that crash when run headless.

## [0.8.0] - 2026-11-10

### Highlights
- Pill Phone: pair an Android phone by QR over your home network (Settings, Phone). Its notifications show on the island (Hide, Mark read, Reply) and files go both ways. Off by default, no encryption, local network only.
- Liquid motion everywhere: every movement springs with inertia, the edge sags and ripples at rest, and the island idles at half the frame rate on fast displays.
- Song lyrics (off by default), new Home player styles, choose what is on Home and which tabs show, weather tiles.
- Answer Claude Code from the island (off by default), opencode, tables in AI answers.
- Screenshot markup, recordings with sound, translate screen text, timed shutdown commands, Wi-Fi list, own VPN client, the island over fullscreen apps.

### Also
- Music: the equaliser bars follow the real spectrum; the dance listens to the player's own sound (works behind Sonar and Voicemeeter); AIMP and Winamp are players; the Home volume bar controls the computer or the player.
- Look: island colour (9 presets or any hex), keyboard layout chip and virtual desktop chip, hotkeys for the island theme and the music view, card duration, search engine for the command bar, big XL pet, the liquid edge under tail and legs.
- Timers: the island glows until a finished timer is answered, own alert sound, mouse wheel on the ring, download ring by the clock, temp files ignored, no early "finished" for a Save-as dialog.
- Window: the hotkey opens the island over fullscreen apps, it returns by itself if another program hides it (auto-hide excepted), tray "Open island", a list where it stays visible, GPU acceleration switch, a watchdog that restarts a frozen island.
- Home "Recently copied" card (off by default); Settings, Modules chips; hidden tabs still open by hotkey and command.
- Fixes: the chat answer card cleared in the right order; the window self-heal no longer fights auto-hide.
- PILL_PERF=1 logs frame cost and why the island asked for frames.

## [0.7.6] - 2026-11-09

### Added
- Screen reader support: the island is a UI Automation pane named by what it shows ("Pill, 12:30", the agent state, the card title), so Narrator and other readers announce it.

### Changed
- Internal: the uninstaller's command layer moved to its own module; animation tests no longer depend on the system "reduce animations" setting.

## [0.7.5] - 2026-11-08

### Fixed
- Typing in the Note editor, the reminder / custom-time fields and the chat composer works again: the island is a no-activate overlay and these tabs never asked for the keyboard (the island now takes it while a field has the caret, and stays open while you type).
- The "Agent working" row no longer flips to a plain text row (no spinner, larger text) after you use the panel: the Agents tab wrote the same live row as the island's live layer; the live layer now owns it.

### Added
- A log file: everything the app prints to stderr and the panic messages go to `%LOCALAPPDATA%\Pill\logs\pill.log` (rotated at 1 MiB, one older generation kept). The release build has no console, so a failure used to leave no trace.

### Changed
- The Note tab's small prefs file is written beside the file and renamed over it (no truncated file after a crash).

## [0.7.4] - 2026-11-03

### Fixed
- On a live-row change (e.g. the agent state) the row no longer spills out of the still-narrow capsule on the left: the leading spinner/icon was clipped and the text pushed to the edge until the capsule had grown.

## [0.7.3] - 2026-11-03

### Changed
- The music peaks' dependence on the system volume now rises fast at low volume and eases toward full (20% volume is already about half height, 50% about three quarters; mute still flattens them).

## [0.7.2] - 2026-11-03

### Changed
- Music-reactive peaks (edge spikes, equalizer, pet) react sharper on dense, loud music: faster attack, bands are judged against their own recent average so a compressed track no longer sits flat at the top, and a one-frame jump (kick, snare) gets an extra boost.
- The peaks follow the system volume (the loopback is captured before the volume control): quieter playback gives smaller peaks, mute flattens them. Settings `audio.volumeAware` (default on) and `audio.sensitivity` (0.5-2, default 1).

## [0.7.1] - 2026-10-31

### Fixed
- The "Eyes" pet and the legs characters' eyes now stand on the text line of the live row in every row (clock, music, agents): the pet was placed on the capsule floor like the other pets, which put the eyes about 2.5-3.5 px too high. The other pets are unchanged.

## [0.7.0] - 2026-10-30

### Removed
- The web (WebView2) interface and the `--web-ui` / `--native` switches (also `PILL_WEB_UI`, `PILL_NATIVE` and the `ui.native.*` / `ui.lazyBarSecs` settings keys). Pill is native only: no WebView2 process is ever started, and the installer no longer carries the WebView2 bootstrapper.

### Fixed
- The "Eyes" pet no longer sits above the text line while the AI is thinking (the thinking pose lifted it by 2.5 units; now 0.8).

## [0.6.1] - 2026-10-30

### Fixed
- Native UI: the pets and the characters (tail, legs, eyes) animate again: the reaction state was re-applied on every frame, which restarted the blinking, glancing and breathing before they could show.
- Native UI: the settings sidebar scrolls (mouse wheel, Tab) down to the last page; its list height was computed as 12 px.
- Native UI: text is drawn as glyph outlines with full 2-D antialiasing, so curves and diagonals no longer show stair-steps. `PILL_TEXT_MODE` (outline, sym, natural, glasskit), `PILL_TEXT_GAMMA` and `PILL_TEXT_CONTRAST` tune it.

## [0.6.0] - 2026-10-30

### Added
- Native UI preview (opt-in): the island, the panel tabs, the command bar (with the uninstall panel), the settings window and the screen-capture overlays are also available as native Rust windows drawn with Direct2D, without WebView2. Start Pill with `--native` (or set `PILL_NATIVE=1`), or turn on `ui.native.pill`, `ui.native.bar`, `ui.native.settings` and `ui.native.capture` individually in `settings.json`; `--web-ui` forces the old web windows. Nothing changes unless you opt in. Pets, characters and every tab were ported with their animations; Reduce motion is respected.

### Changed
- The command bar window can be created on demand and released when idle (`ui.lazyBarSecs`, seconds; default 0 = never, as before).
- Internal: an in-process event bus, a facade that calls every backend command by name, a native window host and a logic crate (`pill-ui-core`) carry the native UI.

## [0.5.3] - 2026-10-29

### Changed
- While a track plays the pet (its eyes included) is tinted in the cover's accent colour, the same colour as the wavy outline; before, it used the generic music colour.

## [0.5.2] - 2026-10-29

### Fixed
- Legs' eyes now stand on the same line as the text of the folded island (they sat about 1-3 px lower than the time, the pet and the icon): the eyes' height is taken from the middle of the live row's first text.
- The "Eyes" pet drew its face lower than the island's text (about 3 px); the artwork now sits on the text line, both in the calm state and with the happy arcs.
- The command bar search works while an uninstall runs. Typing (any letter, Backspace, Delete) while the uninstall panel is up now steps the panel aside and searches for what you typed; before, the panel took the keyboard and nothing could be searched during the leftover scan, the wait for the uninstaller or the deletion. The job itself (waiting, scanning, deleting, the administrator step) always ran in the background and keeps running; Esc inside the panel only closes the view, "Stop searching" / "Stop waiting" / Close stop or drop the job.
- A status strip under the search results shows the running uninstall ("qBittorrent: searching for leftovers, found 812" with a thin progress bar and a count that glides). When the step finishes it turns into "leftovers to review" with a small pop; clicking it, Ctrl+U or `u <name>` bring the panel back exactly where it was (checklist and ticks kept). If the bar is closed when a step finishes, the island shows a card ("Uninstall of qBittorrent: leftovers to review") with an Open button instead of the bar jumping open over what you are doing (quiet hours apply). The panel's logic is a small pure state machine (`src/uninstall-state.js`, `node src/uninstall-state.test.mjs`).

## [0.5.1] - 2026-10-29

### Fixed
- Folded island spacing: the pet, the weather icon, the time and the legs' eyes now stand at even distances. When the pet is on the left the weather icon moves to the right side (and the other way round), the eyes stand in their side column next to the time when it is empty, an empty column next to the pet collapses, and the clock row is measured again once the typeface and the character are in (the width could stay stale).

## [0.5.0] - 2026-10-29

### Fixed
- Safety hardening of the uninstaller (from an independent review). Folders: an install record can no longer make a generic or system folder deletable (`ProgramData\Microsoft`, `Common Files\Services`, Windows Defender, WindowsApps, `Microsoft*` and similar are denied outright, also after resolving links); a symlink or junction anywhere on a path, including the install folder and its parents, is refused; only fixed local drives are accepted; Windows, Program Files and the profile folders come from the system, never from environment variables. Recycle Bin: files are recycled with a guarantee (a mapped drive, a path over 259 characters, a drive set to "remove immediately" or an item bigger than the bin end in an error and nothing is deleted). Elevation: Pill keeps its own exe locked from the start and re-checks its SHA-256 and path before the Windows permission prompt, starts system tools by absolute path, no longer sends GUIDs to the elevated helper (it finds them itself), shows its own OK / Cancel dialog with the exact items before removing anything, ignores strangers on its local socket and notices a helper that stops. Matching: a GUID alone is only Probable for COM / Installer keys, everything at the top of a drive is Probable, a registry key shared with other versions is Probable, an install folder holding several programs is Probable. Deleting: tasks and services go first and a service that is still running is not reported deleted; registry backups are complete or the item is not deleted (no partial backups, line breaks and quotes are written exactly, the file is read back); a panic in a worker thread no longer leaves the panel spinning.
- The app windows now run under a strict Content-Security-Policy (no inline scripts, no `eval`, no network from the pages, `connect-src` limited to Tauri's own IPC); `node src/csp.test.mjs` keeps the front end compatible with it.

### Added
- Deep clean after an uninstall: the leftover search now covers the whole PC, not only the usual folders. It looks in every fixed drive's top levels, every readable user profile (AppData, LocalLow, Documents, Saved Games, Start Menu, Desktop, taskbar pins, Temp, Downloads installers), ProgramData, Program Files and Common Files, and in the registry (software keys, file associations and shell handlers, COM classes, App Paths, autostart entries, history lists, Windows Installer records, services, scheduled tasks, firewall rules). Every item shows why it matched and is either Certain (points into the install folder, carries the product GUID, or is named exactly like the app: pre-ticked) or Probable (the app's full name as words, or a shared publisher folder: unticked), with counts and sizes per group.
- Leftovers that need administrator rights (HKLM keys, services, scheduled tasks, firewall rules, Program Files, other users' profiles) can be removed with a second button, "Remove system leftovers (administrator)": Pill restarts itself elevated through the normal Windows permission prompt, re-derives the list itself from its own scan, and deletes only what you ticked. "Search more as administrator" shows what only an elevated scan can see. Registry items are saved to a `.reg` backup first (importable back); "Open backups folder" is in the summary.

### Changed
- Animations for the newer features. Command bar: the selection highlight glides between rows, row buttons pop in and press down, results that disappear fade out, the right-click menu opens from the cursor with its items in a stagger, pinning pops the pin icon, flashes the row and slides the message in and out. Island: the launcher strip slides aside for a newly pinned icon, the Agents tab slides rows when the order changes and pulses the dot of working sessions, the clock row fades and pops when the weather icon, temperature, date or battery appear or go. Settings: pages cross-fade, the sidebar indicator glides, search results stagger in and the target row pulses, quiet-hours day chips pop, the first-run wizard slides between steps with progress dots, status messages slide in. Reduce motion shows every end state at once.
- The uninstall panel animates every step: steps slide in and out, rows drop in one by one, groups expand and collapse, ticks draw their check, numbers glide, removed rows slide out as they are deleted, a failure shakes once, and the elevated step has its own progress animation. With Reduce motion everything appears at once.
- A name that only contains the app's name as words (for example `Foo Editor Data` for Foo Editor) is now offered as Probable instead of being ignored; it is never pre-ticked.

## [0.4.3] - 2026-10-29

### Added
- Command bar: an app row has a trash button and "Uninstall..." in its right-click menu; it puts `u <app name>` in the box, so the uninstall row (with its confirm step) shows right there.

### Changed
- Folded island: the weather icon has its own switch ("Weather icon"); "Temperature" now hides only the number, no longer the icon too.

## [0.4.2] - 2026-10-29

### Fixed
- Settings: a row whose switch has long labels (for example "Hotkey mode" on Voice to text) no longer squeezes its title and description into a narrow strip; the switch goes under the text.

## [0.4.1] - 2026-10-29

### Changed
- The pin button in a command-bar row (and the right-click menu and Ctrl+P) now also pins Microsoft Store apps to the island; they open and show their own icon like any other link.

## [0.4.0] - 2026-10-29

### Added
- Pin an app, file or folder to the island from the command bar: the pin button on the row, the right-click menu or Ctrl+P. It goes to the launcher strip (module "Launcher"); Microsoft Store apps cannot be pinned yet.
- After an update the island shows a "Pill <version>" card with that version's notes (taken from the changelog built into the app, no network) and an "All changes" button that opens Settings > Updates. Never on a fresh install; Settings > Updates has a switch for it.
- Settings > Updates > Report a problem: creates `Pill-report-<date>` in Downloads (versions, enabled modules, the settings export without secrets, the end of the voice log) and opens it. Nothing is sent anywhere.
- The "Agent finished" card has "Folder" (opens the session's folder in Explorer) and "VS Code" (only when `code` is installed) next to "Path". The app looks the folder up by session, and only an existing local directory is opened.
- `pill.exe --open agents` (or `--open settings`) started a second time is forwarded to the running Pill, which opens the Agents tab (or Settings) and the second process exits; Pill is now single-instance. Other arguments are ignored.
- Uninstall apps completely from the command bar: type `u`, `del`, `uninstall` or `удалить` and a name (switch: Settings > Modules > Complete app uninstall). Pill asks to confirm, runs the app's own uninstaller (its own window and Windows permission prompt; Pill never closes it), then scans for leftovers with strict exact-name matching and shows a checklist: the install folder, folders and Start Menu / Desktop shortcuts named like the app, HKCU keys and autostart entries. Files go to the Recycle Bin, registry keys are exported to a `.reg` backup under `%LOCALAPPDATA%\Pill\uninstall-backups` first, and a log is written beside it. Microsoft Store apps of the current user can be removed too. Anything in HKLM, services and scheduled tasks is only listed for you to remove by hand. System components, updates, runtimes and drivers stay hidden unless the query includes `all`.
- First-run wizard in Settings for a brand-new install only (language, modules, hotkeys, a pointer to AI setup; nothing downloaded or turned on, Skip always visible). Existing installs never see it; General has "Run again".
- Settings search: a field above the sidebar (Ctrl+F) finds pages and rows by their titles and descriptions in the current language; arrows and Enter jump to the page and highlight the row.
- Quiet hours (Settings > Behavior): from/to time (may cross midnight) and days of the week. While quiet, event cards, agent flashes and live-event pulses are not shown or queued; your timers, reminders and anything urgent still ring. Windows Focus Assist is not read (that was the rule then; since the next release it can be read, but only if you turn it on: see Unreleased).

### Changed
- Settings pages are regrouped: General (language, autostart, backup), Appearance (the island's looks, folded-island content, motion, frame rate), Behavior (auto-hide, pass-through, screenshots) and a new File search page (Everything). "Pill during music" moved to Sound. Long descriptions are shorter.

### Fixed
- Event cards (for example "Agent finished"): while a card is on screen, and for a moment after it closes, resting the cursor on the island no longer opens it, so pressing Dismiss does not pop the island open.

## [0.3.7] - 2026-10-28

### Changed
- The folder button on the "Agent finished" card is shortened to "Path" ("Путь").
- Medeo Sans (SIL OFL, Latin + Cyrillic subset) is the UI font in the island, the command bar, the capture overlay and Settings; it replaces Inter and the Segoe-based face.

### Added
- Settings > General can download the official Everything installer and es.exe from voidtools.com (size and SHA-256 checked, only on your click); the installer starts on a second click, with Windows' own permission prompt, and the command bar finds the downloaded es.exe.

## [0.3.6] - 2026-10-28

### Changed
- The "Agent finished" card and the short "Done" flash name the project of the session that finished, and the folder button reads "Copy folder path" in Russian too.
- Accessibility: every setting row names its control for screen readers, toggles expose a switch role, icon-only buttons have names, and keyboard focus is visible everywhere. Settings follows the island's Reduce motion switch, not only the system setting.

### Internal
- A CI self-check fails when the front end calls a command that is not registered in Rust.
- The calculator and unit conversion live in `command/calc.rs`.

## [0.3.5] - 2026-10-27

### Added
- Agents tab in the expanded island: every tracked Claude Code session with its project, state and time in that state, waiting ones first. The pill says which project needs your input ("2 need your input · project" when several wait).
- Settings > Modules: named profiles. Save the current module and live-event switches under a name and apply them with one click (up to 8; network opt-ins, keys and paths are never part of a profile).

### Changed
- Steam manifests are re-read only when the file changed; the local database uses `synchronous=NORMAL` with WAL.
- Settings message lines, hidden elements and long paths are laid out consistently.

### Fixed
- The AI setup page opened slowly when a local server port hung instead of refusing; ports that do not accept within 300 ms are treated as off.
- Remaining poison-panicking mutex locks in the system and updater code.
- "Needs your input" no longer stays on the island after you answered: while a session waits, the island watches the modification time of that session's transcript (its content is never read) and goes back to "working" once it changes. The status helper now also records the transcript path.
- Settings > Updates: the result line ("You are up to date") sits inside the card with the same inset and text size as the rows, and a failed install is shown in red.

## [0.3.4] - 2026-10-27

### Fixed
- Command bar no longer closes right after it opens (the focus hand-over blur is ignored for 400 ms) and no longer flashes the previous frame before its pop animation.
- Smoother side flares of the collapsed island: they are drawn from an anti-aliased vector mask instead of a hard gradient edge, so the curve no longer stair-steps on light wallpapers.

## [0.3.3] - 2026-10-27

### Added
- Notifications tab: a history of the toasts of other apps (cap 200 entries / 14 days; OCR and QR content is never stored; mail previews off by default). Switches in Settings: module and "keep history".
- Shelf is a first-class feature: dragging files towards the island shows a drop card, the island shows a file-count badge, the same files can be dropped again, dragging away cancels.
- Steam: the percent of a big download is read from the Steam content log when the manifest does not move yet; the chip is re-sent every 10 s so a restarted island picks it up.

### Changed
- Command bar is faster: one file-search process per query with a result cap, timeout and cancel, cached settings, notes index, app list and icons. Files are not searched for fewer than 2 characters unless the `f ` filter is used.
- Home tab: the volume slider eases to its target, the wheel steps 2 %, the arrows 1 %, a drag writes every percent, and an outside change moves the slider.
- Liquid edge of the command bar and the closer eyes pet.

### Fixed
- The command bar now takes the OS foreground and the WebView focus (with a retry), so the keyboard layout hotkeys switch the layout inside the search field.
- Updates: the code comment said the check was off by default; it is on by default and only checks, installing is always your click.
## [0.3.2] - 2026-10-26

### Changed
- Lower idle cost: GPU stats come from one long-lived `nvidia-smi` process (stopped when nobody needs them) instead of a new process every 2 s; the cursor loop backs off while the pointer rests on the folded island; the Steam, notification, OBS, window-watch and audio pollers wake far less often (shared condvar naps, 250 ms / 1 s / 16 ms); the running-timer chip is edited in place once a second instead of being re-rendered; tickers of the hidden island are paused and resume on show; fewer per-frame allocations, a size-limited icon cache in the command bar and an unused refresh-rate probe removed.

## [0.3.1] - 2026-10-26

### Added
- Command bar: the selected app / file / folder row has buttons, and a right-click menu of its own: open, show in folder, copy the path (Ctrl+Shift+C), run as administrator (Ctrl+Shift+Enter). The WebView's default context menu (Back / Reload / Save as / Print) is gone from the bar.

### Changed
- Command bar is smaller (560 x 350, compact rows, 15 px input).
- Type: Segoe UI Variable first (the metrics the layout is built on), Noto Sans bundled as a fallback; every bold label is weight 600; smaller text in the collapsed island, the temperature sits on the clock's line, "Agent working" is lighter.
- Settings window: a page fades in on change, the selected segment pill slides, dependent rows fade.

### Fixed
- A transparent window could turn into an opaque black slab when something switched DWM blur-behind off after it was created (for example a Windhawk mod unloading); the bar re-asserts it every time it opens and the island every 10 s.
- Steam downloads: the chip follows the app-state phases (downloading / staging / committing) and the live size of steamapps\downloading, so it no longer sits at 0 % while Steam has not rewritten the manifest yet.

## [0.3.0] - 2026-10-25

### Added
- Command bar: AI answers are formatted (paragraphs, lists, **bold**, *italic*, `code`, code blocks with a copy button; links stay plain text). Built from DOM nodes, never from raw HTML.
- Command bar: after an answer the next line you type is a follow-up in the same conversation (last 6 turns, kept in memory only; Esc ends it, «Новый разговор» starts afresh). A line starting with `>` or `=` goes back to normal search.
- Live events: new-mail cards over IMAP («Новое письмо: sender — subject», «и ещё N»). Opt-in, off by default, own switch on the «Живые события» page. TLS only (port 993, plain IMAP is refused), read-only EXAMINE, only `BODY.PEEK[HEADER.FIELDS (FROM SUBJECT)]` is fetched, so mail is never marked as read and no body or attachment is downloaded. The mailbox password is encrypted with Windows DPAPI, never shown again after saving; a «Проверить подключение» button reports the result in plain words. Polls every 2 minutes and when the settings change, with back-off after errors; only the highest seen UID is remembered (`mail-state.json`, no mail content).
- Calendar: the .ics field also accepts an `https://` or `webcal://` subscription link (fetched every 30 minutes, 2 MB and 15 s limits, last good copy cached next to the settings so it works offline, only the host is ever logged; other schemes and plain `http://` are rejected).

## [0.2.0] - 2026-10-25

### Added
- Command bar: a query starting with `? `, `ии ` or `ai ` is a question for the chat model from Settings > AI. Enter sends it, the answer appears under the input (selectable, scrollable), Enter again copies it.
- Command bar: a microphone button (and F4) dictates with the same voice-to-text pipeline as the Text tab; the transcript is typed into the input.
- Live events: a card «Загружено: file name» when a file finishes in Downloads (click opens the folder with the file selected), connected / removed removable drives, battery warnings at 20 % and 10 % plus «Charging» / «Fully charged» (laptops only), and «In 10 min: title» for the next event of a local .ics file (off by default; path in Settings > Live events). Each has its own switch; everything is local and read-only.

## [0.1.6] - 2026-10-25

### Changed
- The typeface is now Inter (bundled, SIL OFL) with smooth unhinted rendering instead of Nunito, which looked blocky on small text.

## [0.1.5] - 2026-10-25

### Added
- Text tab: the AI mode is connected. Translate, fix errors, shorten, summarize, formal / friendly tone, bullet list, explain, continue, or type your own request; it works on the selection (or the whole text) through the chat endpoint from Settings, and Ctrl+Z restores the original.

### Changed
- Typography: the whole UI uses a bundled typeface (SIL OFL).
- New installer: artwork in the welcome and header areas, English and Russian pages chosen from the system language.

### Fixed
- The command bar's key hint shows the real shortcut (`Alt+Shift+Space`) instead of dropping `Shift`.

## [0.1.4] - 2026-10-25

### Added
- The command bar shows real icons: an application's own icon, the type icon of a file, the folder icon of a folder.

### Changed
- The command bar opens under the island instead of covering it.

## [0.1.3] - 2026-10-25

### Changed
- "Check on start" is on by default: about 20 seconds after launch Pill checks GitHub for a newer release and shows a card (installing is still your click). Turn it off in Settings > Updates.

## [0.1.2] - 2026-10-25

### Changed
- The system monitor is on by default (Settings > Live events > System monitor turns it off).
- The island's coloured edge has a soft glow, so it reads on light and grey wallpapers.

### Fixed
- Tail and legs characters were never drawn (an SVG overlay of zero size is not rendered); they are now drawn as smooth shapes and match the reference: a tail that hangs down in a smooth arc, legs standing right under the eyes.
- The legs' eye slot now widens the island (the content used to be pushed against the right edge).
- The Claude 8-bit pet has three real sizes (14 / 21 / 28 px) at any island size, and the settings preview follows the size.

## [0.1.1] - 2026-10-24

### Added
- First-run "AI setup" page: local Whisper (whisper.cpp, hash-checked download) or Ollama models, or a cloud service.
- Push-to-talk: hold the voice hotkey while you speak (Settings > Voice to text > hotkey mode).
- AI actions on clipboard items: translate, shorten, fix spelling, explain simply (uses your configured chat model).
- System monitor: CPU, RAM and GPU load and temperature on the Controls tab, plus an overheating alert chip (Settings > Live events).
- Settings backup: export/import without secrets or machine-specific paths; Everything starts by itself for file search.
- GitHub Actions: CI (`cargo check`/`cargo test`, `node --check` of the front-end) and a tag-triggered release workflow.
- winget manifest templates (`packaging/winget`) and `tools/winget-manifest.ps1`.
- `docs/SIGNING.md` on code signing options.
- `tools/dev`: live-check scripts (CDP evaluate, CPU profile, transition audit, sideways-jump detector).

### Fixed
- The island no longer jumps sideways for a frame after collapsing (the window keeps one width), and the collapse spring no longer undershoots into a clipped sliver.
- The clipboard trash button now also clears the system clipboard and the Win+V history.
- Dictation survives a microphone that is reconfigured mid-recording (reopens it); each take is logged to `%APPDATA%\pill\voice.log` (durations only).

## [0.1.0] - 2026-10-24

First public release.

### Added
- Capsule with a liquid edge, pets and characters; music, clock, notifications and coding-agent status.
- Expanded panel: clipboard history, notes and reminders, weather, shelf, quick controls, launcher and command bar.
- AI chat (local models or a cloud provider), voice to text with an OpenAI-compatible Whisper endpoint, screen capture, OCR, colour picker, QR reader.
- Opt-in updater with signed updates; all network features off by default.
