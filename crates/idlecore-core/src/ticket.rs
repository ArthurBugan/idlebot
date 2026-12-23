pub const PREFIX: &str = "idlebot-login-1";
pub const TICKET_SECS: u64 = 5 * 60;
pub const SESSION_SECS: u64 = 30 * 86_400;
pub const NAME_MIN: usize = 3;
pub const NAME_MAX: usize = 20;
pub const NEEDS_NAME: &str = "Escolha o nome do seu aventureiro";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub steam_id: u64,
    pub identity: String,
    pub expires: u64,
    pub signature: [u8; 64],
}

pub fn hex_bytes<const N: usize>(s: &str) -> Option<[u8; N]> {
    if s.len() != N * 2 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0; N];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

impl Ticket {
    pub fn parse(raw: &str) -> Option<Ticket> {
        let mut parts = raw.trim().split('.');
        let (id, identity, expires, sig) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || hex_bytes::<32>(identity).is_none() || !id.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Some(Ticket { steam_id: id.parse().ok().filter(|n| *n > 0)?, identity: identity.to_lowercase(), expires: expires.parse().ok()?, signature: hex_bytes(sig)? })
    }

    pub fn message(&self) -> String {
        format!("{PREFIX}|{}|{}|{}", self.steam_id, self.identity, self.expires)
    }

    pub fn refusal(&self, sender: &str, now: u64) -> Option<&'static str> {
        if !self.identity.eq_ignore_ascii_case(sender) {
            Some("Este login foi feito em outro aparelho. Entre com a Steam de novo")
        } else if now >= self.expires || self.expires > now + 2 * TICKET_SECS {
            Some("O login da Steam expirou. Entre de novo")
        } else {
            None
        }
    }
}

pub fn clean_name(raw: &str) -> Result<String, &'static str> {
    let name = raw.trim().to_lowercase();
    let n = name.chars().count();
    if name.is_empty() {
        return Err(NEEDS_NAME);
    }
    if !(NAME_MIN..=NAME_MAX).contains(&n) {
        return Err("O nome precisa ter de 3 a 20 letras");
    }
    if !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err("Use só letras, números e _ no nome");
    }
    if name.starts_with("bot") {
        return Err("Esse nome é reservado");
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw() -> String {
        format!("76561198000000001.{}.1000.{}", "ab".repeat(32), "0f".repeat(64))
    }

    #[test]
    fn a_ticket_reads_back_what_was_signed() {
        let t = Ticket::parse(&raw()).unwrap();
        assert_eq!((t.steam_id, t.expires, t.signature[0]), (76561198000000001, 1000, 15));
        assert_eq!(t.message(), format!("idlebot-login-1|76561198000000001|{}|1000", "ab".repeat(32)));
    }

    #[test]
    fn broken_tickets_are_refused() {
        for bad in ["", "a.b.c.d", "1.2.3", &raw().replace("7656", "-656"), &format!("{}.x", raw()), &raw().replace("0f0f", "0g0f"), &raw().replacen("76561198000000001", "0", 1), &raw()[..100]] {
            assert!(Ticket::parse(bad).is_none(), "{bad}");
        }
        assert!(Ticket::parse(&"é".repeat(90)).is_none());
    }

    #[test]
    fn tickets_belong_to_one_device_and_a_short_time() {
        let t = Ticket::parse(&raw()).unwrap();
        let me = "AB".repeat(32);
        assert_eq!(t.refusal(&me, 900), None);
        assert!(t.refusal(&"cd".repeat(32), 900).unwrap().contains("outro aparelho"));
        assert!(t.refusal(&me, 1000).unwrap().contains("expirou"));
        assert!(Ticket { expires: 1_000_000, ..t }.refusal(&me, 900).is_some());
    }

    #[test]
    fn names_are_plain_and_reserved_ones_are_kept() {
        assert_eq!(clean_name("  Ana_1 "), Ok("ana_1".to_string()));
        assert_eq!(clean_name(" "), Err(NEEDS_NAME));
        for bad in ["ab", "a b c", "x|y|z", "bot-1", "botão", &"a".repeat(21)] {
            assert!(clean_name(bad).is_err(), "{bad}");
        }
    }
}
