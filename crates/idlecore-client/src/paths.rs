#![cfg_attr(target_arch = "wasm32", allow(dead_code))]


use std::path::{Path, PathBuf};

pub fn pick_home(home: Option<String>, profile_dir: Option<String>) -> PathBuf {
    PathBuf::from(home.filter(|h| !h.is_empty()).or(profile_dir.filter(|h| !h.is_empty())).unwrap_or_else(|| ".".to_string()))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn home() -> PathBuf {
    pick_home(std::env::var("HOME").ok(), std::env::var("USERPROFILE").ok())
}

pub fn pick_profile(env: Option<String>, live: bool) -> String {
    match env {
        Some(p) if !p.is_empty() => p,
        _ if live => "live".to_string(),
        _ => String::new(),
    }
}

pub fn profile() -> String {
    pick_profile(std::env::var("IDLEBOT_PROFILE").ok(), crate::stream::on())
}

pub fn pick_assets(env: Option<String>, beside_exe: Option<PathBuf>, built: &str) -> String {
    if let Some(e) = env.filter(|e| !e.is_empty()) {
        return e;
    }
    match beside_exe {
        Some(dir) if !Path::new(built).is_dir() && dir.is_dir() => dir.to_string_lossy().into_owned(),
        _ => built.to_string(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

#[cfg(target_arch = "wasm32")]
pub fn assets() -> String {
    ".".to_string()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn assets() -> String {
    let built = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");
    pick_assets(std::env::var("IDLEBOT_ASSETS").ok(), exe_dir().map(|d| d.join("assets")), built)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_falls_back_to_the_windows_profile() {
        assert_eq!(pick_home(Some("/u/a".into()), Some("C:\\Users\\a".into())), PathBuf::from("/u/a"));
        assert_eq!(pick_home(None, Some("C:\\Users\\a".into())), PathBuf::from("C:\\Users\\a"));
        assert_eq!(pick_home(Some(String::new()), None), PathBuf::from("."));
    }

    #[test]
    fn the_live_game_keeps_its_own_profile() {
        assert_eq!(pick_profile(None, false), "");
        assert_eq!(pick_profile(None, true), "live");
        assert_eq!(pick_profile(Some("x".into()), true), "x");
    }

    #[test]
    fn a_copied_game_finds_the_assets_beside_it() {
        let here = std::env::temp_dir();
        assert_eq!(pick_assets(Some("/a".into()), None, "/b"), "/a");
        assert_eq!(pick_assets(None, Some(here.clone()), "/nowhere/at/all"), here.to_string_lossy());
        let built = env!("CARGO_MANIFEST_DIR");
        assert_eq!(pick_assets(None, Some(here), built), built);
        assert_eq!(pick_assets(None, Some(PathBuf::from("/nowhere/x")), "/nowhere/y"), "/nowhere/y");
    }
}
