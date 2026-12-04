// Pill Pro: a Gumroad license key unlocks the Pro pets (every pet outside `FREE_PETS`) and the XL pet size. Everything else stays free.
//
// * The key is checked once against the Gumroad license API (POST api.gumroad.com/v2/licenses/verify, no account or token needed),
//   only when the user clicks "Activate" in Settings > Appearance > Pill Pro, and saved in %APPDATA%\pill\pro.json. Pro then works offline.
// * Every 30 days a background re-check runs at start-up; only a definite "no" (unknown / disabled key, refund, chargeback) turns Pro
//   off again. A network error never does.
// * A pet or size that is already chosen keeps working without a key: the gate is only on CHANGING to a Pro value (settings::apply_patch).
// * One Gumroad product for Pill and Glass Widgets: a key activated in Glass Widgets (%APPDATA%\macshell\pro.json) counts here too.
//
// The code is MIT and public, so this is a convenience lock for honest users, not DRM.
use crate::net::{self, Feature, Opts};
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// The Gumroad product (its "product_id"); one product for Pill and Glass Widgets.
pub const GUMROAD_PRODUCT_ID: &str = "sv3FFsMHpSlxUxh836aTPQ==";
const VERIFY_URL: &str = "https://api.gumroad.com/v2/licenses/verify";
const RECHECK_SECS: i64 = 30 * 24 * 3600;

use pill_ui_core::settings::pickers::is_pro_pet;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static LOADED: AtomicBool = AtomicBool::new(false);

fn own_path() -> PathBuf {
    crate::store::dir().join("pro.json")
}

fn glass_path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("macshell").join("pro.json"))
}

fn read(p: &std::path::Path) -> Option<Value> {
    let v: Value = serde_json::from_slice(&std::fs::read(p).ok()?).ok()?;
    v["key"].as_str().filter(|k| !k.is_empty())?;
    Some(v)
}

fn load() -> Option<Value> {
    read(&own_path()).or_else(|| glass_path().and_then(|p| read(&p)))
}

/// Pro is on (a license file of Pill or Glass Widgets is present and not revoked).
pub fn active() -> bool {
    if !LOADED.swap(true, Ordering::SeqCst) {
        ACTIVE.store(load().is_some(), Ordering::SeqCst);
    }
    ACTIVE.load(Ordering::SeqCst)
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn save(key: &str, email: &str) -> Result<(), String> {
    let v = json!({ "key": key, "email": email, "checked": now() });
    std::fs::write(own_path(), serde_json::to_vec_pretty(&v).unwrap_or_default()).map_err(|e| e.to_string())
}

fn revoke() {
    let _ = std::fs::remove_file(own_path());
    ACTIVE.store(glass_path().and_then(|p| read(&p)).is_some(), Ordering::SeqCst);
}

/// What the license API said.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// a paid, not refunded purchase (the buyer's email)
    Valid(String),
    /// a definite "no" (with the reason to show)
    Invalid(String),
    /// no answer we can trust (network, server error): change nothing
    Unknown(String),
}

/// Pure: the HTTP status and body of `licenses/verify` -> verdict.
pub fn parse_verify(status: u16, body: &[u8]) -> Verdict {
    let v: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
    if status == 404 || (status == 200 && v["success"] == false) {
        return Verdict::Invalid(v["message"].as_str().unwrap_or("license key not found").to_string());
    }
    if status != 200 || v["success"] != true {
        return Verdict::Unknown(format!("http {status}"));
    }
    let p = &v["purchase"];
    if p["refunded"] == true || p["chargebacked"] == true || p["disputed"] == true {
        return Verdict::Invalid("purchase refunded".into());
    }
    if p["subscription_ended_at"].as_str().is_some() || p["subscription_failed_at"].as_str().is_some() {
        return Verdict::Invalid("subscription ended".into());
    }
    Verdict::Valid(p["email"].as_str().unwrap_or("").to_string())
}

fn verify(key: &str, count_use: bool) -> Verdict {
    if GUMROAD_PRODUCT_ID.is_empty() {
        return Verdict::Unknown("Pro is not set up in this build".into());
    }
    let form = format!("product_id={}&license_key={}&increment_uses_count={count_use}", net::urlenc(GUMROAD_PRODUCT_ID), net::urlenc(key));
    let o = Opts {
        feature: Feature::License,
        method: "POST",
        url: VERIFY_URL,
        headers: &[("Content-Type", "application/x-www-form-urlencoded"), ("Accept", "application/json")],
        body: Some(form.as_bytes()),
        max_body: 256 << 10,
        recv_ms: 15_000,
        decompress: false,
        abort: None,
    };
    match net::request_checked(&o, &mut None, &["api.gumroad.com".to_string()]) {
        Ok(r) => parse_verify(r.status, &r.body),
        Err(e) => Verdict::Unknown(e),
    }
}

/// Settings > Pill Pro > Activate (blocking; the UI calls it off the UI thread like every backend command).
/// {"ok": true, "email"} or {"ok": false, "error"}.
pub fn pro_activate(key: String) -> Value {
    let key = key.trim().to_string();
    if key.is_empty() {
        return json!({ "ok": false, "error": "empty key" });
    }
    match verify(&key, true) {
        Verdict::Valid(email) => match save(&key, &email) {
            Ok(()) => {
                ACTIVE.store(true, Ordering::SeqCst);
                LOADED.store(true, Ordering::SeqCst);
                json!({ "ok": true, "email": email })
            }
            Err(e) => json!({ "ok": false, "error": e }),
        },
        Verdict::Invalid(e) | Verdict::Unknown(e) => json!({ "ok": false, "error": e }),
    }
}

/// Start-up: re-check a saved Pill key once every 30 days on a background thread. Only a definite "no" turns Pro off.
pub fn init() {
    let Some(v) = read(&own_path()) else { return };
    if now() - v["checked"].as_i64().unwrap_or(0) < RECHECK_SECS {
        return;
    }
    let _ = std::thread::Builder::new().name("pro-recheck".into()).spawn(move || {
        let key = v["key"].as_str().unwrap_or("").to_string();
        match verify(&key, false) {
            Verdict::Valid(email) => {
                let _ = save(&key, &email);
            }
            Verdict::Invalid(_) => revoke(),
            Verdict::Unknown(_) => {}
        }
    });
}

/// The gate of `settings::apply_patch`: without Pro, a patch may not SWITCH to a Pro pet or to the XL size (a value that is already
/// set stays, so nothing an existing user had is taken away). Returns the keys that were dropped.
pub fn filter_patch(patch: &mut Map<String, Value>, current: &Map<String, Value>, pro: bool) -> Vec<String> {
    if pro {
        return Vec::new();
    }
    let mut dropped = Vec::new();
    let cur = |k: &str| current.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if let Some(p) = patch.get("pet").and_then(Value::as_str) {
        if is_pro_pet(p) && p != cur("pet") {
            dropped.push("pet".to_string());
        }
    }
    if patch.get("pet.size").and_then(Value::as_str) == Some("xl") && cur("pet.size") != "xl" {
        dropped.push("pet.size".to_string());
    }
    for k in &dropped {
        patch.remove(k);
    }
    dropped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdicts() {
        let ok = br#"{"success":true,"uses":1,"purchase":{"email":"a@b.c","refunded":false,"chargebacked":false,"subscription_ended_at":null}}"#;
        assert_eq!(parse_verify(200, ok), Verdict::Valid("a@b.c".into()));
        assert!(matches!(parse_verify(200, br#"{"success":true,"purchase":{"refunded":true}}"#), Verdict::Invalid(_)));
        assert!(matches!(parse_verify(404, br#"{"success":false,"message":"x"}"#), Verdict::Invalid(_)));
        assert!(matches!(parse_verify(500, b"oops"), Verdict::Unknown(_)));
    }

    #[test]
    fn gate_keeps_what_the_user_already_has() {
        let cur: Map<String, Value> = serde_json::from_value(json!({"pet": "koi", "pet.size": "m"})).unwrap();
        let mut p: Map<String, Value> = serde_json::from_value(json!({"pet": "hamster", "pet.size": "xl", "size": 100})).unwrap();
        assert_eq!(filter_patch(&mut p, &cur, false), vec!["pet".to_string(), "pet.size".to_string()]);
        assert_eq!(p.len(), 1);
        let mut p: Map<String, Value> = serde_json::from_value(json!({"pet": "koi"})).unwrap();
        assert!(filter_patch(&mut p, &cur, false).is_empty(), "the current pet stays");
        let mut p: Map<String, Value> = serde_json::from_value(json!({"pet": "cat"})).unwrap();
        assert!(filter_patch(&mut p, &cur, false).is_empty(), "free pets are free");
        let mut p: Map<String, Value> = serde_json::from_value(json!({"pet": "hamster", "pet.size": "xl"})).unwrap();
        assert!(filter_patch(&mut p, &cur, true).is_empty(), "Pro unlocks everything");
    }
}
