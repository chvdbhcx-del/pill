//! Schema integrity and coverage tests of the whole settings module: structure, options, ranges, references, wording in both
//! languages, `set` -> `BackendCall` for every row, and the comparison with the Rust side (`settings.rs` defaults,
//! `settingswin.rs` hotkey table) which keeps users' settings.json working: no key renamed or invented.
use super::calls::BackendCall;
use super::hotkey;
use super::model::SettingsModel;
use super::schema::{schema, Action, Commit, Control, Dynamic, Row};
use super::search;
use super::tr::{Lang, Tr};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};

fn repr(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        o => o.to_string(),
    }
}

fn complete(t: Tr) -> bool {
    t.is_complete()
}

fn same_value(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => (x - y).abs() < 1e-9,
        _ => a == b,
    }
}

// ------------------------------------------------------------------------------------------------ structure

#[test]
fn ids_and_keys_are_unique() {
    let mut ids = HashSet::new();
    let mut keys = HashSet::new();
    for (p, r) in schema().all_rows() {
        assert!(ids.insert(r.id), "duplicate row id {} on {}", r.id, p.id);
        if r.is_stored() {
            assert!(keys.insert(r.key), "duplicate key {}", r.key);
            assert_eq!(r.id, r.key, "a stored row's id is its key");
            assert!(!r.key.contains(char::is_whitespace) && !r.key.is_empty());
        } else {
            assert!(r.id.contains('.'), "{}: ids of unstored rows are <page>.<name>", r.id);
        }
    }
    let mut pages = HashSet::new();
    for p in &schema().pages {
        assert!(pages.insert(p.id), "duplicate page {}", p.id);
    }
    assert_eq!(schema().pages.len(), 17);
}

#[test]
fn every_text_has_both_languages() {
    for p in &schema().pages {
        assert!(complete(p.title), "page {}", p.id);
        assert!(p.head.is_blank() || complete(p.head), "head {}", p.id);
        assert!(p.footnote.is_blank() || complete(p.footnote), "footnote {}", p.id);
        for g in &p.groups {
            assert!(g.title.is_blank() || complete(g.title), "group title on {}", p.id);
            assert!(g.footer.is_blank() || complete(g.footer), "group footer on {}", p.id);
            assert!(!g.rows.is_empty(), "empty group on {}", p.id);
            for r in &g.rows {
                assert!(complete(r.label), "label of {}", r.id);
                assert!(r.hint.is_blank() || complete(r.hint), "hint of {}", r.id);
                match &r.control {
                    Control::Segmented { options, .. } | Control::Select { options, .. } => {
                        for o in options {
                            assert!(complete(o.label), "option {:?} of {}", o.value, r.id);
                        }
                    }
                    Control::Button { label, .. } => assert!(complete(*label), "button of {}", r.id),
                    Control::Text { placeholder, .. } | Control::Lines { placeholder, .. } => assert!(placeholder.is_blank() || complete(*placeholder), "placeholder of {}", r.id),
                    _ => {}
                }
                for k in r.search_keywords {
                    assert!(!k.trim().is_empty() && *k == k.trim(), "keyword {k:?} of {}", r.id);
                }
            }
        }
    }
}

#[test]
fn options_are_unique_and_defaults_are_options() {
    for (_, r) in schema().all_rows() {
        let opts = match &r.control {
            Control::Segmented { options, .. } | Control::Select { options, .. } => options,
            _ => continue,
        };
        assert!(!opts.is_empty(), "{} has no options", r.id);
        let mut seen = HashSet::new();
        for o in opts {
            assert!(seen.insert(repr(&o.value)), "duplicate option {:?} in {}", o.value, r.id);
        }
        let dynamic = matches!(&r.control, Control::Segmented { dynamic, .. } | Control::Select { dynamic, .. } if *dynamic != super::schema::Dynamic::None);
        if !dynamic || r.is_stored() {
            assert!(seen.contains(&repr(&r.default)), "default {:?} of {} is not one of its options", r.default, r.id);
        }
    }
}

#[test]
fn ranges_and_steps_are_sane() {
    let mut sliders = 0;
    for (_, r) in schema().all_rows() {
        match &r.control {
            Control::Slider { min, max, step, .. } => {
                sliders += 1;
                assert!(min < max && *step > 0.0 && *step <= max - min, "{}", r.id);
                let steps = (max - min) / step;
                assert!((steps - steps.round()).abs() < 1e-9, "{}: the range is not a whole number of steps", r.id);
                let d = r.default.as_f64().unwrap_or_else(|| panic!("{} default is not a number", r.id));
                assert!(d >= *min && d <= *max, "{} default outside its range", r.id);
                let on_step = (d - min) / step;
                assert!((on_step - on_step.round()).abs() < 1e-9, "{} default is off its step", r.id);
            }
            Control::Number { min, max } => {
                assert!(min < max, "{}", r.id);
                let d = r.default.as_i64().unwrap_or_else(|| panic!("{} default is not an integer", r.id));
                assert!(d >= *min && d <= *max, "{}", r.id);
            }
            Control::Toggle => assert!(r.default.is_boolean(), "{} default must be a bool", r.id),
            Control::Time => assert!(super::model::valid_time(r.default.as_str().unwrap_or("")), "{}", r.id),
            Control::Weekdays => assert!(r.default.as_array().is_some_and(|a| a.len() == 7)),
            Control::Hotkey { action } => {
                assert_eq!(r.key, hotkey::key_of(action));
                assert!(hotkey::action(action).is_some(), "{action}");
            }
            _ => {}
        }
    }
    assert_eq!(sliders, 6, "size, opacityCol, opacityExp, offsetX, passThroughOpacity, media.widget.offset and no others");
}

#[test]
fn slider_ranges_match_the_web_window() {
    let sl = |id: &str| match &schema().row(id).unwrap().control {
        Control::Slider { min, max, step, .. } => (*min, *max, *step),
        c => panic!("{id}: {c:?}"),
    };
    assert_eq!(sl("size"), (80.0, 200.0, 5.0));
    assert_eq!(sl("opacityCol"), (0.0, 60.0, 5.0));
    assert_eq!(sl("opacityExp"), (0.0, 60.0, 5.0));
    assert_eq!(sl("offsetX"), (-50.0, 50.0, 1.0));
    assert_eq!(sl("passThroughOpacity"), (0.0, 80.0, 5.0));
}

#[test]
fn frame_rate_options_are_exactly_the_web_ones() {
    let opts = |id: &str| match &schema().row(id).unwrap().control {
        Control::Segmented { options, .. } => options.iter().map(|o| repr(&o.value)).collect::<Vec<_>>(),
        c => panic!("{c:?}"),
    };
    assert_eq!(opts("fps"), ["auto", "30", "60", "120", "144", "240"]);
    assert_eq!(opts("edgeIdleFps"), ["15", "30", "60"]);
    assert_eq!(schema().row("fps").unwrap().default, json!("auto"));
    assert_eq!(schema().row("edgeIdleFps").unwrap().default, json!(30));
    assert_eq!(opts("capture.fps"), ["30", "60"]);
    assert_eq!(opts("language"), ["auto", "ru", "en"]);
    assert_eq!(opts("theme"), ["dark", "light", "auto"]);
    assert_eq!(opts("shape"), ["notch", "capsule"]);
    assert_eq!(opts("musicPill"), ["title", "mini", "lyrics"]);
    assert_eq!(opts("sound.reminderTone"), ["chime", "bell", "beep"]);
    assert_eq!(opts("clipboard.maxItems"), ["50", "200", "500", "1000"]);
    assert_eq!(opts("clipboard.retentionDays"), ["7", "30", "90", "365"]);
    assert_eq!(opts("capture.format"), ["mp4", "gif"]);
    assert_eq!(opts("capture.encoder"), ["auto", "nvenc", "x264"]);
    assert_eq!(opts("capture.shotAction"), ["both", "copy", "save"]);
    assert_eq!(opts("weather.units"), ["metric", "imperial"]);
    assert_eq!(opts("voice.mode"), ["toggle", "hold"]);
    assert_eq!(opts("voice.language"), ["auto", "ru", "en"]);
    assert_eq!(opts("pet.side"), ["left", "right"]);
    assert_eq!(opts("pet.size"), ["s", "m", "l", "xl"]);
    assert_eq!(opts("clock24"), ["false", "true"]);
}

#[test]
fn conditions_reference_existing_keys_and_rows_stay_reachable() {
    let sc = schema();
    for (_, r) in sc.all_rows() {
        let mut keys = Vec::new();
        r.visible_if.keys(&mut keys);
        r.enabled_if.keys(&mut keys);
        for k in keys {
            let target = sc.row_for_key(k).unwrap_or_else(|| panic!("{}: condition on unknown key {k}", r.id));
            assert_ne!(target.id, r.id, "{} depends on itself", r.id);
            assert!(matches!(target.default, Value::Bool(_) | Value::String(_)), "{k}: conditions use bool or string keys");
        }
    }
    // with the defaults no row is hidden except the ones whose condition is false on purpose
    let m = SettingsModel::new("en");
    let hidden: Vec<&str> = sc.all_rows().filter(|(_, r)| !m.row_state(r).visible).map(|(_, r)| r.id).collect();
    assert!(hidden.is_empty(), "rows hidden by default: {hidden:?}");
}

#[test]
fn custom_widgets_and_actions_are_a_closed_vocabulary() {
    // the renderer must implement exactly these; adding one means adding it here and to the renderer
    let known: BTreeSet<&str> = [
        "character.reactions", "general.backup", "hotkeys.launcher", "modules.home", "modules.profiles", "modules.tabs", "search.everything", "ai.providers", "aisetup.intro", "aisetup.whisper", "aisetup.chat",
        "voice.providers", "weather.city", "updates.whatsnew", "phone.link", "phone.devices", "phone.apps", "pcs.link", "pcs.devices", "energy.cost", "look.share",
    ]
    .into_iter()
    .collect();
    let mut used = BTreeSet::new();
    let mut actions = BTreeSet::new();
    for (_, r) in schema().all_rows() {
        match &r.control {
            Control::Custom(c) => {
                used.insert(*c);
            }
            Control::Button { action, .. } => {
                actions.insert(format!("{action:?}"));
            }
            Control::Text { commit: Commit::Backend(a), .. } => {
                actions.insert(format!("{a:?}"));
            }
            _ => {}
        }
    }
    assert_eq!(used, known);
    for a in ["RunWizard", "ReportProblem", "ReportIssue", "ClipWipe", "WeatherRefresh", "PlaySignal", "AgentsSnippets", "AiList", "AiTest", "UpdateCheck", "VoiceTestMic", "MailTest", "NotifAllow", "AiSetupLater"] {
        assert!(actions.contains(a), "{a} is no longer used");
    }
}

#[test]
fn secrets_and_buttons_never_own_a_settings_key() {
    for (_, r) in schema().all_rows() {
        match &r.control {
            Control::Text { secret: true, commit, kind, .. } => {
                assert!(!r.is_stored(), "{}: a secret field must not write settings.json", r.id);
                assert!(matches!(commit, Commit::Backend(_)) && *kind == super::schema::TextKind::Secret);
            }
            Control::Text { secret: false, commit, .. } => assert!(matches!(commit, Commit::Settings) && r.is_stored(), "{}", r.id),
            Control::Button { .. } => assert!(!r.is_stored() || r.key == "aiSetupDone", "{}", r.id),
            Control::BackendToggle(_) => assert!(!r.is_stored(), "{}", r.id),
            _ => {}
        }
        assert!(!super::schema::schema().row(r.id).is_none());
        let lower = r.key.to_ascii_lowercase();
        assert!(!lower.ends_with("enc") && !lower.contains("password") && !lower.contains("apikey"), "{} looks like a secret key", r.key);
    }
}

#[test]
fn icons_and_nav_cover_every_page() {
    for p in &schema().pages {
        assert!(super::nav::ICONS.contains(&p.icon), "{}", p.id);
    }
}

#[test]
fn no_row_needs_a_restart() {
    // the backend applies every patch at once; the only exception is the GPU switch (the renderer is chosen once, at start)
    let restart: Vec<&str> = schema().all_rows().filter(|(_, r)| r.restart_needed).map(|(_, r)| r.id).collect();
    assert_eq!(restart, ["ui.gpu"]);
    let hint = schema().row("ui.gpu").unwrap().hint;
    assert!(hint.get(Lang::En).contains("restarts") && hint.get(Lang::Ru).contains("перезапуска"), "the hint tells when it applies");
}

// ------------------------------------------------------------------------------------------------ the re-layout lost nothing

// The settings.json keys of the 16-page schema this one replaced (a snapshot: none may be renamed, dropped or added by a re-layout).
const OLD_KEYS: [&str; 196] = [
    "shape", "theme", "island.color", "size",
    "monitor", "character", "character.liquid", "pet",
    "pet.side", "pet.size", "pet.keepDuringMusic", "showTime",
    "showDate", "showWxIcon", "showTemp", "showSeconds",
    "clock24", "showBattery", "island.colorCustom", "opacityCol",
    "opacityExp", "offsetX", "underTaskbar", "reduceMotion",
    "fps", "edgeIdleFps", "ui.gpu", "language",
    "hideInFullscreen", "fullscreenPeek", "autoHide", "quiet.on",
    "quiet.from", "quiet.to", "quiet.days", "search.engine",
    "search.customUrl", "fullscreenPeekEdge", "autoHideKeepDesktop", "hideInApps",
    "showInApps", "passThrough", "passThroughOpacity", "showInCapture",
    "everything.autostart", "hotkey.toggle", "hotkey.command", "hotkey.chat",
    "hotkey.voice", "hotkey.clipboard", "hotkey.pastePlain", "hotkey.mic",
    "hotkey.record", "hotkey.shotArea", "hotkey.shotFull", "hotkey.ocr",
    "hotkey.pipette", "hotkey.qr", "hotkey.uninstall", "hotkey.passThrough",
    "hotkey.theme", "hotkey.musicView", "hotkey.vpn", "module.media",
    "module.shelf", "module.launcher", "module.fileSearch", "module.clipboard",
    "module.text", "module.chat", "module.note", "module.weather",
    "module.controls", "module.phone", "module.notifs", "module.vpn",
    "net.weather", "weather.city", "weather.units", "vpn.own.name",
    "vpn.own.connect", "vpn.own.disconnect", "vpn.admin", "live.volume",
    "live.music", "live.micCam", "live.recording", "live.obs",
    "live.downloads", "live.dlDone", "live.steam", "live.usb",
    "live.battery", "live.sysmon", "live.keyboardLayout", "live.virtualDesktopFlash",
    "live.copy", "live.shelf", "live.notifications", "live.reminders",
    "live.phone", "live.calendar", "live.calendar.path", "live.mail",
    "mail.host", "mail.port", "mail.user", "mail.mailbox",
    "live.agents", "agents.answerFromIsland", "cards.duration", "history.keep",
    "history.mail", "live.downloadRing", "live.dlIgnoreExt", "live.keyboardLayoutAlways",
    "live.virtualDesktop", "live.obs.port", "clipboard.maxItems", "clipboard.retentionDays",
    "clipboard.skipSecrets", "capture.shotAction", "capture.annotate", "capture.folder",
    "capture.format", "capture.fps", "capture.recordSystemAudio", "capture.recordMic",
    "capture.videoFolder", "clipClickPaste", "clipboard.denyList", "clipboard.maxImageMb",
    "capture.encoder", "capture.revealAfterSave", "sound.volumeDevice", "sound.micDevice",
    "audio.volumeTarget", "musicPill", "audio.reactive", "music.lyrics",
    "home.player", "home.lyrics", "sound.reminders", "sound.reminderTone",
    "voice.enabled", "voice.provider", "voice.language", "voice.mode",
    "voice.paste", "audio.perApp", "media.legacyPlayers", "timer.sound",
    "timer.soundFile", "voice.endpoint", "voice.model", "voice.autostop",
    "phone.enabled", "phone.clipboard", "phone.clipToPhone", "phone.clipFromPhone",
    "phone.downloadDir", "phone.autoAccept", "phone.relay", "phone.maxFileMB",
    "phone.apkUrl", "phone.relayUrl", "phone.relayMaxFileMB", "net.ai", "pc.enabled",
    "ai.provider", "ai.baseUrl", "ai.model", "aiSetupDone",
    "updateAuto", "whatsNew",
    // added with the live preview panel and with the bottom edge (the only keys since the re-layout)
    "live.local", "settings.preview", "edge.position", "edge.align", "edge.monitor", "media.widget", "media.widget.edge", "media.widget.align", "media.widget.offset",
    // Power (ui/host/energy.rs)
    "energy.saver", "energy.battery", "energy.pauseLocked", "energy.pauseDisplayOff", "energy.pauseRdp",
    // keyboard-first use and accessibility: the keyboard-mode hotkey, high contrast, the command bar shortcuts
    "hotkey.keys", "a11y.contrast", "command.shortcuts",
    // Windows Focus Assist and the small system indicators (opt-in)
    "notify.respectFocus", "live.capsLock", "live.numLock", "live.btBattery",
];

// The ids of the rows that write no key (buttons, backend toggles, widgets) in that schema.
const OLD_UNSTORED: [&str; 44] = [
    "character.reactions", "general.autostart", "behavior.hideAddActive",
    "behavior.showAddActive", "search.everything", "general.backup",
    "general.wizard", "hotkeys.launcher", "modules.profiles",
    "weather.refresh", "modules.tabs", "modules.home",
    "live.notifications.allow", "mail.password", "live.mail.test", "live.local.test",
    "live.agents.snippets", "live.obs.password", "clipboard.private",
    "clipboard.wipe", "sound.play", "voice.key",
    "voice.test-mic", "voice.test-service", "phone.link", "pro.key", "pro.buy",
    "phone.devices", "phone.apps", "pcs.link", "pcs.devices", "ai.key",
    "ai.list", "ai.test", "aisetup.intro",
    "aisetup.whisper", "aisetup.cloud-voice", "aisetup.chat",
    "updates.check", "updates.whatsnew", "updates.report", "energy.cost", "updates.issue", "look.share",
];

/// Switches that said the same thing twice and are ONE switch now (`overlap::fold` migrates the old keys; see its table): no row any more, but
/// the key stays in `OLD_KEYS` (what 0.9.0 wrote) and in `settings.rs` defaults, so an old file still loads and the backend still reads it.
const MERGED: [&str; 3] = ["module.weather", "module.phone", "history.keep"];

/// Ids of rows that are gone on purpose (and why): "Set up a cloud AI" only jumped to the assistant section that now stands right above it,
/// and "Choose service and key" (voice) only jumped to the recognition-service chips that now stand in the same Voice to text section.
/// Both were buttons without a key, so no setting is lost.
const DROPPED: [&str; 2] = ["aisetup.cloud-chat", "aisetup.cloud-voice"];

/// Rows whose label and/or hint were reworded because their neighbours (the overlapping switches of one feature) made the old words
/// ambiguous, or because the page they pointed to changed. Their key, control, default and gating are still held to the old ones.
const RELABELED: [&str; 6] = ["live.shelf", "phone.enabled", "live.phone", "module.notifs", "aisetup.intro", "aiSetupDone"];

#[test]
fn no_key_changed_and_every_old_row_is_on_exactly_one_new_page() {
    // the keys: the snapshot above is the whole set, nothing renamed, nothing dropped, nothing invented
    let now: BTreeSet<&str> = schema().all_rows().filter(|(_, r)| r.is_stored()).map(|(_, r)| r.key).collect();
    let old: BTreeSet<&str> = OLD_KEYS.iter().copied().filter(|k| !MERGED.contains(k)).collect();
    assert_eq!(old.len() + MERGED.len(), OLD_KEYS.len(), "the snapshot has no duplicates and holds every merged key");
    assert_eq!(now.difference(&old).collect::<Vec<_>>(), Vec::<&&str>::new(), "keys that were not there before");
    assert_eq!(old.difference(&now).collect::<Vec<_>>(), Vec::<&&str>::new(), "keys that are gone");
    // the rows without a key: the same set, minus the dropped ones
    let now_unstored: BTreeSet<&str> = schema().all_rows().filter(|(_, r)| !r.is_stored()).map(|(_, r)| r.id).collect();
    let old_unstored: BTreeSet<&str> = OLD_UNSTORED.iter().copied().filter(|i| !DROPPED.contains(i)).collect();
    assert_eq!(now_unstored, old_unstored);
    // exactly one place each (a row stands in one page, one section)
    let mut seen = BTreeSet::new();
    for p in &schema().pages {
        for (gi, g) in p.groups.iter().enumerate() {
            for r in &g.rows {
                assert!(seen.insert(r.id), "{} stands twice (page {} section {gi})", r.id, p.id);
            }
        }
    }
    // and each is the very row it was: label, hint, control, default, gating (only the search keywords grew)
    let old_pages = super::pages::old_pages_for_tests();
    let mut checked = 0;
    for op in &old_pages {
        for o in op.rows() {
            if DROPPED.contains(&o.id) || MERGED.contains(&o.id) {
                assert!(schema().row(o.id).is_none(), "{} was dropped", o.id);
                continue;
            }
            let n = schema().row(o.id).unwrap_or_else(|| panic!("{} (page {}) is gone", o.id, op.id));
            if RELABELED.contains(&o.id) {
                assert_eq!((n.id, n.key), (o.id, o.key), "{}", o.id);
                assert!(n.label != o.label || n.hint != o.hint, "{} is listed as reworded but is not", o.id);
                assert!(!n.label.is_blank() && complete(n.label) && (n.hint.is_blank() || complete(n.hint)), "{} keeps both languages", o.id);
            } else {
                assert_eq!((n.id, n.key, n.label, n.hint), (o.id, o.key, o.label, o.hint), "{}", o.id);
            }
            assert_eq!((&n.control, &n.default, &n.visible_if, &n.enabled_if, n.restart_needed, n.status, n.block), (&o.control, &o.default, &o.visible_if, &o.enabled_if, o.restart_needed, o.status, o.block), "{}", o.id);
            assert!(o.search_keywords.iter().all(|k| n.search_keywords.contains(k)), "{} keeps its keywords", o.id);
            checked += 1;
        }
    }
    assert_eq!(checked, schema().all_rows().count());
}

#[test]
fn the_advanced_groups_are_a_titled_trailing_run() {
    let mut with = 0;
    for p in &schema().pages {
        let flags: Vec<bool> = p.groups.iter().map(|g| g.advanced).collect();
        if let Some(i) = flags.iter().position(|a| *a) {
            with += 1;
            assert!(flags[i..].iter().all(|a| *a), "{}: the advanced groups come last, one run: {flags:?}", p.id);
            assert!(i >= 1, "{}: something stays outside the section", p.id);
            for g in &p.groups[i..] {
                assert!(!g.title.is_blank(), "{}: the closed header lists the section names, so each has one", p.id);
                assert!(g.rows.iter().all(|r| !matches!(r.control, Control::PetsPicker | Control::CharacterPicker)), "{}: pickers stay in view", p.id);
            }
        }
    }
    assert!(with >= 8, "{with} pages keep rare rows behind the section");
    // the texts of the header exist in both languages
    assert!(complete(super::schema::ADVANCED) && complete(super::schema::ADVANCED_HINT));
    // the section is a view state only: no row, key or default stands for it, so nothing can be stored or exported
    assert!(schema().all_rows().all(|(_, r)| !r.key.to_lowercase().contains("advanced")));
}

#[test]
fn first_choice_rows_stand_outside_the_section_and_technical_ones_inside() {
    let in_advanced = |id: &str| {
        let p = schema().page_of(id).unwrap_or_else(|| panic!("no row {id}"));
        p.groups.iter().find(|g| g.rows.iter().any(|r| r.id == id)).unwrap().advanced
    };
    for id in ["quiet.on", "language", "hotkey.toggle", "module.chat", "live.volume", "clipboard.maxItems", "sound.volumeDevice", "phone.enabled", "net.ai", "updates.check", "shape"] {
        assert!(!in_advanced(id), "{id} is a first-choice row");
    }
    for id in ["capture.encoder", "phone.relayUrl", "voice.endpoint", "vpn.own.connect", "live.obs.port", "fullscreenPeekEdge", "hotkey.uninstall", "timer.soundFile"] {
        assert!(in_advanced(id), "{id} is technical");
    }
    // every page is short: the part that is in view has eighteen rows at most (the biggest page of the old schema had 38)
    for p in &schema().pages {
        let main: usize = p.groups.iter().filter(|g| !g.advanced).map(|g| g.rows.len()).sum();
        assert!(main <= 18, "{}: {main} rows in view", p.id);
        let sections = p.groups.iter().filter(|g| !g.advanced).count();
        // a page with several sections names each of them; a one-section page is named by its heading
        assert!(p.groups.iter().filter(|g| !g.advanced).skip(1).all(|g| !g.title.is_blank() || g.rows.len() == 1), "{}: unnamed sections ({sections})", p.id);
    }
}

// ------------------------------------------------------------------------------------------------ one section per feature

/// (feature, page, the ids that stand together in ONE section, switch first). Advanced parts of a feature are in `ADVANCED_PARTS`.
const FEATURES: [(&str, &str, &[&str]); 21] = [
    ("Weather", "weather", &["net.weather", "weather.city", "weather.units", "weather.refresh", "showWxIcon", "showTemp"]),
    ("Notes and timer", "tools", &["module.note", "live.reminders", "sound.reminders", "sound.reminderTone", "sound.play"]),
    ("File shelf", "tools", &["module.shelf", "live.shelf"]),
    ("System controls", "tools", &["module.controls", "live.sysmon"]),
    ("Media player", "media", &["module.media", "live.music", "musicPill", "audio.reactive", "music.lyrics", "home.player", "home.lyrics"]),
    ("Volume and microphone", "media", &["live.volume", "sound.volumeDevice", "audio.volumeTarget", "sound.micDevice", "live.micCam"]),
    ("Voice to text", "voice", &["voice.enabled", "voice.mode", "voice.language", "voice.paste", "voice.provider", "voice.key", "aisetup.whisper", "voice.test-mic", "voice.test-service"]),
    ("Clipboard history", "clipboard", &["module.clipboard", "live.copy", "clipboard.maxItems", "clipboard.retentionDays", "clipboard.private", "clipboard.skipSecrets", "clipboard.wipe"]),
    ("Screen recording", "capture", &["live.recording", "capture.format", "capture.fps", "capture.recordSystemAudio", "capture.recordMic", "capture.videoFolder"]),
    ("Phone link", "phone", &["phone.enabled", "live.phone", "phone.link", "phone.devices"]),
    ("AI assistant and chat", "ai", &["net.ai", "module.chat", "ai.provider", "ai.key", "ai.baseUrl", "ai.model", "ai.list", "ai.test"]),
    ("AI agents", "ai", &["live.agents", "live.agents.snippets", "agents.answerFromIsland"]),
    ("Notifications", "notifications", &["module.notifs", "live.notifications", "live.notifications.allow"]),
    ("Downloads", "notifications", &["live.downloads", "live.dlDone", "live.steam"]),
    ("Battery", "notifications", &["live.battery", "showBattery"]),
    ("Keyboard layout", "notifications", &["live.keyboardLayout", "live.keyboardLayoutAlways"]),
    ("Virtual desktops", "notifications", &["live.virtualDesktopFlash", "live.virtualDesktop"]),
    ("Calendar", "calendar", &["live.calendar", "live.calendar.path"]),
    ("Mail", "calendar", &["live.mail", "mail.host", "mail.port", "mail.user", "mail.mailbox", "mail.password", "live.mail.test"]),
    ("Command bar search", "general", &["module.fileSearch", "search.engine", "search.customUrl"]),
    ("Hiding the pill", "general", &["hideInFullscreen", "fullscreenPeek", "autoHide"]),
];

/// The rare rows of a feature: they stand together in one `.adv()` section of the same page as the feature.
const ADVANCED_PARTS: [(&str, &str, &[&str]); 11] = [
    ("Notes and timer", "tools", &["timer.sound", "timer.soundFile"]),
    ("VPN", "tools", &["vpn.own.name", "vpn.own.connect", "vpn.own.disconnect", "vpn.admin"]),
    ("Media player", "media", &["audio.perApp", "media.legacyPlayers"]),
    ("Voice to text", "voice", &["voice.endpoint", "voice.model", "voice.autostop"]),
    ("Clipboard history", "clipboard", &["clipClickPaste", "clipboard.denyList", "clipboard.maxImageMb"]),
    ("Screen recording", "capture", &["capture.encoder"]),
    ("Screenshots", "capture", &["capture.revealAfterSave", "showInCapture"]),
    ("Notifications", "notifications", &["cards.duration", "history.mail"]),
    ("Downloads", "notifications", &["live.downloadRing", "live.dlIgnoreExt"]),
    ("OBS", "calendar", &["live.obs.port", "live.obs.password"]),
    ("Phone files", "phone", &["phone.maxFileMB", "phone.apkUrl"]),
];

#[test]
fn every_feature_is_one_section_with_its_switch_first() {
    let section_of = |id: &str| {
        let p = schema().page_of(id).unwrap_or_else(|| panic!("no row {id}"));
        let g = p.groups.iter().find(|g| g.rows.iter().any(|r| r.id == id)).unwrap();
        (p.id, g)
    };
    for (name, page, ids) in FEATURES {
        let (_, g) = section_of(ids[0]);
        assert!(!g.advanced, "{name}: the switch is in view");
        assert_eq!(g.rows.iter().map(|r| r.id).collect::<Vec<_>>(), ids, "{name}: one section, in this order");
        assert_eq!(section_of(ids[0]).0, page, "{name} stands on {page}");
        assert!(complete(schema().page(page).unwrap().title), "{name}: the page is named");
    }
    for (name, page, ids) in ADVANCED_PARTS {
        let (pg, g) = section_of(ids[0]);
        assert!(g.advanced && pg == page, "{name}: the rare rows are in the Advanced part of {page}");
        for id in ids {
            assert!(g.rows.iter().any(|r| r.id == *id), "{name}: {id} is in the same advanced section");
        }
    }
    // the two groups of switches that still overlap (different things: the link and its cards, the shelf and its badge) are told apart by words;
    // the ones that said the same thing twice are one switch (`MERGED`, `overlap::fold`)
    for (a, b) in [("phone.enabled", "live.phone"), ("module.shelf", "live.shelf")] {
        let (ra, rb) = (schema().row(a).unwrap(), schema().row(b).unwrap());
        assert!(ra.label != rb.label && ra.key != rb.key, "{a} and {b} are two switches with two names");
    }
}

#[test]
fn the_feature_name_finds_every_row_of_the_feature() {
    for lang in Lang::ALL {
        let idx = search::build_index(lang);
        for (q, ids) in [("weather", &["weather.units", "showTemp", "net.weather"][..]), ("погода", &["weather.city", "net.weather"]), ("media player", &["musicPill", "live.music"]), ("battery", &["showBattery"])] {
            let hits = search::search(&idx, q, 300);
            for id in ids {
                assert!(hits.iter().any(|e| e.row_id == *id), "{q:?} ({lang:?}) finds {id}");
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------ search over the new layout

#[test]
fn search_finds_rows_inside_the_advanced_sections_on_the_page_that_holds_them() {
    for lang in Lang::ALL {
        let idx = search::build_index(lang);
        for p in &schema().pages {
            for g in p.advanced_groups() {
                for r in &g.rows {
                    let e = idx.iter().find(|e| e.row_id == r.id).unwrap_or_else(|| panic!("{} is not searchable", r.id));
                    assert_eq!(e.page, p.id, "{}", r.id);
                }
            }
        }
    }
    // picking such a hit goes to its page and row (the window then opens the section)
    let mut m = SettingsModel::new("en-US");
    m.begin(Map::new(), None);
    assert!(matches!(m.search_input("video encoder"), search::SearchStep::Paint { .. }));
    match m.search_key(search::SearchKey::Enter) {
        search::SearchStep::Go(t) => assert_eq!((t.page.as_str(), t.row_id.as_str(), t.row), ("capture", "capture.encoder", true)),
        s => panic!("{s:?}"),
    }
}

#[test]
fn the_old_page_names_still_find_their_rows() {
    // (an old page name, in either language) -> a row that is on `page` now
    let cases = [
        ("behavior", "general", "hideInFullscreen"),
        ("Поведение", "general", "quiet.on"),
        ("character", "edge", "pet.size"),
        ("Персонаж", "edge", "character.liquid"),
        ("weather", "weather", "weather.city"),
        ("voice", "voice", "voice.enabled"),
        ("Голос в текст", "voice", "voice.provider"),
        ("aisetup", "voice", "aisetup.whisper"),
        ("aisetup", "ai", "aisetup.chat"),
        ("Установка ИИ", "ai", "aisetup.chat"),
        ("search", "general", "search.engine"),
        ("Поиск файлов", "general", "everything.autostart"),
        ("Живые события", "notifications", "live.steam"),
        ("live events", "notifications", "live.usb"),
        ("sound", "media", "sound.micDevice"),
        ("modules", "tabs", "modules.tabs"),
        ("appearance", "look", "island.colorCustom"),
        ("general", "general", "general.autostart"),
        ("hotkeys", "hotkeys", "hotkey.qr"),
        // the names of the 38 one-function pages are the titles of the sections now
        ("Clock and date", "look", "showTime"),
        ("Pet", "edge", "pet.side"),
        ("Voice to text", "voice", "voice.mode"),
        ("Screen recording", "capture", "capture.fps"),
        ("Launcher", "tools", "module.launcher"),
        ("USB drives", "notifications", "live.usb"),
        ("Mail", "calendar", "mail.host"),
        ("OBS", "calendar", "live.obs"),
        ("AI agents", "ai", "live.agents"),
    ];
    for (q, page, row) in cases {
        for lang in Lang::ALL {
            let idx = search::build_index(lang);
            let hits = search::search(&idx, q, 300);
            assert!(hits.iter().any(|e| e.page == page && e.row_id == row), "{q:?} ({lang:?}) finds {row} on {page}");
        }
    }
}

// ------------------------------------------------------------------------------------------------ the screen edge

#[test]
fn the_screen_edge_row_is_a_three_way_choice_that_defaults_to_the_top() {
    let r = schema().row("edge.position").expect("the row exists");
    assert_eq!(r.key, "edge.position");
    assert_eq!(r.default, json!("top"));
    match &r.control {
        Control::Segmented { options, dynamic } => {
            let vals: Vec<_> = options.iter().map(|o| o.value.clone()).collect();
            assert_eq!(vals, [json!("top"), json!("bottom"), json!("taskbar")]);
            assert!(*dynamic == Dynamic::None, "a fixed choice: the preview island may hear it");
            for o in options {
                assert!(complete(o.label), "both languages: {:?}", o.value);
            }
        }
        c => panic!("a segmented choice, not {c:?}"),
    }
    assert!(complete(r.label) && complete(r.hint));
    // it stands in the Look page next to the monitor, and the taskbar switch tells what it does at either edge
    let (page, _) = schema().all_rows().find(|(_, r)| r.id == "edge.position").unwrap();
    assert_eq!(page.id, "look");
    let under = schema().row("underTaskbar").unwrap();
    let hint = under.hint.get(Lang::En);
    assert!(hint.contains("bottom") && hint.contains("above"), "{hint}");
    assert!(under.hint.get(Lang::Ru).contains("над"), "{}", under.hint.get(Lang::Ru));
    // the side along that edge: three values, the middle by default, only meaningful at the bottom
    let a = schema().row("edge.align").expect("the side row exists");
    assert_eq!((a.key, &a.default), ("edge.align", &json!("center")));
    match &a.control {
        Control::Segmented { options, .. } => assert_eq!(options.iter().map(|o| o.value.clone()).collect::<Vec<_>>(), [json!("center"), json!("left"), json!("right")]),
        c => panic!("a segmented choice, not {c:?}"),
    }
    assert!(complete(a.label) && complete(a.hint));
    assert_eq!(a.enabled_if, super::schema::Cond::Ne("edge.position", json!("top")), "it applies to the bottom edge and to the taskbar");
    let off = schema().row("offsetX").unwrap();
    assert!(off.hint.get(Lang::En).contains("corner"), "the offset says it is not used in a corner");
    // the taskbar row is named in both languages and the keep-clear switch is greyed out in the bar
    let edge = schema().row("edge.position").unwrap();
    assert!(edge.hint.get(Lang::En).contains("taskbar") && edge.hint.get(Lang::Ru).contains("панел"));
    assert_eq!(under.enabled_if, super::schema::Cond::Ne("edge.position", json!("taskbar")), "a pill inside the bar has nothing to keep clear of");
    // the model takes the two values and refuses anything else
    let mut m = SettingsModel::new("en-US");
    assert_eq!(m.get("edge.position"), json!("top"));
    assert_eq!(m.set("edge.position", json!("bottom")), vec![super::calls::BackendCall::put("edge.position", json!("bottom"))]);
    assert_eq!(m.get("edge.position"), json!("bottom"));
    assert!(m.try_set("edge.position", json!("left")).is_err(), "only top, bottom and the taskbar");
    assert_eq!(m.get("edge.align"), json!("center"));
    // the taskbar puts a never-chosen side to the left (beside Start), and keeps a side that was chosen
    let calls = m.set("edge.position", json!("taskbar"));
    assert_eq!(m.get("edge.position"), json!("taskbar"));
    assert_eq!(m.get("edge.align"), json!("left"));
    match &calls[0] {
        super::calls::BackendCall::SettingsSet { patch } => assert_eq!((patch.get("edge.position"), patch.get("edge.align")), (Some(&json!("taskbar")), Some(&json!("left")))),
        c => panic!("{c:?}"),
    }
    assert!(m.try_set("edge.align", json!("right")).is_ok());
    m.set("edge.position", json!("bottom"));
    m.set("edge.position", json!("taskbar"));
    assert_eq!(m.get("edge.align"), json!("right"), "a chosen side stays");
    m.set("edge.position", json!("bottom"));
    assert!(m.try_set("edge.align", json!("left")).is_ok() && m.try_set("edge.align", json!("up")).is_err());
    // it is found by search in both languages
    for (q, lang) in [("bottom", Lang::En), ("снизу", Lang::Ru), ("edge", Lang::En)] {
        let idx = search::build_index(lang);
        assert!(search::search(&idx, q, 300).iter().any(|e| e.row_id == "edge.position"), "{q:?} finds the row");
    }
}

#[test]
fn the_music_widget_rows_default_to_off_and_to_the_bottom_left_corner() {
    let get = |k: &str| schema().row(k).unwrap_or_else(|| panic!("{k} has a row"));
    let w = get("media.widget");
    assert_eq!((&w.control, &w.default), (&Control::Toggle, &json!(false)), "off by default: nothing changes for anybody");
    let e = get("media.widget.edge");
    assert_eq!(e.default, json!("bottom"));
    let a = get("media.widget.align");
    assert_eq!(a.default, json!("left"));
    let opts = |r: &Row| match &r.control {
        Control::Segmented { options, .. } => options.iter().map(|o| o.value.clone()).collect::<Vec<_>>(),
        c => panic!("a segmented choice, not {c:?}"),
    };
    assert_eq!(opts(e), [json!("top"), json!("bottom"), json!("taskbar")]);
    assert_eq!(opts(a), [json!("left"), json!("center"), json!("right")]);
    let off = get("media.widget.offset");
    assert!(matches!(off.control, Control::Slider { min, max, .. } if min == -50.0 && max == 50.0) && off.default == json!(0));
    for r in [w, e, a, off] {
        assert!(complete(r.label) && complete(r.hint), "{}", r.id);
        assert!(!r.restart_needed, "{} applies live", r.id);
    }
    // the placement rows wait for the switch, the offset also for the middle position
    assert_eq!(e.enabled_if, super::schema::Cond::On("media.widget"));
    let at = |align: &str, on: bool| {
        let get = |k: &str| match k {
            "media.widget" => json!(on),
            "media.widget.align" => json!(align),
            _ => json!(null),
        };
        off.enabled_if.eval(&get)
    };
    assert!(at("center", true) && !at("left", true) && !at("center", false));
    // they stand on the "Media and sound" page, in their own section, and the model takes the values
    let (page, _) = schema().all_rows().find(|(_, r)| r.id == "media.widget").unwrap();
    assert_eq!(page.id, "media");
    let mut m = SettingsModel::new("en-US");
    assert_eq!((m.get("media.widget"), m.get("media.widget.edge"), m.get("media.widget.align")), (json!(false), json!("bottom"), json!("left")));
    assert!(m.try_set("media.widget.edge", json!("left")).is_err() && m.try_set("media.widget.align", json!("up")).is_err());
    assert!(m.try_set("media.widget.edge", json!("top")).is_ok() && m.try_set("media.widget.offset", json!(-20)).is_ok());
    assert!(m.try_set("media.widget.edge", json!("taskbar")).is_ok(), "the widget can stand inside the taskbar like the pill");
    assert!(e.hint.get(Lang::En).contains("taskbar") && e.hint.get(Lang::Ru).contains("панел"), "the hint says what the taskbar choice does");
    for (q, lang) in [("taskbar", Lang::En), ("панели задач", Lang::Ru)] {
        let idx = search::build_index(lang);
        assert!(search::search(&idx, q, 300).iter().any(|r| r.row_id == "media.widget.edge"), "{q:?} finds the widget edge row");
    }
    // found by search in both languages
    for (q, lang) in [("widget", Lang::En), ("виджет", Lang::Ru), ("player widget", Lang::En)] {
        let idx = search::build_index(lang);
        assert!(search::search(&idx, q, 300).iter().any(|e| e.row_id == "media.widget"), "{q:?} finds the switch");
    }
}

// ------------------------------------------------------------------------------------------------ rows per page

#[test]
fn rows_per_page() {
    let counts: BTreeMap<&str, usize> = schema().pages.iter().map(|p| (p.id, p.rows().count())).collect();
    eprintln!("rows per page: {counts:?}");
    // the 211 rows of the old 16 pages, minus the two dropped as duplicates (the two "cloud" buttons that only jumped to a section next to them) and the three switches merged into another (`MERGED`), plus the live-preview switch, the screen-edge choices (edge, side and follow-the-active-window) and the four rows of the music widget, plus the two Pill Pro rows (key, buy) on the edge page
    let expect = [
        ("look", 20), ("edge", 9), ("tabs", 3),
        ("weather", 6), ("media", 18), ("voice", 12), ("clipboard", 10), ("capture", 12), ("tools", 18),
        ("notifications", 20), ("calendar", 14),
        ("phone", 18), ("ai", 14),
        ("general", 26), ("performance", 9), ("hotkeys", 21), ("updates", 6),
    ];
    for (id, n) in expect {
        assert_eq!(counts[id], n, "row count of {id}");
    }
    assert_eq!(schema().all_rows().count(), expect.iter().map(|e| e.1).sum::<usize>());
}

#[test]
fn no_page_is_longer_than_the_cap_and_look_is_short_again() {
    for p in &schema().pages {
        assert!(p.rows().count() <= super::nav::MOST_ROWS, "{}: {} rows", p.id, p.rows().count());
    }
    // Look had 29 rows (frame rate and power folded behind its Advanced section); Performance holds those now, in view
    assert!(schema().page("look").unwrap().rows().count() <= 22);
    assert!(schema().page("performance").unwrap().groups.iter().all(|g| !g.advanced));
    assert_eq!(schema().page_of("energy.saver").unwrap().id, "performance");
    assert_eq!(schema().page_of("fps").unwrap().id, "performance");
}

// ------------------------------------------------------------------------------------------------ set() -> BackendCall

fn settable(r: &Row) -> bool {
    r.is_stored() && !r.key.starts_with("hotkey.") && !matches!(r.control, Control::Button { .. })
}

#[test]
fn setting_a_rows_default_round_trips_through_settings_set() {
    let mut checked = 0;
    for (_, r) in schema().all_rows().filter(|(_, r)| settable(r)) {
        let mut m = SettingsModel::new("en");
        m.begin(Map::new(), None);
        let calls = m.try_set(r.key, r.default.clone()).unwrap_or_else(|e| panic!("{}: {:?} refused: {e:?}", r.key, r.default));
        let BackendCall::SettingsSet { patch } = &calls[0] else { panic!("{}: first call is {:?}", r.key, calls[0]) };
        assert!(patch.get(r.key).is_some_and(|v| same_value(v, &r.default)), "{}: patch {patch:?} vs default {:?}", r.key, r.default);
        assert_eq!(calls[0].command(), "settings_set");
        assert!(m.get(r.key) == m.values()[r.key] || same_value(&m.get(r.key), &r.default), "{}: applied locally", r.key);
        checked += 1;
    }
    assert!(checked >= 90, "only {checked} rows checked");
}

#[test]
fn every_option_is_accepted_and_foreign_values_are_refused() {
    for (_, r) in schema().all_rows().filter(|(_, r)| settable(r)) {
        let opts = match &r.control {
            Control::Segmented { options, dynamic: super::schema::Dynamic::None } | Control::Select { options, dynamic: super::schema::Dynamic::None } => options,
            _ => continue,
        };
        let mut m = SettingsModel::new("en");
        m.begin(Map::new(), None);
        for o in opts {
            let patch = match m.try_set(r.key, o.value.clone()).unwrap().remove(0) {
                BackendCall::SettingsSet { patch } => patch,
                c => panic!("{c:?}"),
            };
            assert_eq!(patch[r.key], o.value, "{}", r.key);
            // the same value as text (a renderer that only has strings) maps to the typed option
            let txt = json!(repr(&o.value));
            if r.key != "language" {
                assert_eq!(m.normalize(r.key, &txt).unwrap()[r.key], o.value, "{} as text", r.key);
            }
        }
        assert!(m.try_set(r.key, json!("__not_an_option__")).is_err(), "{}", r.key);
    }
}

#[test]
fn every_toggle_flips_with_one_settings_set() {
    let mut n = 0;
    for (_, r) in schema().all_rows().filter(|(_, r)| matches!(r.control, Control::Toggle)) {
        let mut m = SettingsModel::new("en");
        m.begin(Map::new(), None);
        let flipped = !r.default.as_bool().unwrap();
        assert_eq!(m.set(r.key, json!(flipped)), vec![BackendCall::put(r.key, json!(flipped))], "{}", r.key);
        assert_eq!(m.get(r.key), json!(flipped));
        assert!(m.try_set(r.key, json!(1)).is_err());
        n += 1;
    }
    assert!(n >= 50);
}

// ------------------------------------------------------------------------------------------------ against the Rust side

/// Every `json!({ ... })` literal of `settings::defaults()` merged (the function is the source of truth for the file).
fn rust_defaults() -> Map<String, Value> {
    let src = include_str!("../../../src/settings.rs");
    let start = src.find("pub(crate) fn defaults()").expect("defaults()");
    let end = start + src[start..].find("static EXISTED").expect("end of defaults()");
    let body = &src[start..end];
    let mut out = Map::new();
    let mut rest = body;
    while let Some(i) = rest.find("json!(") {
        let lit = &rest[i + "json!(".len()..];
        // match the braces of the object literal
        let (mut depth, mut in_str, mut esc, mut stop) = (0i32, false, false, 0usize);
        for (pos, c) in lit.char_indices() {
            if in_str {
                if esc {
                    esc = false;
                } else if c == '\\' {
                    esc = true;
                } else if c == '"' {
                    in_str = false;
                }
                continue;
            }
            match c {
                '"' => in_str = true,
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        stop = pos + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        assert!(stop > 0, "unbalanced json! literal");
        let cleaned: String = lit[..stop].lines().map(|l| if let Some(c) = l.find("//") { if l[..c].matches('"').count() % 2 == 0 { &l[..c] } else { l } } else { l }).collect::<Vec<_>>().join("\n");
        let v: Value = serde_json::from_str(&cleaned).unwrap_or_else(|e| panic!("defaults literal: {e}\n{cleaned}"));
        out.extend(v.as_object().unwrap().clone());
        rest = &lit[stop..];
    }
    out
}

/// Stored keys the schema shows whose default does not live in `settings.rs::defaults()`: each module reads them with its own
/// default (the same value the page shows). Documented here so a new key cannot slip in unnoticed.
const UI_ONLY: &[(&str, &str)] = &[
    ("settings.preview", "the live preview panel of the settings window: absent = on, only the window reads it"),
    ("opacityCol", "pill.js S: default 0"),
    ("opacityExp", "pill.js S: default 0"),
    ("showTime", "pill.js S: default true"),
    ("showDate", "pill.js S: default false"),
    ("showTemp", "pill.js S: default true"),
    ("showWxIcon", "pill.js S: default true"),
    ("showSeconds", "pill.js S: default false"),
    ("showBattery", "pill.js S: default true"),
    ("fps", "pill.js S: default 'auto' (frame-rate cap)"),
    ("edgeIdleFps", "pill.js S: default 30 (calm-edge rate)"),
    ("everything.autostart", "command.rs: default true"),
    ("net.weather", "net.rs: opt-in, default off"),
    ("net.ai", "chat.rs: opt-in, default off"),
    ("weather.units", "net.rs: default metric"),
    ("weather.city", "net.rs: default empty (set by weather_set_city)"),
    ("sound.volumeDevice", "media.rs: default '' (same as Windows)"),
    ("sound.micDevice", "media.rs: default '' (same as Windows)"),
    ("clipClickPaste", "clipboard.rs / tab-clipboard.js: default true"),
    ("clipboard.maxItems", "clipboard.rs: default 1000"),
    ("clipboard.retentionDays", "clipboard.rs: default 30"),
    ("clipboard.maxImageMb", "clipboard.rs: default 512"),
    ("clipboard.skipSecrets", "clipboard.rs: default true"),
    ("clipboard.denyList", "clipboard.rs: built-in list of password managers"),
    ("capture.folder", "capture.rs: default '' (Pictures\\Screenshots\\Pill)"),
    ("capture.videoFolder", "capture.rs: default '' (Videos\\Pill)"),
    ("live.obs.port", "obs.rs: default 4455"),
    ("ai.provider", "settings.js provId(): derived from ai.baseUrl when unset"),
    ("ai.baseUrl", "chat.rs: default ''"),
    ("ai.model", "chat.rs: default ''"),
    ("voice.enabled", "voice.rs: opt-in, default off"),
    ("voice.mode", "voice.rs: default 'toggle'"),
    ("voice.provider", "voice.rs: default 'groq'"),
    ("voice.endpoint", "voice.rs: default = the Groq URL"),
    ("voice.model", "voice.rs: default '' (the provider's model)"),
    ("voice.language", "voice.rs: default 'auto'"),
    ("voice.paste", "voice.rs: default false"),
    ("voice.autostop", "voice.rs: default false"),
    ("hotkey.chat", "settingswin::ACTIONS default"),
    ("hotkey.voice", "settingswin::ACTIONS default"),
    ("hotkey.record", "settingswin::ACTIONS default"),
    ("hotkey.shotArea", "settingswin::ACTIONS default"),
    ("hotkey.shotFull", "settingswin::ACTIONS default"),
    ("hotkey.ocr", "settingswin::ACTIONS default"),
    ("hotkey.uninstall", "JS-only row: settingswin::ACTIONS has no 'uninstall' (hotkey_set answers reason 'action')"),
    ("hotkey.pastePlain", "settingswin::ACTIONS default"),
    ("hotkey.mic", "settingswin::ACTIONS default"),
    ("hotkey.pipette", "settingswin::ACTIONS default"),
    ("hotkey.qr", "settingswin::ACTIONS default"),
    ("hotkey.passThrough", "settingswin::ACTIONS default"),
    ("hotkey.vpn", "settingswin::ACTIONS default"),
    ("hotkey.keys", "settingswin::ACTIONS default"),
    ("a11y.contrast", "ui/a11y/contrast.rs: default auto (follow Windows high contrast)"),
    ("command.shortcuts", "command/shortcuts.rs: default empty list"),
    ("hotkey.theme", "settingswin::ACTIONS default"),
    ("hotkey.musicView", "settingswin::ACTIONS default"),
];

/// Keys of `settings.rs::defaults()` the schema has no row for, with the reason. The test lists them and fails when the
/// set changes, so a new Rust-side key has to be looked at.
const NOT_EXPOSED: &[(&str, &str)] = &[
    ("firstRunDone", "written by the wizard (calls::put), not a row"),
    ("aisetup.whisper.enabled", "managed by the AI setup page through aisetup_whisper_set"),
    ("aisetup.whisper.model", "managed by the AI setup page through aisetup_whisper_set"),
    ("aisetup.whisper.port", "managed by aisetup.rs (next free port)"),
    ("module.uninstall", "the uninstall module has no switch in the web settings (always on)"),
    ("home.recent", "a chip of the Modules page's Home widget (modules.home), not a row"),
    ("home.volume", "a chip of the Modules page's Home widget (modules.home), not a row"),
    ("home.tile.area", "a chip of the Modules page's Home widget (modules.home), not a row"),
    ("home.tile.screen", "a chip of the Modules page's Home widget (modules.home), not a row"),
    ("home.tile.ocr", "a chip of the Modules page's Home widget (modules.home), not a row"),
    ("home.tile.qr", "a chip of the Modules page's Home widget (modules.home), not a row"),
    ("home.tile.picker", "a chip of the Modules page's Home widget (modules.home), not a row"),
    ("home.tile.plain", "a chip of the Modules page's Home widget (modules.home), not a row"),
    ("home.tile.record", "a chip of the Modules page's Home widget (modules.home), not a row"),
    ("home.tile.command", "a chip of the Modules page's Home widget (modules.home), not a row"),
    ("phone.port", "chosen by phone.rs (the first free port from 41717 up is remembered)"),
    ("phone.mutedApps", "the app chips of the Phone page (phone.apps), a list of package names"),
    ("tabs.hidden", "the chips of the Modules page's tab widget (modules.tabs), a list of tab ids"),
    ("module.weather", "merged into net.weather (the one Weather switch); the Tabs page hides the tab; overlap::fold migrates it"),
    ("module.phone", "merged into the Tabs page (tabs.hidden); overlap::fold migrates it"),
    ("history.keep", "merged into module.notifs (the one notification centre switch); overlap::fold migrates it"),
];

#[test]
fn every_schema_key_is_a_rust_default_or_documented_ui_only() {
    let rust = rust_defaults();
    assert!(rust.len() > 80, "parsed only {} defaults", rust.len());
    let ui_only: BTreeMap<&str, &str> = UI_ONLY.iter().copied().collect();
    assert_eq!(ui_only.len(), UI_ONLY.len(), "duplicate UI_ONLY entries");
    let mut stored: BTreeSet<&str> = BTreeSet::new();
    for (_, r) in schema().all_rows().filter(|(_, r)| r.is_stored()) {
        stored.insert(r.key);
        assert!(rust.contains_key(r.key) || ui_only.contains_key(r.key), "key {} is neither in settings.rs defaults nor documented UI-only", r.key);
        assert!(!(rust.contains_key(r.key) && ui_only.contains_key(r.key)), "{} is in settings.rs, remove it from UI_ONLY", r.key);
    }
    for k in ui_only.keys() {
        assert!(stored.contains(k), "UI_ONLY lists {k} but no row owns it any more");
    }
}

#[test]
fn schema_defaults_equal_the_rust_defaults() {
    let rust = rust_defaults();
    let mut compared = 0;
    for (_, r) in schema().all_rows().filter(|(_, r)| r.is_stored()) {
        if let Some(v) = rust.get(r.key) {
            assert!(same_value(&r.default, v), "default of {}: schema {:?} vs settings.rs {:?}", r.key, r.default, v);
            compared += 1;
        }
    }
    assert!(compared > 60, "only {compared} defaults compared");
}

#[test]
fn rust_keys_the_schema_does_not_expose() {
    let rust = rust_defaults();
    let stored: HashSet<&str> = schema().all_rows().filter(|(_, r)| r.is_stored()).map(|(_, r)| r.key).collect();
    let missing: BTreeSet<&str> = rust.keys().map(String::as_str).filter(|k| !stored.contains(k)).collect();
    eprintln!("settings.rs keys the schema does not expose: {missing:?}");
    let expected: BTreeSet<&str> = NOT_EXPOSED.iter().map(|e| e.0).collect();
    assert_eq!(missing, expected, "a key of settings.rs defaults() gained or lost its row: update NOT_EXPOSED");
}

#[test]
fn hotkey_table_matches_settingswin() {
    let src = include_str!("../../../src/settingswin.rs");
    let start = src.find("pub const ACTIONS").expect("ACTIONS");
    let end = start + src[start..].find("];").unwrap();
    let rust: BTreeMap<String, String> = src[start..end]
        .lines()
        .filter_map(|l| {
            let l = l.trim().strip_prefix("(\"")?;
            let (id, rest) = l.split_once("\", \"")?;
            let (combo, _) = rest.split_once('"')?;
            Some((id.to_string(), combo.to_string()))
        })
        .collect();
    assert_eq!(rust.len(), 18, "settingswin::ACTIONS parsed");
    for a in hotkey::ACTIONS.iter() {
        match rust.get(a.id) {
            Some(c) => assert_eq!(c, a.default, "default combo of {}", a.id),
            None => assert_eq!(a.id, "uninstall", "{} is not in settingswin::ACTIONS", a.id),
        }
    }
    for id in rust.keys() {
        assert!(hotkey::action(id).is_some(), "settingswin has {id}, the page does not show it");
    }
    // settings.rs repeats three of them as plain defaults
    let d = rust_defaults();
    for (k, id) in [("hotkey.toggle", "toggle"), ("hotkey.command", "command"), ("hotkey.clipboard", "clipboard")] {
        assert_eq!(d[k], json!(hotkey::action(id).unwrap().default));
    }
}

#[test]
fn settings_open_accepts_the_same_pages_as_settingswin() {
    let src = include_str!("../../../src/settingswin.rs");
    let start = src.find("const PAGES:").expect("PAGES");
    let list = &src[start..start + src[start..].find("];").expect("end of PAGES")];
    let rust: BTreeSet<&str> = list.split('"').skip(1).step_by(2).collect();
    let ours: BTreeSet<&str> = super::nav::OPENABLE.iter().copied().collect();
    assert_eq!(ours, rust);
}

#[test]
fn network_features_stay_opt_in() {
    for k in ["net.ai", "net.weather", "live.mail", "live.calendar", "live.obs", "voice.enabled", "history.mail", "capture.revealAfterSave"] {
        assert_eq!(schema().default_of(k), Some(&json!(false)), "{k} must default to off");
    }
    // the profile deny-list of settings.rs: these never travel in a profile, so they must not be plain module/live toggles by accident
    for k in ["live.mail", "live.calendar"] {
        assert!(schema().row_for_key(k).is_some());
    }
}

// ------------------------------------------------------------------------------------------------ search over the real schema

#[test]
fn every_row_is_found_by_its_own_label_in_both_languages() {
    for lang in Lang::ALL {
        let idx = search::build_index(lang);
        for (p, r) in schema().all_rows() {
            let q = r.label.get(lang);
            let hits = search::search(&idx, q, 1000);
            assert!(hits.iter().any(|e| e.row_id == r.id), "{lang:?}: '{q}' ({}) is not found on {}", r.id, p.id);
        }
    }
}

#[test]
fn keywords_make_rows_findable_in_english_and_russian() {
    let ru = search::build_index(Lang::Ru);
    let en = search::build_index(Lang::En);
    for (q, id) in [("autostart", "general.autostart"), ("автозапуск", "general.autostart"), ("fullscreen", "hideInFullscreen"), ("nvidia", "showInCapture"), ("ollama", "ai.provider"), ("webcal", "live.calendar"), ("imap", "live.mail")] {
        assert!(search::search(&ru, q, 8).iter().any(|e| e.row_id == id), "ru index: {q}");
        assert!(search::search(&en, q, 8).iter().any(|e| e.row_id == id), "en index: {q}");
    }
}

#[test]
fn every_control_family_has_feedback_or_is_documented_static() {
    for (_, r) in schema().all_rows() {
        let fb = super::anim::feedback(&r.control);
        let static_ok = matches!(r.control, Control::Text { .. } | Control::Lines { .. } | Control::Number { .. } | Control::Time | Control::Select { .. } | Control::Custom(_) | Control::Color);
        assert!(fb.is_some() || static_ok, "{}: no animation kind for {:?}", r.id, r.control);
    }
    let _ = Action::RunWizard;
}

// ------------------------------------------------------------------------------------------------ the Phone page

#[test]
fn the_phone_page_has_the_link_widgets_and_gated_rows() {
    let p = schema().page("phone").expect("phone page");
    let ids: Vec<&str> = p.rows().map(|r| r.id).collect();
    assert_eq!(ids, ["phone.enabled", "live.phone", "phone.link", "phone.devices", "phone.apps", "phone.clipboard", "phone.clipToPhone", "phone.clipFromPhone", "phone.downloadDir", "phone.autoAccept", "phone.relay", "pc.enabled", "pcs.link", "pcs.devices", "phone.maxFileMB", "phone.apkUrl", "phone.relayUrl", "phone.relayMaxFileMB"]);
    let sw = schema().row("phone.enabled").unwrap();
    assert_eq!(sw.default, json!(false), "the server never starts by itself");
    let note = p.groups[0].footer;
    assert!(note.get(Lang::En).contains("NOT encrypted") && note.get(Lang::Ru).contains("без шифрования"), "the plain no-TLS note");
    for id in ["phone.downloadDir", "phone.maxFileMB", "phone.autoAccept", "phone.apkUrl", "phone.relay"] {
        assert_eq!(schema().row(id).unwrap().enabled_if, super::schema::Cond::On("phone.enabled"), "{id} waits for the switch");
    }
    assert_eq!(schema().row("phone.maxFileMB").unwrap().control, Control::Number { min: 1, max: 1_048_576 });
}

#[test]
fn the_clipboard_rows_are_opt_in_and_gated() {
    use super::schema::Cond;
    // the master switch is OFF by default (a clipboard holds passwords); the two directions default on but wait for it
    assert_eq!(schema().row("phone.clipboard").unwrap().default, json!(false));
    assert_eq!(schema().row("phone.clipToPhone").unwrap().default, json!(true));
    assert_eq!(schema().row("phone.clipFromPhone").unwrap().default, json!(true));
    assert_eq!(schema().row("phone.clipboard").unwrap().enabled_if, Cond::On("phone.enabled"));
    for id in ["phone.clipToPhone", "phone.clipFromPhone"] {
        assert_eq!(schema().row(id).unwrap().enabled_if, Cond::All(vec![Cond::On("phone.enabled"), Cond::On("phone.clipboard")]), "{id} waits for the master switch");
    }
    let p = schema().page("phone").unwrap();
    let g = p.groups.iter().find(|g| g.rows.iter().any(|r| r.id == "phone.clipboard")).expect("a clipboard group");
    assert!(g.footer.get(Lang::En).contains("password managers") && g.footer.get(Lang::Ru).contains("менеджеров паролей"));
}

#[test]
fn the_relay_rows_are_idle_by_default_and_carry_the_privacy_note() {
    let p = schema().page("phone").unwrap();
    let relay = p.groups.iter().find(|g| g.rows.iter().any(|r| r.id == "phone.relay")).expect("a relay group");
    let note = relay.footer;
    assert!(note.get(Lang::En).contains("end-to-end encrypted") && note.get(Lang::En).contains("sees only that two devices exchange data, when and how much"));
    assert!(note.get(Lang::Ru).contains("сквозно зашифрованы"));
    assert_eq!(schema().row("phone.relay").unwrap().default, json!(true));
    assert_eq!(schema().row("phone.relayUrl").unwrap().default, json!("wss://pill-relay.chvdbhcx-pill.workers.dev"), "the deployed relay is the default");
    assert_eq!(schema().row("phone.relayMaxFileMB").unwrap().default, json!(100));
    assert_eq!(schema().row("phone.relayMaxFileMB").unwrap().control, Control::Number { min: 1, max: 4096 });
    for id in ["phone.relayUrl", "phone.relayMaxFileMB"] {
        assert_eq!(schema().row(id).unwrap().enabled_if, super::schema::Cond::All(vec![super::schema::Cond::On("phone.enabled"), super::schema::Cond::On("phone.relay")]), "{id}");
    }
}

#[test]
fn muted_apps_are_a_list_of_package_names() {
    let mut m = SettingsModel::new("en");
    m.begin(Map::new(), None);
    let calls = m.try_set("phone.mutedApps", json!(["org.telegram.messenger"])).unwrap();
    assert_eq!(calls[0].command(), "settings_set");
    assert!(m.try_set("phone.mutedApps", json!("org.telegram.messenger")).is_err());
    assert!(m.try_set("phone.mutedApps", json!([""])).is_err());
    assert!(m.try_set("phone.mutedApps", json!([5])).is_err());
}

#[test]
fn the_desktop_flash_is_a_live_toggle_that_is_on_by_default() {
    let row = schema().row("live.virtualDesktopFlash").expect("row");
    assert_eq!(row.default, json!(true));
    assert!(matches!(row.control, Control::Toggle), "a plain switch like its siblings");
    assert_eq!(rust_defaults().get("live.virtualDesktopFlash"), Some(&json!(true)), "settings.rs agrees");
    assert!(!row.hint.get(Lang::En).is_empty() && !row.hint.get(Lang::Ru).is_empty() && !row.label.get(Lang::Ru).is_empty());
}
