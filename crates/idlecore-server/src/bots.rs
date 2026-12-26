use idlecore_core::notices as nt;
use idlecore_core::combat_event::STATUS_ONLINE;
use spacetimedb::{ReducerContext, Table};
use idlecore_core::crafting::{self as cr, Output, Station};
use idlecore_core::world_object::{OBJ_CRAFT_BENCH, OBJ_GRASS, OBJ_LOG, OBJ_ROCK, OBJ_TREE};
use crate::objects::count_item;
use idlecore_core::live as lv;
use idlecore_core::live_brain::{self as lb, Plan, Sight};
use idlecore_core::live_mind as lm;
use idlecore_core::fishing as fi;
use crate::types::{bot, bot_mind, fishing_cast, live_duel, live_rally, live_viewer, scenery_stump, gear, ground_deco, ground_item, item_known, mob, player, player_item, tile_center, tile_id_of, world_object, Bot};

const NAMES: &[&str] = &["Ana", "Bruno", "Caio", "Duda", "Enzo", "Fefa", "Gabi", "Hugo", "Iara", "Joao", "Kai", "Lia"];
const SKINS: &[&str] = &["Alex", "Josh", "Lyria", "Manu", "Tori"];
const MAX_BOTS: usize = 12;
const SPEED: f64 = idlecore_core::player::BASE_SPEED as f64;
const STEP_S: f64 = 0.25;

const TASK_WANDER: u8 = 0;
const TASK_FIGHT: u8 = 1;
const TASK_DECO: u8 = 2;
const TASK_OBJECT: u8 = 3;
const TASK_FLEE: u8 = 4;
const TASK_LOOT: u8 = 5;
const TASK_FISH: u8 = 6;
const TASK_TREE: u8 = 7;
const TREE_SLOTS: i32 = 7;
const TREE_SLOTS_WIDE: i32 = 13;
const SCOUT_SLOTS: i32 = 36;
const SCOUT_STRIDE: usize = 3;
const SCOUT_MIN: f64 = 12.0;
const SCOUT_MOB_RANGE: f64 = 260.0;
const LOOK_HEXES: i32 = 4;
const SKIP_MS: u64 = 40_000;
const STUCK_TICKS: u32 = 16;

thread_local! {
    static SKIP: std::cell::RefCell<std::collections::HashMap<String, Vec<(u64, u64)>>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static STUCK: std::cell::RefCell<std::collections::HashMap<String, (u64, u32, f64)>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static BLOCKED: std::cell::RefCell<std::collections::HashMap<String, u32>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static TIRED: std::cell::RefCell<std::collections::HashMap<String, (u8, u64)>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static WELCOME: std::cell::RefCell<std::collections::HashMap<String, (String, u64)>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static GREETED: std::cell::RefCell<std::collections::HashMap<String, (u64, u64)>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static SQUADS: std::cell::RefCell<(u64, std::collections::HashMap<String, String>)> = std::cell::RefCell::new((0, std::collections::HashMap::new()));
    static LAST_CRAFT: std::cell::RefCell<std::collections::HashMap<String, u64>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static RESCUED: std::cell::RefCell<std::collections::HashMap<String, (String, u64)>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static RALLIED: std::cell::RefCell<std::collections::HashMap<String, u64>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static GROUPED: std::cell::RefCell<std::collections::HashMap<String, String>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

fn skipped(addr: &str, id: u64, now_ms: u64) -> bool {
    SKIP.with(|s| s.borrow().get(addr).is_some_and(|l| l.iter().any(|(t, until)| *t == id && *until > now_ms)))
}

fn skip(addr: &str, id: u64, now_ms: u64) {
    SKIP.with(|s| {
        let mut m = s.borrow_mut();
        let l = m.entry(addr.to_string()).or_default();
        l.retain(|(_, until)| *until > now_ms);
        l.push((id, now_ms + SKIP_MS));
    });
    STUCK.with(|s| s.borrow_mut().remove(addr));
}

fn stuck(addr: &str, id: u64, gap: f64) -> u32 {
    STUCK.with(|s| {
        let mut m = s.borrow_mut();
        let e = m.entry(addr.to_string()).or_insert((id, 0, f64::MAX));
        if e.0 != id {
            *e = (id, 0, f64::MAX);
        }
        if gap < e.2 - 0.3 {
            e.1 = 0;
            e.2 = gap;
        } else {
            e.1 += 1;
        }
        e.1
    })
}

fn unstuck(addr: &str) {
    STUCK.with(|s| s.borrow_mut().remove(addr));
}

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
    ("fishing_rod", 1),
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
    let existing: Vec<String> = ctx.db.bot().iter().map(|b| b.address).filter(|a| !lv::is_live(a)).collect();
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
    let bots: Vec<Bot> = ctx.db.bot().iter().filter(|b| !lv::is_live(&b.address)).collect();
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

type MobSeen = (u64, (f64, f64), u32);

fn nearest_mob(ctx: &ReducerContext, at: (f64, f64), range: f64, now_s: u64) -> Option<(u64, (f64, f64))> {
    mobs_near(ctx, at, range, now_s, &|_, _| true, u32::MAX).0.map(|(id, pos, _)| (id, pos))
}

fn mobs_near(ctx: &ReducerContext, at: (f64, f64), range: f64, now_s: u64, ok: &dyn Fn(u64, (f64, f64)) -> bool, max_level: u32) -> (Option<MobSeen>, Option<MobSeen>) {
    let table = ctx.db.mob();
    let seen = table
        .iter()
        .filter(|m| crate::types::mob_is_active(m, now_s) && dist((m.position_x, m.position_y), at) <= range && ok(m.mob_id, (m.position_x, m.position_y)))
        .map(|m| (m.mob_id, (m.position_x, m.position_y), m.mob_level));
    lm::closest_mobs(seen, at, max_level)
}

fn nearest_drop(ctx: &ReducerContext, addr: &str, at: (f64, f64), now_s: u64, ok: &dyn Fn(u64, (f64, f64)) -> bool) -> Option<(u64, (f64, f64))> {
    ctx.db
        .ground_item()
        .iter()
        .filter(|d| d.expires_at > now_s && dist((d.position_x, d.position_y), at) <= lb::LOOT_REACH && ok(d.drop_id, (d.position_x, d.position_y)))
        .filter(|d| idlecore_core::bag::may_take(&d.owner_lock, d.lock_until, now_s, addr, |o| crate::party::same_party(ctx, o, addr)))
        .map(|d| (d.drop_id, (d.position_x, d.position_y)))
        .min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)))
}

fn nearest_water(q: i32, r: i32, at: (f64, f64)) -> Option<(f64, f64)> {
    (-5..=5)
        .flat_map(|dq| (-5..=5).map(move |dr| (q + dq, r + dr)))
        .filter(|(wq, wr)| fi::water_at_tile(*wq, *wr).is_some())
        .map(|(wq, wr)| tile_center(wq, wr))
        .min_by(|a, b| dist(*a, at).total_cmp(&dist(*b, at)))
}

fn nearest_water_wide(at: (f64, f64)) -> Option<(f64, f64)> {
    let (q, r) = crate::movement::tile_at(at.0, at.1);
    (-11..=11)
        .flat_map(|dq| (-11..=11).map(move |dr| (q + dq, r + dr)))
        .filter(|(wq, wr)| fi::water_at_tile(*wq, *wr).is_some())
        .map(|(wq, wr)| tile_center(wq, wr))
        .min_by(|a, b| dist(*a, at).total_cmp(&dist(*b, at)))
}

fn is_water(x: f64, y: f64) -> bool {
    let (q, r) = crate::movement::tile_at(x, y);
    fi::water_at_tile(q, r).is_some()
}

fn shore(at: (f64, f64), water: (f64, f64)) -> ((f64, f64), (f64, f64)) {
    let d = dist(at, water).max(1e-6);
    let (ux, uy) = ((at.0 - water.0) / d, (at.1 - water.1) / d);
    let mut back = 3.0;
    while back < d && is_water(water.0 + ux * back, water.1 + uy * back) {
        back += 2.0;
    }
    let stand = (water.0 + ux * (back + 1.5), water.1 + uy * (back + 1.5));
    let cast = (water.0 + ux * (back - 2.0).max(0.0), water.1 + uy * (back - 2.0).max(0.0));
    (stand, cast)
}

fn equip_best(ctx: &ReducerContext, addr: &str, level: u32) {
    let owned: Vec<crate::types::Gear> = ctx.db.gear().gear_by_owner().filter(addr).collect();
    let mut slots: Vec<u8> = owned.iter().map(|g| g.slot).collect();
    slots.sort_unstable();
    slots.dedup();
    for slot in slots {
        let best = owned
            .iter()
            .filter(|g| g.slot == slot && idlecore_core::zones::gear_level_ok(g.item_level, level.max(1)))
            .max_by_key(|g| (lb::gear_score(g.dmg, g.def, g.hp, g.crit_pct), g.equipped));
        if let Some(g) = best.filter(|g| !g.equipped) {
            let _ = crate::loot::equip(ctx, addr, g.gear_id);
        }
    }
}

pub fn arm(ctx: &ReducerContext, addr: &str) {
    let armed = ctx.db.gear().gear_by_owner().filter(addr).any(|g| g.slot == idlecore_core::action_combat::SLOT_WEAPON);
    if armed {
        return;
    }
    crate::objects::add_item(ctx, addr, cr::STICK, 4);
    crate::objects::add_item(ctx, addr, cr::ROPE, 1);
    if crate::crafting::craft_recipe(ctx, addr, "club", 1).is_ok() {
        crate::objects::add_item(ctx, addr, cr::BANDAGE, 2);
        if lb::style_of(addr) == lb::Style::Fisher {
            crate::objects::add_item(ctx, addr, fi::FISHING_ROD, 1);
        }
    }
}

fn hexes_around(q: i32, r: i32) -> impl Iterator<Item = u64> {
    (-LOOK_HEXES..=LOOK_HEXES).flat_map(move |dq| (-LOOK_HEXES..=LOOK_HEXES).map(move |dr| tile_id_of(q + dq, r + dr)))
}

fn nearest_deco(ctx: &ReducerContext, q: i32, r: i32, at: (f64, f64), want: &[&str], ok: &dyn Fn(u64, (f64, f64)) -> bool) -> Option<(u64, (f64, f64))> {
    hexes_around(q, r)
        .flat_map(|h| ctx.db.ground_deco().deco_by_hex().filter(h).collect::<Vec<_>>())
        .filter_map(|d| {
            let y = cr::deco_yield(&d.kind)?;
            if !want.is_empty() && !y.iter().any(|(i, _)| want.contains(i)) {
                return None;
            }
            Some((d.deco_id, obj_pos(d.hex_id, d.offset_x, d.offset_y)))
        })
        .filter(|(id, pos)| ok(*id, *pos))
        .min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)))
}

fn scout_tree(ctx: &ReducerContext, at: (f64, f64), anchor: (f64, f64), ok: &dyn Fn(u64, (f64, f64)) -> bool) -> Option<(f64, f64)> {
    use idlecore_core::scenery as sc;
    let now = crate::types::now_secs(ctx);
    let (q, r) = crate::movement::tile_at(at.0, at.1);
    let (cx, cy) = tile_center(q, r);
    let (sx, sy) = idlecore_core::slots::slot_at_tile_offset(q, r, (at.0 - cx) as f32, (at.1 - cy) as f32);
    (-SCOUT_SLOTS..=SCOUT_SLOTS)
        .step_by(SCOUT_STRIDE)
        .flat_map(|dx| (-SCOUT_SLOTS..=SCOUT_SLOTS).step_by(SCOUT_STRIDE).map(move |dy| (sx + dx, sy + dy)))
        .filter(|(x, y)| sc::tree_at_slot(*x, *y).is_some())
        .map(|(x, y)| {
            let (tq, tr) = idlecore_core::slots::slot_tile(x, y);
            let (tx, ty) = tile_center(tq, tr);
            let (ox, oy) = idlecore_core::slots::slot_offset_in_tile(x, y);
            (sc::stump_key(x, y), (tx + ox as f64, ty + oy as f64))
        })
        .filter(|(key, p)| dist(*p, anchor) <= lv::LEASH * lm::ROAM_SHARE && dist(*p, at) > SCOUT_MIN && ok(*key, *p))
        .filter(|(key, _)| ctx.db.scenery_stump().key().find(key).is_none_or(|s| s.regrow_at <= now))
        .min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)))
        .map(|(_, p)| p)
}

fn nearest_tree(ctx: &ReducerContext, at: (f64, f64), reach: i32, ok: &dyn Fn(u64, (f64, f64)) -> bool) -> Option<(u64, (f64, f64))> {
    use idlecore_core::scenery as sc;
    let now = crate::types::now_secs(ctx);
    let (q, r) = crate::movement::tile_at(at.0, at.1);
    let (cx, cy) = tile_center(q, r);
    let (sx, sy) = idlecore_core::slots::slot_at_tile_offset(q, r, (at.0 - cx) as f32, (at.1 - cy) as f32);
    let mut spots: Vec<(u64, (f64, f64))> = (-reach..=reach)
        .flat_map(|dx| (-reach..=reach).map(move |dy| (sx + dx, sy + dy)))
        .filter_map(|(x, y)| {
            let spot = sc::tree_at_slot(x, y)?;
            let (tq, tr) = idlecore_core::slots::slot_tile(x, y);
            let (tx, ty) = tile_center(tq, tr);
            let (ox, oy) = sc::trunk_offset_in_tile(x, y, &spot);
            Some((sc::stump_key(x, y), (tx + ox as f64, ty + oy as f64)))
        })
        .filter(|(key, pos)| ok(*key, *pos))
        .collect();
    spots.sort_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)));
    spots.into_iter().find(|(key, _)| ctx.db.scenery_stump().key().find(key).is_none_or(|s| s.regrow_at <= now))
}

fn nearest_object(ctx: &ReducerContext, q: i32, r: i32, at: (f64, f64), kinds: &[&str], ok: &dyn Fn(u64, (f64, f64)) -> bool) -> Option<(u64, (f64, f64))> {
    hexes_around(q, r)
        .flat_map(|h| ctx.db.world_object().object_by_hex().filter(h).collect::<Vec<_>>())
        .filter(|o| kinds.contains(&o.kind.as_str()))
        .filter(|o| o.mature_at == 0 || o.mature_at <= crate::types::now_secs(ctx))
        .map(|o| (o.object_id, obj_pos(o.hex_id, o.offset_x, o.offset_y)))
        .filter(|(id, pos)| ok(*id, *pos))
        .min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)))
}

fn owns_output(ctx: &ReducerContext, addr: &str, r: &cr::Recipe) -> u64 {
    match r.output {
        Output::Item(i, _) => count_item(ctx, addr, i),
        _ => ctx.db.gear().gear_by_owner().filter(addr).filter(|g| g.name == r.name).count() as u64,
    }
}

fn craftable(ctx: &ReducerContext, addr: &str) -> Option<&'static str> {
    let p = crate::economy::find_player(ctx, addr)?;
    CRAFT_PLAN.iter().find_map(|(id, want)| {
        let r = cr::recipe(id)?;
        let ready = owns_output(ctx, addr, r) < *want
            && !(r.station == Station::Workbench && *id == "workbench")
            && cr::missing(r, |i| count_item(ctx, addr, i), 1).is_empty()
            && crate::crafting::station_near(ctx, &p, r.station);
        ready.then_some(*id)
    })
}

fn try_craft(ctx: &ReducerContext, addr: &str) -> Option<&'static str> {
    let p = crate::economy::find_player(ctx, addr)?;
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
            return Some(r.name);
        }
    }
    if let Some(r) = cr::recipe("workbench") {
        if !crate::crafting::station_near(ctx, &p, Station::Workbench)
            && count_item(ctx, addr, cr::WORKBENCH) == 0
            && cr::missing(r, |i| count_item(ctx, addr, i), 1).is_empty()
        {
            return crate::crafting::craft_recipe(ctx, addr, "workbench", 1).is_ok().then_some(r.name);
        }
    }
    None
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

pub struct Mate {
    pub at: (f64, f64),
    pub hp: f64,
    pub level: u32,
    pub fleeing: bool,
    pub fighting: bool,
    pub target: u64,
}

pub struct Crowd {
    pub hunted: std::collections::HashMap<u64, u32>,
    pub live: Vec<(String, (f64, f64))>,
    pub mates: std::collections::HashMap<String, Mate>,
    pub duels: Vec<crate::types::LiveDuel>,
    pub rally: Option<(u64, (f64, f64))>,
    pub squad: std::collections::HashMap<String, String>,
}

const HUNTERS_PER_MOB: u32 = 4;
const CHORE_MS: u64 = 15_000;
const TRADE_REACH: f64 = lm::GREET_REACH;
const SURPLUS: u64 = 12;
const GIVE: u64 = 4;
const GEAR_KEEP: usize = 24;

fn chore_due(addr: &str, now_ms: u64) -> bool {
    let offset = addr.bytes().fold(0u64, |h, c| h.wrapping_mul(31).wrapping_add(u64::from(c))) % CHORE_MS;
    (now_ms + offset) % CHORE_MS < 1300
}

fn learn(ctx: &ReducerContext, addr: &str, level: u32) {
    let levels = crate::skills::levels_of(ctx, addr, level);
    let ids = idlecore_core::skills::unlocked_ids(&levels);
    for (slot, id) in [(1u8, ids.last()), (2u8, ids.iter().rev().nth(1))] {
        if let Some(id) = id {
            let _ = crate::skills::equip_skill(ctx, addr, slot, id.to_string());
        }
    }
    let path = (addr.len() % idlecore_core::talents::OPTIONS) as u8;
    for tier in 0..idlecore_core::talents::TIERS as u8 {
        if crate::powers::pick(ctx, addr, tier, path).is_err() {
            let _ = crate::powers::pick(ctx, addr, tier, (path + 1) % idlecore_core::talents::OPTIONS as u8);
        }
    }
}

fn tidy(ctx: &ReducerContext, addr: &str) {
    let mut spare: Vec<crate::types::Gear> = ctx.db.gear().gear_by_owner().filter(addr).filter(|g| !g.equipped).collect();
    if spare.len() <= GEAR_KEEP {
        return;
    }
    spare.sort_by_key(|g| lb::gear_score(g.dmg, g.def, g.hp, g.crit_pct));
    let extra = spare.len() - GEAR_KEEP;
    for g in spare.into_iter().take(extra) {
        let _ = crate::loot::salvage(ctx, addr, g.gear_id);
    }
}

fn trade(ctx: &ReducerContext, addr: &str, at: (f64, f64), crowd: &Crowd) -> Option<String> {
    let (mate, _) = crowd.live.iter().filter(|(a, pos)| a != addr && dist(*pos, at) <= TRADE_REACH).min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)))?;
    for item in wanted_materials(ctx, mate) {
        if count_item(ctx, addr, item) >= SURPLUS && crate::objects::remove_item(ctx, addr, item, GIVE) {
            crate::objects::add_item(ctx, mate, item, GIVE);
            return Some(format!("deu {GIVE} {{{item}}} para {}", nick_of(ctx, mate)));
        }
    }
    None
}

fn think(ctx: &ReducerContext, b: &mut Bot, now_ms: u64, crowd: &Crowd) {
    let Some(p) = crate::economy::find_player(ctx, &b.address) else { return };
    let now_s = now_ms / 1000;
    let at = (p.position_x, p.position_y);
    let hp = crate::combat::hp_of(&p) as f64 / crate::combat::max_hp_of(&p).max(1) as f64;
    let order = crate::live::order_of(ctx, &b.address, now_s);
    let kind = order.as_ref().map_or(lv::ORDER_FREE, |o| o.0);
    let live = lv::is_live(&b.address);
    let anchor = if live { crate::live::host_spot(ctx).unwrap_or((b.home_x, b.home_y)) } else { (b.home_x, b.home_y) };
    if live {
        arm(ctx, &b.address);
    }
    equip_best(ctx, &b.address, p.level);
    if live && duel_think(b, at, now_ms, crowd) {
        return;
    }
    if chore_due(&b.address, now_ms) {
        learn(ctx, &b.address, p.level);
        tidy(ctx, &b.address);
        if live {
            if let Some(line) = trade(ctx, &b.address, at, crowd) {
                crate::live::say_as(ctx, &b.address, &line);
            }
        }
    }
    if live && hp < 1.0 && lv::aura_heals_now(now_ms, idlecore_core::combat_clock::COMBAT_TICK_MS) && crate::live::aura_of(ctx, &b.address, now_s).is_some() {
        if let Some(mut me) = ctx.db.player().address().find(b.address.clone()) {
            let max = crate::combat::max_hp_of(&me);
            me.player_hp = (crate::combat::hp_of(&me) + (max * lv::AURA_REGEN_PCT / 100).max(1)).min(max);
            ctx.db.player().address().update(me);
        }
    }
    let crafted = !try_place_station(ctx, &b.address) && !live && try_craft(ctx, &b.address).is_some();
    if crafted && live {
        crate::minds::credit(ctx, &b.address, lm::PURPOSE_CRAFTER, 1);
    }
    if kind == lv::ORDER_REST {
        for item in [cr::POTION, cr::BANDAGE, cr::MUSHROOM] {
            if hp < 0.95 && count_item(ctx, &b.address, item) > 0 && crate::crafting::use_item(ctx, &b.address, item).is_ok() {
                break;
            }
        }
    }
    if let Some((k, arg)) = &order {
        if live && matches!(*k, lv::ORDER_DUEL | lv::ORDER_GROUP | lv::ORDER_GIVE) && live_order(ctx, b, *k, arg, at, hp, now_ms, crowd) {
            let mut row = crate::minds::load(ctx, &b.address, lb::style_of(&b.address), p.level, at, now_ms);
            let m = lm::enter(&crate::minds::mind_of(&row), lm::STATE_OBEY, now_ms);
            crate::minds::put(&mut row, &m);
            crate::minds::save(ctx, row);
            return;
        }
        if *k != lv::ORDER_FIGHT && *k != lv::ORDER_GATHER && *k != lv::ORDER_CRAFT && obey(ctx, b, *k, arg, at, hp, now_ms) {
            if live {
                let mut row = crate::minds::load(ctx, &b.address, lb::style_of(&b.address), p.level, at, now_ms);
                let m = lm::enter(&crate::minds::mind_of(&row), lm::STATE_OBEY, now_ms);
                crate::minds::put(&mut row, &m);
                crate::minds::save(ctx, row);
            }
            return;
        }
    }
    let style = lb::style_for(&b.address, kind);
    let me = b.address.clone();
    let ok = move |id: u64, pos: (f64, f64)| !skipped(&me, id, now_ms) && (!live || dist(pos, anchor) <= lv::LEASH * lm::TARGET_SHARE);
    let mine = b.target_id;
    let rally_id = crowd.rally.map_or(0, |r| r.0);
    let free_mob = |id: u64, pos: (f64, f64)| ok(id, pos) && (id == mine || id == rally_id || crowd.hunted.get(&id).copied().unwrap_or(0) < HUNTERS_PER_MOB);
    let mind_row = live.then(|| crate::minds::load(ctx, &b.address, lb::style_of(&b.address), p.level, at, now_ms));
    let hunting = mind_row.as_ref().is_some_and(|m| m.purpose == lm::PURPOSE_STRENGTH) || kind == lv::ORDER_FIGHT;
    let range = if hunting || live { lb::sense(style, lv::ORDER_FIGHT) } else { lb::sense(style, kind) };
    let cap = mind_row.as_ref().map_or(u32::MAX, |m| p.level + lm::courage(lb::bravery(style), m.purpose));
    let (foe, brave_foe) = mobs_near(ctx, at, range.max(lb::FLEE_NEAR), now_s, &free_mob, cap);
    let drop = nearest_drop(ctx, &b.address, at, now_s, &ok);
    let want = if kind == lv::ORDER_GATHER { Vec::new() } else { wanted_materials(ctx, &b.address) };
    let mut kinds = vec![OBJ_GRASS, OBJ_LOG];
    if crate::objects::has_tool(ctx, &b.address, cr::PICKAXE) || want.contains(&cr::PEBBLE) {
        kinds.push(OBJ_ROCK);
    }
    if crate::objects::has_tool(ctx, &b.address, cr::AXE) {
        kinds.push(OBJ_TREE);
    }
    let object = nearest_object(ctx, p.hex_q, p.hex_r, at, &kinds, &ok).map(|(id, pos)| (TASK_OBJECT, id, pos));
    let deco = nearest_deco(ctx, p.hex_q, p.hex_r, at, &want, &ok).or_else(|| nearest_deco(ctx, p.hex_q, p.hex_r, at, &[], &ok)).map(|(id, pos)| (TASK_DECO, id, pos));
    let gathering = mind_row.as_ref().is_some_and(|m| matches!(m.purpose, lm::PURPOSE_WEALTH | lm::PURPOSE_CRAFTER)) || kind == lv::ORDER_GATHER;
    let near = [object, deco].into_iter().flatten().any(|n| dist(n.2, at) <= lm::OPPORTUNITY);
    let tree = if !live || near { None } else { nearest_tree(ctx, at, if gathering { TREE_SLOTS_WIDE } else { TREE_SLOTS }, &ok).map(|(id, pos)| (TASK_TREE, id, pos)) };
    let node = [object, deco, tree].into_iter().flatten().min_by(|a, b| dist(a.2, at).total_cmp(&dist(b.2, at)));
    let rod = count_item(ctx, &b.address, fi::FISHING_ROD) > 0;
    let water = if rod { nearest_water(p.hex_q, p.hex_r, at) } else { None };
    let fishing = ctx.db.fishing_cast().address().find(&b.address).is_some();
    let can_heal = [cr::POTION, cr::BANDAGE, cr::MUSHROOM].iter().any(|i| count_item(ctx, &b.address, i) > 0);
    let sight = Sight {
        hp,
        level: p.level,
        mob: foe.map(|(_, pos, lvl)| (dist(pos, at), lvl)),
        drop: drop.map(|(_, pos)| dist(pos, at)),
        node: node.map(|(_, _, pos)| dist(pos, at)),
        water: water.map(|w| dist(w, at)),
        rod,
        fishing,
        can_heal,
    };
    if let Some(row) = mind_row {
        let view = View { at, anchor, style, kind, foe, brave_foe, drop, node, water, fishing, crafted };
        live_mind(ctx, b, &p, row, &sight, &view, now_ms, crowd);
        return;
    }
    match lb::plan(&sight, style, kind) {
        Plan::Flee => {
            let danger = foe.map_or(at, |f| f.1);
            b.task = TASK_FLEE;
            (b.goal_x, b.goal_y) = lv::leash(anchor, lb::flee_spot(at, danger));
        }
        Plan::Heal => {
            for item in [cr::POTION, cr::BANDAGE, cr::MUSHROOM] {
                if count_item(ctx, &b.address, item) > 0 && crate::crafting::use_item(ctx, &b.address, item).is_ok() {
                    break;
                }
            }
            b.task = TASK_WANDER;
            (b.goal_x, b.goal_y) = at;
        }
        Plan::Loot => {
            let (id, pos) = drop.unwrap_or((0, at));
            b.task = TASK_LOOT;
            b.target_id = id;
            (b.goal_x, b.goal_y) = pos;
        }
        Plan::Fight => {
            let (id, pos, _) = foe.unwrap_or((0, at, 0));
            b.task = TASK_FIGHT;
            b.target_id = id;
            (b.goal_x, b.goal_y) = pos;
        }
        Plan::Gather => {
            let (task, id, pos) = node.unwrap_or((TASK_WANDER, 0, at));
            b.task = task;
            b.target_id = id;
            (b.goal_x, b.goal_y) = pos;
        }
        Plan::Fish => {
            if !fishing {
                let w = water.unwrap_or(at);
                let (stand, _) = shore(at, w);
                (b.goal_x, b.goal_y) = stand;
                (b.home_x, b.home_y) = w;
            }
            b.task = TASK_FISH;
        }
        Plan::Roam => {
            if b.task == TASK_WANDER && lb::keep_roaming((b.goal_x, b.goal_y), at, anchor) {
                return;
            }
            let a = (rng(ctx) % 6283) as f64 / 1000.0;
            let step = lb::ROAM_STEP * (0.5 + (rng(ctx) % 100) as f64 / 100.0);
            b.task = TASK_WANDER;
            (b.goal_x, b.goal_y) = if live { lb::roam_spot(anchor, at, a, step) } else { (anchor.0 + a.cos() * 18.0, anchor.1 + a.sin() * 18.0) };
        }
    }
    if live && matches!(b.task, TASK_WANDER | TASK_FLEE) {
        (b.goal_x, b.goal_y) = lv::leash(anchor, (b.goal_x, b.goal_y));
    }
}

struct View {
    at: (f64, f64),
    anchor: (f64, f64),
    style: lb::Style,
    kind: u8,
    foe: Option<MobSeen>,
    brave_foe: Option<MobSeen>,
    drop: Option<(u64, (f64, f64))>,
    node: Option<(u8, u64, (f64, f64))>,
    water: Option<(f64, f64)>,
    fishing: bool,
    crafted: bool,
}

#[allow(clippy::too_many_arguments)]
fn live_mind(ctx: &ReducerContext, b: &mut Bot, p: &crate::types::Player, mut row: crate::types::BotMind, sight: &Sight, v: &View, now_ms: u64, crowd: &Crowd) {
    let at = v.at;
    let mut m = crate::minds::mind_of(&row);
    if lm::finished(&m) {
        let title = lm::purpose_title(m.purpose);
        m = lm::advance(&m, v.style, row.done, now_ms);
        row.done += 1;
        row.base_level = p.level;
        if let Some(mut me) = ctx.db.player().address().find(b.address.clone()) {
            crate::economy::add_xp(ctx, &mut me, lm::REWARD_XP, "live_purpose");
        }
        crate::objects::add_item(ctx, &b.address, cr::POTION, 1);
        crate::live::say_as(ctx, &b.address, &format!("concluiu: {title}!"));
        crate::live::event(ctx, lv::EVENT_GOAL, &nick_of(ctx, &b.address), &b.address, row.done);
        crate::live_events::count(ctx, lm::GOAL_PURPOSE_POINTS);
    }
    if !sight.rod {
        crate::objects::add_item(ctx, &b.address, fi::FISHING_ROD, 1);
    }
    let now_s = now_ms / 1000;
    let squad_foe = squad_target(ctx, &b.address, at, now_s, crowd);
    let brave_foe = squad_foe.or(v.brave_foe);
    let brave = brave_foe.map(|(_, pos, _)| dist(pos, at));
    let rally = crowd.rally.filter(|(_, pos)| dist(*pos, at) <= lm::RALLY_REACH);
    let rescue = rescue_target(ctx, &b.address, at, now_s, crowd);
    let craft_ready = lm::craft_due(LAST_CRAFT.with(|c| c.borrow().get(&b.address).copied()), now_ms);
    let guest = WELCOME.with(|w| w.borrow().get(&b.address).filter(|(_, until)| *until > now_ms).map(|(a, _)| a.clone()));
    let welcoming = guest.as_ref().and_then(|g| crowd.live.iter().find(|(a, _)| a == g)).cloned();
    let mate = welcoming.clone().or_else(|| crowd.live.iter().filter(|(a, pos)| *a != b.address && dist(*pos, at) <= lm::SOCIAL_REACH).min_by(|x, y| dist(x.1, at).total_cmp(&dist(y.1, at))).cloned());
    let met_ms = GREETED.with(|g| g.borrow().get(&b.address).filter(|(episode, _)| *episode == m.social_ms).map(|(_, t)| *t));
    let look = lm::Look {
        hp: sight.hp,
        mob: sight.mob.map(|(d, _)| d),
        brave_mob: brave,
        drop: sight.drop,
        node: sight.node,
        water: sight.water,
        rod: sight.rod,
        fishing: v.fishing,
        can_heal: sight.can_heal,
        can_craft: craftable(ctx, &b.address).is_some(),
        ordered: false,
        mate_near: mate.is_some(),
        met_ms,
        from_anchor: dist(at, v.anchor),
        leash: lv::LEASH,
        tired: TIRED.with(|t| t.borrow().get(&b.address).filter(|(_, until)| *until > now_ms).map(|(s, _)| *s)),
        rally: rally.map(|(_, pos)| dist(pos, at)),
        rescue: rescue.as_ref().map(|(_, _, pos)| dist(*pos, at)),
        craft_due: craft_ready,
    };
    let state = match v.kind {
        lv::ORDER_FIGHT if lm::available(lm::STATE_HUNT, &look) => lm::STATE_HUNT,
        lv::ORDER_GATHER if lm::available(lm::STATE_GATHER, &look) => lm::STATE_GATHER,
        lv::ORDER_CRAFT if look.can_craft => lm::STATE_CRAFT,
        _ => lm::step(&m, &look, now_ms),
    };
    let entering = state != m.state;
    if let Some(bored) = lm::tires(&m, state, now_ms) {
        TIRED.with(|t| t.borrow_mut().insert(b.address.clone(), (bored, now_ms + lm::TIRED_MS)));
    }
    m = lm::enter(&m, state, now_ms);
    match state {
        lm::STATE_FLEE => {
            let danger = v.foe.map_or(at, |f| f.1);
            b.task = TASK_FLEE;
            b.target_id = v.foe.map_or(0, |f| f.0);
            (b.goal_x, b.goal_y) = lv::leash(v.anchor, lb::flee_spot(at, danger));
        }
        lm::STATE_HEAL => {
            for item in [cr::POTION, cr::BANDAGE, cr::MUSHROOM] {
                if count_item(ctx, &b.address, item) > 0 && crate::crafting::use_item(ctx, &b.address, item).is_ok() {
                    break;
                }
            }
            b.task = TASK_WANDER;
            (b.goal_x, b.goal_y) = at;
        }
        lm::STATE_RESCUE => {
            if let Some((mate, chaser, pos)) = &rescue {
                b.task = TASK_FIGHT;
                b.target_id = *chaser;
                (b.goal_x, b.goal_y) = *pos;
                let fresh = RESCUED.with(|r| r.borrow().get(&b.address).is_none_or(|(who, until)| who != mate || *until <= now_ms));
                if fresh {
                    RESCUED.with(|r| r.borrow_mut().insert(b.address.clone(), (mate.clone(), now_ms + lm::RESCUE_AGAIN_MS)));
                    let mate_nick = nick_of(ctx, mate);
                    crate::live::speak(ctx, &b.address, &format!("aguenta, {mate_nick}!"));
                    crate::live::event(ctx, lv::EVENT_RESCUE, &nick_of(ctx, &b.address), &b.address, 0);
                }
            }
        }
        lm::STATE_RALLY => {
            if let Some((id, pos)) = rally {
                b.task = TASK_FIGHT;
                b.target_id = id;
                (b.goal_x, b.goal_y) = pos;
                let first = RALLIED.with(|r| r.borrow_mut().insert(b.address.clone(), id) != Some(id));
                if crate::live_events::joined(&b.address, id) && first && rng(ctx).is_multiple_of(3) {
                    let shout = ["ao chefão!", "todos juntos!", "vamos derrubar ele!"][(rng(ctx) % 3) as usize];
                    crate::live::speak(ctx, &b.address, shout);
                }
            }
        }
        lm::STATE_LOOT => {
            let (id, pos) = v.drop.unwrap_or((0, at));
            b.task = TASK_LOOT;
            b.target_id = id;
            (b.goal_x, b.goal_y) = pos;
        }
        lm::STATE_HUNT => {
            let (id, pos, _) = brave_foe.unwrap_or((0, at, 0));
            b.task = TASK_FIGHT;
            b.target_id = id;
            (b.goal_x, b.goal_y) = pos;
        }
        lm::STATE_GATHER => {
            let (task, id, pos) = v.node.unwrap_or((TASK_WANDER, 0, at));
            b.task = task;
            b.target_id = id;
            (b.goal_x, b.goal_y) = pos;
        }
        lm::STATE_FISH => {
            if !v.fishing {
                let w = v.water.unwrap_or(at);
                let (stand, _) = shore(at, w);
                (b.goal_x, b.goal_y) = stand;
                (b.home_x, b.home_y) = w;
            }
            b.task = TASK_FISH;
        }
        lm::STATE_CRAFT => {
            if !v.crafted && lm::craft_ready(&m, now_ms) {
                LAST_CRAFT.with(|c| c.borrow_mut().insert(b.address.clone(), now_ms));
                if let Some(made) = try_craft(ctx, &b.address) {
                    m = lm::credit(&m, lm::PURPOSE_CRAFTER, 1);
                    crate::live::speak(ctx, &b.address, &format!("fiz {made}!"));
                    m.since_ms = now_ms;
                }
            }
            b.task = TASK_WANDER;
            (b.goal_x, b.goal_y) = at;
        }
        lm::STATE_SOCIAL => {
            if let Some((mate_addr, pos)) = mate {
                b.task = TASK_WANDER;
                let a = (at.1 - pos.1).atan2(at.0 - pos.0);
                (b.goal_x, b.goal_y) = (pos.0 + a.cos() * 2.2, pos.1 + a.sin() * 2.2);
                let greeted = GREETED.with(|g| g.borrow().get(&b.address).is_some_and(|(episode, _)| *episode == m.social_ms));
                if !greeted && lm::greets(dist(pos, at)) {
                    GREETED.with(|g| g.borrow_mut().insert(b.address.clone(), (m.social_ms, now_ms)));
                    let hello = if welcoming.as_ref().is_some_and(|(a, _)| *a == mate_addr) {
                        WELCOME.with(|w| w.borrow_mut().remove(&b.address));
                        format!("deu boas-vindas a {}", nick_of(ctx, &mate_addr))
                    } else {
                        format!("conversou com {}", nick_of(ctx, &mate_addr))
                    };
                    let line = trade(ctx, &b.address, at, crowd).unwrap_or(hello);
                    crate::live::say_as(ctx, &b.address, &line);
                }
            }
        }
        lm::STATE_CELEBRATE => {
            let turn = (now_ms % 1600) as f64 / 1600.0 * std::f64::consts::TAU;
            b.task = TASK_WANDER;
            (b.goal_x, b.goal_y) = (at.0 + turn.cos() * 1.5, at.1 + turn.sin() * 1.5);
        }
        lm::STATE_RETURN => {
            b.task = TASK_WANDER;
            (b.goal_x, b.goal_y) = lv::ring_spot(v.anchor, &b.address);
        }
        _ => {
            let moving = b.task == TASK_WANDER && !entering && lb::keep_roaming((b.goal_x, b.goal_y), at, v.anchor);
            let lead = if moving { None } else { scout(ctx, &b.address, m.purpose, sight, at, v.anchor, p.level, v.style, now_ms) };
            if let Some(spot) = lead {
                b.task = TASK_WANDER;
                (b.goal_x, b.goal_y) = spot;
                row.heading = (spot.1 - at.1).atan2(spot.0 - at.0);
            } else if !moving {
                if lm::new_mark((row.mark_x, row.mark_y), at) {
                    m = lm::credit(&m, lm::PURPOSE_EXPLORER, 1);
                    (row.mark_x, row.mark_y) = at;
                }
                let edge = dist(at, v.anchor) > lv::LEASH * lm::ROAM_SHARE * 0.85;
                let home = (v.anchor.1 - at.1).atan2(v.anchor.0 - at.0);
                row.heading = lm::next_heading(row.heading, rng(ctx), edge, home);
                if !edge {
                    let friend = crowd.live.iter().filter(|(a, _)| *a != b.address).map(|(_, pos)| *pos).min_by(|x, y| dist(*x, at).total_cmp(&dist(*y, at)));
                    row.heading = lm::lean_toward(row.heading, at, friend);
                }
                b.task = TASK_WANDER;
                let leg = (at.0 + row.heading.cos() * lm::EXPLORE_LEG, at.1 + row.heading.sin() * lm::EXPLORE_LEG);
                (b.goal_x, b.goal_y) = lm::keep_in(v.anchor, leg, lv::LEASH * lm::ROAM_SHARE);
            }
        }
    }
    crate::minds::put(&mut row, &m);
    crate::minds::save(ctx, row);
}

#[allow(clippy::too_many_arguments)]
fn scout(ctx: &ReducerContext, addr: &str, purpose: u8, sight: &Sight, at: (f64, f64), anchor: (f64, f64), level: u32, style: lb::Style, now_ms: u64) -> Option<(f64, f64)> {
    let now_s = now_ms / 1000;
    let inside = |p: (f64, f64)| dist(p, anchor) <= lv::LEASH * lm::ROAM_SHARE && dist(p, at) > SCOUT_MIN;
    let fresh = |id: u64, _: (f64, f64)| !skipped(addr, id, now_ms);
    let water = || nearest_water_wide(at).filter(|w| inside(*w));
    let trees = || scout_tree(ctx, at, anchor, &fresh);
    let mobs = || {
        let ok = |_: u64, pos: (f64, f64)| inside(pos);
        mobs_near(ctx, at, SCOUT_MOB_RANGE, now_s, &ok, level + lm::courage(lb::bravery(style), purpose)).1.map(|(_, pos, _)| pos)
    };
    let _ = sight;
    match purpose {
        lm::PURPOSE_WEALTH => trees().or_else(mobs).or_else(water),
        lm::PURPOSE_CRAFTER => trees().or_else(mobs),
        lm::PURPOSE_ANGLER => water().or_else(trees),
        lm::PURPOSE_STRENGTH => mobs().or_else(trees).or_else(water),
        _ => None,
    }
}

pub fn welcome(ctx: &ReducerContext, address: &str, guest: &str, now_ms: u64) -> bool {
    let Some(mut row) = ctx.db.bot_mind().address().find(address.to_string()) else { return false };
    let m = crate::minds::mind_of(&row);
    if matches!(m.state, lm::STATE_FLEE | lm::STATE_HEAL | lm::STATE_OBEY | lm::STATE_SOCIAL | lm::STATE_DUEL | lm::STATE_RALLY | lm::STATE_RESCUE) {
        return false;
    }
    let m = lm::enter(&m, lm::STATE_SOCIAL, now_ms);
    crate::minds::put(&mut row, &m);
    crate::minds::save(ctx, row);
    WELCOME.with(|w| w.borrow_mut().insert(address.to_string(), (guest.to_string(), now_ms + lm::SOCIAL_WALK_MS)));
    if let Some(mut b) = ctx.db.bot().address().find(address.to_string()) {
        b.next_think_ms = 0;
        ctx.db.bot().address().update(b);
    }
    crate::live::say_as(ctx, address, &format!("foi dar boas-vindas a {}", nick_of(ctx, guest)));
    true
}

fn nick_of(ctx: &ReducerContext, address: &str) -> String {
    crate::live_events::nick(ctx, address)
}

fn end_order(ctx: &ReducerContext, address: &str) {
    if let Some(mut v) = ctx.db.live_viewer().address().find(address.to_string()) {
        v.order = lv::ORDER_FREE;
        v.order_arg = String::new();
        v.order_until = 0;
        ctx.db.live_viewer().address().update(v);
    }
}

fn squad_target(ctx: &ReducerContext, me: &str, at: (f64, f64), now_s: u64, crowd: &Crowd) -> Option<MobSeen> {
    let leader = crowd.squad.get(me)?;
    let lead = crowd.mates.get(leader).filter(|l| l.fighting && l.target != 0)?;
    let m = ctx.db.mob().mob_id().find(lead.target).filter(|m| crate::types::mob_is_active(m, now_s))?;
    let pos = (m.position_x, m.position_y);
    (dist(pos, at) <= lm::SQUAD_REACH * 2.0).then_some((m.mob_id, pos, m.mob_level))
}

fn rescue_target(ctx: &ReducerContext, me: &str, at: (f64, f64), now_s: u64, crowd: &Crowd) -> Option<(String, u64, (f64, f64))> {
    let (mate, chaser) = lm::rescue_pick(me, at, crowd.mates.iter().map(|(a, m)| (a.as_str(), m.at, m.hp, m.fleeing, m.target)))?;
    let m = ctx.db.mob().mob_id().find(chaser).filter(|m| crate::types::mob_is_active(m, now_s))?;
    Some((mate, chaser, (m.position_x, m.position_y)))
}

fn duel_think(b: &mut Bot, at: (f64, f64), now_ms: u64, crowd: &Crowd) -> bool {
    let Some(d) = crate::live_events::duel_of(crowd, &b.address) else { return false };
    let foe = if d.a == b.address { &d.b } else { &d.a };
    let Some(f) = crowd.mates.get(foe) else { return false };
    b.task = TASK_WANDER;
    if d.winner == b.address {
        let turn = (now_ms % 1600) as f64 / 1600.0 * std::f64::consts::TAU;
        (b.goal_x, b.goal_y) = (at.0 + turn.cos() * 1.5, at.1 + turn.sin() * 1.5);
    } else if !d.winner.is_empty() || lm::sparring(at, f.at) {
        (b.goal_x, b.goal_y) = at;
    } else {
        (b.goal_x, b.goal_y) = lm::duel_spot(at, f.at);
    }
    true
}

fn group_leader(me: &str, at: (f64, f64), crowd: &Crowd) -> Option<String> {
    let leaders: std::collections::HashSet<&String> = crowd.squad.values().collect();
    let near = |only: &dyn Fn(&String, &Mate) -> bool| {
        crowd.mates.iter().filter(|(a, m)| a.as_str() != me && dist(m.at, at) <= lv::LEASH && only(a, m)).min_by(|x, y| dist(x.1.at, at).total_cmp(&dist(y.1.at, at))).map(|(a, _)| a.clone())
    };
    near(&|a, _| leaders.contains(a)).or_else(|| near(&|_, m| m.fighting)).or_else(|| near(&|_, _| true))
}

#[allow(clippy::too_many_arguments)]
fn live_order(ctx: &ReducerContext, b: &mut Bot, kind: u8, arg: &str, at: (f64, f64), hp: f64, now_ms: u64, crowd: &Crowd) -> bool {
    let now_s = now_ms / 1000;
    match kind {
        lv::ORDER_DUEL => {
            end_order(ctx, &b.address);
            crate::live_events::challenge(ctx, &b.address, arg, crowd, now_ms);
            b.task = TASK_WANDER;
            (b.goal_x, b.goal_y) = at;
            true
        }
        lv::ORDER_GROUP => {
            let kept = GROUPED.with(|g| g.borrow().get(&b.address).cloned()).filter(|l| crowd.mates.contains_key(l));
            let Some(leader) = kept.or_else(|| group_leader(&b.address, at, crowd)) else {
                end_order(ctx, &b.address);
                crate::live::speak(ctx, &b.address, "não tem ninguém pra formar grupo");
                return false;
            };
            if GROUPED.with(|g| g.borrow_mut().insert(b.address.clone(), leader.clone())).as_ref() != Some(&leader) {
                crate::live::speak(ctx, &b.address, &format!("vou com você, {}!", nick_of(ctx, &leader)));
            }
            let Some(lead) = crowd.mates.get(&leader) else { return false };
            if hp > 0.5 && lead.fighting && lead.target != 0 {
                if let Some(m) = ctx.db.mob().mob_id().find(lead.target).filter(|m| crate::types::mob_is_active(m, now_s)) {
                    b.task = TASK_FIGHT;
                    b.target_id = m.mob_id;
                    (b.goal_x, b.goal_y) = (m.position_x, m.position_y);
                    return true;
                }
            }
            b.task = TASK_WANDER;
            let side = (b.address.len() % 6) as f64 * 1.05;
            (b.goal_x, b.goal_y) = (lead.at.0 + side.cos() * 2.4, lead.at.1 + side.sin() * 2.4);
            true
        }
        lv::ORDER_GIVE => give_order(ctx, b, arg, at, now_ms, crowd),
        _ => false,
    }
}

fn give_order(ctx: &ReducerContext, b: &mut Bot, arg: &str, at: (f64, f64), now_ms: u64, crowd: &Crowd) -> bool {
    let now_s = now_ms / 1000;
    let Some(mut v) = ctx.db.live_viewer().address().find(b.address.clone()) else { return false };
    let cap = now_s + lm::GIVE_MS / 1000;
    if v.order_until > cap {
        v.order_until = cap;
        ctx.db.live_viewer().address().update(v);
    }
    let friend = crate::live_events::resolve(ctx, arg).filter(|a| *a != b.address);
    let Some((friend, pos)) = friend.and_then(|f| crowd.mates.get(&f).map(|m| (f, m.at))) else {
        end_order(ctx, &b.address);
        crate::live::speak(ctx, &b.address, &format!("não achei {}", lm::wanted_name(arg)));
        return false;
    };
    if dist(pos, at) > lm::GIVE_REACH {
        b.task = TASK_WANDER;
        let a = (at.1 - pos.1).atan2(at.0 - pos.0);
        (b.goal_x, b.goal_y) = (pos.0 + a.cos() * 2.0, pos.1 + a.sin() * 2.0);
        return true;
    }
    end_order(ctx, &b.address);
    let wanted = wanted_materials(ctx, &friend);
    let pick = lm::gift_choice(&wanted, &[cr::POTION, cr::BANDAGE, cr::MUSHROOM, fi::FISHING_ROD], |i| count_item(ctx, &b.address, i));
    let friend_nick = nick_of(ctx, &friend);
    match pick {
        Some((item, n)) if crate::objects::remove_item(ctx, &b.address, item, n) => {
            crate::objects::add_item(ctx, &friend, item, n);
            crate::live::say_as(ctx, &b.address, &format!("deu {n} {{{item}}} para {friend_nick}"));
            crate::live::speak(ctx, &friend, "valeu!");
        }
        _ => crate::live::speak(ctx, &b.address, &format!("não tenho nada pra {friend_nick}")),
    }
    b.task = TASK_WANDER;
    (b.goal_x, b.goal_y) = at;
    true
}

fn obey(ctx: &ReducerContext, b: &mut Bot, kind: u8, arg: &str, at: (f64, f64), hp: f64, now_ms: u64) -> bool {
    let done = steer(ctx, b, kind, arg, at, hp, now_ms);
    if let Some(host) = crate::live::host_spot(ctx) {
        (b.home_x, b.home_y) = lv::leash(host, (b.home_x, b.home_y));
        (b.goal_x, b.goal_y) = lv::leash(host, (b.goal_x, b.goal_y));
    }
    done
}

fn steer(ctx: &ReducerContext, b: &mut Bot, kind: u8, arg: &str, at: (f64, f64), hp: f64, now_ms: u64) -> bool {
    let now_s = now_ms / 1000;
    match kind {
        lv::ORDER_REST => {
            b.task = TASK_WANDER;
            (b.goal_x, b.goal_y) = at;
            true
        }
        lv::ORDER_DANCE => {
            let turn = (now_ms % 2400) as f64 / 2400.0 * std::f64::consts::TAU;
            b.task = TASK_WANDER;
            (b.goal_x, b.goal_y) = (b.home_x + turn.cos() * 1.4, b.home_y + turn.sin() * 1.4);
            if dist(at, (b.home_x, b.home_y)) > 4.0 {
                (b.home_x, b.home_y) = at;
            }
            b.next_think_ms = 0;
            true
        }
        lv::ORDER_EXPLORE => {
            let Some((dx, dy)) = lv::heading(arg) else { return false };
            if dist(at, (b.home_x, b.home_y)) < 6.0 {
                let turn = (rng(ctx) % 1000) as f64 / 1000.0 - 0.5;
                let (dx, dy) = (dx - dy * turn, dy + dx * turn);
                (b.home_x, b.home_y) = (at.0 + dx * lv::EXPLORE_STEP, at.1 + dy * lv::EXPLORE_STEP);
            }
            if hp > 0.6 {
                if let Some((id, pos)) = nearest_mob(ctx, at, 6.0, now_s) {
                    b.task = TASK_FIGHT;
                    b.target_id = id;
                    (b.goal_x, b.goal_y) = pos;
                    return true;
                }
            }
            b.task = TASK_WANDER;
            (b.goal_x, b.goal_y) = (b.home_x, b.home_y);
            true
        }
        lv::ORDER_FOLLOW => {
            let Some(mate) = crate::live::find_mate(ctx, arg) else { return false };
            (b.home_x, b.home_y) = mate;
            if hp > 0.6 {
                if let Some((id, pos)) = nearest_mob(ctx, mate, 8.0, now_s) {
                    b.task = TASK_FIGHT;
                    b.target_id = id;
                    (b.goal_x, b.goal_y) = pos;
                    return true;
                }
            }
            b.task = TASK_WANDER;
            let side = (b.address.len() % 4) as f64 * 1.57;
            (b.goal_x, b.goal_y) = (mate.0 + side.cos() * 1.8, mate.1 + side.sin() * 1.8);
            true
        }
        _ => false,
    }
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
            let reach = lb::strike_reach(p.weapon >= 61 && count_item(ctx, &b.address, cr::ARROW) > 0);
            if dist(mp, at) <= reach {
                b.goal_x = at.0;
                b.goal_y = at.1;
                let angle = (mp.1 - at.1).atan2(mp.0 - at.0) as f32;
                let (dx, dy) = ((mp.0 - at.0) as f32, (mp.1 - at.1) as f32);
                let skilled = [2u8, 1, 0].iter().any(|slot| crate::skills::use_skill(ctx, &b.address, *slot, dx, dy).is_ok());
                if !skilled {
                    let _ = crate::combat::player_strike(ctx, &b.address, angle);
                }
                crate::live_events::struck(&b.address, b.target_id);
                unstuck(&b.address);
            } else if stuck(&b.address, b.target_id, dist(mp, at)) > STUCK_TICKS {
                skip(&b.address, b.target_id, now_ms);
                return true;
            }
            false
        }
        TASK_LOOT => {
            if ctx.db.ground_item().drop_id().find(b.target_id).is_none() {
                return true;
            }
            if stuck(&b.address, b.target_id, dist((b.goal_x, b.goal_y), at)) > STUCK_TICKS {
                skip(&b.address, b.target_id, now_ms);
                return true;
            }
            dist((b.goal_x, b.goal_y), at) <= 0.8
        }
        TASK_FISH => {
            if let Some(cast) = ctx.db.fishing_cast().address().find(&b.address) {
                b.goal_x = at.0;
                b.goal_y = at.1;
                if now_ms >= cast.bite_at_ms + 200 {
                    if crate::fishing::reel(ctx, &b.address).is_ok() {
                        crate::minds::credit(ctx, &b.address, lm::PURPOSE_ANGLER, 1);
                        if lv::is_live(&b.address) {
                            crate::live_events::count(ctx, 1);
                        }
                    }
                    return true;
                }
                return false;
            }
            if dist((b.goal_x, b.goal_y), at) <= 1.0 {
                let (_, spot) = shore(at, (b.home_x, b.home_y));
                let spot = if dist(spot, at) <= fi::CAST_REACH && is_water(spot.0, spot.1) { spot } else { (b.home_x, b.home_y) };
                return crate::fishing::cast(ctx, &b.address, spot.0, spot.1).is_err();
            }
            false
        }
        TASK_DECO => {
            if ctx.db.ground_deco().deco_id().find(b.target_id).is_none() {
                return true;
            }
            if dist((b.goal_x, b.goal_y), at) <= 1.6 {
                if crate::crafting::gather_deco(ctx, &b.address, b.target_id).is_err() {
                    skip(&b.address, b.target_id, now_ms);
                } else {
                    crate::minds::credit(ctx, &b.address, lm::PURPOSE_WEALTH, 1);
                }
                return true;
            }
            if stuck(&b.address, b.target_id, dist((b.goal_x, b.goal_y), at)) > STUCK_TICKS {
                skip(&b.address, b.target_id, now_ms);
                return true;
            }
            false
        }
        TASK_TREE => {
            if dist((b.goal_x, b.goal_y), at) <= idlecore_core::scenery::CHOP_REACH - 0.6 {
                let (sx, sy) = idlecore_core::scenery::slot_of_stump(b.target_id);
                return match crate::crafting::chop_scenery(ctx, &b.address, sx, sy) {
                    Ok(r) if r == "chop" => false,
                    Ok(_) => {
                        crate::minds::credit(ctx, &b.address, lm::PURPOSE_WEALTH, 1);
                        unstuck(&b.address);
                        true
                    }
                    Err(_) => {
                        skip(&b.address, b.target_id, now_ms);
                        true
                    }
                };
            }
            if stuck(&b.address, b.target_id, dist((b.goal_x, b.goal_y), at)) > STUCK_TICKS {
                skip(&b.address, b.target_id, now_ms);
                return true;
            }
            false
        }
        TASK_OBJECT => {
            if ctx.db.world_object().object_id().find(b.target_id).is_none() {
                return true;
            }
            if dist((b.goal_x, b.goal_y), at) <= 2.2 {
                if crate::objects::gather_object(ctx, &b.address, b.target_id).is_ok() {
                    crate::minds::credit(ctx, &b.address, lm::PURPOSE_WEALTH, 1);
                    unstuck(&b.address);
                    return true;
                }
            }
            if stuck(&b.address, b.target_id, dist((b.goal_x, b.goal_y), at)) > STUCK_TICKS {
                skip(&b.address, b.target_id, now_ms);
                return true;
            }
            false
        }
        _ => dist((b.goal_x, b.goal_y), at) <= 0.6,
    }
}

thread_local! {
    static DETOURS: std::cell::RefCell<std::collections::HashMap<String, (u32, u64)>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

fn stuck_again(addr: &str, now_ms: u64) -> bool {
    DETOURS.with(|m| {
        let mut m = m.borrow_mut();
        let e = m.entry(addr.to_string()).or_insert((0, now_ms));
        if now_ms > e.1 + lb::STUCK_WINDOW_MS {
            *e = (0, now_ms);
        }
        e.0 += 1;
        e.0 >= lb::STUCK_DETOURS
    })
}

fn blocked_ticks(addr: &str, moved: f64, wanted: f64) -> u32 {
    BLOCKED.with(|m| {
        let mut m = m.borrow_mut();
        if lb::blocked(moved, wanted) {
            let n = m.entry(addr.to_string()).or_default();
            *n += 1;
            *n
        } else {
            m.remove(addr);
            0
        }
    })
}

fn escape(ctx: &ReducerContext, b: &mut Bot, now_ms: u64, at: (f64, f64)) -> bool {
    let walls = |x: i32, y: i32| crate::housing::solid_at(ctx, x, y).is_some_and(idlecore_core::housing::Piece::blocks_mob);
    let way = idlecore_core::housing::way_out(at, idlecore_core::housing::WAY_OUT_REACH, idlecore_core::housing::WAY_OUT_BUDGET, walls);
    if let Some(spot) = way {
        b.task = TASK_WANDER;
        (b.goal_x, b.goal_y) = spot;
        b.next_think_ms = now_ms + lb::DETOUR_MS * 2;
        return true;
    }
    let reach = idlecore_core::housing::WAY_OUT_REACH;
    let Some(spot) = idlecore_core::housing::open_spot_near(at, reach / 2, reach * 3, walls) else { return false };
    let (q, r) = crate::movement::tile_at(spot.0, spot.1);
    crate::player::update_hex(ctx, &b.address, q, r, spot.0, spot.1, now_ms / 1000);
    spacetimedb::log::info!("BOT-UNSTUCK {} sealed in, moved out", b.address);
    b.task = TASK_WANDER;
    (b.goal_x, b.goal_y) = spot;
    b.next_think_ms = now_ms + lb::DETOUR_MS;
    true
}

fn detour(ctx: &ReducerContext, b: &mut Bot, now_ms: u64, at: (f64, f64)) {
    if matches!(b.task, TASK_FIGHT | TASK_LOOT | TASK_DECO | TASK_OBJECT | TASK_TREE) {
        skip(&b.address, b.target_id, now_ms);
    }
    if lv::is_live(&b.address) && stuck_again(&b.address, now_ms) && escape(ctx, b, now_ms, at) {
        return;
    }
    let heading = (b.goal_y - at.1).atan2(b.goal_x - at.0);
    let best = lb::detour_angles(heading, rng(ctx) % 2 == 0)
        .into_iter()
        .map(|a| (at.0 + a.cos() * lb::DETOUR_STEP, at.1 + a.sin() * lb::DETOUR_STEP))
        .max_by(|x, y| dist(crate::housing::bot_step(ctx, at, *x), at).total_cmp(&dist(crate::housing::bot_step(ctx, at, *y), at)));
    if let Some(spot) = best {
        b.task = TASK_WANDER;
        (b.goal_x, b.goal_y) = spot;
        b.next_think_ms = now_ms + lb::DETOUR_MS;
    }
}

fn slide(ctx: &ReducerContext, from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
    let straight = crate::housing::bot_step(ctx, from, to);
    let want = dist(from, to);
    if !lb::blocked(dist(from, straight), want) {
        return straight;
    }
    [(to.0, from.1), (from.0, to.1)]
        .into_iter()
        .map(|t| crate::housing::bot_step(ctx, from, t))
        .chain(std::iter::once(straight))
        .max_by(|a, b| dist(from, *a).total_cmp(&dist(from, *b)))
        .unwrap_or(straight)
}

fn step_toward(ctx: &ReducerContext, b: &Bot, now_s: u64) -> (f64, f64) {
    let Some(p) = crate::economy::find_player(ctx, &b.address) else { return (0.0, 0.0) };
    let (dx, dy) = (b.goal_x - p.position_x, b.goal_y - p.position_y);
    let d = dx.hypot(dy);
    let stop = if b.task == TASK_FIGHT { lb::FIGHT_STOP } else { 0.0 };
    let (x, y) = if d <= stop + 1e-3 {
        (p.position_x, p.position_y)
    } else {
        let step = (SPEED * lb::pace(b.task == TASK_FIGHT) * STEP_S).min(d - stop);
        (p.position_x + dx / d * step, p.position_y + dy / d * step)
    };
    let wanted = dist((p.position_x, p.position_y), (x, y));
    let (x, y) = slide(ctx, (p.position_x, p.position_y), (x, y));
    let (q, r) = crate::movement::tile_at(x, y);
    crate::player::update_hex(ctx, &b.address, q, r, x, y, now_s);
    (dist((p.position_x, p.position_y), (x, y)), wanted)
}

pub fn tick(ctx: &ReducerContext, now_ms: u64) {
    let now_s = now_ms / 1000;
    if now_ms % 5000 < 250 {
        crate::live::sweep(ctx, now_s);
    }
    let bots: Vec<Bot> = ctx.db.bot().iter().collect();
    let mut crowd = Crowd { hunted: std::collections::HashMap::new(), live: Vec::new(), mates: std::collections::HashMap::new(), duels: Vec::new(), rally: None, squad: std::collections::HashMap::new() };
    for b in &bots {
        if b.task == TASK_FIGHT {
            *crowd.hunted.entry(b.target_id).or_default() += 1;
        }
        if lv::is_live(&b.address) {
            if let Some(p) = ctx.db.player().address().find(b.address.clone()) {
                if !crate::combat::is_alive(&p, now_s) {
                    continue;
                }
                let at = (p.position_x, p.position_y);
                crowd.live.push((b.address.clone(), at));
                let hp = crate::combat::hp_of(&p) as f64 / crate::combat::max_hp_of(&p).max(1) as f64;
                let fighting = b.task == TASK_FIGHT;
                crowd.mates.insert(b.address.clone(), Mate { at, hp, level: p.level, fleeing: b.task == TASK_FLEE, fighting, target: if fighting || b.task == TASK_FLEE { b.target_id } else { 0 } });
            }
        }
    }
    if !crowd.mates.is_empty() {
        crowd.duels = ctx.db.live_duel().iter().collect();
        crowd.rally = ctx.db.live_rally().id().find(0).and_then(|r| ctx.db.mob().mob_id().find(r.mob_id)).filter(|m| crate::types::mob_is_active(m, now_s)).map(|m| (m.mob_id, (m.position_x, m.position_y)));
        crowd.squad = SQUADS.with(|s| {
            let mut s = s.borrow_mut();
            if now_ms >= s.0 + 1000 || now_ms < s.0 {
                let fighters: Vec<(String, (f64, f64), u32)> = crowd.mates.iter().filter(|(a, m)| m.fighting || lb::style_of(a) == lb::Style::Fighter).map(|(a, m)| (a.clone(), m.at, m.level)).collect();
                *s = (now_ms, lm::squads(&fighters, lm::SQUAD_REACH));
            }
            s.1.clone()
        });
        if now_ms % 5000 < 250 {
            crate::live_events::tick(ctx, now_ms, &crowd);
        }
        crate::live_events::duels(ctx, now_ms, &crowd);
    }
    for mut b in bots {
        let Some(mut p) = crate::economy::find_player(ctx, &b.address) else {
            ctx.db.bot().address().delete(&b.address);
            continue;
        };
        if p.status != STATUS_ONLINE {
            p.status = STATUS_ONLINE.to_string();
            ctx.db.player().address().update(p.clone());
        }
        if !crate::combat::is_alive(&p, now_s) {
            crate::fishing::drop_line(ctx, &b.address);
            b.task = TASK_WANDER;
            b.next_think_ms = now_ms + 2000;
            ctx.db.bot().address().update(b);
            continue;
        }
        let done = act(ctx, &mut b, now_ms) && !(b.task == TASK_WANDER && crate::live::order_of(ctx, &b.address, now_s).is_some_and(|o| o.0 == lv::ORDER_DANCE));
        if done || now_ms >= b.next_think_ms {
            if b.task == TASK_FIGHT {
                if let Some(n) = crowd.hunted.get_mut(&b.target_id) {
                    *n = n.saturating_sub(1);
                }
            }
            think(ctx, &mut b, now_ms, &crowd);
            if b.task == TASK_FIGHT {
                *crowd.hunted.entry(b.target_id).or_default() += 1;
            }
            b.next_think_ms = now_ms + 1200;
        }
        if b.task != TASK_FISH {
            crate::fishing::drop_line(ctx, &b.address);
        }
        let (moved, wanted) = step_toward(ctx, &b, now_s);
        if blocked_ticks(&b.address, moved, wanted) >= lb::BLOCKED_TICKS {
            BLOCKED.with(|m| m.borrow_mut().remove(&b.address));
            detour(ctx, &mut b, now_ms, (p.position_x, p.position_y));
        }
        ctx.db.bot().address().update(b);
    }
}
