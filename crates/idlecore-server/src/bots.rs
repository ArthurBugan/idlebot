use idlecore_core::notices as nt;
use idlecore_core::combat_event::STATUS_ONLINE;
use spacetimedb::{ReducerContext, Table};
use idlecore_core::crafting::{self as cr, Output, Station};
use idlecore_core::world_object::{OBJ_CRAFT_BENCH, OBJ_GRASS, OBJ_LOG, OBJ_ROCK, OBJ_TREE};
use crate::objects::count_item;
use crate::types::{bot, gear, ground_deco, item_known, mob, player, player_item, tile_center, tile_id_of, world_object, Bot};

const NAMES: &[&str] = &["Ana", "Bruno", "Caio", "Duda", "Enzo", "Fefa", "Gabi", "Hugo", "Iara", "Joao", "Kai", "Lia"];
const SKINS: &[&str] = &["Alex", "Josh", "Lyria", "Manu", "Tori"];
const MAX_BOTS: usize = 12;
const SPEED: f64 = 7.0;
const STEP_S: f64 = 0.25;
const HOME_RADIUS: f64 = 22.0;

const TASK_WANDER: u8 = 0;
const TASK_FIGHT: u8 = 1;
const TASK_DECO: u8 = 2;
const TASK_OBJECT: u8 = 3;
const TASK_FLEE: u8 = 4;

const CRAFT_PLAN: &[(&str, u64)] = &[
    ("rope", 2),
    ("club", 1),
    ("workbench", 1),
    ("wood_pickaxe", 1),
    ("wood_axe", 1),
    ("bandage", 2),
    ("leather_chest", 1),
    ("leather_helmet", 1),
    ("leather_boots", 1),
    ("leather_legs", 1),
    ("wood_bow", 1),
    ("arrows", 12),
    ("potion", 2),
    ("furnace", 1),
    ("coal", 2),
    ("copper_ingot", 6),
    ("anvil", 1),
    ("copper_sword", 1),
    ("copper_pickaxe", 1),
    ("copper_chest", 1),
];

fn rng(ctx: &ReducerContext) -> u64 {
    ctx.random::<u64>()
}

pub fn spawn_near(ctx: &ReducerContext, caller: &str, count: u32) -> Result<(), String> {
    let me = crate::economy::find_player(ctx, caller).ok_or(nt::NO_PLAYER)?;
    let now = crate::types::now_secs(ctx);
    let existing: Vec<String> = ctx.db.bot().iter().map(|b| b.address).collect();
    let free = MAX_BOTS.saturating_sub(existing.len());
    let n = (count as usize).clamp(1, 8).min(free);
    if n == 0 {
        return Err(nt::EXISTEM_BOTS.with(&[&MAX_BOTS]));
    }
    let mut made = 0;
    for name in NAMES {
        if made >= n {
            break;
        }
        let address = format!("bot-{}", name.to_lowercase());
        if existing.contains(&address) || ctx.db.player().address().find(&address).is_some() {
            continue;
        }
        let outcome = crate::player::resolve_login(None, &address, "bot", now)?;
        let mut p = outcome.player;
        let a = (rng(ctx) % 6283) as f64 / 1000.0;
        let d = 6.0 + (rng(ctx) % 800) as f64 / 100.0;
        let (x, y) = (me.position_x + a.cos() * d, me.position_y + a.sin() * d);
        let (q, r) = crate::movement::tile_at(x, y);
        p.position_x = x;
        p.position_y = y;
        p.hex_q = q;
        p.hex_r = r;
        p.hex_id = tile_id_of(q, r);
        p.display_name = Some(format!("{name} (bot)"));
        p.avatar = SKINS[made % SKINS.len()].to_string();
        p.status = STATUS_ONLINE.to_string();
        p.weapon = 0;
        ctx.db.player().insert(p);
        ctx.db.bot().insert(Bot {
            address,
            home_x: x,
            home_y: y,
            goal_x: x,
            goal_y: y,
            task: TASK_WANDER,
            target_id: 0,
            next_think_ms: 0,
        });
        made += 1;
    }
    Ok(())
}

pub fn remove_all(ctx: &ReducerContext) {
    let bots: Vec<Bot> = ctx.db.bot().iter().collect();
    for b in bots {
        let items: Vec<String> = ctx.db.player_item().items_by_player().filter(&b.address).map(|i| i.key).collect();
        for k in items {
            ctx.db.player_item().key().delete(k);
        }
        crate::upgrade::forget_owner(ctx, &b.address);
        let gears: Vec<u64> = ctx.db.gear().gear_by_owner().filter(&b.address).map(|g| g.gear_id).collect();
        for g in gears {
            ctx.db.gear().gear_id().delete(g);
        }
        let known: Vec<String> = ctx.db.item_known().known_by_player().filter(&b.address).map(|k| k.key).collect();
        for k in known {
            ctx.db.item_known().key().delete(k);
        }
        ctx.db.player().address().delete(&b.address);
        ctx.db.bot().address().delete(&b.address);
    }
}

fn obj_pos(hex_id: u64, ox: f32, oy: f32) -> (f64, f64) {
    let (q, r) = crate::types::hex_coords_of(hex_id);
    let (cx, cy) = tile_center(q, r);
    (cx + ox as f64, cy + oy as f64)
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn nearest_mob(ctx: &ReducerContext, at: (f64, f64), range: f64, now_s: u64) -> Option<(u64, (f64, f64))> {
    ctx.db
        .mob()
        .iter()
        .filter(|m| crate::types::mob_is_active(m, now_s))
        .map(|m| (m.mob_id, (m.position_x, m.position_y)))
        .filter(|(_, p)| dist(*p, at) <= range)
        .min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)))
}

fn hexes_around(q: i32, r: i32) -> impl Iterator<Item = u64> {
    (-2..=2).flat_map(move |dq| (-2..=2).map(move |dr| tile_id_of(q + dq, r + dr)))
}

fn nearest_deco(ctx: &ReducerContext, q: i32, r: i32, at: (f64, f64), want: &[&str]) -> Option<(u64, (f64, f64))> {
    hexes_around(q, r)
        .flat_map(|h| ctx.db.ground_deco().deco_by_hex().filter(h).collect::<Vec<_>>())
        .filter_map(|d| {
            let y = cr::deco_yield(&d.kind)?;
            if !want.is_empty() && !y.iter().any(|(i, _)| want.contains(i)) {
                return None;
            }
            Some((d.deco_id, obj_pos(d.hex_id, d.offset_x, d.offset_y)))
        })
        .min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)))
}

fn nearest_object(ctx: &ReducerContext, q: i32, r: i32, at: (f64, f64), kinds: &[&str]) -> Option<(u64, (f64, f64))> {
    hexes_around(q, r)
        .flat_map(|h| ctx.db.world_object().object_by_hex().filter(h).collect::<Vec<_>>())
        .filter(|o| kinds.contains(&o.kind.as_str()))
        .filter(|o| o.mature_at == 0 || o.mature_at <= crate::types::now_secs(ctx))
        .map(|o| (o.object_id, obj_pos(o.hex_id, o.offset_x, o.offset_y)))
        .min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)))
}

fn owns_output(ctx: &ReducerContext, addr: &str, r: &cr::Recipe) -> u64 {
    match r.output {
        Output::Item(i, _) => count_item(ctx, addr, i),
        _ => ctx.db.gear().gear_by_owner().filter(addr).filter(|g| g.name == r.name).count() as u64,
    }
}

fn try_craft(ctx: &ReducerContext, addr: &str) -> bool {
    let p = match crate::economy::find_player(ctx, addr) {
        Some(p) => p,
        None => return false,
    };
    for (id, want) in CRAFT_PLAN {
        let Some(r) = cr::recipe(id) else { continue };
        if owns_output(ctx, addr, r) >= *want {
            continue;
        }
        if r.station == Station::Workbench && *id == "workbench" {
            continue;
        }
        if !cr::missing(r, |i| count_item(ctx, addr, i), 1).is_empty() {
            continue;
        }
        if !crate::crafting::station_near(ctx, &p, r.station) {
            continue;
        }
        if crate::crafting::craft_recipe(ctx, addr, id, 1).is_ok() {
            return true;
        }
    }
    if let Some(r) = cr::recipe("workbench") {
        if !crate::crafting::station_near(ctx, &p, Station::Workbench)
            && count_item(ctx, addr, cr::WORKBENCH) == 0
            && cr::missing(r, |i| count_item(ctx, addr, i), 1).is_empty()
        {
            return crate::crafting::craft_recipe(ctx, addr, "workbench", 1).is_ok();
        }
    }
    false
}

fn try_place_station(ctx: &ReducerContext, addr: &str) -> bool {
    let Some(p) = crate::economy::find_player(ctx, addr) else { return false };
    for (item, station) in [(cr::WORKBENCH, Station::Workbench), (cr::FURNACE, Station::Furnace), (cr::ANVIL, Station::Anvil)] {
        if count_item(ctx, addr, item) == 0 || crate::crafting::station_near(ctx, &p, station) {
            continue;
        }
        let (q, r) = (p.hex_q, p.hex_r);
        let (cx, cy) = tile_center(q, r);
        let (sx, sy) = idlecore_core::slots::slot_at_tile_offset(q, r, (p.position_x - cx) as f32, (p.position_y - cy) as f32);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1), (1, 1)] {
            let (tx, ty) = (sx + dx, sy + dy);
            if idlecore_core::slots::slot_tile(tx, ty) != (q, r) {
                continue;
            }
            let kind = station.object_kind().unwrap_or(OBJ_CRAFT_BENCH);
            if crate::objects::place_object_from_item(ctx, addr, tile_id_of(q, r), tx, ty, item, kind).is_ok() {
                return true;
            }
        }
    }
    false
}

fn wanted_materials(ctx: &ReducerContext, addr: &str) -> Vec<&'static str> {
    let mut want = Vec::new();
    for (id, n) in CRAFT_PLAN {
        let Some(r) = cr::recipe(id) else { continue };
        if owns_output(ctx, addr, r) >= *n {
            continue;
        }
        for (i, _) in cr::missing(r, |i| count_item(ctx, addr, i), 1) {
            if !want.contains(&i) {
                want.push(i);
            }
        }
        if want.len() >= 3 {
            break;
        }
    }
    want
}

fn think(ctx: &ReducerContext, b: &mut Bot, now_ms: u64) {
    let Some(p) = crate::economy::find_player(ctx, &b.address) else { return };
    let now_s = now_ms / 1000;
    let at = (p.position_x, p.position_y);
    let hp = crate::combat::hp_of(&p) as f64 / crate::combat::max_hp_of(&p).max(1) as f64;
    if hp < 0.45 {
        for item in [cr::POTION, cr::BANDAGE, cr::MUSHROOM] {
            if count_item(ctx, &b.address, item) > 0 && crate::crafting::use_item(ctx, &b.address, item).is_ok() {
                return;
            }
        }
        if nearest_mob(ctx, at, 10.0, now_s).is_some() {
            b.task = TASK_FLEE;
            b.goal_x = b.home_x + (at.0 - b.home_x).signum() * -4.0;
            b.goal_y = b.home_y + (at.1 - b.home_y).signum() * -4.0;
            return;
        }
    }
    if try_place_station(ctx, &b.address) || try_craft(ctx, &b.address) {
        b.task = TASK_WANDER;
        b.goal_x = at.0;
        b.goal_y = at.1;
        return;
    }
    if hp > 0.6 {
        if let Some((id, pos)) = nearest_mob(ctx, at, 14.0, now_s) {
            if dist(pos, (b.home_x, b.home_y)) < HOME_RADIUS * 1.6 {
                b.task = TASK_FIGHT;
                b.target_id = id;
                b.goal_x = pos.0;
                b.goal_y = pos.1;
                return;
            }
        }
    }
    let want = wanted_materials(ctx, &b.address);
    let has_pick = crate::objects::has_tool(ctx, &b.address, cr::PICKAXE);
    let mut kinds = vec![OBJ_GRASS, OBJ_LOG];
    if has_pick || want.contains(&cr::PEBBLE) {
        kinds.push(OBJ_ROCK);
    }
    if crate::objects::has_tool(ctx, &b.address, cr::AXE) {
        kinds.push(OBJ_TREE);
    }
    let wants_node = want.iter().any(|i| [cr::FIBER, cr::WOOD, cr::STONE, cr::COPPER_ORE, cr::COAL, cr::IRON_ORE].contains(i));
    if wants_node {
        if let Some((id, pos)) = nearest_object(ctx, p.hex_q, p.hex_r, at, &kinds) {
            if dist(pos, at) < 28.0 {
                b.task = TASK_OBJECT;
                b.target_id = id;
                b.goal_x = pos.0;
                b.goal_y = pos.1;
                return;
            }
        }
    }
    if let Some((id, pos)) = nearest_deco(ctx, p.hex_q, p.hex_r, at, &want) {
        if dist(pos, at) < 26.0 {
            b.task = TASK_DECO;
            b.target_id = id;
            b.goal_x = pos.0;
            b.goal_y = pos.1;
            return;
        }
    }
    let a = (rng(ctx) % 6283) as f64 / 1000.0;
    let d = (rng(ctx) % 1800) as f64 / 100.0;
    b.task = TASK_WANDER;
    b.goal_x = b.home_x + a.cos() * d;
    b.goal_y = b.home_y + a.sin() * d;
}

fn act(ctx: &ReducerContext, b: &mut Bot, now_ms: u64) -> bool {
    let Some(p) = crate::economy::find_player(ctx, &b.address) else { return true };
    let at = (p.position_x, p.position_y);
    match b.task {
        TASK_FIGHT => {
            let Some(m) = ctx.db.mob().mob_id().find(b.target_id) else { return true };
            if !crate::types::mob_is_active(&m, now_ms / 1000) {
                return true;
            }
            let mp = (m.position_x, m.position_y);
            b.goal_x = mp.0;
            b.goal_y = mp.1;
            let reach = if p.weapon >= 61 && count_item(ctx, &b.address, cr::ARROW) > 0 { 9.0 } else { 1.9 };
            if dist(mp, at) <= reach {
                b.goal_x = at.0;
                b.goal_y = at.1;
                let angle = (mp.1 - at.1).atan2(mp.0 - at.0) as f32;
                let _ = crate::combat::player_strike(ctx, &b.address, angle);
            }
            false
        }
        TASK_DECO => {
            if ctx.db.ground_deco().deco_id().find(b.target_id).is_none() {
                return true;
            }
            if dist((b.goal_x, b.goal_y), at) <= 1.6 {
                let _ = crate::crafting::gather_deco(ctx, &b.address, b.target_id);
                return true;
            }
            false
        }
        TASK_OBJECT => {
            if ctx.db.world_object().object_id().find(b.target_id).is_none() {
                return true;
            }
            if dist((b.goal_x, b.goal_y), at) <= 2.2 {
                return crate::objects::gather_object(ctx, &b.address, b.target_id).is_ok()
                    || now_ms % 4000 < 250;
            }
            false
        }
        _ => dist((b.goal_x, b.goal_y), at) <= 0.6,
    }
}

fn step_toward(ctx: &ReducerContext, b: &Bot, now_s: u64) {
    let Some(p) = crate::economy::find_player(ctx, &b.address) else { return };
    let (dx, dy) = (b.goal_x - p.position_x, b.goal_y - p.position_y);
    let d = dx.hypot(dy);
    let stop = if b.task == TASK_FIGHT { 1.4 } else { 0.0 };
    let (x, y) = if d <= stop + 1e-3 {
        (p.position_x, p.position_y)
    } else {
        let step = (SPEED * STEP_S).min(d - stop);
        (p.position_x + dx / d * step, p.position_y + dy / d * step)
    };
    let (x, y) = crate::housing::bot_step(ctx, (p.position_x, p.position_y), (x, y));
    let (q, r) = crate::movement::tile_at(x, y);
    crate::player::update_hex(ctx, &b.address, q, r, x, y, now_s);
}

pub fn tick(ctx: &ReducerContext, now_ms: u64) {
    let now_s = now_ms / 1000;
    for mut b in ctx.db.bot().iter().collect::<Vec<Bot>>() {
        let Some(mut p) = crate::economy::find_player(ctx, &b.address) else {
            ctx.db.bot().address().delete(&b.address);
            continue;
        };
        if p.status != STATUS_ONLINE {
            p.status = STATUS_ONLINE.to_string();
            ctx.db.player().address().update(p.clone());
        }
        if !crate::combat::is_alive(&p, now_s) {
            b.task = TASK_WANDER;
            b.next_think_ms = now_ms + 2000;
            ctx.db.bot().address().update(b);
            continue;
        }
        let done = act(ctx, &mut b, now_ms);
        if done || now_ms >= b.next_think_ms {
            think(ctx, &mut b, now_ms);
            b.next_think_ms = now_ms + 1200;
        }
        step_toward(ctx, &b, now_s);
        ctx.db.bot().address().update(b);
    }
}
