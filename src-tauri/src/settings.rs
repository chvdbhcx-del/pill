// User settings: flat JSON map in %APPDATA%\pill\settings.json, cached in memory, atomic writes.
// Owner: pill agent (lane L1). Other modules read their own keys through get_str/get_bool/get_f64.
// Keys: size (80-200), theme (dark|light|auto), clock24, autoHide, monitor ("primary"|"1".."n"), reduceMotion,
// showInCapture, hideInApps (list of exe names), hotkey.<action> (live: hotkeys.rs), module.<id>, live.<id>, capture.*.
use crate::ui::bus;
use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

type Cfg = Map<String, Value>;
static CACHE: OnceLock<Mutex<Cfg>> = OnceLock::new();

fn path() -> std::path::PathBuf {
    crate::store::dir().join("settings.json")
}

pub(crate) fn defaults() -> Cfg {
    let Value::Object(mut m) = json!({
        "size": 100, "theme": "dark", "clock24": true, "autoHide": false, "monitor": "primary",
        "reduceMotion": false, "showInCapture": true, "hideInApps": [],
        "hotkey.toggle": "Ctrl+Alt+I", "hotkey.command": "Alt+Shift+Space", "hotkey.clipboard": "Ctrl+Alt+V",
        // settings window (settingswin.rs / settings.js)
        "language": "auto", "shape": "notch", "character": "liquid", "pet": "cat", "pet.side": "right", "pet.size": "m", "hideInFullscreen": true, "autoHideKeepDesktop": false, "updateAuto": true, "whatsNew": true,
        "underTaskbar": true, "edge.position": "top", "edge.align": "center", "edge.monitor": "primary", "passThrough": false, "passThroughOpacity": 50, "offsetX": 0, "musicPill": "title",
        "audio.reactive": true, "sound.reminders": true, "sound.reminderTone": "chime", "firstRunDone": false
    }) else { unreachable!() };
    // second literal: one json! macro would hit the recursion limit
    let Value::Object(more) = json!({
        // Settings > Modules (module.<id>) and > Live events (live.<id>): everything on except OBS, which needs its own WebSocket server
        "character.liquid": true, "pet.keepDuringMusic": true,
        "module.media": true, "module.shelf": true, "module.launcher": true, "module.fileSearch": true, "module.clipboard": true,
        "module.text": true, "module.chat": true, "module.note": true, "module.weather": true, "module.controls": true, "module.uninstall": true,
        "live.volume": true, "live.music": true, "live.micCam": true, "live.downloads": true, "live.recording": true, "live.notifications": true,
        "live.reminders": true, "live.keyboardLayout": true, "live.copy": true, "live.obs": false, "live.agents": true, "agents.answerFromIsland": false, "live.steam": true, "live.sysmon": true,
        "live.dlDone": true, "live.shelf": true, "live.usb": true, "live.battery": true, "live.calendar": false, "live.calendar.path": "",
        // screen capture (capture.rs)
        "capture.format": "mp4", "capture.fps": 30, "capture.encoder": "auto", "capture.shotAction": "both", "capture.revealAfterSave": false,        // first-run AI setup wizard (aisetup.rs)
        "aiSetupDone": false, "aisetup.whisper.enabled": false, "aisetup.whisper.model": "base", "aisetup.whisper.port": 8179
    }) else { unreachable!() };
    m.extend(more);
    // third literal (recursion limit again): mail notifications (mail.rs) and local live activities (liveact.rs: `live.local`, the pipe), both opt-in; the password lives DPAPI-encrypted in mail.passwordEnc, never plain
    let Value::Object(mail) = json!({ "live.mail": false, "mail.host": "", "mail.port": 993, "mail.user": "", "mail.mailbox": "INBOX", "live.local": false }) else { unreachable!() };
    m.extend(mail);
    // capture.rs: markup on the selection, and the sound of a screen recording (PC sound on, microphone off; both stay on this PC)
    let Value::Object(cap) = json!({ "capture.annotate": true, "capture.recordSystemAudio": true, "capture.recordMic": false }) else { unreachable!() };
    m.extend(cap);
    // notification centre (notifhist.rs, tab-notifs.js): history.keep = store what the island showed; history.mail = also keep mail / Windows-notification bodies (off: title only)
    let Value::Object(hist) = json!({ "module.notifs": true, "history.keep": true, "history.mail": false }) else { unreachable!() };
    m.extend(hist);
    // quiet hours (src/quiet.js, Settings > Behavior): days are strings "0" (Sunday) .. "6"
    let Value::Object(quiet) = json!({ "quiet.on": false, "quiet.from": "22:00", "quiet.to": "07:00", "quiet.days": ["0", "1", "2", "3", "4", "5", "6"] }) else { unreachable!() };
    m.extend(quiet);
    // Windows Focus Assist (focus.rs) and the small system indicators (indicators.rs): all opt-in, off by default
    let Value::Object(ind) = json!({ "notify.respectFocus": false, "live.capsLock": false, "live.numLock": false, "live.btBattery": false }) else { unreachable!() };
    m.extend(ind);
    // island looks and small behaviour (island.color: a ready colour or hex, "" = the theme's own; island.colorCustom: typed hex that wins), chips beside the time, card lifetime, web search engine
    let Value::Object(look) = json!({
        "island.color": "", "island.colorCustom": "", "live.keyboardLayoutAlways": false, "live.virtualDesktop": "off", "live.virtualDesktopFlash": true, "cards.duration": "normal", "search.engine": "google", "search.customUrl": ""
    }) else { unreachable!() };
    m.extend(look);
    // audio sources (audio.rs, media.rs): perApp = the spectrum follows the player's own sound (process loopback), legacyPlayers = AIMP / Winamp
    // as media sources, volumeTarget = what the Home volume strip controls ("master" computer | "player" the player's audio session)
    let Value::Object(src) = json!({ "audio.perApp": true, "media.legacyPlayers": true, "audio.volumeTarget": "master" }) else { unreachable!() };
    m.extend(src);
    // window behaviour (guard.rs / fspeek.rs / win32.rs): programs where the pill always stays, the pill over fullscreen apps (hotkey, top edge),
    // GPU drawing (off = software rendering, read once at start)
    let Value::Object(win) = json!({ "showInApps": [], "fullscreenPeek": true, "fullscreenPeekEdge": false, "ui.gpu": true }) else { unreachable!() };
    m.extend(win);
    // timer alert sound (alert.rs) and the download ring / ignored extensions (dlguard.rs, ui-core live system)
    let Value::Object(alerts) = json!({ "live.downloadRing": false, "live.dlIgnoreExt": "", "timer.sound": "default", "timer.soundFile": "" }) else { unreachable!() };
    m.extend(alerts);
    // song lyrics (lyrics.rs, opt-in: sends the playing track's title/artist/album/duration to lrclib.net) and the Home player (tab-home): style mirror | fill | compact, lyrics column
    let Value::Object(lyr) = json!({ "music.lyrics": false, "home.player": "mirror", "home.lyrics": true }) else { unreachable!() };
    m.extend(lyr);
    // the music widget (ui/musicwidget): the player as its own small window, off by default. The island keeps its own player as well.
    // edge top | bottom, align left | center | right along that edge, offset = percent of the monitor width (-50..50), only for the centred position
    let Value::Object(mw) = json!({ "media.widget": false, "media.widget.edge": "bottom", "media.widget.align": "left", "media.widget.offset": 0 }) else { unreachable!() };
    m.extend(mw);
    // VPN (vpn.rs): the whole feature is behind module.vpn; the own client is a name plus a connect and a disconnect command (or client:// link)
    let Value::Object(vpn) = json!({ "module.vpn": true, "vpn.own.name": "", "vpn.own.connect": "", "vpn.own.disconnect": "", "vpn.admin": false }) else { unreachable!() };
    m.extend(vpn);
    // Settings > Modules > What is on Home (home.*; the player and the shortcuts are module.media / module.launcher) and Island tabs (tabs.hidden: tabs
    // taken off the strip that still open by hotkey and command). "Recently copied" shows clipboard text on Home, so it is opt-in.
    let Value::Object(homes) = json!({
        "home.recent": false, "home.volume": true, "home.tile.area": true, "home.tile.screen": true, "home.tile.ocr": true, "home.tile.qr": true,
        "home.tile.picker": true, "home.tile.plain": true, "home.tile.record": true, "home.tile.command": true, "tabs.hidden": []
    }) else { unreachable!() };
    m.extend(homes);
    // Pill Phone link (phone.rs, docs/phone-protocol.md): the server runs only while phone.enabled is on. phone.port = where it listens (the first free one
    // from 41717 up is remembered), phone.downloadDir "" = Downloads\Pill, phone.maxFileMB = size cap per file, phone.mutedApps = package names whose
    // notifications are ignored, module.phone / live.phone = the island tab and the cards on the folded island. phone.relay / phone.relayUrl /
    // phone.relayMaxFileMB = the internet relay of protocol v2 (docs/phone-relay.md): on by default but idle until a relay URL is set.
    // phone.clipboard (OFF: a clipboard holds passwords) / phone.clipToPhone / phone.clipFromPhone = the clipboard sync of protocol v1.2.
    let Value::Object(phone) = json!({
        "phone.enabled": false, "phone.port": 41717, "phone.downloadDir": "", "phone.maxFileMB": 4096, "phone.autoAccept": true,
        "phone.apkUrl": "https://github.com/chvdbhcx-del/pill/releases/download/phone-latest/PillPhone.apk", "phone.mutedApps": [], "module.phone": true, "live.phone": true,
        "phone.relay": true, "phone.relayUrl": "wss://pill-relay.chvdbhcx-pill.workers.dev", "phone.relayMaxFileMB": 100,
        "phone.clipboard": false, "phone.clipToPhone": true, "phone.clipFromPhone": true,
        // PC link (phone/pc.rs, docs/pc-link.md): off until the first PC is paired (pairing switches it on); a paired PC shares the clipboard by default
        "pc.enabled": false
    }) else { unreachable!() };
    m.extend(phone);
    // energy rules (ui/host/energy.rs): 30 fps on Windows Energy Saver (and, opt-in, on battery); draw nothing while locked, display off or a remote client is minimised
    let Value::Object(energy) = json!({ "energy.saver": true, "energy.battery": false, "energy.pauseLocked": true, "energy.pauseDisplayOff": true, "energy.pauseRdp": true }) else { unreachable!() };
    m.extend(energy);
    m
}

static EXISTED: AtomicBool = AtomicBool::new(true); // settings.json was there when Pill started (a corrupt file counts as there)
static FIRST_RUN: AtomicBool = AtomicBool::new(false); // a genuinely new install whose first-run wizard has not finished

fn load() -> Cfg {
    let p = path();
    EXISTED.store(p.exists(), Ordering::Relaxed);
    let Ok(text) = std::fs::read_to_string(&p) else { return Cfg::new() }; // missing file = first run
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(mut m)) => {
            // 0.9.0 and before: switches that said the same thing twice are one now (`overlap::fold`); write the file back once
            if pill_ui_core::settings::overlap::fold(&mut m) {
                save(&m);
            }
            m
        }
        _ => {
            // Never overwrite a corrupt file: move it aside and start from defaults.
            eprintln!("settings: {} is corrupt, moved to settings.corrupt.json", p.display());
            let _ = std::fs::rename(&p, p.with_file_name("settings.corrupt.json"));
            Cfg::new()
        }
    }
}

fn cache() -> &'static Mutex<Cfg> {
    CACHE.get_or_init(|| Mutex::new(load()))
}

fn lock() -> std::sync::MutexGuard<'static, Cfg> {
    cache().lock().unwrap_or_else(|e| e.into_inner())
}

fn save(m: &Cfg) {
    let p = path();
    let tmp = p.with_extension("json.tmp");
    let ok = serde_json::to_vec_pretty(m).ok().is_some_and(|b| std::fs::write(&tmp, b).is_ok());
    if !ok || std::fs::rename(&tmp, &p).is_err() {
        eprintln!("settings: could not write {}", p.display());
    }
}

pub fn init(app: &tauri::App) {
    let _ = cache();
    let gate = first_run_gate(EXISTED.load(Ordering::Relaxed), &lock());
    match gate {
        FirstRun::Done => {}
        FirstRun::MarkExisting => set("firstRunDone", json!(true)), // an existing install never sees the wizard
        FirstRun::Show => {
            FIRST_RUN.store(true, Ordering::Relaxed);
            let h = app.handle().clone();
            let _ = std::thread::Builder::new().name("first-run".into()).spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(2500));
                crate::settingswin::open(&h, Some("welcome"));
            });
        }
    }
}

#[derive(Debug, PartialEq)]
enum FirstRun {
    Show,
    MarkExisting,
    Done,
}

/// First-run wizard gate. `file_existed`: settings.json was on disk at startup; `stored`: what it held (no defaults merged).
/// Only a start with no settings file and nothing stored is a new install; anything else is an existing one and is marked done.
fn first_run_gate(file_existed: bool, stored: &Cfg) -> FirstRun {
    if stored.get("firstRunDone").and_then(Value::as_bool) == Some(true) {
        FirstRun::Done
    } else if file_existed || !stored.is_empty() {
        FirstRun::MarkExisting
    } else {
        FirstRun::Show
    }
}

/// True while the first-run wizard of a new install is still to be finished (the AI setup page then does not open by itself).
pub fn first_run_pending() -> bool {
    FIRST_RUN.load(Ordering::Relaxed) && !get_bool("firstRunDone", false)
}

fn raw(key: &str) -> Option<Value> {
    lock().get(key).cloned()
}

pub fn get_str(key: &str, default: &str) -> String {
    match raw(key) {
        Some(Value::String(s)) => s,
        Some(Value::Number(n)) => n.to_string(),
        _ => default.to_string(),
    }
}

pub fn get_bool(key: &str, default: bool) -> bool {
    raw(key).and_then(|v| v.as_bool()).unwrap_or(default)
}

pub fn get_f64(key: &str, default: f64) -> f64 {
    match raw(key) {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(default),
        Some(Value::String(s)) => s.trim().parse().unwrap_or(default),
        _ => default,
    }
}

/// A list of strings (hideInApps); anything else reads as empty.
pub fn get_list(key: &str) -> Vec<String> {
    match raw(key) {
        Some(Value::Array(a)) => a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    }
}

#[allow(dead_code)] // public API for other modules
pub fn set(key: &str, value: Value) {
    let mut m = lock();
    m.insert(key.to_string(), value);
    save(&m);
}

pub(crate) fn merged() -> Cfg {
    let mut m = defaults();
    m.extend(lock().clone());
    m.insert("pro.active".into(), json!(crate::pro::active())); // computed, never stored: shows / hides the Pro badges and the Buy row
    m
}

pub fn settings_get() -> Cfg {
    merged()
}

pub fn settings_set(app: tauri::AppHandle, patch: Cfg) -> Cfg {
    let (all, res) = apply_patch(&app, patch);
    if let Err(e) = res {
        eprintln!("settings: hotkey change refused and rolled back: {e}");
    }
    all
}

/// Save a patch, run the Rust-side reactions and broadcast `settings:changed`. When a `hotkey.*` key cannot be registered
/// (taken by another program, invalid) every `hotkey.*` key of the patch goes back to its old value, the previous bindings stay
/// registered and the second value is Err(text). `module.*` keys re-sync the hotkeys of that module (never fails the patch).
pub fn apply_patch(app: &tauri::AppHandle, mut patch: Cfg) -> (Cfg, Result<(), String>) {
    if let Some(v) = patch.get("size").and_then(|v| v.as_f64()) {
        patch.insert("size".into(), json!(v.clamp(80.0, 200.0).round()));
    }
    patch.remove("pro.active");
    let dropped = crate::pro::filter_patch(&mut patch, &merged(), crate::pro::active());
    if !dropped.is_empty() {
        eprintln!("settings: {dropped:?} need Pill Pro, not changed");
    }
    let old_keys: Vec<(String, Option<Value>)> = patch.keys().filter(|k| k.starts_with("hotkey.")).map(|k| (k.clone(), raw(k))).collect();
    {
        let mut m = lock();
        for (k, v) in &patch {
            m.insert(k.clone(), v.clone());
        }
        pill_ui_core::settings::overlap::fold(&mut m); // an imported 0.9.0 backup or an old profile may still carry the merged-away keys
        save(&m);
    }
    let mut res = Ok(());
    if !old_keys.is_empty() || patch.keys().any(|k| k.starts_with("module.")) {
        let strict: Vec<String> = old_keys.iter().filter_map(|(k, _)| k.strip_prefix("hotkey.").map(str::to_string)).collect();
        if let Err(e) = crate::hotkeys::reload(app, &strict) {
            if !old_keys.is_empty() {
                {
                    let mut m = lock();
                    for (k, v) in old_keys {
                        match v {
                            Some(v) => m.insert(k, v),
                            None => m.remove(&k),
                        };
                    }
                    save(&m);
                }
                let _ = crate::hotkeys::reload(app, &[]);
                res = Err(e);
            }
        }
    }
    crate::pill::on_settings(app, &patch);
    crate::ui::musicwidget::on_settings(app, &patch);
    crate::ui::host::energy::on_settings(&patch);
    crate::media::on_settings(&patch);
    crate::vdesk::on_settings(&patch);
    crate::focus::on_settings(&patch);
    crate::indicators::on_settings(&patch);
    crate::agent_bridge::on_settings(&patch);
    crate::lyrics::on_settings(&patch);
    let all = merged();
    let _ = bus::emit("settings:changed", &all);
    (all, res)
}

// ---------- profiles ("scenes"): named on/off states of the island modules and live events ----------
// Stored in the same settings.json under `profiles` {name: {key: bool}}. Only boolean module.* / live.* keys travel; network opt-ins
// (net.*, the mail and calendar-link feeds), secrets, paths and everything else are never read into a profile nor written by one.
const MAX_PROFILES: usize = 8;
const NAME_MAX: usize = 24;
const PROFILE_DENY: &[&str] = &["live.mail", "live.calendar", "module.weather", "module.phone"]; // the last two are merged away (`overlap::fold`)

fn profile_key(k: &str) -> bool {
    // `module.<id>` / `live.<id>` only: sub-settings such as live.calendar.path or live.obs.port are not toggles
    let id = k.strip_prefix("module.").or_else(|| k.strip_prefix("live."));
    id.is_some_and(|id| !id.contains('.')) && !PROFILE_DENY.contains(&k) && !crate::settings_backup::is_secret(k)
}

/// The profile-able part of a config: boolean toggles only.
fn profile_snapshot(cfg: &Cfg) -> Cfg {
    cfg.iter().filter(|(k, v)| profile_key(k) && v.is_boolean()).map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// What applying a stored profile writes. Re-filtered on every apply, so a hand-edited settings.json cannot smuggle other keys in.
fn profile_patch(profile: &Value) -> Cfg {
    profile.as_object().map(|o| profile_snapshot(o)).unwrap_or_default()
}

fn profile_name(raw: &str) -> Option<String> {
    let n: String = raw.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(NAME_MAX).collect();
    let n = n.trim().to_string();
    (!n.is_empty()).then_some(n)
}

/// Add or replace `name`; a ninth new profile is refused (replacing an existing one is always allowed).
fn profiles_put(profiles: &mut Cfg, name: &str, snap: Cfg) -> Result<(), &'static str> {
    if !profiles.contains_key(name) && profiles.len() >= MAX_PROFILES {
        return Err("full");
    }
    profiles.insert(name.to_string(), Value::Object(snap));
    Ok(())
}

fn stored_profiles() -> Cfg {
    match raw("profiles") {
        Some(Value::Object(o)) => o,
        _ => Cfg::new(),
    }
}

pub fn profile_save(app: tauri::AppHandle, name: String) -> Value {
    let Some(name) = profile_name(&name) else { return json!({ "ok": false, "error": "name" }) };
    let mut all = stored_profiles();
    if let Err(e) = profiles_put(&mut all, &name, profile_snapshot(&merged())) {
        return json!({ "ok": false, "error": e });
    }
    let _ = apply_patch(&app, Cfg::from_iter([("profiles".to_string(), Value::Object(all))]));
    json!({ "ok": true })
}

pub fn profile_apply(app: tauri::AppHandle, name: String) -> Value {
    let Some(p) = stored_profiles().get(&name).map(profile_patch) else { return json!({ "ok": false, "error": "missing" }) };
    let n = p.len();
    let _ = apply_patch(&app, p);
    json!({ "ok": true, "applied": n })
}

pub fn profile_delete(app: tauri::AppHandle, name: String) -> Value {
    let mut all = stored_profiles();
    all.remove(&name);
    let _ = apply_patch(&app, Cfg::from_iter([("profiles".to_string(), Value::Object(all))]));
    json!({ "ok": true })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merged_away_switches_never_travel_in_a_profile() {
        assert!(profile_key("module.notifs") && profile_key("module.chat"));
        assert!(!profile_key("module.weather") && !profile_key("module.phone"), "folded into net.weather / tabs.hidden (settings::overlap)");
    }

    #[test]
    fn first_run_wizard_gate() {
        let none = Cfg::new();
        let some = json!({ "theme": "dark", "lastTab": "home" }).as_object().unwrap().clone();
        let done = json!({ "firstRunDone": true }).as_object().unwrap().clone();
        let undone = json!({ "firstRunDone": false, "theme": "dark" }).as_object().unwrap().clone();
        assert_eq!(first_run_gate(false, &none), FirstRun::Show); // no file, nothing stored: a new install
        assert_eq!(first_run_gate(true, &none), FirstRun::MarkExisting); // an empty or corrupt file that was moved aside
        assert_eq!(first_run_gate(true, &some), FirstRun::MarkExisting); // an existing install without the flag (every older version)
        assert_eq!(first_run_gate(false, &some), FirstRun::MarkExisting);
        assert_eq!(first_run_gate(true, &undone), FirstRun::MarkExisting);
        assert_eq!(first_run_gate(true, &done), FirstRun::Done);
        assert_eq!(first_run_gate(false, &done), FirstRun::Done);
    }

    fn cfg() -> Cfg {
        let Value::Object(m) = json!({
            "module.chat": false, "module.media": true, "live.agents": false, "live.sysmon": true,
            "live.mail": true, "live.calendar": true, "live.calendar.path": "C:/x.ics", "live.obs.port": 4455,
            "net.ai": true, "net.weather": true, "ai.apiKeyEnc": "blob", "voice.key.groq": true, "module.tokenX": true,
            "hotkey.toggle": "Ctrl+Alt+I", "size": 100, "theme": "dark", "capture.folder": "C:/v", "history.mail": true
        }) else { unreachable!() };
        m
    }

    #[test]
    fn profile_snapshot_takes_only_plain_module_and_live_toggles() {
        let mut k: Vec<_> = profile_snapshot(&cfg()).keys().cloned().collect();
        k.sort();
        assert_eq!(k, ["live.agents", "live.sysmon", "module.chat", "module.media"]);
    }

    #[test]
    fn applying_a_profile_never_touches_excluded_keys() {
        // a hand-edited / tampered profile: only the allowed boolean keys survive
        let evil = json!({ "module.chat": true, "net.ai": false, "live.mail": false, "live.calendar": false, "hotkey.toggle": "X", "size": 1,
            "ai.apiKeyEnc": true, "live.calendar.path": true, "module.media": "no", "live.agents": true });
        let mut k: Vec<_> = profile_patch(&evil).keys().cloned().collect();
        k.sort();
        assert_eq!(k, ["live.agents", "module.chat"]);
        assert!(profile_patch(&json!("not an object")).is_empty());
    }

    #[test]
    fn save_then_apply_round_trips_the_toggles() {
        let snap = profile_snapshot(&cfg());
        let mut now = cfg();
        now.insert("module.chat".into(), json!(true));
        now.insert("live.agents".into(), json!(true));
        for (k, v) in profile_patch(&Value::Object(snap)) {
            now.insert(k, v);
        }
        assert_eq!((&now["module.chat"], &now["live.agents"]), (&json!(false), &json!(false)));
        assert_eq!((&now["net.ai"], &now["live.mail"], &now["size"]), (&json!(true), &json!(true), &json!(100)));
    }

    #[test]
    fn profile_count_is_capped_but_replacing_is_allowed() {
        let mut p = Cfg::new();
        for i in 0..MAX_PROFILES {
            assert!(profiles_put(&mut p, &format!("p{i}"), Cfg::new()).is_ok());
        }
        assert_eq!(profiles_put(&mut p, "extra", Cfg::new()), Err("full"));
        assert!(profiles_put(&mut p, "p3", profile_snapshot(&cfg())).is_ok());
        assert_eq!(p.len(), MAX_PROFILES);
    }

    #[test]
    fn profile_names_are_cleaned() {
        assert_eq!(profile_name("  Work
 "), Some("Work".into()));
        assert_eq!(profile_name("   "), None);
        assert_eq!(profile_name(&"x".repeat(60)).unwrap().chars().count(), NAME_MAX);
    }

    #[test]
    fn pet_defaults() {
        let d = super::defaults();
        assert_eq!(d["character"], "liquid");
        assert_eq!(d["pet"], "cat");
        assert_eq!(d["pet.side"], "right");
        assert_eq!(d["pet.size"], "m");
        assert_eq!((&d["history.keep"], &d["history.mail"], &d["module.notifs"]), (&serde_json::json!(true), &serde_json::json!(false), &serde_json::json!(true)));
    }
}
