use spacetimedb::{ReducerContext, Table};

use crate::types::{now_secs, player, presence, Player, Presence};

pub const LINGER_SECS: u64 = 10;
pub const BRIEF_ABSENCE_SECS: u64 = 120;

fn connection(ctx: &ReducerContext) -> String {
    ctx.connection_id().map(|c| c.to_string()).unwrap_or_default()
}

pub fn lingers(p: &Player, now: u64) -> bool {
    p.hostile_until > now && p.death_until <= now
}

pub fn holds_seat(seat: Option<&Presence>, connection: &str) -> bool {
    seat.is_none_or(|s| s.connection == connection)
}

pub fn brief_absence(last_seen: u64, now: u64) -> bool {
    now.saturating_sub(last_seen) <= BRIEF_ABSENCE_SECS
}

pub fn arrive(ctx: &ReducerContext, address: &str) {
    let row = Presence { player: address.to_lowercase(), connection: connection(ctx), leave_at: 0 };
    if ctx.db.presence().player().find(&row.player).is_some() {
        ctx.db.presence().player().update(row);
    } else {
        ctx.db.presence().insert(row);
    }
}

pub fn leave(ctx: &ReducerContext, address: &str) {
    let address = address.to_lowercase();
    let seat = ctx.db.presence().player().find(&address);
    if !holds_seat(seat.as_ref(), &connection(ctx)) {
        return;
    }
    let now = now_secs(ctx);
    let Some(p) = ctx.db.player().address().find(&address) else { return };
    if let Some(mut s) = seat {
        if s.leave_at != 0 {
            return;
        }
        if lingers(&p, now) {
            s.leave_at = now + LINGER_SECS;
            ctx.db.presence().player().update(s);
            return;
        }
        ctx.db.presence().player().delete(&address);
    }
    crate::player::logout(ctx, &address);
}

pub fn tick(ctx: &ReducerContext, now: u64) {
    let due: Vec<Presence> = ctx.db.presence().iter().filter(|s| s.leave_at != 0 && s.leave_at <= now).collect();
    for s in due {
        ctx.db.presence().player().delete(&s.player);
        crate::player::logout(ctx, &s.player);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seat(connection: &str) -> Presence {
        Presence { player: "ana".into(), connection: connection.into(), leave_at: 0 }
    }

    #[test]
    fn only_a_living_fighter_stays_behind() {
        let mut p = crate::player::resolve_login(None, "ana", "id", 100).unwrap().player;
        assert!(!lingers(&p, 100));
        p.hostile_until = 105;
        assert!(lingers(&p, 100));
        assert!(!lingers(&p, 105));
        p.death_until = 120;
        assert!(!lingers(&p, 100));
    }

    #[test]
    fn an_old_connection_cannot_kick_the_new_one() {
        assert!(holds_seat(None, "a"));
        assert!(holds_seat(Some(&seat("a")), "a"));
        assert!(!holds_seat(Some(&seat("b")), "a"));
    }

    #[test]
    fn a_dropped_line_is_not_a_new_visit() {
        assert!(brief_absence(1000, 1000));
        assert!(brief_absence(1000, 1000 + BRIEF_ABSENCE_SECS));
        assert!(!brief_absence(1000, 1001 + BRIEF_ABSENCE_SECS));
    }
}
