use idlecore_core::notices as nt;
use std::collections::{BTreeMap, HashMap};

use spacetimedb::{rand::Rng, ReducerContext, Table};

use idlecore_core::action_combat::{self as ac, dist};
use idlecore_core::constellation as cs;
use idlecore_core::corruption::{self as co, Area, Deed};
use idlecore_core::{earth, grid::global_to_tile, landmarks as lm, zones};

use crate::economy::{add_gold, find_player};
use crate::types::{blessing, corruption, corruption_spot, mob, now_secs, player, purifier, site_boss, Blessing, Corruption, CorruptionSpot, Mob, Player, Purifier, SiteBoss};

fn row_at(ctx: &ReducerContext, q: i32, r: i32) -> Option<Corruption> {
    ctx.db.corruption().key().find(co::key(co::area_of(q, r)))
}

pub fn level_at(ctx: &ReducerContext, q: i32, r: i32) -> u32 {
    row_at(ctx, q, r).map_or(0, |c| c.level)
}

pub fn taken_over_near(ctx: &ReducerContext, v: &idlecore_core::villages::Village) -> bool {
    ctx.db.corruption().iter().any(|c| c.level >= co::FULL && co::village_gap(v, (c.area_q, c.area_r)) <= 1)
}

fn area(c: &Corruption) -> Area {
    (c.area_q, c.area_r)
}

fn save(ctx: &ReducerContext, c: Corruption) {
    ctx.db.corruption().key().update(c);
}

pub fn tick(ctx: &ReducerContext, now: u64) {
    let people: Vec<Player> = crate::player::online_players(ctx)
        .filter(|p| crate::combat::is_alive(p, now) && !p.address.starts_with("bot-") && !idlecore_core::depths::inside(p.position_x, p.position_y))
        .collect();
    if now % co::STEP_SECS == 0 {
        spread(ctx, &people, now);
        guard_spots(ctx, now);
    }
    if now % co::STEP_SECS == 3 {
        for p in &people {
            grow_spot(ctx, p, now);
            wake_boss(ctx, p, now);
        }
    }
}

fn spread(ctx: &ReducerContext, people: &[Player], now: u64) {
    let homes: BTreeMap<Area, ()> = people.iter().map(|p| (co::area_of(p.hex_q, p.hex_r), ())).collect();
    for c in ctx.db.corruption().iter().collect::<Vec<_>>() {
        let calm_over = c.level == 0 && c.cleansed_until <= now;
        if calm_over || co::drop_out(c.updated_at.max(c.cleansed_until), now) {
            wipe(ctx, c.key);
            ctx.db.corruption().key().delete(c.key);
            continue;
        }
        if c.level == 0 || !homes.keys().any(|h| co::gap(*h, area(&c)) <= co::NEAR_AREAS) {
            continue;
        }
        let slow = crate::works::wall_slow(ctx, area(&c));
        let level = co::grown(c.level, 1, slow);
        save(ctx, Corruption { level, updated_at: now, ..c });
    }
    let mut rng = ctx.rng();
    for home in homes.keys() {
        let near: Vec<Corruption> = co::neighbours(*home, co::NEAR_AREAS).filter_map(|a| ctx.db.corruption().key().find(co::key(a))).collect();
        let active = near.iter().filter(|c| c.level > 0).count();
        let odds = if active == 0 { 10 } else { 200 };
        if active >= co::MAX_NEAR || rng.gen_range(0..odds) != 0 {
            continue;
        }
        let Some(a) = co::seed_choice(*home, |a| near.iter().any(|c| area(c) == a), rng.gen::<u64>()) else { continue };
        ctx.db.corruption().insert(Corruption {
            key: co::key(a),
            area_q: a.0,
            area_r: a.1,
            level: co::SEED_LEVEL,
            updated_at: now,
            boss_mob: 0,
            boss_at: 0,
            cleansed_until: 0,
            cleansed_at: 0,
        });
        spacetimedb::log::info!("CORRUPTION-SEED {a:?}");
    }
}

fn open_ground(ctx: &ReducerContext, me: (f64, f64), a: Area, min: f64, max: f64) -> Option<(f64, f64)> {
    let mut rng = ctx.rng();
    (0..10).find_map(|_| {
        let (t, d) = (rng.gen_range(0.0..std::f64::consts::TAU), rng.gen_range(min..max));
        let at = (me.0 + t.cos() * d, me.1 + t.sin() * d);
        let (q, r) = global_to_tile(at.0, at.1);
        let ok = co::area_of(q, r) == a && earth::is_spawnable_tile(q, r) && !crate::housing::built_near(ctx, at);
        ok.then_some(at)
    })
}

fn spots_in(ctx: &ReducerContext, key: u64) -> Vec<CorruptionSpot> {
    ctx.db.corruption_spot().spots_by_area().filter(key).collect()
}

fn grow_spot(ctx: &ReducerContext, p: &Player, now: u64) {
    let Some(c) = row_at(ctx, p.hex_q, p.hex_r).filter(|c| (co::SPOT_FROM..co::FULL).contains(&c.level)) else { return };
    let me = (p.position_x, p.position_y);
    let spots = spots_in(ctx, c.key);
    if spots.len() >= co::SPOTS_PER_AREA || spots.iter().any(|s| dist(me, (s.x, s.y)) < co::SPOT_MAX * 1.5) {
        return;
    }
    let Some(at) = open_ground(ctx, me, area(&c), co::SPOT_MIN, co::SPOT_MAX) else { return };
    let (q, r) = global_to_tile(at.0, at.1);
    let Some(biome) = earth::biome_at_tile(q, r) else { return };
    let spot = ctx.db.corruption_spot().insert(CorruptionSpot { spot_id: 0, area: c.key, x: at.0, y: at.1, hex_q: q, hex_r: r, guards: co::SPOT_GUARDS as u32, born_at: now });
    let level = (zones::zone_level(q, r) + 1).min(zones::LEVEL_CAP);
    let roster = ac::biome_roster(biome);
    let mut rng = ctx.rng();
    for i in 0..co::SPOT_GUARDS {
        let t = i as f64 / co::SPOT_GUARDS as f64 * std::f64::consts::TAU;
        let near = (at.0 + t.cos() * 5.0, at.1 + t.sin() * 5.0);
        let near = if earth::is_land_global(near.0, near.1) { near } else { at };
        let elite = i == 0;
        let affixes = if elite { idlecore_core::affixes::roll(level, |n| rng.gen_range(0..n)) } else { 0 };
        crate::roam::spawn_one(ctx, roster[rng.gen_range(0..roster.len())], near, level, elite, affixes, co::spot_pack(spot.spot_id), now);
    }
}

fn guard_spots(ctx: &ReducerContext, now: u64) {
    let spots: Vec<CorruptionSpot> = ctx.db.corruption_spot().iter().collect();
    if spots.is_empty() {
        return;
    }
    let packs = pack_sizes(ctx);
    for s in spots {
        let gone = now >= s.born_at + co::SPOT_TTL_SECS || ctx.db.corruption().key().find(s.area).is_none_or(|c| c.level == 0);
        if gone {
            ctx.db.corruption_spot().spot_id().delete(s.spot_id);
            continue;
        }
        let guards = packs.get(&co::spot_pack(s.spot_id)).copied().unwrap_or(0);
        if guards != s.guards {
            ctx.db.corruption_spot().spot_id().update(CorruptionSpot { guards, ..s });
        }
    }
}

pub fn pack_sizes(ctx: &ReducerContext) -> HashMap<u64, u32> {
    let mut out = HashMap::new();
    for m in ctx.db.mob().iter() {
        *out.entry(m.pack_id).or_insert(0) += 1;
    }
    out
}

fn wake_boss(ctx: &ReducerContext, p: &Player, now: u64) {
    let Some(mut c) = row_at(ctx, p.hex_q, p.hex_r).filter(|c| c.level >= co::FULL) else { return };
    if c.boss_mob != 0 && ctx.db.mob().mob_id().find(c.boss_mob).is_some() {
        return;
    }
    if c.boss_at != 0 && now < c.boss_at + co::BOSS_RETURN_SECS {
        return;
    }
    let a = area(&c);
    let Some(at) = open_ground(ctx, (p.position_x, p.position_y), a, 40.0, 65.0) else { return };
    let (q, r) = global_to_tile(at.0, at.1);
    let region = co::region(a);
    let level = (zones::zone_level(q, r) + co::BOSS_LEVEL_BONUS).min(zones::LEVEL_CAP + co::BOSS_LEVEL_BONUS);
    let Some(m) = spawn_boss(ctx, region, at, level, co::boss_pack(a), now) else { return };
    c.boss_mob = m;
    c.boss_at = now;
    spacetimedb::log::info!("CORRUPTION-BOSS {a:?} {} lvl {level}", region.boss_name);
    save(ctx, c);
}

pub fn spawn_boss(ctx: &ReducerContext, region: &lm::Region, at: (f64, f64), level: u32, pack: u64, now: u64) -> Option<u64> {
    let mut rng = ctx.rng();
    let affixes = idlecore_core::affixes::roll(level.max(20), |n| rng.gen_range(0..n)) & !idlecore_core::affixes::SUMMONER;
    let mut m = crate::roam::spawn_one(ctx, region.boss, at, level, true, affixes, pack, now)?;
    m.max_hp = m.max_hp.saturating_mul(lm::BOSS_HP_MULT);
    m.hp = m.max_hp;
    let id = m.mob_id;
    ctx.db.site_boss().insert(SiteBoss { mob_id: id, name: region.boss_name.to_string(), level: m.mob_level, x: at.0, y: at.1, hex_q: m.hex_q, hex_r: m.hex_r });
    ctx.db.mob().mob_id().update(m);
    Some(id)
}

fn helped(ctx: &ReducerContext, area: u64, who: &str, points: u32) {
    if who.starts_with("bot-") {
        return;
    }
    let key = format!("{area}|{who}");
    match ctx.db.purifier().key().find(&key) {
        Some(mut p) => {
            p.points = p.points.saturating_add(points);
            ctx.db.purifier().key().update(p);
        }
        None => {
            ctx.db.purifier().insert(Purifier { key, area, player: who.to_string(), points });
        }
    }
}

fn wipe(ctx: &ReducerContext, area: u64) {
    for p in ctx.db.purifier().purifiers_by_area().filter(area).collect::<Vec<_>>() {
        ctx.db.purifier().key().delete(p.key);
    }
    for s in spots_in(ctx, area) {
        ctx.db.corruption_spot().spot_id().delete(s.spot_id);
    }
}

pub fn deed(ctx: &ReducerContext, tile: (i32, i32), who: &str, deed: Deed, now: u64) {
    let Some(mut c) = row_at(ctx, tile.0, tile.1).filter(|c| c.level > 0 && c.level < co::FULL) else { return };
    let Some(p) = find_player(ctx, who) else { return };
    let group = crate::party::share_targets(ctx, &p);
    for g in &group {
        helped(ctx, c.key, &g.address, deed.help());
    }
    let people = ctx.db.purifier().purifiers_by_area().filter(c.key).count();
    let power = crate::constellation::bonus(ctx, who, cs::DAWN);
    c.level = c.level.saturating_sub(co::relief(deed, people, power));
    c.updated_at = now;
    if c.level == 0 { cleanse(ctx, c, 1, now) } else { save(ctx, c) }
}

pub fn on_kill(ctx: &ReducerContext, m: &Mob, killer: &str, now: u64) {
    deed(ctx, (m.hex_q, m.hex_r), killer, if m.elite { Deed::Elite } else { Deed::Kill }, now);
}

pub fn on_boss_down(ctx: &ReducerContext, a: Area, winners: &[String], now: u64) {
    let Some(c) = ctx.db.corruption().key().find(co::key(a)) else { return };
    for w in winners {
        helped(ctx, c.key, w, co::MIN_HELP);
    }
    cleanse(ctx, c, 3, now);
}

fn cleanse(ctx: &ReducerContext, mut c: Corruption, mult: u32, now: u64) {
    let helpers: Vec<Purifier> = ctx.db.purifier().purifiers_by_area().filter(c.key).filter(|p| p.points >= co::MIN_HELP).collect();
    for h in &helpers {
        if let Some(mut p) = find_player(ctx, &h.player) {
            crate::economy::add_purity(ctx, &mut p, co::CLEANSE_POINTS * mult);
        }
        bless(ctx, &h.player, co::BLESSING_SECS, now);
    }
    spacetimedb::log::info!("CORRUPTION-CLEANSED {:?} by {}", area(&c), helpers.len());
    wipe(ctx, c.key);
    c.level = 0;
    c.boss_mob = 0;
    c.boss_at = 0;
    c.updated_at = now;
    c.cleansed_at = now;
    c.cleansed_until = now + co::CALM_SECS;
    save(ctx, c);
}

pub fn bless(ctx: &ReducerContext, who: &str, secs: u64, now: u64) {
    match ctx.db.blessing().player().find(who.to_string()) {
        Some(mut b) => {
            b.until = b.until.max(now + secs);
            ctx.db.blessing().player().update(b);
        }
        None => {
            ctx.db.blessing().insert(Blessing { player: who.to_string(), until: now + secs, prayed_at: 0 });
        }
    }
}

pub fn blessed_xp(ctx: &ReducerContext, who: &str, xp: u64, now: u64) -> u64 {
    let until = ctx.db.blessing().player().find(who.to_string()).map_or(0, |b| b.until);
    co::blessed(xp, until, now)
}

pub fn purify_refusal(alive: bool, distance: f64, guards: u32) -> Option<&'static str> {
    if !alive {
        Some("Morto")
    } else if distance > co::REACH {
        Some("Chegue mais perto da fenda")
    } else if guards > 0 {
        Some("Derrote os guardiões da fenda primeiro")
    } else {
        None
    }
}

pub fn purify(ctx: &ReducerContext, address: &str, spot_id: u64) -> Result<(), String> {
    let now = now_secs(ctx);
    let mut p = find_player(ctx, address).ok_or(nt::NO_PLAYER)?;
    let s = ctx.db.corruption_spot().spot_id().find(spot_id).ok_or(nt::FENDA_FOI_FECHADA)?;
    let guards = ctx.db.mob().mob_by_pack().filter(co::spot_pack(spot_id)).count() as u32;
    let away = dist((p.position_x, p.position_y), (s.x, s.y));
    if let Some(why) = purify_refusal(crate::combat::is_alive(&p, now), away, guards) {
        return Err(why.to_string());
    }
    ctx.db.corruption_spot().spot_id().delete(spot_id);
    crate::economy::add_purity(ctx, &mut p, Deed::Spot.help());
    add_gold(ctx, &mut p, 10 + 2 * u64::from(zones::zone_level(s.hex_q, s.hex_r)), "purify");
    ctx.db.player().address().update(p);
    deed(ctx, (s.hex_q, s.hex_r), address, Deed::Spot, now);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rift_closes_only_up_close_and_unguarded() {
        assert_eq!(purify_refusal(true, 3.0, 0), None);
        assert!(purify_refusal(false, 3.0, 0).is_some());
        assert!(purify_refusal(true, co::REACH + 0.1, 0).unwrap().contains("perto"));
        assert!(purify_refusal(true, 3.0, 1).unwrap().contains("guardiões"));
    }
}
