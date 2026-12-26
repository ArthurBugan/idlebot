use idlecore_core::notices as nt;
use spacetimedb::{rand::Rng, ReducerContext, Table};

use idlecore_core::action_combat as ac;
use idlecore_core::bag;
use idlecore_core::constellation as cs;
use idlecore_core::corruption as co;
use idlecore_core::mob_config as cfg;
use idlecore_core::player_combat as combat;
use idlecore_core::powers::{self as pw, Power};

use crate::combat::{emit_player_event, is_alive};
use crate::objects::{add_item, put_back};
use crate::types::{gear, ground_item, player, Gear, GroundItem, Mob, Player, CE_PICKUP};

const BOW_DROP_ARROWS: u64 = 20;

fn drop_at(ctx: &ReducerContext, m: &Mob) -> (f64, f64) {
    let mut rng = ctx.rng();
    let a: f64 = rng.gen_range(0.0..std::f64::consts::TAU);
    let r: f64 = rng.gen_range(0.5..2.5);
    (m.position_x + a.cos() * r, m.position_y + a.sin() * r)
}

fn put_gear(ctx: &ReducerContext, m: &Mob, g: &ac::GearRoll, owner: &str, now_s: u64) {
    let (x, y) = drop_at(ctx, m);
    ctx.db.ground_item().insert(GroundItem {
        drop_id: 0,
        position_x: x,
        position_y: y,
        kind: "gear".to_string(),
        qty: 1,
        slot: g.slot,
        weapon_id: g.weapon_id,
        base: g.base.clone(),
        name: g.name.clone(),
        rarity: g.rarity,
        item_level: g.item_level,
        dmg: g.dmg,
        def: g.def,
        hp: g.hp,
        crit_pct: g.crit_pct,
        owner_lock: owner.to_string(),
        lock_until: now_s + ac::DROP_LOCK_SECS,
        dropped_at: now_s,
        expires_at: now_s + ac::DROP_LIFETIME_SECS,
    });
}

fn put_material(ctx: &ReducerContext, m: &Mob, item: &str, qty: u32, owner: &str, now_s: u64) {
    let (x, y) = drop_at(ctx, m);
    ctx.db.ground_item().insert(GroundItem {
        drop_id: 0,
        position_x: x,
        position_y: y,
        kind: item.to_string(),
        qty,
        slot: 0,
        weapon_id: 0,
        base: item.to_string(),
        name: item.to_string(),
        rarity: 0,
        item_level: 0,
        dmg: 0,
        def: 0,
        hp: 0,
        crit_pct: 0,
        owner_lock: owner.to_string(),
        lock_until: now_s + ac::DROP_LOCK_SECS,
        dropped_at: now_s,
        expires_at: now_s + ac::DROP_LIFETIME_SECS,
    });
}

pub const DEATH_DROP_LOCK_SECS: u64 = 120;
pub const DEATH_DROP_LIFETIME_SECS: u64 = 600;

pub fn drop_on_death(ctx: &ReducerContext, address: &str, x: f64, y: f64, now_s: u64, guard_secs: u64) {
    use crate::types::player_item;
    let items: Vec<(String, u64)> = ctx
        .db
        .player_item()
        .items_by_player()
        .filter(address)
        .map(|i| (i.item.clone(), i.count))
        .collect();
    let level = crate::economy::find_player(ctx, address).map_or(1, |p| p.level);
    let pct = pw::death_loss_pct(level, crate::powers::of(ctx, address).of(Power::SafePack));
    let mut n = 0u32;
    for (item, count) in items {
        let lost = count * pct / 100;
        if lost == 0 || !crate::objects::remove_item(ctx, address, &item, lost) {
            continue;
        }
        let a = n as f64 * 2.399;
        let r = 0.8 + 0.35 * n as f64;
        n += 1;
        ctx.db.ground_item().insert(GroundItem {
            drop_id: 0,
            position_x: x + a.cos() * r,
            position_y: y + a.sin() * r,
            kind: item.clone(),
            qty: lost.min(u32::MAX as u64) as u32,
            slot: 0,
            weapon_id: 0,
            base: item.clone(),
            name: item,
            rarity: 0,
            item_level: 0,
            dmg: 0,
            def: 0,
            hp: 0,
            crit_pct: 0,
            owner_lock: address.to_string(),
            lock_until: now_s + guard_secs,
            dropped_at: now_s,
            expires_at: now_s + DEATH_DROP_LIFETIME_SECS,
        });
    }
    if n > 0 {
        spacetimedb::log::info!("DEATH-DROP {address}: {n} stacks at ({x:.1},{y:.1})");
    }
}

fn biome_of(m: &Mob) -> Option<idlecore_core::earth::Biome> {
    idlecore_core::earth::biome_at_tile(m.hex_q, m.hex_r)
}

fn boss_rewards(ctx: &ReducerContext, m: &Mob, winners: Vec<String>, xp_mult: u64, now_s: u64) {
    let relic = idlecore_core::landmarks::site_of_pack(m.pack_id).map(|s| s.region.relic).or_else(|| co::area_of_boss_pack(m.pack_id).map(|a| co::region(a).relic));
    let mut r = ac::Roller::new(ctx.random::<u64>());
    for w in winners {
        let Some(mut p) = crate::economy::find_player(ctx, &w) else { continue };
        for _ in 0..idlecore_core::world_boss::GEAR_PER_CONTRIBUTOR {
            let g = ac::roll_gear(&mut r, m.mob_level.max(1), 2);
            put_gear(ctx, m, &g, &w, now_s);
        }
        if let Some(relic) = relic {
            put_material(ctx, m, relic, 1, &w, now_s);
        }
        for (grade, qty) in idlecore_core::upgrade::boss_drops(m.mob_level.max(1)) {
            put_material(ctx, m, &grade.item(), qty, &w, now_s);
        }
        if let Some(b) = idlecore_core::blueprints::boss_scroll(m.mob_level, biome_of(m), || r.below(1_000_000)) {
            put_material(ctx, m, &idlecore_core::blueprints::scroll_item(b.id), 1, &w, now_s);
        }
        let xp = idlecore_core::zones::kill_xp(m.mob_level.max(1), p.level.max(1), xp_mult);
        let xp = crate::corruption::blessed_xp(ctx, &w, xp, now_s);
        crate::economy::add_gold(ctx, &mut p, idlecore_core::zones::kill_gold(m.mob_level, xp_mult), "world_boss");
        if xp > 0 {
            crate::economy::add_xp(ctx, &mut p, xp, "world_boss");
        }
        crate::quests::record_boss(ctx, &w, m);
    }
}

pub fn on_roamer_kill(ctx: &ReducerContext, m: &Mob, kind: &cfg::MobKind, killer: &str, now_s: u64) {
    if idlecore_core::live::is_live(killer) {
        crate::minds::credit(ctx, killer, idlecore_core::live_mind::PURPOSE_STRENGTH, 1);
    }
    crate::live_events::on_kill(ctx, m, killer);
    if crate::world_boss::is_boss(ctx, m.mob_id) {
        let winners = crate::world_boss::on_killed(ctx, m, now_s);
        boss_rewards(ctx, m, winners, idlecore_core::world_boss::XP_MULT, now_s);
        return;
    }
    crate::roam::rest_ground(ctx, m, now_s);
    crate::sites::on_guard_down(ctx, m, killer, now_s);
    if crate::sites::is_boss(ctx, m.mob_id) {
        let winners = crate::world_boss::contributors(ctx, m.mob_id);
        crate::sites::forget_boss(ctx, m.mob_id);
        let area = co::area_of_boss_pack(m.pack_id);
        if let Some(a) = area {
            crate::corruption::on_boss_down(ctx, a, &winners, now_s);
        }
        boss_rewards(ctx, m, winners, if area.is_some() { co::BOSS_XP_MULT } else { idlecore_core::landmarks::BOSS_XP_MULT }, now_s);
        return;
    }
    let boss = ac::is_colossal(kind.name);
    let luck = if boss { 2 } else if m.elite { 1 } else { 0 };
    let mut r = ac::Roller::new(ctx.random::<u64>());
    let gear_drops = if boss {
        2
    } else if m.elite || r.below(100) < 8 {
        1
    } else {
        0
    };
    for _ in 0..gear_drops {
        let g = ac::roll_gear(&mut r, m.mob_level.max(1), luck);
        put_gear(ctx, m, &g, killer, now_s);
    }
    for (item, qty) in idlecore_core::crafting::roll_drops(kind.name, || r.below(1_000_000)) {
        put_material(ctx, m, item, qty, killer, now_s);
    }
    if idlecore_core::crafting::prime_cut(kind.name, m.mob_level, u64::from(r.below(1_000_000))) {
        put_material(ctx, m, idlecore_core::crafting::PRIME_MEAT, 1, killer, now_s);
    }
    if let Some(b) = idlecore_core::blueprints::scroll_drop(m.mob_level, m.elite || boss, biome_of(m), || r.below(1_000_000)) {
        put_material(ctx, m, &idlecore_core::blueprints::scroll_item(b.id), 1, killer, now_s);
    }
    if boss {
        for (grade, qty) in idlecore_core::upgrade::boss_drops(m.mob_level.max(1)) {
            put_material(ctx, m, &grade.item(), qty, killer, now_s);
        }
    } else if let Some((grade, qty)) = idlecore_core::upgrade::mob_drop(m.mob_level.max(1), m.elite, || r.below(1_000_000)) {
        put_material(ctx, m, &grade.item(), qty, killer, now_s);
    }
    let mult = if boss { 6 } else if m.elite { 3 } else { 1 };
    let danger = co::reward_pct(crate::corruption::level_at(ctx, m.hex_q, m.hex_r));
    crate::corruption::on_kill(ctx, m, killer, now_s);
    if let Some(k) = crate::economy::find_player(ctx, killer) {
        let group = crate::party::share_targets(ctx, &k);
        let n = group.len();
        let helpers: Vec<String> = group.iter().map(|p| p.address.clone()).collect();
        for mut p in group {
            let gold = idlecore_core::party::share_xp(idlecore_core::zones::kill_gold(m.mob_level.max(1), if kind.name == ac::GOLDEN_SLIME { ac::GOLDEN_GOLD_MULT } else { mult }) * danger / 100, n);
            let gold = cs::raise(gold, crate::constellation::bonus(ctx, &p.address, cs::FORTUNE) + crate::powers::of(ctx, &p.address).of(Power::GoldFind));
            crate::economy::add_gold(ctx, &mut p, gold, "kill_gold");
            let xp = idlecore_core::zones::kill_xp(m.mob_level.max(1), p.level.max(1), mult);
            let xp = idlecore_core::party::share_xp(xp * danger / 100, n);
            let xp = crate::corruption::blessed_xp(ctx, &p.address, xp, now_s);
            if xp > 0 {
                crate::economy::add_xp(ctx, &mut p, xp, if n > 1 { "party_kill" } else { "roamer_kill" });
            }
            crate::quests::record_kill(ctx, &p.address, m);
        }
        crate::region_events::on_kill(ctx, m, &helpers, now_s);
    }
}

pub fn pickup_pass(ctx: &ReducerContext, now_ms: u64) {
    let now_s = now_ms / 1000;
    let drops: Vec<GroundItem> = ctx.db.ground_item().iter().collect();
    if drops.is_empty() {
        return;
    }
    let players: Vec<Player> = crate::player::online_players(ctx)
        .filter(|p| is_alive(p, now_s))
        .collect();
    let reach: std::collections::HashMap<String, f64> = players.iter().map(|p| (p.address.clone(), crate::pets::reach(ctx, &p.address))).collect();
    for d in drops {
        if d.expires_at <= now_s {
            ctx.db.ground_item().drop_id().delete(d.drop_id);
            continue;
        }
        let taker = players
            .iter()
            .filter(|p| idlecore_core::live::shared_drop(&d.owner_lock, &p.address) || bag::may_take(&d.owner_lock, d.lock_until, now_s, &p.address, |o| crate::party::same_party(ctx, o, &p.address)))
            .filter(|p| {
                let (dx, dy) = (p.position_x - d.position_x, p.position_y - d.position_y);
                (dx * dx + dy * dy).sqrt() <= reach.get(&p.address).copied().unwrap_or(ac::PICKUP_RADIUS)
            })
            .min_by(|a, b| {
                let da = (a.position_x - d.position_x).powi(2) + (a.position_y - d.position_y).powi(2);
                let db = (b.position_x - d.position_x).powi(2) + (b.position_y - d.position_y).powi(2);
                da.total_cmp(&db)
            });
        let Some(p) = taker else { continue };
        if idlecore_core::live::is_live(&p.address) {
            crate::minds::credit(ctx, &p.address, idlecore_core::live_mind::PURPOSE_WEALTH, 1);
        }
        let tossed = bag::tossed_by(&d.owner_lock).is_some();
        if d.kind == "gear" {
            let held = ctx.db.gear().gear_by_owner().filter(&p.address).filter(|g| !g.equipped).count();
            if held >= ac::GEAR_BAG_CAP {
                continue;
            }
            let better = is_upgrade(ctx, &p.address, d.slot, ac::gear_score(d.dmg, d.def, d.hp, d.crit_pct));
            if !tossed {
                crate::announce::found(ctx, &p.address, &d.name, d.rarity);
            }
            crate::ledger::gear(ctx, &p.address, &d.name, 1);
            ctx.db.gear().insert(Gear {
                gear_id: 0,
                owner: p.address.clone(),
                slot: d.slot,
                weapon_id: d.weapon_id,
                base: d.base.clone(),
                name: d.name.clone(),
                rarity: d.rarity,
                item_level: d.item_level,
                dmg: d.dmg,
                def: d.def,
                hp: d.hp,
                crit_pct: d.crit_pct,
                equipped: false,
                found_at: now_s,
            });
            if d.slot == ac::SLOT_WEAPON && !tossed {
                if let Some(ammo) = combat::weapon(d.weapon_id).and_then(|w| w.ammo) {
                    add_item(ctx, &p.address, ammo, BOW_DROP_ARROWS);
                }
            }
            emit_player_event(
                ctx,
                CE_PICKUP,
                p.hex_id,
                0,
                0,
                &idlecore_core::combat_event::pickup_detail(&d.name, d.rarity, d.qty, &p.address, better),
                now_s,
            );
            ctx.db.ground_item().drop_id().delete(d.drop_id);
            continue;
        } else if tossed {
            crate::crafting::mark_known(ctx, &p.address, &d.kind);
            put_back(ctx, &p.address, &d.kind, u64::from(d.qty));
        } else {
            add_item(ctx, &p.address, &d.kind, u64::from(d.qty));
        }
        emit_player_event(
            ctx,
            CE_PICKUP,
            p.hex_id,
            0,
            0,
            &idlecore_core::combat_event::pickup_detail(&d.name, d.rarity, d.qty, &p.address, false),
            now_s,
        );
        ctx.db.ground_item().drop_id().delete(d.drop_id);
    }
}

fn score(g: &Gear) -> u32 {
    ac::gear_score(g.dmg, g.def, g.hp, g.crit_pct)
}

fn is_upgrade(ctx: &ReducerContext, owner: &str, slot: u8, candidate: u32) -> bool {
    let current = ctx
        .db
        .gear()
        .gear_by_owner()
        .filter(owner)
        .find(|o| o.equipped && o.slot == slot);
    current.as_ref().is_none_or(|c| candidate > score(c))
}

pub fn grant_roll(ctx: &ReducerContext, owner: &str, g: ac::GearRoll) -> Gear {
    crate::ledger::gear(ctx, owner, &g.name, 1);
    crate::announce::found(ctx, owner, &g.name, g.rarity);
    ctx.db.gear().insert(Gear {
        gear_id: 0,
        owner: owner.to_string(),
        slot: g.slot,
        weapon_id: g.weapon_id,
        base: g.base,
        name: g.name,
        rarity: g.rarity,
        item_level: g.item_level,
        dmg: g.dmg,
        def: g.def,
        hp: g.hp,
        crit_pct: g.crit_pct,
        equipped: false,
        found_at: crate::types::now_secs(ctx),
    })
}

pub fn grant_common(ctx: &ReducerContext, owner: &str, slot: u8, weapon_id: u8, name: &str, def: u32) -> Gear {
    crate::ledger::gear(ctx, owner, name, 1);
    ctx.db.gear().insert(Gear {
        gear_id: 0,
        owner: owner.to_string(),
        slot,
        weapon_id,
        base: name.to_string(),
        name: name.to_string(),
        rarity: ac::RARITY_COMMON,
        item_level: 1,
        dmg: 0,
        def,
        hp: 0,
        crit_pct: 0,
        equipped: false,
        found_at: crate::types::now_secs(ctx),
    })
}

pub fn best_of_weapon(ctx: &ReducerContext, owner: &str, tier: u8) -> Option<Gear> {
    ctx.db
        .gear()
        .gear_by_owner()
        .filter(owner)
        .filter(|g| g.slot == ac::SLOT_WEAPON && g.weapon_id == tier)
        .max_by_key(score)
}

pub fn owns_base(ctx: &ReducerContext, owner: &str, base: &str) -> bool {
    ctx.db.gear().gear_by_owner().filter(owner).any(|g| g.base == base)
}

pub fn owns_tool(ctx: &ReducerContext, owner: &str, kind: &str) -> bool {
    let suffix = format!(" {kind}");
    ctx.db
        .gear()
        .gear_by_owner()
        .filter(owner)
        .any(|g| g.slot == ac::SLOT_WEAPON && (g.base == kind || g.base.ends_with(&suffix)))
}

pub fn current_defense(g: &Gear) -> u32 {
    if g.rarity != ac::RARITY_COMMON || g.slot == ac::SLOT_WEAPON {
        return g.def;
    }
    combat::armors().iter().find(|a| a.name == g.base).map_or(g.def, |a| a.def.max(g.def))
}

pub fn migrate_legacy(ctx: &ReducerContext, owner: &str) {
    use crate::objects::{count_item, remove_item};
    let Some(p) = ctx.db.player().address().find(owner.to_string()) else { return };

    for mut g in ctx.db.gear().gear_by_owner().filter(owner).collect::<Vec<_>>() {
        if g.slot == ac::SLOT_ARMOR {
            let want = ac::armor_slot(&g.base);
            if want != g.slot {
                g.slot = want;
                ctx.db.gear().gear_id().update(g);
            }
        }
    }
    for mut g in ctx.db.gear().gear_by_owner().filter(owner).collect::<Vec<_>>() {
        let def = current_defense(&g);
        if def != g.def {
            g.def = def;
            ctx.db.gear().gear_id().update(g);
        }
    }
    for w in combat::weapons().iter().filter(|w| w.id != 0) {
        let n = count_item(ctx, owner, &w.name);
        if n == 0 {
            continue;
        }
        remove_item(ctx, owner, &w.name, n);
        if best_of_weapon(ctx, owner, w.id).is_none() {
            grant_common(ctx, owner, ac::SLOT_WEAPON, w.id, &w.name, 0);
        }
    }
    let mut fresh_armor: Vec<u64> = Vec::new();
    for a in combat::armors() {
        let n = count_item(ctx, owner, &a.name);
        if n == 0 {
            continue;
        }
        remove_item(ctx, owner, &a.name, n);
        if !owns_base(ctx, owner, &a.name) {
            let g = grant_common(ctx, owner, ac::armor_slot(&a.name), 0, &a.name, a.def);
            fresh_armor.push(g.gear_id);
        }
    }

    let rows: Vec<Gear> = ctx.db.gear().gear_by_owner().filter(owner).collect();
    let weapon_on = rows.iter().any(|g| g.equipped && g.slot == ac::SLOT_WEAPON);
    if !weapon_on && p.weapon != 0 && combat::weapon(p.weapon).is_some() {
        let g = match best_of_weapon(ctx, owner, p.weapon) {
            Some(g) => g,
            None => {
                let name = combat::weapon(p.weapon).map(|w| w.name.clone()).unwrap_or_default();
                grant_common(ctx, owner, ac::SLOT_WEAPON, p.weapon, &name, 0)
            }
        };
        set_equipped(ctx, g, true);
    }
    for slot in [ac::SLOT_HELMET, ac::SLOT_ARMOR, ac::SLOT_LEGS, ac::SLOT_BOOTS] {
        let rows: Vec<Gear> = ctx.db.gear().gear_by_owner().filter(owner).filter(|g| g.slot == slot).collect();
        let on: Vec<&Gear> = rows.iter().filter(|g| g.equipped).collect();
        if on.len() > 1 {
            let keep = on.iter().max_by_key(|g| score(g)).map(|g| g.gear_id);
            for g in on.iter().filter(|g| Some(g.gear_id) != keep) {
                set_equipped(ctx, (*g).clone(), false);
            }
        } else if on.is_empty() {
            if let Some(best) = rows.iter().filter(|g| fresh_armor.contains(&g.gear_id)).max_by_key(|g| score(g)) {
                set_equipped(ctx, best.clone(), true);
            }
        }
    }
    refresh_stats(ctx, owner);
}

fn set_equipped(ctx: &ReducerContext, mut g: Gear, on: bool) {
    if g.equipped != on {
        g.equipped = on;
        ctx.db.gear().gear_id().update(g);
    }
}

pub fn refresh_stats(ctx: &ReducerContext, owner: &str) {
    let Some(mut p) = ctx.db.player().address().find(owner.to_string()) else { return };
    let (mut dmg, mut def, mut hp, mut crit) = (0u32, 0u32, 0u32, 0u32);
    let mut weapon = None;
    let mut look = 0u32;
    for g in ctx.db.gear().gear_by_owner().filter(owner).filter(|g| g.equipped) {
        if let (Some(shift), Some(mat)) = (ac::armor_look_shift(g.slot), ac::armor_material(&g.base)) {
            look |= (mat as u32 + 1) << shift;
        }
        let base_dmg = if g.slot == ac::SLOT_WEAPON { combat::weapon(g.weapon_id).map_or(0, |w| w.dmg) } else { 0 };
        let (gd, gf) = idlecore_core::upgrade::apply(g.slot, base_dmg, g.dmg, g.def, crate::upgrade::level_of(ctx, g.gear_id));
        dmg += gd;
        def += gf;
        hp += g.hp;
        crit += g.crit_pct;
        if g.slot == ac::SLOT_WEAPON {
            weapon = Some(g.weapon_id);
        }
    }
    let perk = crate::quests::perk(ctx, owner);
    let stars = crate::constellation::chart(ctx, owner);
    let powers = crate::powers::of(ctx, owner);
    p.gear_dmg = dmg + perk.dmg + cs::bonus(&stars, cs::EDGE);
    p.gear_def = def + perk.def + cs::bonus(&stars, cs::GUARD);
    let extra = hp + perk.hp + cs::bonus(&stars, cs::VITALITY);
    p.gear_hp = extra + (combat::player_max_hp(p.level) + extra) * powers.of(Power::Vitality) / 100;
    p.gear_crit = (crit + perk.crit + cs::bonus(&stars, cs::PRECISION) + powers.of(Power::Precision)).min(60);
    p.armor_look = look;
    p.weapon = weapon.filter(|w| combat::weapon(*w).is_some()).unwrap_or(0);
    ctx.db.player().address().update(p);
}

pub fn equip(ctx: &ReducerContext, owner: &str, gear_id: u64) -> Result<(), String> {
    let g = ctx.db.gear().gear_id().find(gear_id).ok_or(nt::NO_ITEM)?;
    if g.owner != owner {
        return Err(nt::NOT_YOURS.wire());
    }
    let level = crate::economy::find_player(ctx, owner).map(|p| p.level.max(1)).unwrap_or(1);
    if !g.equipped && !idlecore_core::zones::gear_level_ok(g.item_level, level) {
        return Err(nt::REQUER_NIVEL.with(&[&g.item_level.saturating_sub(2)]));
    }
    for mut o in ctx.db.gear().gear_by_owner().filter(owner).filter(|o| o.equipped && o.slot == g.slot) {
        if o.gear_id != g.gear_id {
            o.equipped = false;
            ctx.db.gear().gear_id().update(o);
        }
    }
    if !g.equipped {
        let mut g = g;
        g.equipped = true;
        ctx.db.gear().gear_id().update(g);
    }
    refresh_stats(ctx, owner);
    Ok(())
}

pub fn unequip(ctx: &ReducerContext, owner: &str, gear_id: u64) -> Result<(), String> {
    let mut g = ctx.db.gear().gear_id().find(gear_id).ok_or(nt::NO_ITEM)?;
    if g.owner != owner {
        return Err(nt::NOT_YOURS.wire());
    }
    if g.equipped {
        let slot = g.slot;
        g.equipped = false;
        ctx.db.gear().gear_id().update(g);
        if slot == ac::SLOT_WEAPON {
            if let Some(mut p) = ctx.db.player().address().find(owner.to_string()) {
                p.weapon = 0;
                ctx.db.player().address().update(p);
            }
        }
    }
    refresh_stats(ctx, owner);
    Ok(())
}

pub fn salvage(ctx: &ReducerContext, owner: &str, gear_id: u64) -> Result<(), String> {
    let g = ctx.db.gear().gear_id().find(gear_id).ok_or(nt::NO_ITEM)?;
    if g.owner != owner {
        return Err(nt::NOT_YOURS.wire());
    }
    if crate::storage::gear_locked(ctx, owner, gear_id) {
        return Err(nt::ITEM_TRAVADO_DESTRAVE.wire());
    }
    let was_weapon = g.equipped && g.slot == ac::SLOT_WEAPON;
    ctx.db.gear().gear_id().delete(gear_id);
    crate::ledger::gear(ctx, owner, &g.name, -1);
    crate::upgrade::forget(ctx, gear_id);
    let n = 1 + u64::from(g.rarity) * 2 + u64::from(g.item_level / 4);
    add_item(ctx, owner, crate::types::ITEM_BONE, n);
    if g.rarity >= ac::RARITY_RARE {
        add_item(ctx, owner, crate::types::ITEM_METAL_PART, u64::from(g.rarity));
    }
    if was_weapon {
        if let Some(mut p) = ctx.db.player().address().find(owner.to_string()) {
            p.weapon = 0;
            ctx.db.player().address().update(p);
        }
    }
    refresh_stats(ctx, owner);
    Ok(())
}

fn toss_place(ctx: &ReducerContext, p: &Player) -> (f64, f64) {
    let here = (p.position_x, p.position_y);
    let deep = crate::depths::diving(ctx, &p.address).is_some();
    bag::toss_spot(here, f64::from(p.strike_angle), crate::pets::reach(ctx, &p.address), |at| {
        (deep || idlecore_core::earth::is_land_global(at.0, at.1)) && crate::housing::clear_shot(ctx, here, at)
    })
}

pub fn toss(ctx: &ReducerContext, address: &str, item: &str, qty: u32) -> Result<(), String> {
    let p = crate::economy::find_player(ctx, address).ok_or(nt::NO_PLAYER)?;
    let now = crate::types::now_secs(ctx);
    if !is_alive(&p, now) {
        return Err(nt::DEAD.wire());
    }
    let locked = match bag::gear_id_of(item) {
        Some(id) => crate::storage::gear_locked(ctx, address, id),
        None => crate::storage::is_locked(ctx, address, item),
    };
    if locked {
        return Err(nt::TOSS_LOCKED.wire());
    }
    let mark = bag::toss_mark(address);
    if ctx.db.ground_item().iter().filter(|g| g.owner_lock == mark).count() >= bag::TOSS_MAX {
        return Err(nt::TOSS_MANY.wire());
    }
    let (position_x, position_y) = toss_place(ctx, &p);
    let mut drop = GroundItem {
        drop_id: 0,
        position_x,
        position_y,
        kind: item.to_string(),
        qty,
        slot: 0,
        weapon_id: 0,
        base: item.to_string(),
        name: item.to_string(),
        rarity: 0,
        item_level: 0,
        dmg: 0,
        def: 0,
        hp: 0,
        crit_pct: 0,
        owner_lock: mark,
        lock_until: now + bag::TOSS_BAR_SECS,
        dropped_at: now,
        expires_at: now + bag::TOSS_LIFETIME_SECS,
    };
    match bag::gear_id_of(item) {
        Some(id) => {
            let g = ctx.db.gear().gear_id().find(id).ok_or(nt::NO_ITEM)?;
            if g.owner != address {
                return Err(nt::NOT_YOURS.wire());
            }
            if g.equipped {
                return Err(nt::TOSS_WORN.wire());
            }
            if crate::upgrade::touched(ctx, id) {
                return Err(nt::TOSS_UPGRADED.wire());
            }
            ctx.db.gear().gear_id().delete(id);
            crate::ledger::gear(ctx, address, &g.name, -1);
            drop = GroundItem { kind: "gear".into(), qty: 1, slot: g.slot, weapon_id: g.weapon_id, base: g.base, name: g.name, rarity: g.rarity, item_level: g.item_level, dmg: g.dmg, def: g.def, hp: g.hp, crit_pct: g.crit_pct, ..drop };
        }
        None if qty == 0 || !crate::objects::remove_item(ctx, address, item, u64::from(qty)) => return Err(nt::NO_TEM_ITEM.wire()),
        None => {}
    }
    ctx.db.ground_item().insert(drop);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(base: &str, rarity: u8, def: u32) -> Gear {
        Gear { gear_id: 1, owner: "ana".into(), slot: ac::armor_slot(base), weapon_id: 0, base: base.into(), name: base.into(), rarity, item_level: 1, dmg: 0, def, hp: 0, crit_pct: 0, equipped: false, found_at: 0 }
    }

    #[test]
    fn crafted_armor_catches_up_with_todays_defense() {
        let a = combat::armors().iter().max_by_key(|a| a.def).unwrap();
        assert_eq!(current_defense(&piece(&a.name, ac::RARITY_COMMON, 1)), a.def);
        assert_eq!(current_defense(&piece(&a.name, ac::RARITY_COMMON, a.def + 5)), a.def + 5);
        assert_eq!(current_defense(&piece(&a.name, ac::RARITY_RARE, 1)), 1);
        assert_eq!(current_defense(&piece("Nada", ac::RARITY_COMMON, 3)), 3);
    }
}
