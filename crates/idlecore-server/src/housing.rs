use spacetimedb::{ReducerContext, Table};

use idlecore_core::crafting::Station;
use idlecore_core::housing::{self as hs, Cell, Layer, Piece, Role, Room, Tier};
use idlecore_core::scenery as sc;
use idlecore_core::slots::{slot_offset_in_tile, slot_tile};

use crate::economy::find_player;
use crate::objects::{add_item, clear_deco_at};
use crate::types::{
    defense_structure, hex_tile, house_block, now_secs, player, player_home, scenery_stump, tile_id_of,
    world_object, DefenseStructure, HouseBlock, Player, PlayerHome, SceneryStump,
};

const SPAWN_CLEARING: i32 = 3;
const NEVER_REGROW_SECS: u64 = sc::BUILT_OVER_SECS * 2;

fn block_at(ctx: &ReducerContext, sx: i32, sy: i32, layer: Layer) -> Option<HouseBlock> {
    ctx.db.house_block().key().find(hs::block_key(sx, sy, layer))
}

fn piece_at(ctx: &ReducerContext, sx: i32, sy: i32, layer: Layer) -> Option<&'static Piece> {
    block_at(ctx, sx, sy, layer).and_then(|b| hs::get(&b.kind))
}

pub fn solid_at(ctx: &ReducerContext, sx: i32, sy: i32) -> Option<&'static Piece> {
    piece_at(ctx, sx, sy, Layer::Solid).or_else(|| idlecore_core::landmarks::piece_at(sx, sy, Layer::Solid))
}

pub fn built_at(ctx: &ReducerContext, sx: i32, sy: i32) -> bool {
    Layer::ALL.into_iter().any(|l| block_at(ctx, sx, sy, l).is_some())
}

pub fn built_near(ctx: &ReducerContext, at: (f64, f64)) -> bool {
    let (sx, sy) = hs::slot_at_global(at.0, at.1);
    let (q, r) = slot_tile(sx, sy);
    idlecore_core::landmarks::covers(sx, sy) || idlecore_core::villages::no_building(sx, sy) || near_blocks(ctx, q, r).next().is_some()
}

fn near_blocks(ctx: &ReducerContext, q: i32, r: i32) -> impl Iterator<Item = HouseBlock> + '_ {
    (-1..=1).flat_map(move |dq| (-1..=1).flat_map(move |dr| ctx.db.house_block().house_block_by_hex().filter((q + dq, r + dr))))
}

fn stops_mob(ctx: &ReducerContext, sx: i32, sy: i32) -> bool {
    idlecore_core::villages::safe_slot(sx, sy) || solid_at(ctx, sx, sy).is_some_and(Piece::blocks_mob)
}

fn step(ctx: &ReducerContext, from: (f64, f64), to: (f64, f64), blocked: fn(&ReducerContext, i32, i32) -> bool) -> (f64, f64) {
    let end = hs::step_around(from, to, |x, y| blocked(ctx, x, y));
    if end == to || idlecore_core::earth::is_land_global(end.0, end.1) {
        end
    } else {
        from
    }
}

pub fn bot_step(ctx: &ReducerContext, from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
    step(ctx, from, to, |ctx, x, y| solid_at(ctx, x, y).is_some_and(Piece::blocks_mob))
}

pub fn mob_step(ctx: &ReducerContext, from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
    step(ctx, from, to, stops_mob)
}

pub fn mob_throw(ctx: &ReducerContext, from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
    hs::walk_until_blocked(from, to, |x, y| stops_mob(ctx, x, y))
}

pub fn clear_shot(ctx: &ReducerContext, from: (f64, f64), to: (f64, f64)) -> bool {
    hs::line_clear(from, to, |x, y| solid_at(ctx, x, y).is_some_and(Piece::encloses))
}

fn room_at(ctx: &ReducerContext, sx: i32, sy: i32) -> Option<Room> {
    hs::survey((sx, sy), |x, y| Cell {
        solid: solid_at(ctx, x, y),
        floor: piece_at(ctx, x, y, Layer::Floor),
        roof: block_at(ctx, x, y, Layer::Roof).is_some(),
    })
}

pub fn may_touch(owner: &str, me: &str, same_party: bool) -> bool {
    owner == me || same_party
}

fn allowed(ctx: &ReducerContext, owner: &str, me: &str) -> bool {
    may_touch(owner, me, owner != me && crate::party::same_party(ctx, owner, me))
}

pub fn near_spawn(q: i32, r: i32, spawn: (i32, i32)) -> bool {
    hs::slot_gap((q, r), spawn) <= SPAWN_CLEARING
}

fn ready_player(ctx: &ReducerContext, address: &str, sx: i32, sy: i32) -> Result<Player, String> {
    let p = find_player(ctx, &address.to_lowercase()).ok_or("Player not found")?;
    if !crate::combat::is_alive(&p, now_secs(ctx)) {
        return Err("Morto".to_string());
    }
    let (x, y) = hs::slot_center_global(sx, sy);
    if (x - p.position_x).hypot(y - p.position_y) > hs::REACH {
        return Err("Longe demais para construir".to_string());
    }
    Ok(p)
}

fn check_ground(ctx: &ReducerContext, me: &str, (sx, sy): (i32, i32), piece: &Piece) -> Result<(), String> {
    let (q, r) = slot_tile(sx, sy);
    let hex_id = tile_id_of(q, r);
    crate::world::ensure_hex(ctx, q, r);
    let tile = ctx.db.hex_tile().hex_id().find(hex_id).ok_or("Hex not found")?;
    if tile.terrain == "Water" {
        return Err("Não dá para construir na água".to_string());
    }
    if idlecore_core::villages::no_building(sx, sy) {
        return Err("Aqui é área da vila: construa mais longe".to_string());
    }
    if idlecore_core::landmarks::covers(sx, sy) {
        return Err("Não dá para construir num lugar antigo".to_string());
    }
    if tile.terrain == "City" || near_spawn(q, r, idlecore_core::earth::resolve_spawn_tile()) {
        return Err("Aqui é área da vila: construa mais longe".to_string());
    }
    if near_blocks(ctx, q, r).any(|b| hs::slot_gap((b.slot_x, b.slot_y), (sx, sy)) <= hs::NEIGHBOR_GAP && !allowed(ctx, &b.owner, me)) {
        return Err("Perto demais da construção de outro jogador".to_string());
    }
    let plots = tile.plots.as_deref().map(crate::types::plot_map_from_json).unwrap_or_default();
    if plots.get(&crate::types::PlotState::key(sx, sy)).is_some_and(|p| p.tilled) {
        return Err("Há uma plantação aqui".to_string());
    }
    let (ox, oy) = slot_offset_in_tile(sx, sy);
    for o in ctx.db.world_object().object_by_hex().filter(hex_id) {
        if (o.offset_x - ox).abs() > 1.0 || (o.offset_y - oy).abs() > 1.0 {
            continue;
        }
        if Station::of_object(&o.kind).is_none() {
            return Err("Limpe o terreno primeiro".to_string());
        }
        if piece.layer() == Layer::Solid {
            return Err("Esse espaço já está ocupado".to_string());
        }
    }
    Ok(())
}

fn stump_row(ctx: &ReducerContext, sx: i32, sy: i32) -> Option<SceneryStump> {
    ctx.db.scenery_stump().key().find(sc::stump_key(sx, sy))
}

fn claim_tree_spot(ctx: &ReducerContext, sx: i32, sy: i32, now: u64) -> Result<(), String> {
    if sc::tree_at_slot(sx, sy).is_none() {
        return Ok(());
    }
    let mut row = stump_row(ctx, sx, sy).filter(|s| s.regrow_at > now).ok_or("Corte a árvore primeiro")?;
    row.regrow_at = now + NEVER_REGROW_SECS;
    ctx.db.scenery_stump().key().update(row);
    Ok(())
}

fn release_tree_spot(ctx: &ReducerContext, sx: i32, sy: i32, now: u64) {
    if built_at(ctx, sx, sy) {
        return;
    }
    if let Some(mut row) = stump_row(ctx, sx, sy) {
        row.regrow_at = now + sc::REGROW_SECS;
        ctx.db.scenery_stump().key().update(row);
    }
}

fn chest_in(ctx: &ReducerContext, sx: i32, sy: i32) -> Option<DefenseStructure> {
    let (q, r) = slot_tile(sx, sy);
    ctx.db.defense_structure().structure_by_hex().filter(tile_id_of(q, r)).find(|s| s.kind == hs::CHEST && (s.slot_x, s.slot_y) == (sx, sy))
}

fn put_chest(ctx: &ReducerContext, owner: &str, sx: i32, sy: i32, now: u64) {
    let (q, r) = slot_tile(sx, sy);
    let (offset_x, offset_y) = slot_offset_in_tile(sx, sy);
    ctx.db.defense_structure().insert(DefenseStructure {
        structure_id: 0,
        capital_id: 0,
        owner: owner.to_string(),
        hex_id: tile_id_of(q, r),
        slot: 0,
        slot_x: sx,
        slot_y: sy,
        offset_x,
        offset_y,
        kind: hs::CHEST.to_string(),
        hp: 1,
        built_at: now,
        level: 1,
        total_xp: 0,
        hex_q: q,
        hex_r: r,
    });
}

fn take_chest(ctx: &ReducerContext, sx: i32, sy: i32) {
    if let Some(s) = chest_in(ctx, sx, sy) {
        crate::buildings::refund_chest(ctx, s.structure_id, &s.owner);
        ctx.db.defense_structure().structure_id().delete(s.structure_id);
    }
}

fn chest_fits(sx: i32, sy: i32, taken: bool) -> bool {
    !taken && !idlecore_core::villages::no_building(sx, sy) && !idlecore_core::landmarks::covers(sx, sy)
}

pub fn adopt_chest(ctx: &ReducerContext, mut s: DefenseStructure) {
    let (sx, sy) = (s.slot_x, s.slot_y);
    let Some(piece) = hs::buildable(hs::CHEST) else { return };
    let there = block_at(ctx, sx, sy, Layer::Solid);
    if there.as_ref().is_some_and(|b| b.kind == hs::CHEST) {
        return;
    }
    let (q, r) = slot_tile(sx, sy);
    if !chest_fits(sx, sy, there.is_some()) || tile_id_of(q, r) != s.hex_id {
        crate::buildings::refund_chest(ctx, s.structure_id, &s.owner);
        refund(ctx, &s.owner, piece);
        ctx.db.defense_structure().structure_id().delete(s.structure_id);
        return;
    }
    s.capital_id = 0;
    let row = house_row(sx, sy, piece.layer(), piece.id.to_string(), s.owner.clone(), s.built_at);
    ctx.db.defense_structure().structure_id().update(s.clone());
    ctx.db.house_block().insert(row);
    crate::quests::know_piece(ctx, &s.owner, hs::CHEST);
}

fn house_row(sx: i32, sy: i32, layer: Layer, kind: String, owner: String, placed_at: u64) -> HouseBlock {
    let (hex_q, hex_r) = slot_tile(sx, sy);
    HouseBlock { key: hs::block_key(sx, sy, layer), slot_x: sx, slot_y: sy, layer: layer as u8, kind, owner, hex_q, hex_r, placed_at }
}

fn refund(ctx: &ReducerContext, address: &str, piece: &Piece) {
    for (item, n) in piece.cost {
        add_item(ctx, address, item, u64::from(*n));
    }
}

fn check_bystanders(ctx: &ReducerContext, me: &Player, sx: i32, sy: i32, piece: &Piece) -> Result<(), String> {
    if !piece.blocks_mob() {
        return Ok(());
    }
    let (cx, cy) = hs::slot_center_global(sx, sy);
    let half = idlecore_core::slots::SLOT_SIZE as f64 * 0.5 + hs::BODY_RADIUS;
    for p in crate::player::online_players(ctx) {
        let (dx, dy) = ((p.position_x - cx).abs(), (p.position_y - cy).abs());
        if piece.blocks_player() && dx < half && dy < half {
            return Err("Tem alguém no caminho".to_string());
        }
        let slot = hs::slot_at_global(p.position_x, p.position_y);
        if hs::slot_gap(slot, (sx, sy)) <= hs::BYSTANDER_GAP && !allowed(ctx, &p.address, &me.address) {
            return Err("Outro jogador está perto demais".to_string());
        }
    }
    Ok(())
}

pub fn place(ctx: &ReducerContext, address: &str, sx: i32, sy: i32, kind: &str) -> Result<(), String> {
    let piece = hs::buildable(kind).ok_or("Peça desconhecida")?;
    let look = hs::split(kind).1;
    let p = ready_player(ctx, address, sx, sy)?;
    let me = p.address.clone();
    let now = now_secs(ctx);
    let layer = piece.layer();
    let cells: Vec<(i32, i32)> = piece.cells((sx, sy)).collect();
    let old = block_at(ctx, sx, sy, layer);
    if let Some(b) = &old {
        if !allowed(ctx, &b.owner, &me) {
            return Err("Essa construção é de outro jogador".to_string());
        }
        if !hs::get(&b.kind).is_none_or(|o| piece.swaps(look, o, hs::split(&b.kind).1)) {
            return Err("Esse espaço já está ocupado".to_string());
        }
    }
    for c in &cells {
        if piece.big() && block_at(ctx, c.0, c.1, layer).is_some() {
            return Err("Essa construção precisa de mais espaço livre".to_string());
        }
        check_ground(ctx, &me, *c, piece)?;
        check_bystanders(ctx, &p, c.0, c.1, piece)?;
    }
    if piece.role == Role::Hang && !piece_at(ctx, sx, sy, Layer::Solid).is_some_and(Piece::holds_hang) {
        return Err(NEEDS_WALL.to_string());
    }
    if piece.role == Role::Roof && !hs::roof_supported(sx, sy, |x, y| solid_at(ctx, x, y).is_some_and(Piece::encloses)) {
        return Err("O telhado precisa de uma parede por perto".to_string());
    }
    if old.is_none() && ctx.db.house_block().house_block_by_owner().filter(&me).count() + cells.len() > hs::MAX_BLOCKS {
        return Err(format!("Limite de {} blocos por jogador", hs::MAX_BLOCKS));
    }
    for c in &cells {
        claim_tree_spot(ctx, c.0, c.1, now)?;
    }
    let owner = old.as_ref().map_or_else(|| me.clone(), |b| b.owner.clone());
    if let Some(b) = old {
        clear_block(ctx, &b, &me);
    }
    crate::storage::pay(ctx, &p, &idlecore_core::gather::needs(piece.cost, 1)).map_err(|_| "Faltam materiais para essa peça".to_string())?;
    for c in &cells {
        let (q, r) = slot_tile(c.0, c.1);
        clear_deco_at(ctx, tile_id_of(q, r), c.0, c.1);
        if *c != (sx, sy) {
            ctx.db.house_block().insert(house_row(c.0, c.1, layer, hs::part_kind(c.0 - sx, c.1 - sy), owner.clone(), now));
        }
    }
    if piece.id == hs::CHEST {
        put_chest(ctx, &owner, sx, sy, now);
    }
    crate::makers::install(ctx, piece.id, &owner, sx, sy);
    ctx.db.house_block().insert(house_row(sx, sy, layer, hs::kind_of(piece.id, look), owner, now));
    if layer == Layer::Solid && !piece.holds_hang() {
        drop_hang(ctx, sx, sy);
    }
    crate::quests::know_piece(ctx, &me, piece.id);
    Ok(())
}

const NEEDS_WALL: &str = "Isso se pendura em uma parede ou janela sua";

fn clear_block(ctx: &ReducerContext, b: &HouseBlock, refund_to: &str) {
    ctx.db.house_block().key().delete(b.key);
    if b.kind == hs::CHEST {
        take_chest(ctx, b.slot_x, b.slot_y);
    }
    crate::makers::uninstall(ctx, b.key, &b.owner);
    let Some(piece) = hs::get(&b.kind) else { return };
    refund(ctx, refund_to, piece);
    if piece.big() {
        for c in piece.cells((b.slot_x, b.slot_y)) {
            ctx.db.house_block().key().delete(hs::block_key(c.0, c.1, piece.layer()));
        }
    }
}

fn drop_hang(ctx: &ReducerContext, sx: i32, sy: i32) {
    if let Some(h) = block_at(ctx, sx, sy, Layer::Hang) {
        clear_block(ctx, &h, &h.owner);
    }
}

fn whole_piece(ctx: &ReducerContext, b: HouseBlock) -> HouseBlock {
    let (id, look) = hs::split(&b.kind);
    if id != hs::PART {
        return b;
    }
    let (x, y) = hs::part_anchor((b.slot_x, b.slot_y), look);
    let covers = |a: &HouseBlock| hs::get(&a.kind).is_some_and(|p| p.big() && p.cells((x, y)).any(|c| c == (b.slot_x, b.slot_y)));
    block_at(ctx, x, y, Layer::Solid).filter(covers).unwrap_or(b)
}

pub fn remove(ctx: &ReducerContext, address: &str, sx: i32, sy: i32, layer: u8) -> Result<(), String> {
    let layer = Layer::from_u8(layer).ok_or("Camada inválida")?;
    ready_player(ctx, address, sx, sy)?;
    let b = whole_piece(ctx, block_at(ctx, sx, sy, layer).ok_or("Não há nada para remover aqui")?);
    let me = address.to_lowercase();
    if !allowed(ctx, &b.owner, &me) {
        return Err("Essa construção é de outro jogador".to_string());
    }
    clear_block(ctx, &b, &b.owner);
    if layer == Layer::Solid {
        drop_hang(ctx, b.slot_x, b.slot_y);
    }
    let cells: Vec<_> = hs::get(&b.kind).map_or_else(|| vec![(sx, sy)], |p| p.cells((b.slot_x, b.slot_y)).collect());
    for c in cells {
        release_tree_spot(ctx, c.0, c.1, now_secs(ctx));
    }
    Ok(())
}

pub fn own_block(ctx: &ReducerContext, address: &str, sx: i32, sy: i32) -> Result<(Player, HouseBlock), String> {
    let p = ready_player(ctx, address, sx, sy)?;
    let b = block_at(ctx, sx, sy, Layer::Solid).ok_or("Não há nada aqui")?;
    if b.owner != p.address {
        return Err("Essa construção é de outro jogador".to_string());
    }
    Ok((p, b))
}

pub fn farm_buildings(ctx: &ReducerContext, owner: &str) -> Vec<(String, (i32, i32))> {
    ctx.db.house_block().house_block_by_owner().filter(owner).filter(|b| idlecore_core::makers::about(hs::split(&b.kind).0).is_some()).map(|b| (b.kind, (b.slot_x, b.slot_y))).collect()
}

pub fn rest_in_bed(ctx: &ReducerContext, address: &str, sx: i32, sy: i32) -> Result<(), String> {
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or("Player not found")?;
    let now = now_secs(ctx);
    if !crate::combat::is_alive(&p, now) {
        return Err("Morto".to_string());
    }
    if solid_at(ctx, sx, sy).is_none_or(|b| !b.is_bed()) {
        return Err("Não há cama aqui".to_string());
    }
    let bed = hs::slot_center_global(sx, sy);
    let here = (p.position_x, p.position_y);
    if (bed.0 - here.0).hypot(bed.1 - here.1) > hs::BED_REACH || !clear_shot(ctx, here, bed) {
        return Err("Longe demais da cama".to_string());
    }
    if p.hostile_until > now {
        return Err("Não dá para dormir em combate".to_string());
    }
    let room = room_at(ctx, sx, sy).ok_or("A cama precisa estar dentro de um cômodo")?;
    let tier = room.tier().ok_or_else(|| room.status())?;
    p.rested_until = p.rested_until.max(now + tier.rest_secs());
    p.player_hp = crate::combat::max_hp_of(&p);
    let row = PlayerHome { player: p.address.clone(), slot_x: sx, slot_y: sy, tier: tier as u8, rested_until: p.rested_until, bound: true };
    if ctx.db.player_home().player().find(&row.player).is_some() {
        ctx.db.player_home().player().update(row);
    } else {
        ctx.db.player_home().insert(row);
    }
    crate::quests::record(ctx, &p.address, idlecore_core::quests::Event::Rested { tier: tier as u8 });
    ctx.db.player().address().update(p);
    Ok(())
}

pub fn home_tier(rested_until: u64, home: Option<&PlayerHome>) -> Option<Tier> {
    home.filter(|h| h.rested_until == rested_until).and_then(|h| Tier::from_u8(h.tier))
}

pub fn rested_xp_pct(ctx: &ReducerContext, p: &Player) -> u64 {
    hs::rested_xp_pct(home_tier(p.rested_until, ctx.db.player_home().player().find(&p.address).as_ref()))
}

pub fn unbind_home(ctx: &ReducerContext, address: &str) {
    if let Some(mut h) = ctx.db.player_home().player().find(address.to_string()) {
        h.bound = false;
        ctx.db.player_home().player().update(h);
    }
}

pub fn wake_slot(bed: (i32, i32), cells: &[(i32, i32)], blocked: impl Fn(i32, i32) -> bool) -> Option<(i32, i32)> {
    cells.iter().copied().filter(|c| !blocked(c.0, c.1)).min_by_key(|c| ((c.0 - bed.0).pow(2) + (c.1 - bed.1).pow(2), *c))
}

pub fn home_spawn(ctx: &ReducerContext, address: &str) -> Option<(f64, f64)> {
    let h = ctx.db.player_home().player().find(address.to_string()).filter(|h| h.bound)?;
    solid_at(ctx, h.slot_x, h.slot_y).filter(|b| b.is_bed())?;
    let room = room_at(ctx, h.slot_x, h.slot_y).filter(Room::is_home)?;
    let taken = |x, y| solid_at(ctx, x, y).is_some_and(Piece::blocks_player);
    let s = wake_slot((h.slot_x, h.slot_y), &room.cells, taken)?;
    Some(hs::slot_center_global(s.0, s.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_owner_and_the_party_touch_a_house() {
        assert!(may_touch("ana", "ana", false));
        assert!(may_touch("ana", "bia", true));
        assert!(!may_touch("ana", "bia", false));
    }

    #[test]
    fn old_chests_stay_only_where_a_chest_may_stand() {
        assert!(chest_fits(900_000, 0, false));
        assert!(!chest_fits(900_000, 0, true));
        let v = &idlecore_core::villages::VILLAGES[0];
        assert!(!chest_fits(v.origin.0, v.origin.1, false));
    }

    #[test]
    fn a_house_row_matches_its_slot() {
        let row = house_row(-5, 9, Layer::Solid, hs::CHEST.into(), "ana".into(), 7);
        assert_eq!(row.key, hs::block_key(-5, 9, Layer::Solid));
        assert_eq!((row.hex_q, row.hex_r), slot_tile(-5, 9));
        assert_eq!((row.kind.as_str(), row.owner.as_str(), row.placed_at), (hs::CHEST, "ana", 7));
    }

    #[test]
    fn spawn_area_stays_open() {
        assert!(near_spawn(10, 10, (10, 10)));
        assert!(near_spawn(13, 7, (10, 10)));
        assert!(!near_spawn(14, 10, (10, 10)));
    }

    #[test]
    fn house_bonus_only_counts_for_the_rest_taken_at_home() {
        let h = PlayerHome { player: "ana".into(), slot_x: 0, slot_y: 0, tier: Tier::Cozy as u8, rested_until: 500, bound: true };
        assert_eq!(home_tier(500, Some(&h)), Some(Tier::Cozy));
        assert_eq!(home_tier(900, Some(&h)), None);
        assert_eq!(home_tier(500, None), None);
    }

    #[test]
    fn players_wake_beside_the_bed() {
        let cells = [(0, 0), (1, 0), (3, 0), (0, 2)];
        let taken = |x: i32, y: i32| (x, y) == (0, 0) || (x, y) == (1, 0);
        assert_eq!(wake_slot((0, 0), &cells, taken), Some((0, 2)));
        assert_eq!(wake_slot((0, 0), &cells, |_, _| true), None);
    }

    #[test]
    fn built_over_trees_never_come_back_on_their_own() {
        assert!(sc::built_over(NEVER_REGROW_SECS, 0));
        assert!(!sc::built_over(sc::REGROW_SECS, 0));
    }
}
