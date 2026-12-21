use idlecore_core::combat_event::{STATUS_ONLINE, STATUS_OFFLINE};
use spacetimedb::{ReducerContext, Table};
use crate::types::respawn_point;
use crate::types::{
    tile_center, tile_id_of, now_secs, player, Player, RAPID_LOGIN_BAN_SECS, RAPID_LOGIN_WINDOW_SECS,
    STARTING_GOLD,
};

#[derive(Debug, Clone)]
pub struct LoginOutcome {
    pub created: bool,
    pub player: Player,
    pub rapid: bool,
    pub rebound: bool,
}

pub fn resolve_login(
    existing: Option<&Player>,
    address: &str,
    identity: &str,
    now: u64,
) -> Result<LoginOutcome, String> {
    let lower = address.to_lowercase();
    let Some(existing) = existing else {
        return Ok(LoginOutcome {
            created: true,
            player: new_player(&lower, identity, now),
            rapid: false,
            rebound: false,
        });
    };
    let rebound = !existing.identity.is_empty() && existing.identity != identity;
    let mut player = existing.clone();
    player.identity = identity.to_string();

    if !idlecore_core::earth::is_land_global(player.position_x, player.position_y) {
        let (sq, sr) = idlecore_core::earth::resolve_spawn_tile();
        let (sx, sy) = tile_center(sq, sr);
        tracing::info!(
            "RELOCATE {lower}: was at sea ({:.0},{:.0}) -> spawn ({sq},{sr})",
            player.position_x,
            player.position_y
        );
        player.hex_q = sq;
        player.hex_r = sr;
        player.hex_id = tile_id_of(sq, sr);
        player.position_x = sx;
        player.position_y = sy;
    }

    let rapid = player.last_login > 0
        && now.saturating_sub(player.last_login) < RAPID_LOGIN_WINDOW_SECS;
    player.rapid_login_count = if rapid {
        player.rapid_login_count.saturating_add(1)
    } else {
        0
    };
    if rapid && player.rapid_login_count >= 2 {
        player.idle_gains_blocked_until = now.saturating_add(RAPID_LOGIN_BAN_SECS);
        tracing::warn!(
            "ANTI_CHEAT rapid logins x{} address={} idle gains blocked 90d",
            player.rapid_login_count,
            lower
        );
        player.rapid_login_count = 0;
    }

    player.status = STATUS_ONLINE.to_string();
    player.last_login = now;
    player.last_seen = now;
    Ok(LoginOutcome {
        created: false,
        player,
        rapid,
        rebound,
    })
}

pub fn login(
    ctx: &ReducerContext,
    address: &str,
    sender_identity: &str,
) -> Result<(bool, bool), String> {
    let now = now_secs(ctx);
    let lower = address.to_lowercase();
    let existing = ctx.db.player().address().find(lower.clone());
    let mut outcome = resolve_login(existing.as_ref(), &lower, sender_identity, now)?;
    outcome.player.last_seen = now;
    if let Some(prev) = existing.as_ref() {
        let p = &mut outcome.player;
        if p.player_hp > 0 && crate::combat::is_alive(p, now) {
            let offline = now.saturating_sub(prev.last_seen);
            p.player_hp = crate::combat::offline_regen(p.player_hp, crate::combat::max_hp_of(p), offline);
        }
    }
    if outcome.rebound {
        tracing::warn!(
            "REBIND {lower}: stored identity was stale (server re-key?) -> {}",
            sender_identity
        );
    }
    if outcome.created {
        let (sq, sr) = idlecore_core::zones::random_starter_tile(|| ctx.random::<u64>(), 512);
        let (sx, sy) = tile_center(sq, sr);
        outcome.player.hex_q = sq;
        outcome.player.hex_r = sr;
        outcome.player.hex_id = tile_id_of(sq, sr);
        outcome.player.position_x = sx;
        outcome.player.position_y = sy;
        let (lon, lat) = idlecore_core::earth::tile_lonlat(sq, sr);
        tracing::info!("SPAWN {lower}: tile ({sq},{sr}) lon {lon:.3} lat {lat:.3}");
        ctx.db.player().insert(outcome.player.clone());
        ctx.db.respawn_point().insert(crate::types::RespawnPoint { player: lower.clone(), hex_q: sq, hex_r: sr, set_at: now, campfire_id: 0 });
        crate::world::ensure_tiles_around(ctx, sq, sr);
        crate::world::ensure_deco_around(ctx, sq, sr);
    } else {
        ctx.db.player().address().update(outcome.player.clone());
    }
    Ok((outcome.created, outcome.rapid))
}

fn new_player(address: &str, identity: &str, now: u64) -> Player {
    let (sq, sr) = idlecore_core::earth::resolve_spawn_tile();
    let (sx, sy) = tile_center(sq, sr);
    Player {
        address: address.to_string(),
        identity: identity.to_string(),
        status: STATUS_ONLINE.to_string(),
        display_name: None,
        avatar: "Tetrahedron".to_string(),
        bio: None,
        level: 1,
        total_xp: 0,
        gold: STARTING_GOLD,
        usdt: 0,
        eco_points: 0,
        lifetime_gold_earned: 0,
        lifetime_gold_spent: 0,
        position_x: sx,
        position_y: sy,
        hex_q: sq,
        hex_r: sr,
        hex_id: tile_id_of(sq, sr),
        vehicle: "None".to_string(),
        cosmetics: "[]".to_string(),
        templates: "[]".to_string(),
        last_login: now,
        last_seen: now,
        last_action_at: 0,
        last_spend: now,
        created_at: now,
        rapid_login_count: 0,
        idle_gains_blocked_until: 0,
        total_play_time: 0,
        plants_planted: 0,
        plants_harvested: 0,
        pollution_cleaned: 0,
        templates_published: 0,
        templates_purchased: 0,
        player_hp: 0,
        weapon: 0,
        weapons_owned: 0,
        attack_cd_until: 0,
        dash_cd_until: 0,
        dash_until: 0,
        hostile_until: 0,
        death_until: 0,
        grace_until: 0,
        move_lock_until_ms: 0,
        dodge_until_ms: 0,
        attack_cd_until_ms: 0,
        combo_step: 0,
        combo_until_ms: 0,
        special_cd_until_ms: 0,
        dodge_cd_until_ms: 0,
        gear_dmg: 0,
        gear_def: 0,
        gear_hp: 0,
        gear_crit: 0,
        armor_look: 0,
        rested_until: 0,
        poisoned_until: 0,
    }
}

impl Player {
    pub fn idle_gains_blocked(&self, now: u64) -> bool {
        now < self.idle_gains_blocked_until
    }

    pub fn idle_decay_multiplier(&self, now: u64) -> f32 {
        let days = now.saturating_sub(self.last_spend) / 86_400;
        if days > 30 {
            0.5
        } else if days > 15 {
            0.75
        } else if days > 7 {
            0.9
        } else {
            1.0
        }
    }
}

pub fn logout(ctx: &ReducerContext, address: &str) {
    let Some(mut p) = ctx.db.player().address().find(address.to_lowercase()) else {
        return;
    };
    let now = now_secs(ctx);
    p.status = STATUS_OFFLINE.to_string();
    p.total_play_time = p.total_play_time.saturating_add(now.saturating_sub(p.last_seen));
    p.last_seen = now;
    ctx.db.player().address().update(p);
    tracing::info!("Player logged out: {address}");
}

pub fn update_profile(
    ctx: &ReducerContext,
    address: &str,
    display_name: Option<String>,
    avatar: Option<String>,
    bio: Option<String>,
) -> Result<(), String> {
    let mut p = ctx
        .db
        .player()
        .address()
        .find(address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;

    if let Some(name) = display_name {
        if name.chars().count() > 20 {
            return Err("Display name too long (max 20 chars)".to_string());
        }
        if !name.chars().all(|c| c.is_alphanumeric()) {
            return Err("Display name must be alphanumeric".to_string());
        }
        if !name.is_empty() {
            p.display_name = Some(name);
        }
    }
    if let Some(avatar) = avatar {
        p.avatar = avatar;
    }
    if let Some(bio) = bio {
        if bio.chars().count() <= 200 {
            p.bio = Some(bio);
        }
    }
    ctx.db.player().address().update(p);
    Ok(())
}

pub fn update_hex(ctx: &ReducerContext, address: &str, q: i32, r: i32, x: f64, y: f64, now: u64) {
    let Some(mut p) = ctx.db.player().address().find(address.to_lowercase()) else {
        return;
    };
    let hex_changed = hex_changed((p.hex_q, p.hex_r), (q, r));
    p.hex_q = q;
    p.hex_r = r;
    p.hex_id = tile_id_of(q, r);
    p.position_x = x;
    p.position_y = y;
    p.last_seen = now;
    ctx.db.player().address().update(p);
    if hex_changed {
        crate::world::ensure_tiles_around(ctx, q, r);
        crate::world::ensure_deco_around(ctx, q, r);
    }
}

pub fn hex_changed(old: (i32, i32), new: (i32, i32)) -> bool {
    old != new
}

pub fn online_players(ctx: &ReducerContext) -> impl Iterator<Item = Player> + '_ {
    ctx.db.player().status().filter(STATUS_ONLINE)
}

pub fn players_in_hex(ctx: &ReducerContext, hex_id: u64) -> usize {
    online_players(ctx).filter(|p| p.hex_id == hex_id).count()
}

pub fn address_of_identity(ctx: &ReducerContext, identity: &str) -> Option<String> {
    newest_address(ctx.db.player().identity().filter(identity))
}

pub fn newest_address(rows: impl Iterator<Item = Player>) -> Option<String> {
    rows.max_by_key(|p| p.last_seen).map(|p| p.address)
}

pub fn log_outcome(_ctx: &ReducerContext, address: &str, action: &str, outcome: crate::interactions::Outcome) {
    match outcome {
        crate::interactions::Outcome::Ok(msg) => {
            tracing::info!("ACT-OK {address} {action}: {msg}");
        }
        crate::interactions::Outcome::Err(msg) => {
            tracing::warn!("ACT-REJECTED {address} {action}: {msg}");
        }
    }
}

#[cfg(test)]
mod login_tests {
    use super::*;

    fn sample(address: &str, identity: &str, last_login: u64, count: u32) -> Player {
        let mut p = new_player(address, identity, 1_000_000);
        p.last_login = last_login;
        p.rapid_login_count = count;
        p
    }

    #[test]
    fn creation_from_wallet_address_works() {
        let outcome = resolve_login(None, "0xAbC123", "id-1", 1_000_000).unwrap();
        assert!(outcome.created);
        assert!(!outcome.rapid);
        let p = &outcome.player;
        assert_eq!(p.address, "0xabc123");
        assert_eq!(p.identity, "id-1");
        assert_eq!(p.level, 1);
        assert_eq!(p.gold, STARTING_GOLD);
        assert_eq!(p.status, "online");
        assert_eq!(p.avatar, "Tetrahedron");
    }

    #[test]
    fn stale_identity_rebinds_instead_of_locking_out() {
        let existing = sample("0xa", "id-1", 0, 0);
        let outcome = resolve_login(Some(&existing), "0xA", "id-2", 1_000_000).unwrap();
        assert!(!outcome.created);
        assert!(outcome.rebound, "stale binding must re-bind, not reject");
        assert_eq!(outcome.player.identity, "id-2");
    }

    #[test]
    fn empty_identity_claim_binds() {
        let existing = sample("0xa", "", 0, 0);
        let outcome = resolve_login(Some(&existing), "0xa", "id-9", 1_000_000).unwrap();
        assert!(!outcome.created);
        assert_eq!(outcome.player.identity, "id-9");
    }

    #[test]
    fn hex_changed_only_when_tile_differs() {
        assert!(!hex_changed((3, -2), (3, -2)));
        assert!(hex_changed((3, -2), (4, -2)));
        assert!(hex_changed((3, -2), (3, -1)));
    }

    #[test]
    fn newest_address_picks_most_recent_binding() {
        let mut a = sample("0xa", "id-1", 0, 0);
        a.last_seen = 10;
        let mut b = sample("0xb", "id-1", 0, 0);
        b.last_seen = 50;
        let mut c = sample("0xc", "id-1", 0, 0);
        c.last_seen = 20;
        assert_eq!(newest_address(vec![a, b, c].into_iter()), Some("0xb".to_string()));
        assert_eq!(newest_address(Vec::<Player>::new().into_iter()), None);
    }

    #[test]
    fn regular_relogin_resets_rapid_count() {
        let existing = sample("0xa", "id-1", 1_000_000 - 400, 3);
        let outcome = resolve_login(Some(&existing), "0xa", "id-1", 1_000_000).unwrap();
        assert!(!outcome.rapid);
        assert_eq!(outcome.player.rapid_login_count, 0);
    }
}
