use super::*;

pub const WAIT_SECS: u64 = 5 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginMode {
    Wait,
    Name,
    Steam,
    FirstName,
}

pub fn mode(connected: bool, auth: &Option<Option<String>>, has_ticket: bool, needs_name: bool) -> LoginMode {
    match auth {
        _ if !connected => LoginMode::Wait,
        None => LoginMode::Wait,
        Some(None) => LoginMode::Name,
        Some(Some(_)) if has_ticket && needs_name => LoginMode::FirstName,
        Some(Some(_)) => LoginMode::Steam,
    }
}

pub fn safe_url(url: &str) -> bool {
    let local = ["http://localhost", "http://127.0.0.1"].iter().any(|h| url.strip_prefix(h).is_some_and(|r| r.is_empty() || r.starts_with(':') || r.starts_with('/')));
    (url.starts_with("https://") || local) && url.chars().all(|c| c.is_ascii_alphanumeric() || ":/.-_".contains(c))
}

pub fn start_url(base: &str, identity: &str, port: u16, state: &str) -> String {
    let base = base.trim_end_matches('/');
    if port == 0 { format!("{base}/auth/steam/start?identity={identity}") } else { format!("{base}/auth/steam/start?identity={identity}&port={port}&state={state}") }
}

pub fn field<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    query.split('&').filter_map(|p| p.split_once('=')).find(|(k, _)| *k == name).map(|(_, v)| v)
}

pub fn answer(query: &str) -> Option<Result<String, String>> {
    if let Some(t) = field(query, "ticket").filter(|t| idlecore_core::ticket::Ticket::parse(t).is_some()) {
        return Some(Ok(t.to_string()));
    }
    let why = match field(query, "error")? {
        "cancel" => "Login na Steam cancelado",
        "off" => "O login da Steam ainda não foi ligado neste servidor",
        _ => "A Steam não confirmou o login. Tente de novo",
    };
    Some(Err(why.to_string()))
}

pub fn ticket_is_spent(msg: &str) -> bool {
    msg.contains("Steam")
}

#[cfg(not(target_arch = "wasm32"))]
mod desk {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    static TURN: AtomicU64 = AtomicU64::new(0);
    const PAGE: &str = "<!DOCTYPE html><html lang=\"pt-BR\"><meta charset=\"utf-8\"><title>IdleBot</title><body style=\"background:#0b0e13;color:#e8e2d0;font:18px system-ui;display:grid;place-items:center;height:100vh;margin:0\"><p>Pronto! Pode fechar esta aba e voltar ao jogo.</p></body></html>";

    fn secret() -> String {
        use std::hash::{BuildHasher, Hasher};
        (0..2).map(|_| format!("{:016x}", std::collections::hash_map::RandomState::new().build_hasher().finish())).collect()
    }

    fn open(url: &str) -> std::io::Result<()> {
        let (program, args): (&str, Vec<&str>) = if cfg!(target_os = "macos") {
            ("open", vec![url])
        } else if cfg!(target_os = "windows") {
            ("rundll32", vec!["url.dll,FileProtocolHandler", url])
        } else {
            ("xdg-open", vec![url])
        };
        std::process::Command::new(program).args(args).spawn().map(|_| ())
    }

    pub fn query_of(request: &str, state: &str) -> Option<String> {
        let path = request.strip_prefix("GET ")?.split(' ').next()?;
        let query = path.strip_prefix("/steam?")?;
        (field(query, "state") == Some(state)).then(|| query.to_string())
    }

    pub fn serve(mut s: TcpStream, state: &str) -> Option<Result<String, String>> {
        s.set_nonblocking(false).ok()?;
        s.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
        let mut buf = Vec::new();
        let mut part = [0u8; 1024];
        while buf.len() < 8_192 && !buf.windows(2).any(|w| w == b"\r\n") {
            match s.read(&mut part) {
                Ok(n) if n > 0 => buf.extend_from_slice(&part[..n]),
                _ => break,
            }
        }
        let text = String::from_utf8_lossy(&buf);
        let found = query_of(&text, state).and_then(|q| answer(&q));
        let (status, body) = if found.is_some() { ("200 OK", PAGE) } else { ("404 Not Found", "") };
        let _ = write!(s, "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nReferrer-Policy: no-referrer\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        found
    }

    pub fn begin(base: &str, identity: &str, tx: Sender<NetEvent>) -> Result<(), String> {
        let fail = |e: std::io::Error| format!("Não deu para abrir o navegador: {e}");
        let listener = TcpListener::bind("127.0.0.1:0").map_err(fail)?;
        listener.set_nonblocking(true).map_err(fail)?;
        let port = listener.local_addr().map_err(fail)?.port();
        let state = secret();
        let turn = TURN.fetch_add(1, Ordering::Relaxed) + 1;
        open(&start_url(base, identity, port, &state)).map_err(fail)?;
        std::thread::spawn(move || {
            let end = std::time::Instant::now() + Duration::from_secs(WAIT_SECS);
            while std::time::Instant::now() < end && TURN.load(Ordering::Relaxed) == turn {
                match listener.accept() {
                    Ok((s, _)) => {
                        if let Some(done) = serve(s, &state) {
                            let _ = tx.send(NetEvent::SteamAnswer(done));
                            return;
                        }
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(100)),
                }
            }
        });
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_browser_hands_the_ticket_back_to_the_game() {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let ticket = format!("76561198000000001.{}.1000.{}", "ab".repeat(32), "0f".repeat(64));
            for (state, ok) in [("aa", true), ("bb", false)] {
                let sent = ticket.clone();
                let browser = std::thread::spawn(move || {
                    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
                    write!(s, "GET /steam?ticket={sent}&state={state} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
                    let mut out = String::new();
                    let _ = s.read_to_string(&mut out);
                    out
                });
                let got = serve(listener.accept().unwrap().0, "aa");
                assert_eq!(got, ok.then(|| Ok(ticket.clone())));
                assert!(browser.join().unwrap().starts_with(if ok { "HTTP/1.1 200" } else { "HTTP/1.1 404" }));
            }
        }

        #[test]
        fn every_trip_has_its_own_secret() {
            assert_eq!(secret().len(), 32);
            assert_ne!(secret(), secret());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) use desk::begin;

#[cfg(target_arch = "wasm32")]
pub(super) fn begin(_base: &str, identity: &str, _tx: Sender<NetEvent>) -> Result<(), String> {
    let place = web_sys::window().ok_or("Navegador indisponível")?.location();
    let origin = place.origin().map_err(|_| "Navegador indisponível")?;
    place.set_href(&start_url(&origin, identity, 0, "")).map_err(|_| "Navegador indisponível".to_string())
}

#[cfg(target_arch = "wasm32")]
pub(super) fn answer_in_page() -> Option<Result<String, String>> {
    let window = web_sys::window()?;
    let hash = window.location().hash().ok()?;
    let found = answer(hash.strip_prefix("#steam?")?);
    let _ = window.history().ok()?.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some("/"));
    found
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn answer_in_page() -> Option<Result<String, String>> {
    None
}

impl Net {
    pub fn login_mode(&self) -> LoginMode {
        mode(matches!(self.status, NetStatus::Connected), &self.auth, self.ticket.is_some(), self.needs_name)
    }

    pub fn begin_steam(&mut self) {
        let Some(Some(base)) = self.auth.clone() else { return };
        if !safe_url(&base) {
            self.notice = Some("O endereço de login deste servidor é inválido".to_string());
            return;
        }
        self.notice = match begin(&base, &self.identity, self.sender()) {
            Ok(()) => Some("Termine o login na aba da Steam que abriu".to_string()),
            Err(e) => Some(e),
        };
    }

    pub(super) fn ask_auth_mode(&self) {
        use crate::net::gen::auth_key_table::AuthKeyTableAccess;
        let guard = self.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let (tx, tx_err) = (self.tx.clone(), self.tx.clone());
        conn.subscription_builder()
            .on_applied(move |ctx| {
                let _ = tx.send(NetEvent::AuthMode(ctx.db.auth_key().iter().next().map(|k| k.url)));
            })
            .on_error(move |_ctx, _err| {
                let _ = tx_err.send(NetEvent::AuthMode(None));
            })
            .subscribe(vec!["SELECT * FROM auth_key".to_string()]);
    }

    pub(super) fn auth_mode(&mut self, url: Option<String>) {
        self.auth = Some(url.clone());
        if url.is_none() {
            if let Some(name) = self.address.clone().or_else(|| self.pending_name.clone()) {
                self.send_login(&name);
            }
        } else if self.ticket.is_some() {
            self.send_ticket("");
        } else {
            let tx = self.tx.clone();
            let guard = self.conn.lock().unwrap();
            let Some(conn) = guard.as_ref() else { return };
            let _ = conn.reducers.resume_then(move |_ctx, res| {
                let _ = tx.send(match res {
                    Ok(Ok(())) => NetEvent::ReducerResult { name: "steam", ok: true, msg: String::new() },
                    _ => NetEvent::SessionOver,
                });
            });
        }
    }

    pub fn send_ticket(&mut self, name: &str) {
        let Some(ticket) = self.ticket.clone() else { return };
        self.notice = Some("Entrando...".to_string());
        let tx = self.tx.clone();
        let guard = self.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let _ = conn.reducers.login_steam_then(ticket, name.to_string(), move |_ctx, res| {
            let (ok, msg) = match &res {
                Ok(Ok(())) => (true, String::new()),
                Ok(Err(e)) => (false, e.clone()),
                Err(e) => (false, format!("Problema de conexão: {e}")),
            };
            let _ = tx.send(NetEvent::ReducerResult { name: "steam", ok, msg });
        });
    }

    pub(super) fn steam_answer(&mut self, answer: Result<String, String>) {
        match answer {
            Ok(ticket) => {
                self.ticket = Some(ticket);
                self.needs_name = false;
                if matches!(self.auth, Some(Some(_))) {
                    self.send_ticket("");
                }
            }
            Err(why) => self.notice = Some(why),
        }
    }

    pub(super) fn steam_result(&mut self, ok: bool, msg: String) {
        if ok {
            self.ticket = None;
            self.needs_name = false;
            self.notice = None;
            self.find_my_hero();
            return;
        }
        if ticket_is_spent(&msg) {
            self.ticket = None;
            self.needs_name = false;
        } else {
            self.needs_name = true;
        }
        self.notice = Some(msg);
    }

    fn find_my_hero(&self) {
        use crate::net::gen::player_table::PlayerTableAccess;
        let me = crate::net::region::safe_address(&self.identity);
        let guard = self.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let (tx, mine) = (self.tx.clone(), me.clone());
        conn.subscription_builder()
            .on_applied(move |ctx| {
                let hero = ctx.db.player().iter().filter(|p| p.identity == mine).max_by_key(|p| p.last_seen);
                if let Some(p) = hero {
                    let _ = tx.send(NetEvent::Entered(p.address));
                }
            })
            .subscribe(vec![format!("SELECT * FROM player WHERE identity = '{me}'")]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_asks_only_for_what_is_missing() {
        let steam = Some(Some("https://x.example".to_string()));
        assert_eq!(mode(false, &steam, false, false), LoginMode::Wait);
        assert_eq!(mode(true, &None, false, false), LoginMode::Wait);
        assert_eq!(mode(true, &Some(None), false, false), LoginMode::Name);
        assert_eq!(mode(true, &steam, false, false), LoginMode::Steam);
        assert_eq!(mode(true, &steam, true, true), LoginMode::FirstName);
    }

    #[test]
    fn only_plain_web_addresses_are_opened() {
        assert!(safe_url("https://play.example.com") && safe_url("http://localhost:3012"));
        for bad in ["http://example.com", "file:///etc/passwd", "https://a.b/$(x)", "http://localhost.evil.com", "https://a b", "http://127.0.0.1.evil.com", "-a"] {
            assert!(!safe_url(bad), "{bad}");
        }
    }

    #[test]
    fn answers_carry_a_ticket_or_a_reason() {
        let t = format!("76561198000000001.{}.1000.{}", "ab".repeat(32), "0f".repeat(64));
        assert_eq!(answer(&format!("ticket={t}&state=aa")), Some(Ok(t)));
        assert!(answer("ticket=nope&state=aa").is_none());
        assert!(answer("error=cancel").unwrap().unwrap_err().contains("cancelado"));
        assert!(answer("").is_none());
    }

    #[test]
    fn a_bad_name_keeps_the_ticket_and_a_bad_ticket_does_not() {
        assert!(!ticket_is_spent(idlecore_core::ticket::NEEDS_NAME));
        assert!(!ticket_is_spent("O nome ana já está em uso"));
        assert!(ticket_is_spent("O login da Steam expirou. Entre de novo"));
    }

    #[test]
    fn a_refused_ticket_brings_the_steam_button_back() {
        let mut n = Net { auth: Some(Some("https://x.example".into())), status: NetStatus::Connected, ticket: Some("t".into()), ..Net::default() };
        n.steam_result(false, idlecore_core::ticket::NEEDS_NAME.to_string());
        assert_eq!(n.login_mode(), LoginMode::FirstName);
        n.steam_result(false, "Login da Steam inválido".to_string());
        assert_eq!(n.login_mode(), LoginMode::Steam);
    }
}
