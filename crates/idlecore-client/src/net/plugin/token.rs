use super::*;

pub fn is_auth_error(msg: &str) -> bool {
    let lower = msg.to_lowercase();
    lower.contains("401") || lower.contains("invalidsignature") || lower.contains("invalid token") || lower.contains("unauthorized")
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn identity_token_path() -> std::path::PathBuf {
    let file = match std::env::var("IDLEBOT_PROFILE") {
        Ok(p) if !p.is_empty() => format!(".idlebot_client_identity_{p}"),
        _ => ".idlebot_client_identity".to_string(),
    };
    std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".to_string())).join(file)
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn load_saved_token() -> Option<String> {
    let p = identity_token_path();
    let content = std::fs::read_to_string(&p).ok()?;
    let mut lines = content.lines();
    let _identity = lines.next()?;
    let token = lines.next()?.to_string();
    if token.is_empty() {
        return None;
    }
    Some(token)
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn save_token(identity: &str, token: &str) {
    let user = load_last_username().unwrap_or_default();
    let _ = std::fs::write(identity_token_path(), identity_file(identity, token, &user));
}

pub fn identity_file(identity: &str, token: &str, user: &str) -> String {
    if user.is_empty() {
        format!("{identity}\n{token}\n")
    } else {
        format!("{identity}\n{token}\n{user}\n")
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn clear_saved_token() {
    let _ = std::fs::remove_file(identity_token_path());
}

#[cfg(target_arch = "wasm32")]
pub fn clear_saved_token() {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.remove_item("idlebot_token");
            let _ = storage.remove_item("idlebot_identity");
            let _ = storage.remove_item("idlebot_last_username");
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_last_username() -> Option<String> {
    let p = identity_token_path();
    let content = std::fs::read_to_string(&p).ok()?;
    let mut lines = content.lines();
    lines.next();
    lines.next();
    lines.next().map(|s| s.to_string()).filter(|s| !s.is_empty())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_last_username(username: &str) {
    let p = identity_token_path();
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let mut lines: Vec<&str> = content.lines().collect();
    while lines.len() < 2 {
        lines.push("");
    }
    if lines.len() >= 3 {
        lines[2] = username;
    } else {
        lines.push(username);
    }
    let _ = std::fs::write(identity_token_path(), lines.join("\n") + "\n");
}

#[cfg(target_arch = "wasm32")]
pub(super) fn load_saved_token() -> Option<String> {
    let storage = web_sys::window()?.local_storage().ok()??;
    let v = storage.get_item("idlebot_token").ok()??;
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn save_token(identity: &str, token: &str) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item("idlebot_identity", &identity.to_string());
            let _ = storage.set_item("idlebot_token", &token.to_string());
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub fn load_last_username() -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item("idlebot_last_username")
        .ok()?
        .filter(|s| !s.is_empty())
}

#[cfg(target_arch = "wasm32")]
pub fn save_last_username(username: &str) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item("idlebot_last_username", username);
        }
    }
}
