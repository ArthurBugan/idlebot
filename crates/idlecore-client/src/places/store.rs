pub fn encode(at: Option<(f64, f64)>) -> String {
    at.map_or_else(String::new, |(x, y)| format!("{x:.2};{y:.2}"))
}

pub fn decode(raw: &str) -> Option<(f64, f64)> {
    let (x, y) = raw.trim().split_once(';')?;
    let at = (x.parse::<f64>().ok()?, y.parse::<f64>().ok()?);
    let inside = at.0.abs() <= idlecore_core::earth::EARTH_HALF_W_UNITS && at.1.abs() <= idlecore_core::earth::EARTH_HALF_H_UNITS;
    inside.then_some(at)
}

fn name_for(player: &str) -> String {
    let who: String = player.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    format!("idlebot_marker_{who}")
}

#[cfg(not(target_arch = "wasm32"))]
fn path(player: &str) -> std::path::PathBuf {
    let profile = std::env::var("IDLEBOT_PROFILE").unwrap_or_default();
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(home).join(format!(".{}{}", name_for(player), if profile.is_empty() { profile } else { format!("_{profile}") }))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load(player: &str) -> Option<(f64, f64)> {
    decode(&std::fs::read_to_string(path(player)).ok()?)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save(player: &str, at: Option<(f64, f64)>) {
    let _ = if at.is_some() { std::fs::write(path(player), encode(at)) } else { std::fs::remove_file(path(player)) };
}

#[cfg(target_arch = "wasm32")]
pub fn load(player: &str) -> Option<(f64, f64)> {
    decode(&web_sys::window()?.local_storage().ok()??.get_item(&name_for(player)).ok()??)
}

#[cfg(target_arch = "wasm32")]
pub fn save(player: &str, at: Option<(f64, f64)>) {
    if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
        let _ = storage.set_item(&name_for(player), &encode(at));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_survive_a_round_trip_and_garbage_is_ignored() {
        let at = (-17_123_456.25, 8_000_111.5);
        assert_eq!(decode(&encode(Some(at))), Some(at));
        for bad in ["", "abc", "1;", "NaN;2", "1e99;0"] {
            assert_eq!(decode(bad), None, "{bad}");
        }
        assert_eq!(name_for("a/../b_1"), "idlebot_marker_ab_1");
    }
}
