use std::collections::{BTreeMap, HashSet};

use spacetimedb::{rand::Rng, ReducerContext, Table};

use idlecore_core::action_combat as ac;
use idlecore_core::falls;
use idlecore_core::housing as hs;
use idlecore_core::landmarks::{self as lm, Site, SiteKind};

use crate::economy::{add_gold, add_xp, find_player};
use crate::objects::add_item;
use crate::types::{ground_deco, mob, now_secs, site_boss, site_state, site_visit, tile_id_of, world_object, Mob, Player, SiteBoss, SiteState, SiteVisit};

pub fn visit_key(site: &Site, player: &str) -> String {
    format!("{}|{player}", site.key())
}

pub fn is_boss(ctx: &ReducerContext, mob_id: u64) -> bool {
    ctx.db.site_boss().mob_id().find(mob_id).is_some()
}

pub fn inside(at: (f64, f64)) -> Option<Site> {
    let s = hs::slot_at_global(at.0, at.1);
    lm::site_at(s.0, s.1, 1)
}

pub fn tick(ctx: &ReducerContext, now: u64) {
    let over: Vec<u64> = ctx.db.site_state().iter().filter(|s| s.cleared_until <= now).map(|s| s.key).collect();
    for k in over {
        ctx.db.site_state().key().delete(k);
    }
    let mut near: BTreeMap<u64, Site> = BTreeMap::new();
    for p in crate::player::online_players(ctx).filter(|p| crate::combat::is_alive(p, now)).collect::<Vec<_>>() {
        for s in lm::sites_within(p.position_x, p.position_y, lm::GUARD_RANGE) {
            near.insert(s.key(), s);
        }
        let at = (p.position_x, p.position_y);
        if let Some(s) = inside(at) {
            discover(ctx, p, &s, now);
        } else if let Some((f, _)) = falls::nearest(at.0, at.1, falls::SEEN_WITHIN) {
            admire(ctx, p, &f, now);
        }
    }
    near.retain(|k, _| ctx.db.site_state().key().find(*k).is_none());
    if near.is_empty() {
        return;
    }
    let alive: HashSet<u64> = ctx.db.mob().iter().map(|m| m.pack_id).collect();
    for s in near.values().filter(|s| !alive.contains(&s.pack())) {
        clear_ground(ctx, s);
        spawn_guards(ctx, s, now);
    }
}

pub fn at_peace(ctx: &ReducerContext, at: (f64, f64), now: u64) -> bool {
    lm::sites_within(at.0, at.1, lm::GUARD_RANGE).any(|s| ctx.db.site_state().key().find(s.key()).is_some_and(|t| t.cleared_until > now))
}

fn discover(ctx: &ReducerContext, mut p: Player, s: &Site, now: u64) {
    if p.address.starts_with("bot-") {
        return;
    }
    let key = visit_key(s, &p.address);
    if ctx.db.site_visit().key().find(&key).is_some() {
        return;
    }
    ctx.db.site_visit().insert(SiteVisit {
        key,
        player: p.address.clone(),
        cell_x: s.cell.0,
        cell_y: s.cell.1,
        kind: s.kind.as_str().to_string(),
        found_at: now,
        opened_at: 0,
        cleared_at: 0,
    });
    add_xp(ctx, &mut p, lm::discovery_xp(s.level), "discover");
    crate::quests::record_site(ctx, &p.address, s, false);
}

fn admire(ctx: &ReducerContext, mut p: Player, f: &falls::Fall, now: u64) {
    if p.address.starts_with("bot-") {
        return;
    }
    let key = format!("{}|{}", f.key(), p.address);
    if ctx.db.site_visit().key().find(&key).is_some() {
        return;
    }
    let level = idlecore_core::zones::zone_level(f.q, f.r);
    ctx.db.site_visit().insert(SiteVisit { key, player: p.address.clone(), cell_x: f.area.0, cell_y: f.area.1, kind: falls::KIND.to_string(), found_at: now, opened_at: 0, cleared_at: 0 });
    add_xp(ctx, &mut p, lm::discovery_xp(level), "discover");
}

fn tiles(s: &Site) -> HashSet<u64> {
    let (w, h) = s.kind.size();
    (-1..=w)
        .flat_map(|x| (-1..=h).map(move |y| (x, y)))
        .map(|(x, y)| {
            let (q, r) = idlecore_core::slots::slot_tile(s.origin.0 + x, s.origin.1 + y);
            tile_id_of(q, r)
        })
        .collect()
}

fn clear_ground(ctx: &ReducerContext, s: &Site) {
    for hex in tiles(s) {
        let (q, r) = crate::types::hex_coords_of(hex);
        let covered = |ox: f32, oy: f32| {
            let c = idlecore_core::slots::slot_at_tile_offset(q, r, ox, oy);
            lm::covers(c.0, c.1)
        };
        let objects: Vec<u64> = ctx
            .db
            .world_object()
            .object_by_hex()
            .filter(hex)
            .filter(|o| o.planted_by.is_none() && covered(o.offset_x, o.offset_y))
            .map(|o| o.object_id)
            .collect();
        for id in objects {
            ctx.db.world_object().object_id().delete(id);
        }
        let deco: Vec<u64> = ctx.db.ground_deco().deco_by_hex().filter(hex).filter(|d| lm::covers(d.slot_x, d.slot_y)).map(|d| d.deco_id).collect();
        for id in deco {
            ctx.db.ground_deco().deco_id().delete(id);
        }
    }
}

fn spawn_guards(ctx: &ReducerContext, s: &Site, now: u64) {
    let Some(biome) = idlecore_core::earth::biome_at_tile(s.origin.0.div_euclid(4), s.origin.1.div_euclid(4)) else { return };
    let roster = ac::biome_roster(biome);
    let mut rng = ctx.rng();
    let mut spots = s.guard_spots(s.guards() + 1).into_iter().map(|c| hs::slot_center_global(c.0, c.1));
    for i in 0..s.guards() {
        let Some(at) = spots.next() else { break };
        let elite = i == 0 && s.kind == SiteKind::Ruin;
        let affixes = if elite { idlecore_core::affixes::roll(s.level, |n| rng.gen_range(0..n)) } else { 0 };
        crate::roam::spawn_one(ctx, roster[rng.gen_range(0..roster.len())], at, s.level, elite, affixes, s.pack(), now);
    }
    if s.kind != SiteKind::Lair {
        return;
    }
    let Some(at) = spots.next() else { return };
    let affixes = idlecore_core::affixes::roll(s.level.max(20), |n| rng.gen_range(0..n)) & !idlecore_core::affixes::SUMMONER;
    let Some(mut m) = crate::roam::spawn_one(ctx, s.region.boss, at, s.boss_level(), true, affixes, s.pack(), now) else { return };
    m.max_hp = m.max_hp.saturating_mul(lm::BOSS_HP_MULT);
    m.hp = m.max_hp;
    ctx.db.site_boss().insert(SiteBoss {
        mob_id: m.mob_id,
        name: s.region.boss_name.to_string(),
        level: m.mob_level,
        x: at.0,
        y: at.1,
        hex_q: m.hex_q,
        hex_r: m.hex_r,
    });
    ctx.db.mob().mob_id().update(m);
}

pub fn forget_boss(ctx: &ReducerContext, mob_id: u64) {
    if ctx.db.site_boss().mob_id().delete(mob_id) {
        crate::world_boss::clear_hits(ctx, mob_id);
    }
}

pub fn on_guard_down(ctx: &ReducerContext, m: &Mob, killer: &str, now: u64) {
    let Some(s) = lm::site_of_pack(m.pack_id) else { return };
    if ctx.db.mob().iter().any(|o| o.pack_id == m.pack_id && o.mob_id != m.mob_id) {
        return;
    }
    crate::shrines::mark_cleared(ctx, &s, now);
    crate::corruption::deed(ctx, (m.hex_q, m.hex_r), killer, idlecore_core::corruption::Deed::Site, now);
    let row = SiteState { key: s.key(), cleared_until: now + lm::GUARD_RETURN_SECS };
    if ctx.db.site_state().key().find(row.key).is_some() {
        ctx.db.site_state().key().update(row);
    } else {
        ctx.db.site_state().insert(row);
    }
}

pub fn open_chest(ctx: &ReducerContext, address: &str) -> Result<(), String> {
    let now = now_secs(ctx);
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or("Player not found")?;
    if !crate::combat::is_alive(&p, now) {
        return Err("Morto".to_string());
    }
    let here = (p.position_x, p.position_y);
    let s = inside(here).ok_or("Não há baú aqui")?;
    let c = s.chest();
    let at = hs::slot_center_global(c.0, c.1);
    if (at.0 - here.0).hypot(at.1 - here.1) > lm::CHEST_REACH || !crate::housing::clear_shot(ctx, here, at) {
        return Err("Longe demais do baú".to_string());
    }
    if ctx.db.site_state().key().find(s.key()).is_none_or(|t| t.cleared_until <= now) {
        return Err("Derrote os guardiões primeiro".to_string());
    }
    discover(ctx, p.clone(), &s, now);
    p = find_player(ctx, &p.address).ok_or("Player not found")?;
    let mut v = ctx.db.site_visit().key().find(visit_key(&s, &p.address)).ok_or("Lugar desconhecido")?;
    if !lm::chest_ready(v.opened_at, now) {
        return Err("Você já abriu este baú. Volte amanhã".to_string());
    }
    v.opened_at = now;
    ctx.db.site_visit().key().update(v);
    let me = p.address.clone();
    add_item(ctx, &me, s.region.relic, s.kind.relics());
    let mut r = ac::Roller::new(ctx.random::<u64>());
    if s.kind == SiteKind::Cave {
        add_item(ctx, &me, lm::chest_ore(s.level), 4 + r.below(4));
        add_item(ctx, &me, idlecore_core::crafting::COAL, 3 + r.below(4));
    } else {
        let biome = idlecore_core::earth::biome_at_tile(p.hex_q, p.hex_r);
        if let Some(b) = idlecore_core::blueprints::boss_scroll(s.boss_level(), biome, || r.below(1_000_000)) {
            add_item(ctx, &me, &idlecore_core::blueprints::scroll_item(b.id), 1);
        }
    }
    add_gold(ctx, &mut p, lm::chest_gold(s.level, s.kind), "site_chest");
    crate::quests::record_site(ctx, &me, &s, true);
    Ok(())
}
