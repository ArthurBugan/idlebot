use serde::{Deserialize, Serialize};

pub const DEFAULT_SERVER: &str = "http://127.0.0.1:3200";
pub const FAKE_PEOPLE: u32 = 30;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LiveSetup {
    pub server: String,
    pub channel: String,
    pub twitch: String,
    pub youtube: String,
    pub kick: String,
    pub fake: bool,
    pub wide: bool,
}

impl Default for LiveSetup {
    fn default() -> Self {
        Self { server: DEFAULT_SERVER.to_string(), channel: String::new(), twitch: String::new(), youtube: String::new(), kick: String::new(), fake: false, wide: false }
    }
}

pub fn clean_twitch(raw: &str) -> String {
    let s = raw.trim();
    let s = s.rsplit_once("twitch.tv/").map_or(s, |(_, rest)| rest);
    s.trim_start_matches(['@', '#']).chars().take_while(|c| !matches!(c, '/' | '?' | '#' | ' ')).filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(25).collect::<String>().to_lowercase()
}

pub fn clean_kick(raw: &str) -> String {
    let s = raw.trim();
    let s = s.rsplit_once("kick.com/").map_or(s, |(_, rest)| rest);
    s.trim_start_matches('@').chars().take_while(|c| !matches!(c, '/' | '?' | '#' | ' ')).filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-')).take(25).collect::<String>().to_lowercase()
}

pub fn clean_youtube(raw: &str) -> String {
    let s = raw.trim();
    let word = |t: &str| t.chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')).collect::<String>();
    if let Some((_, v)) = s.split_once("v=") {
        return word(v);
    }
    for mark in ["youtu.be/", "/live/", "/shorts/"] {
        if let Some((_, v)) = s.split_once(mark) {
            return word(v);
        }
    }
    if let Some((_, h)) = s.split_once("/@") {
        return format!("@{}", word(h));
    }
    if let Some((_, c)) = s.split_once("/channel/") {
        return word(c);
    }
    let w = word(s.trim_start_matches('@'));
    let video = w.len() == 11 && !s.starts_with('@') && w.chars().any(|c| c.is_ascii_uppercase()) && w.chars().any(|c| c.is_ascii_lowercase()) && !w.contains('.');
    if w.is_empty() || w.starts_with("UC") && w.len() == 24 || video {
        w
    } else {
        format!("@{w}")
    }
}

pub fn clean_server(raw: &str) -> String {
    let s = raw.trim().trim_end_matches('/');
    if s.is_empty() {
        String::new()
    } else if s.contains("://") {
        s.to_string()
    } else {
        format!("http://{s}")
    }
}

pub fn clean_channel(raw: &str) -> String {
    let s = raw.trim();
    let s = s.rsplit_once("tiktok.com/@").map_or(s, |(_, rest)| rest);
    s.trim_start_matches('@').chars().take_while(|c| !matches!(c, '/' | '?' | '#' | ' ')).filter(|c| c.is_alphanumeric() || matches!(c, '.' | '_')).take(24).collect()
}

impl LiveSetup {
    pub fn cleaned(&self) -> Self {
        Self { server: clean_server(&self.server), channel: clean_channel(&self.channel), twitch: clean_twitch(&self.twitch), youtube: clean_youtube(&self.youtube), kick: clean_kick(&self.kick), fake: self.fake, wide: self.wide }
    }

    pub fn is_wide(&self) -> bool {
        self.wide || self.channel.is_empty() && (!self.twitch.is_empty() || !self.youtube.is_empty() || !self.kick.is_empty())
    }

    pub fn camera(&self) -> &'static str {
        if self.is_wide() { idlecore_core::live::CAMERA_WIDE } else { idlecore_core::live::CAMERA }
    }

    pub fn problem(&self) -> Option<&'static str> {
        if self.server.is_empty() {
            Some("Falta o endereço do servidor SpacetimeDB")
        } else if !self.fake && self.channel.is_empty() && self.twitch.is_empty() && self.youtube.is_empty() && self.kick.is_empty() {
            Some("Falta um canal: TikTok, Twitch, YouTube ou Kick (ou marque o teste sem live)")
        } else {
            None
        }
    }

    pub fn bridge_args(&self, database: &str) -> Vec<String> {
        let mut args: Vec<String> = ["--server", &self.server, "--db", database, "--host", self.camera(), "--watch-parent"].map(String::from).to_vec();
        if self.fake {
            args.extend(["--fake".to_string(), "--people".to_string(), FAKE_PEOPLE.to_string()]);
            if self.is_wide() {
                args.push("--wide".to_string());
            }
            return args;
        }
        for (flag, value) in [("--user", &self.channel), ("--twitch", &self.twitch), ("--youtube", &self.youtube), ("--kick", &self.kick)] {
            if !value.is_empty() {
                args.extend([flag.to_string(), value.clone()]);
            }
        }
        args
    }
}

pub fn wants_live(env: Option<&str>, args: &[String], exe: Option<&str>) -> bool {
    env.is_some_and(|v| !v.is_empty() && v != "0") || args.iter().any(|a| a == "--live") || exe.is_some_and(|e| e.to_lowercase().contains("live"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn status_line(line: &str) -> Option<String> {
    let t = line.trim();
    if t.is_empty() || t.starts_with("enviados ") {
        return None;
    }
    Some(if t.chars().count() > 80 { format!("{}…", t.chars().take(79).collect::<String>()) } else { t.to_string() })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn bridge_name(windows: bool) -> &'static str {
    if windows { "idlebot-live-bridge.exe" } else { "idlebot-live-bridge" }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, PartialEq)]
pub enum BridgeRun {
    Program(std::path::PathBuf),
    Script(std::path::PathBuf),
}

#[cfg(not(target_arch = "wasm32"))]
pub fn pick_bridge(beside: Option<std::path::PathBuf>, scripts: &[std::path::PathBuf]) -> Option<BridgeRun> {
    if let Some(p) = beside.filter(|p| p.is_file()) {
        return Some(BridgeRun::Program(p));
    }
    scripts.iter().find(|p| p.is_file()).cloned().map(BridgeRun::Script)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_addresses_become_urls() {
        assert_eq!(clean_server(" 192.168.0.10:3200/ "), "http://192.168.0.10:3200");
        assert_eq!(clean_server("https://db.nestfeed.app"), "https://db.nestfeed.app");
        assert_eq!(clean_server("   "), "");
    }

    #[test]
    fn channels_come_from_names_or_links() {
        assert_eq!(clean_channel("@arthur.games"), "arthur.games");
        assert_eq!(clean_channel("https://www.tiktok.com/@arthur_b/live?lang=pt"), "arthur_b");
        assert_eq!(clean_channel("  arthur  "), "arthur");
    }

    #[test]
    fn missing_fields_are_named_in_order() {
        let mut s = LiveSetup { server: String::new(), ..LiveSetup::default() };
        assert!(s.problem().unwrap().contains("servidor"));
        s.server = DEFAULT_SERVER.into();
        assert!(s.problem().unwrap().contains("canal"));
        s.fake = true;
        assert_eq!(s.problem(), None);
    }

    #[test]
    fn the_bridge_gets_the_channel_or_the_test_crowd() {
        let real = LiveSetup { channel: "arthur".into(), ..LiveSetup::default() };
        let args = real.bridge_args("nestfeed");
        assert!(args.windows(2).any(|w| w == ["--user", "arthur"]));
        assert!(args.windows(2).any(|w| w == ["--host", idlecore_core::live::CAMERA]));
        assert!(args.contains(&"--watch-parent".to_string()) && !args.contains(&"--fake".to_string()));
        let fake = LiveSetup { fake: true, ..real }.bridge_args("nestfeed");
        assert!(fake.contains(&"--fake".to_string()) && !fake.contains(&"--user".to_string()));
    }

    #[test]
    fn twitch_and_youtube_channels_come_from_names_or_links() {
        assert_eq!(clean_twitch("https://www.twitch.tv/Arthur_Codes?x=1"), "arthur_codes");
        assert_eq!(clean_twitch(" #arthur "), "arthur");
        assert_eq!(clean_youtube("https://www.youtube.com/@ArthurCodes/live"), "@ArthurCodes");
        assert_eq!(clean_youtube("@arthur.codes"), "@arthur.codes");
        assert_eq!(clean_youtube("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=3"), "dQw4w9WgXcQ");
        assert_eq!(clean_youtube("https://youtu.be/dQw4w9WgXcQ"), "dQw4w9WgXcQ");
        assert_eq!(clean_youtube("https://www.youtube.com/live/dQw4w9WgXcQ?si=a"), "dQw4w9WgXcQ");
        assert_eq!(clean_youtube("UCabcdefghijklmnopqrstuv"), "UCabcdefghijklmnopqrstuv");
        assert_eq!(clean_youtube("arthurcodes"), "@arthurcodes");
        assert_eq!(clean_youtube(""), "");
        assert_eq!(clean_kick("https://kick.com/Arthur-Codes?x"), "arthur-codes");
        assert_eq!(clean_kick("@arthur_codes"), "arthur_codes");
    }

    #[test]
    fn twitch_or_youtube_alone_make_a_wide_live_with_its_own_camera() {
        let tiktok = LiveSetup { channel: "a".into(), twitch: "b".into(), ..LiveSetup::default() };
        assert!(!tiktok.is_wide());
        assert_eq!(tiktok.camera(), idlecore_core::live::CAMERA);
        let wide = LiveSetup { twitch: "b".into(), youtube: "@c".into(), ..LiveSetup::default() };
        assert!(wide.is_wide());
        assert_eq!(wide.problem(), None);
        let args = wide.bridge_args("nestfeed");
        assert!(args.windows(2).any(|w| w == ["--host", idlecore_core::live::CAMERA_WIDE]));
        assert!(args.windows(2).any(|w| w == ["--twitch", "b"]) && args.windows(2).any(|w| w == ["--youtube", "@c"]));
        assert!(!args.contains(&"--user".to_string()));
        let kick = LiveSetup { kick: "lia".into(), ..LiveSetup::default() };
        assert!(kick.is_wide() && kick.problem().is_none());
        assert!(kick.bridge_args("nestfeed").windows(2).any(|w| w == ["--kick", "lia"]));
        let test = LiveSetup { fake: true, wide: true, ..LiveSetup::default() }.bridge_args("nestfeed");
        assert!(test.contains(&"--wide".to_string()) && test.windows(2).any(|w| w == ["--host", idlecore_core::live::CAMERA_WIDE]));
    }

    #[test]
    fn live_mode_comes_from_env_flag_or_program_name() {
        assert!(!wants_live(None, &[], Some("idlecore-client")));
        assert!(wants_live(Some("1"), &[], None));
        assert!(!wants_live(Some("0"), &[], None));
        assert!(wants_live(None, &["--live".into()], None));
        assert!(wants_live(None, &[], Some("IdleBot-Live")));
    }

    #[test]
    fn bridge_noise_stays_off_screen() {
        assert_eq!(status_line("enviados 5, recusados 0, na fila 0"), None);
        assert_eq!(status_line("Conectado à live de @a").as_deref(), Some("Conectado à live de @a"));
        assert!(status_line(&"x".repeat(200)).unwrap().chars().count() <= 80);
        assert_eq!(bridge_name(true), "idlebot-live-bridge.exe");
    }

    #[test]
    fn a_bundled_bridge_wins_over_the_script() {
        let dir = std::env::temp_dir().join(format!("idlebot-bridge-pick-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("b.exe");
        let script = dir.join("bridge.ts");
        std::fs::write(&script, "").unwrap();
        assert_eq!(pick_bridge(Some(exe.clone()), &[script.clone()]), Some(BridgeRun::Script(script.clone())));
        std::fs::write(&exe, "").unwrap();
        assert_eq!(pick_bridge(Some(exe.clone()), &[script]), Some(BridgeRun::Program(exe)));
        assert_eq!(pick_bridge(None, &[dir.join("none.ts")]), None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
