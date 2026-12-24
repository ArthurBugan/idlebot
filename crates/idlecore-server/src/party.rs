use idlecore_core::notices as nt;
use idlecore_core::combat_event::STATUS_ONLINE;
use crate::economy::find_player;
use crate::types::{now_secs, party_invitation, party_member, player, PartyInvite, PartyMember, Player};
use idlecore_core::party as pt;
use spacetimedb::{ReducerContext, Table};

pub fn party_of(ctx: &ReducerContext, address: &str) -> Option<u64> {
    ctx.db.party_member().player().find(&address.to_string()).map(|m| m.party_id)
}

pub fn ally_near(ctx: &ReducerContext, p: &Player, now: u64) -> bool {
    party_of(ctx, &p.address).is_some_and(|id| members(ctx, id).into_iter().filter(|a| *a != p.address).filter_map(|a| find_player(ctx, &a)).any(|o| can_help(p, &o, now)))
}

pub fn can_help(fallen: &Player, ally: &Player, now: u64) -> bool {
    ally.status == STATUS_ONLINE && crate::combat::is_alive(ally, now) && (ally.position_x - fallen.position_x).hypot(ally.position_y - fallen.position_y) <= pt::SHARE_RADIUS
}

pub fn members(ctx: &ReducerContext, party_id: u64) -> Vec<String> {
    ctx.db.party_member().members_by_party().filter(party_id).map(|m| m.player).collect()
}

pub fn same_party(ctx: &ReducerContext, a: &str, b: &str) -> bool {
    a == b || matches!((party_of(ctx, a), party_of(ctx, b)), (Some(x), Some(y)) if x == y)
}

pub fn share_targets(ctx: &ReducerContext, killer: &Player) -> Vec<Player> {
    let Some(pid) = party_of(ctx, &killer.address) else { return vec![killer.clone()] };
    let now = now_secs(ctx);
    members(ctx, pid)
        .into_iter()
        .filter_map(|a| find_player(ctx, &a))
        .filter(|p| p.address == killer.address || (p.status == STATUS_ONLINE && crate::combat::is_alive(p, now)))
        .filter(|p| (p.position_x - killer.position_x).hypot(p.position_y - killer.position_y) <= pt::SHARE_RADIUS)
        .collect()
}

fn join(ctx: &ReducerContext, address: &str, party_id: u64) {
    ctx.db.party_member().insert(PartyMember { player: address.to_string(), party_id, joined_at: now_secs(ctx) });
}

fn clear_invites_to(ctx: &ReducerContext, to: &str) {
    let keys: Vec<String> = ctx.db.party_invitation().iter().filter(|i| i.to == to).map(|i| i.key).collect();
    for k in keys {
        ctx.db.party_invitation().key().delete(k);
    }
}

pub fn invite(ctx: &ReducerContext, from: &str, to: &str) -> Result<(), String> {
    let to = crate::social::who(ctx, to).ok_or(nt::NO_PLAYER)?;
    if to == from {
        return Err(nt::NO_CONVIDAR_SI_MESMO.wire());
    }
    let me = find_player(ctx, from).ok_or(nt::NO_PLAYER)?;
    let other = find_player(ctx, &to).ok_or(nt::NO_PLAYER)?;
    if other.status != STATUS_ONLINE {
        return Err(nt::NO_JOGADOR_ONLINE.wire());
    }
    if crate::social::silenced(ctx, &to, from) {
        return Err(nt::NO_JOGADOR_RECEBER.wire());
    }
    if !crate::social::friends(ctx, from, &to) && (me.position_x - other.position_x).hypot(me.position_y - other.position_y) > pt::INVITE_REACH {
        return Err(nt::CHEGUE_PERTO_CONVIDAR.wire());
    }
    if let (Some(a), Some(b)) = (party_of(ctx, from), party_of(ctx, &to)) {
        if a == b {
            return Err(nt::VOCES_ESTAO_MESMO.wire());
        }
    }
    if party_of(ctx, &to).is_some() {
        return Err(nt::OUTRO_GRUPO.with(&[&crate::social::shown(ctx, &to)]));
    }
    if party_of(ctx, from).is_some_and(|pid| members(ctx, pid).len() >= pt::MAX_MEMBERS) {
        return Err(nt::GRUPO_CHEIO.wire());
    }
    let key = format!("{to}|{from}");
    let row = PartyInvite { key: key.clone(), from: from.to_string(), to, sent_at: now_secs(ctx), from_name: Some(crate::social::shown(ctx, from)) };
    if ctx.db.party_invitation().key().find(&key).is_some() {
        ctx.db.party_invitation().key().update(row);
    } else {
        ctx.db.party_invitation().insert(row);
    }
    Ok(())
}

pub fn accept(ctx: &ReducerContext, me: &str, from: &str) -> Result<(), String> {
    let key = format!("{me}|{}", from.to_lowercase());
    let inv = ctx.db.party_invitation().key().find(&key).ok_or(nt::CONVITE_EXPIROU)?;
    ctx.db.party_invitation().key().delete(key);
    if now_secs(ctx) > inv.sent_at + pt::INVITE_TTL_SECS {
        return Err(nt::CONVITE_EXPIROU.wire());
    }
    if party_of(ctx, me).is_some() {
        leave(ctx, me)?;
    }
    let pid = match party_of(ctx, &inv.from) {
        Some(pid) => pid,
        None => {
            let pid = ctx.random::<u64>().max(1);
            join(ctx, &inv.from, pid);
            pid
        }
    };
    if members(ctx, pid).len() >= pt::MAX_MEMBERS {
        return Err(nt::GRUPO_CHEIO_B.wire());
    }
    join(ctx, me, pid);
    clear_invites_to(ctx, me);
    Ok(())
}

pub fn decline(ctx: &ReducerContext, me: &str, from: &str) -> Result<(), String> {
    ctx.db.party_invitation().key().delete(format!("{me}|{}", from.to_lowercase()));
    Ok(())
}

pub fn leave(ctx: &ReducerContext, me: &str) -> Result<(), String> {
    let pid = party_of(ctx, me).ok_or(nt::NO_GRUPO)?;
    ctx.db.party_member().player().delete(me.to_string());
    let rest = members(ctx, pid);
    if rest.len() == 1 {
        ctx.db.party_member().player().delete(rest[0].clone());
    }
    Ok(())
}

pub fn revive(ctx: &ReducerContext, me: &str, target: &str) -> Result<(), String> {
    let target = target.to_lowercase();
    let now = now_secs(ctx);
    let p = find_player(ctx, me).ok_or(nt::NO_PLAYER)?;
    if !crate::combat::is_alive(&p, now) {
        return Err(nt::DEAD.wire());
    }
    if !same_party(ctx, me, &target) || me == target {
        return Err(nt::SO_REVIVER_COLEGAS.wire());
    }
    let mut t = find_player(ctx, &target).ok_or(nt::NO_PLAYER)?;
    if crate::combat::is_alive(&t, now) {
        return Err(nt::NO_COLEGA_CAIDO.wire());
    }
    if (p.position_x - t.position_x).hypot(p.position_y - t.position_y) > pt::REVIVE_REACH {
        return Err(nt::CHEGUE_PERTO_REVIVER.wire());
    }
    t.death_until = 0;
    t.player_hp = pt::revive_hp(crate::combat::max_hp_of(&t));
    t.grace_until = now + 5;
    t.hostile_until = 0;
    ctx.db.player().address().update(t);
    Ok(())
}

pub fn expire_invites(ctx: &ReducerContext, now: u64) {
    let old: Vec<String> = ctx.db.party_invitation().iter().filter(|i| now > i.sent_at + pt::INVITE_TTL_SECS).map(|i| i.key).collect();
    for k in old {
        ctx.db.party_invitation().key().delete(k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_living_ally_nearby_can_help() {
        let hero = crate::player::resolve_login(None, "ana", "id", 100).unwrap().player;
        let mut ally = hero.clone();
        assert!(can_help(&hero, &ally, 100));
        ally.position_x += pt::SHARE_RADIUS + 1.0;
        assert!(!can_help(&hero, &ally, 100));
        ally.position_x = hero.position_x;
        ally.death_until = 110;
        assert!(!can_help(&hero, &ally, 100));
        ally.death_until = 0;
        ally.status = "offline".into();
        assert!(!can_help(&hero, &ally, 100));
    }
}
