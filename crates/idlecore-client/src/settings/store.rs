use serde_json::{json, Map, Value};

use super::keys::KeyMap;
use super::{Settings, SCALES, VOLUME_MAX};

pub fn encode(s: &Settings) -> String {
    let keys: Map<String, Value> = s.keys.changes().map(|(a, k)| (a.to_string(), json!(k))).collect();
    json!({
        "music": s.music,
        "effects": s.effects,
        "mute": s.mute,
        "scale": SCALES[s.scale],
        "shake": s.shake,
        "calm_fx": s.calm_fx,
        "meters": s.meters,
        "soft_dark": s.soft_dark,
        "hold_attack": s.hold_attack,
        "keys": keys,
    })
    .to_string()
}

pub fn decode(text: &str) -> Settings {
    let base = Settings::DEFAULT;
    let Ok(v) = serde_json::from_str::<Value>(text) else { return base };
    let flag = |name: &str, or: bool| v.get(name).and_then(Value::as_bool).unwrap_or(or);
    let volume = |name: &str, or: u8| v.get(name).and_then(Value::as_u64).filter(|n| *n <= u64::from(VOLUME_MAX)).map_or(or, |n| n as u8);
    let scale = v.get("scale").and_then(Value::as_u64).and_then(|n| SCALES.iter().position(|s| u64::from(*s) == n)).unwrap_or(base.scale);
    let keys = v.get("keys").and_then(Value::as_object);
    Settings {
        music: volume("music", base.music),
        effects: volume("effects", base.effects),
        mute: flag("mute", base.mute),
        scale,
        shake: flag("shake", base.shake),
        calm_fx: flag("calm_fx", base.calm_fx),
        meters: flag("meters", base.meters),
        soft_dark: flag("soft_dark", base.soft_dark),
        hold_attack: flag("hold_attack", base.hold_attack),
        keys: keys.map_or(KeyMap::DEFAULT, |k| KeyMap::from_changes(k.iter().filter_map(|(a, k)| Some((a.as_str(), k.as_str()?))))),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn path() -> std::path::PathBuf {
    let file = match std::env::var("IDLEBOT_PROFILE") {
        Ok(p) if !p.is_empty() => format!(".idlebot_settings_{p}.json"),
        _ => ".idlebot_settings.json".to_string(),
    };
    std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".to_string())).join(file)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> Option<String> {
    std::fs::read_to_string(path()).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save(text: &str) {
    let _ = std::fs::write(path(), text);
}

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "idlebot_settings";

#[cfg(target_arch = "wasm32")]
pub fn load() -> Option<String> {
    web_sys::window()?.local_storage().ok()??.get_item(STORAGE_KEY).ok()?
}

#[cfg(target_arch = "wasm32")]
pub fn save(text: &str) {
    if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
        let _ = storage.set_item(STORAGE_KEY, text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::KeyCode;

    #[test]
    fn settings_survive_a_round_trip() {
        let mut s = Settings { music: 3, effects: 0, mute: true, scale: 0, shake: false, calm_fx: true, meters: false, soft_dark: true, hold_attack: true, ..Settings::DEFAULT };
        s.keys.swap(0, KeyCode::ArrowUp);
        assert_eq!(decode(&encode(&s)), s);
        assert_eq!(decode(&encode(&Settings::DEFAULT)), Settings::DEFAULT);
    }

    #[test]
    fn corrupt_or_old_files_fall_back() {
        for bad in ["", "{", "null", "[1,2]", "{\"keys\":7}"] {
            assert_eq!(decode(bad), Settings::DEFAULT, "{bad}");
        }
        let partial = decode(r#"{"music":4,"effects":99,"scale":333,"shake":"sim","keys":{"up":5,"interact":"KeyÇ"}}"#);
        assert_eq!(partial, Settings { music: 4, ..Settings::DEFAULT });
    }
}
