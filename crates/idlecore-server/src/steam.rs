use ed25519_dalek::{Signature, VerifyingKey};
use spacetimedb::{ReducerContext, Table};

use idlecore_core::notices as nt;
use idlecore_core::ticket::{self as tk, Ticket};

use crate::types::{auth_key, now_secs, player, steam_account, steam_session, SteamAccount, SteamSession};

pub fn required(ctx: &ReducerContext) -> bool {
    ctx.db.auth_key().count() > 0
}

pub fn signed_by(ticket: &Ticket, public_key: &str) -> bool {
    let Some(key) = tk::hex_bytes::<32>(public_key.trim()).and_then(|k| VerifyingKey::from_bytes(&k).ok()) else { return false };
    key.verify_strict(ticket.message().as_bytes(), &Signature::from_bytes(&ticket.signature)).is_ok()
}

pub fn session_address(ctx: &ReducerContext, identity: &str) -> Option<String> {
    let s = ctx.db.steam_session().identity().find(identity.to_string()).filter(|s| s.until > now_secs(ctx))?;
    ctx.db.steam_account().steam_id().find(s.steam_id).map(|a| a.address)
}

fn open_session(ctx: &ReducerContext, identity: &str, steam_id: u64, now: u64) {
    let row = SteamSession { identity: identity.to_string(), steam_id, until: now + tk::SESSION_SECS };
    if ctx.db.steam_session().identity().find(identity.to_string()).is_some() {
        ctx.db.steam_session().identity().update(row);
    } else {
        ctx.db.steam_session().insert(row);
    }
    let old: Vec<String> = ctx.db.steam_session().iter().filter(|s| s.until <= now).map(|s| s.identity).collect();
    for i in old {
        ctx.db.steam_session().identity().delete(i);
    }
}

fn taken(ctx: &ReducerContext, address: &str) -> bool {
    ctx.db.steam_account().address().find(address.to_string()).is_some()
}

pub fn login(ctx: &ReducerContext, raw: &str, name: &str) -> Result<(), String> {
    let now = now_secs(ctx);
    let me = ctx.sender().to_string();
    let t = Ticket::parse(raw).ok_or(nt::STEAM_REFUSED)?;
    if !ctx.db.auth_key().iter().any(|k| signed_by(&t, &k.public_key)) {
        return Err(nt::STEAM_REFUSED.into());
    }
    if let Some(why) = t.refusal(&me, now) {
        return Err(why.to_string());
    }
    let address = match ctx.db.steam_account().steam_id().find(t.steam_id) {
        Some(a) => a.address,
        None => {
            let old = crate::player::address_of_identity(ctx, &me).filter(|a| !taken(ctx, a));
            let address = match old {
                Some(a) => a,
                None => {
                    let name = tk::clean_name(name)?;
                    if taken(ctx, &name) || ctx.db.player().address().find(name.clone()).is_some() || crate::social::taken(ctx, &name, &name) {
                        return Err(nt::NAME_TAKEN.with(&[&name]));
                    }
                    name
                }
            };
            ctx.db.steam_account().insert(SteamAccount { steam_id: t.steam_id, address: address.clone(), linked_at: now });
            address
        }
    };
    open_session(ctx, &me, t.steam_id, now);
    crate::enter_world(ctx, &address)
}

pub fn resume(ctx: &ReducerContext) -> Result<(), String> {
    let me = ctx.sender().to_string();
    let address = session_address(ctx, &me).ok_or(nt::ENTER_STEAM)?;
    if let Some(s) = ctx.db.steam_session().identity().find(me.clone()) {
        open_session(ctx, &me, s.steam_id, now_secs(ctx));
    }
    crate::enter_world(ctx, &address)
}

pub fn forget(ctx: &ReducerContext) {
    ctx.db.steam_session().identity().delete(ctx.sender().to_string());
}

pub fn close(ctx: &ReducerContext, address: &str) {
    let Some(account) = ctx.db.steam_account().address().find(address.to_string()) else { return };
    let open: Vec<String> = ctx.db.steam_session().iter().filter(|s| s.steam_id == account.steam_id).map(|s| s.identity).collect();
    for i in open {
        ctx.db.steam_session().identity().delete(i);
    }
    ctx.db.steam_account().steam_id().delete(account.steam_id);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    fn ticket(key: &SigningKey, steam_id: u64) -> Ticket {
        let mut t = Ticket { steam_id, identity: "ab".repeat(32), expires: 1000, signature: [0; 64] };
        t.signature = key.sign(t.message().as_bytes()).to_bytes();
        t
    }

    #[test]
    fn only_the_real_key_opens_the_door() {
        let key = SigningKey::from_bytes(&[7; 32]);
        let public = hex(key.verifying_key().as_bytes());
        let t = ticket(&key, 76561198000000001);
        assert!(signed_by(&t, &public));
        assert!(!signed_by(&t, &hex(SigningKey::from_bytes(&[8; 32]).verifying_key().as_bytes())));
        assert!(!signed_by(&t, "") && !signed_by(&t, "zz"));
    }

    #[test]
    fn changing_anything_breaks_the_signature() {
        let key = SigningKey::from_bytes(&[7; 32]);
        let public = hex(key.verifying_key().as_bytes());
        let t = ticket(&key, 76561198000000001);
        assert!(!signed_by(&Ticket { steam_id: 76561198000000002, ..t.clone() }, &public));
        assert!(!signed_by(&Ticket { expires: 5000, ..t.clone() }, &public));
        assert!(!signed_by(&Ticket { identity: "cd".repeat(32), ..t }, &public));
    }
}
