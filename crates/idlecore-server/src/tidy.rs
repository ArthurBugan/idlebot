use std::collections::HashSet;

use idlecore_core::slots::slot_at_tile_offset;
use idlecore_core::terrain::TerrainType;
use spacetimedb::{ReducerContext, Table};

use crate::objects::{rolled_deco, sprouts};
use crate::types::{deco_hex, deco_regrow, ground_deco, hex_coords_of, hex_tile, now_secs, object_removed, thirsty_hex, tidy_mark, tile_distance, world_object, GroundDeco, HexTile, ObjectRemoved, TidyMark, WorldObject};

pub const BATCH: usize = 120;
pub const KEEP_NEAR_TILES: i32 = 24;

type Slot = (i32, i32);

pub fn same_as_computed(t: &HexTile) -> bool {
    let (q, r) = hex_coords_of(t.hex_id);
    crate::world::fresh_tile(q, r).is_some_and(|f| {
        (t.hex_q, t.hex_r) == (q, r)
            && t.terrain == f.terrain
            && t.elevation.to_bits() == f.elevation.to_bits()
            && t.eco_rating == f.eco_rating
            && !t.is_polluted
            && t.plant.is_none()
            && t.planted_by.is_none()
            && t.plots.is_none()
            && t.cleaned_at.is_none()
            && t.last_interaction == 0
    })
}

pub fn altered(o: &WorldObject) -> bool {
    o.planted_by.is_some() || o.hits != 0 || o.mature_at != 0
}

pub struct Ground {
    pub hex_id: u64,
    pub objects: Vec<WorldObject>,
    pub removed: Vec<ObjectRemoved>,
    pub deco: Vec<GroundDeco>,
    pub rolled: bool,
    pub waiting: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct Spare {
    pub objects: Vec<u64>,
    pub deco: Vec<u64>,
    pub removed: Vec<String>,
}

fn cell_of(o: &WorldObject) -> Slot {
    let (q, r) = hex_coords_of(o.hex_id);
    slot_at_tile_offset(q, r, o.offset_x, o.offset_y)
}

fn object_face(o: &WorldObject) -> (u8, String, u32, u32, i32, i32) {
    (o.slot, o.kind.clone(), o.offset_x.to_bits(), o.offset_y.to_bits(), o.hex_q, o.hex_r)
}

fn deco_face(d: &GroundDeco) -> (Slot, String, u32, u32, i32, i32) {
    ((d.slot_x, d.slot_y), d.kind.clone(), d.offset_x.to_bits(), d.offset_y.to_bits(), d.hex_q, d.hex_r)
}

fn sorted<T: Ord>(items: impl Iterator<Item = T>) -> Vec<T> {
    let mut all: Vec<T> = items.collect();
    all.sort();
    all
}

pub fn spare(g: &Ground, terrain: TerrainType, now: u64, open: impl Fn(Slot) -> bool) -> Option<Spare> {
    if g.waiting || g.removed.iter().any(|r| now < r.respawn_at) {
        return None;
    }
    let (kept, wild): (Vec<&WorldObject>, Vec<&WorldObject>) = g.objects.iter().partition(|o| altered(o));
    let kept_cells: HashSet<Slot> = kept.iter().map(|o| cell_of(o)).collect();
    let blank = sprouts(g.hex_id, terrain, &kept.iter().map(|o| o.slot).collect(), kept_cells.clone());
    let later = sprouts(g.hex_id, terrain, &g.objects.iter().map(|o| o.slot).collect(), g.objects.iter().map(cell_of).collect());
    if sorted(wild.iter().copied().chain(&later).map(object_face)) != sorted(blank.iter().map(object_face)) {
        return None;
    }
    let (q, r) = hex_coords_of(g.hex_id);
    let blank_cells: HashSet<Slot> = blank.iter().map(cell_of).collect();
    let later_cells: HashSet<Slot> = later.iter().map(cell_of).collect();
    let rolled: Vec<GroundDeco> = rolled_deco(g.hex_id, q, r, terrain).into_iter().filter(|d| open((d.slot_x, d.slot_y)) && !kept_cells.contains(&(d.slot_x, d.slot_y))).collect();
    let mut have: Vec<&GroundDeco> = g.deco.iter().collect();
    if !g.rolled {
        let busy: HashSet<Slot> = g.deco.iter().map(|d| (d.slot_x, d.slot_y)).chain(wild.iter().map(|o| cell_of(o))).collect();
        have.extend(rolled.iter().filter(|d| !busy.contains(&(d.slot_x, d.slot_y))));
    }
    let after_visit = have.into_iter().filter(|d| !later_cells.contains(&(d.slot_x, d.slot_y)));
    let after_blank = rolled.iter().filter(|d| !blank_cells.contains(&(d.slot_x, d.slot_y)));
    if sorted(after_visit.map(deco_face)) != sorted(after_blank.map(deco_face)) {
        return None;
    }
    Some(Spare {
        objects: wild.iter().map(|o| o.object_id).collect(),
        deco: g.deco.iter().map(|d| d.deco_id).collect(),
        removed: g.removed.iter().map(|r| r.key.clone()).collect(),
    })
}

pub fn next_batch(sources: &[Vec<u64>], limit: usize) -> (Vec<u64>, u64) {
    let horizon = sources.iter().filter(|s| s.len() >= limit).filter_map(|s| s.iter().max()).min().copied();
    let mut ids: Vec<u64> = sources.iter().flatten().copied().filter(|id| horizon.is_none_or(|h| *id <= h)).collect();
    ids.sort_unstable();
    ids.dedup();
    (ids, horizon.map_or(0, |h| h.wrapping_add(1)))
}

pub fn crowded(q: i32, r: i32, people: &[(i32, i32)]) -> bool {
    people.iter().any(|p| tile_distance(p.0, p.1, q, r) <= KEEP_NEAR_TILES)
}

fn look(ctx: &ReducerContext, hex_id: u64, waiting: bool) -> Ground {
    Ground {
        hex_id,
        objects: ctx.db.world_object().object_by_hex().filter(hex_id).collect(),
        removed: ctx.db.object_removed().removed_by_hex().filter(hex_id).collect(),
        deco: ctx.db.ground_deco().deco_by_hex().filter(hex_id).collect(),
        rolled: ctx.db.deco_hex().hex_id().find(hex_id).is_some_and(|d| d.regrown),
        waiting,
    }
}

fn clear(ctx: &ReducerContext, hex_id: u64, s: Spare) -> u64 {
    let mut gone = (s.objects.len() + s.deco.len() + s.removed.len()) as u64;
    for id in s.objects {
        ctx.db.world_object().object_id().delete(id);
    }
    for id in s.deco {
        ctx.db.ground_deco().deco_id().delete(id);
    }
    for key in s.removed {
        ctx.db.object_removed().key().delete(key);
    }
    gone += u64::from(ctx.db.deco_hex().hex_id().delete(hex_id));
    gone
}

pub fn step(ctx: &ReducerContext) {
    let mut mark = ctx.db.tidy_mark().id().find(0).unwrap_or(TidyMark { id: 0, next_hex: 0, laps: 0, tiles_checked: 0, tiles_cleared: 0, rows_removed: 0, tiles_different: 0 });
    let from = mark.next_hex..;
    let sources = [
        ctx.db.hex_tile().tile_by_id().filter(from.clone()).map(|t| t.hex_id).take(BATCH).collect(),
        ctx.db.deco_hex().rolled_by_id().filter(from.clone()).map(|t| t.hex_id).take(BATCH).collect(),
        ctx.db.world_object().object_by_hex().filter(from.clone()).map(|t| t.hex_id).take(BATCH).collect(),
        ctx.db.ground_deco().deco_by_hex().filter(from.clone()).map(|t| t.hex_id).take(BATCH).collect(),
        ctx.db.object_removed().removed_by_hex().filter(from).map(|t| t.hex_id).take(BATCH).collect(),
    ];
    let (ids, next) = next_batch(&sources, BATCH);
    let people: Vec<(i32, i32)> = crate::player::online_players(ctx).map(|p| (p.hex_q, p.hex_r)).collect();
    let waiting: HashSet<u64> = ctx.db.deco_regrow().iter().map(|d| d.hex_id).collect();
    let now = now_secs(ctx);
    for hex_id in ids {
        let (q, r) = hex_coords_of(hex_id);
        let Some(terrain) = idlecore_core::earth::terrain_at_tile(q, r) else { continue };
        if crowded(q, r, &people) {
            continue;
        }
        mark.tiles_checked += 1;
        let plots = ctx.db.hex_tile().hex_id().find(hex_id).and_then(|t| t.plots).map(|p| crate::types::plot_map_from_json(&p)).unwrap_or_default();
        let open = |s: Slot| !plots.contains_key(&crate::types::PlotState::key(s.0, s.1)) && crate::objects::ground_open(ctx, s.0, s.1);
        let mut gone = 0;
        let found = spare(&look(ctx, hex_id, waiting.contains(&hex_id)), terrain, now, open);
        let whole = found.is_some();
        if let Some(s) = found {
            gone += clear(ctx, hex_id, s);
        }
        let plain = ctx.db.hex_tile().hex_id().find(hex_id);
        let fresh = plain.as_ref().is_none_or(same_as_computed);
        if plain.is_some() && fresh && ctx.db.thirsty_hex().hex_id().find(hex_id).is_none() {
            ctx.db.hex_tile().hex_id().delete(hex_id);
            gone += 1;
        }
        mark.rows_removed += gone;
        mark.tiles_cleared += u64::from(gone > 0);
        mark.tiles_different += u64::from(!whole || !fresh);
    }
    mark.next_hex = next;
    if next == 0 {
        mark.laps = mark.laps.wrapping_add(1);
    }
    if ctx.db.tidy_mark().id().find(0).is_some() {
        ctx.db.tidy_mark().id().update(mark);
    } else {
        ctx.db.tidy_mark().insert(mark);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::tile_id_of;

    const NOW: u64 = 1_000_000;

    fn visit(g: &mut Ground, terrain: TerrainType, open: &impl Fn(Slot) -> bool) {
        let (q, r) = hex_coords_of(g.hex_id);
        g.removed.retain(|r| NOW < r.respawn_at);
        let occupied = g.objects.iter().map(|o| o.slot).chain(g.removed.iter().map(|r| r.slot)).collect();
        for mut o in sprouts(g.hex_id, terrain, &occupied, g.objects.iter().map(cell_of).collect()) {
            g.deco.retain(|d| (d.slot_x, d.slot_y) != cell_of(&o));
            o.object_id = 100 + u64::from(o.slot);
            g.objects.push(o);
        }
        if !g.rolled {
            for mut d in rolled_deco(g.hex_id, q, r, terrain) {
                let s = (d.slot_x, d.slot_y);
                if open(s) && !g.objects.iter().any(|o| cell_of(o) == s) && !g.deco.iter().any(|x| (x.slot_x, x.slot_y) == s) {
                    d.deco_id = 500 + g.deco.len() as u64;
                    g.deco.push(d);
                }
            }
            g.rolled = true;
        }
    }

    fn picture(g: &Ground) -> (Vec<(u8, String, u32, u32, i32, i32)>, Vec<(Slot, String, u32, u32, i32, i32)>) {
        (sorted(g.objects.iter().map(object_face)), sorted(g.deco.iter().map(deco_face)))
    }

    fn blank(q: i32, r: i32) -> Ground {
        Ground { hex_id: tile_id_of(q, r), objects: vec![], removed: vec![], deco: vec![], rolled: false, waiting: false }
    }

    fn after(mut g: Ground, s: &Spare) -> Ground {
        g.objects.retain(|o| !s.objects.contains(&o.object_id));
        g.deco.retain(|d| !s.deco.contains(&d.deco_id));
        g.removed.retain(|r| !s.removed.contains(&r.key));
        g.rolled = false;
        g
    }

    fn wild_tiles() -> Vec<(i32, i32, TerrainType)> {
        let mut out = Vec::new();
        for (lon, lat) in [(-90.0, 45.0), (-62.0, -3.0), (100.0, 62.0), (13.0, 23.0), (86.0, 30.0), (-100.0, 42.0)] {
            let (q, r) = idlecore_core::earth::lonlat_to_tile(lon, lat);
            out.extend(crate::world::patch(q, r, 24).filter_map(|(q, r)| Some((q, r, idlecore_core::earth::terrain_at_tile(q, r)?))));
        }
        out
    }

    fn tree_free(s: Slot) -> bool {
        !idlecore_core::landmarks::covers(s.0, s.1) && idlecore_core::scenery::tree_at_slot(s.0, s.1).is_none()
    }

    #[test]
    fn a_tile_only_walked_over_is_dropped_and_comes_back_the_same() {
        let (mut objects, mut deco) = (0, 0);
        for (q, r, terrain) in wild_tiles() {
            let mut g = blank(q, r);
            visit(&mut g, terrain, &tree_free);
            let before = picture(&g);
            let s = spare(&g, terrain, NOW, tree_free).expect("untouched");
            assert_eq!((s.objects.len(), s.deco.len()), (g.objects.len(), g.deco.len()));
            objects += s.objects.len();
            deco += s.deco.len();
            let mut g = after(g, &s);
            assert!(g.objects.is_empty() && g.deco.is_empty());
            visit(&mut g, terrain, &tree_free);
            assert_eq!(picture(&g), before, "({q},{r})");
        }
        assert!(objects > 50 && deco > 1_000, "{objects} {deco}");
    }

    #[test]
    fn a_tile_seen_only_from_far_is_dropped_too() {
        for (q, r, terrain) in wild_tiles() {
            let mut g = blank(q, r);
            g.deco = rolled_deco(g.hex_id, q, r, terrain).into_iter().filter(|d| tree_free((d.slot_x, d.slot_y))).collect();
            g.rolled = true;
            assert!(spare(&g, terrain, NOW, tree_free).is_some(), "({q},{r})");
        }
    }

    fn rich() -> (Ground, TerrainType) {
        wild_tiles()
            .into_iter()
            .find_map(|(q, r, t)| {
                let mut g = blank(q, r);
                visit(&mut g, t, &tree_free);
                (!g.objects.is_empty() && !g.deco.is_empty()).then_some((g, t))
            })
            .unwrap()
    }

    #[test]
    fn anything_a_player_changed_keeps_the_tile() {
        let deny = |g: &Ground, t| assert_eq!(spare(g, t, NOW, tree_free), None);
        let (mut g, t) = rich();
        g.waiting = true;
        deny(&g, t);
        let (mut g, t) = rich();
        let o = g.objects.remove(0);
        g.removed.push(ObjectRemoved { key: "k".into(), hex_id: g.hex_id, slot: o.slot, respawn_at: NOW + 1 });
        deny(&g, t);
        let (mut g, t) = rich();
        g.deco.remove(0);
        deny(&g, t);
        let (mut g, t) = rich();
        g.deco[0].kind = "statue".into();
        deny(&g, t);
        let (mut g, t) = rich();
        g.deco[0].offset_x += 0.001;
        deny(&g, t);
        let (mut g, t) = rich();
        g.deco.push(g.deco[0].clone());
        deny(&g, t);
        let (mut g, t) = rich();
        g.objects[0].offset_y += 0.5;
        deny(&g, t);
        let (mut g, t) = rich();
        g.objects[0].kind = "Meteor".into();
        deny(&g, t);
    }

    #[test]
    fn a_regrown_slot_counts_as_untouched_again() {
        let (mut g, t) = rich();
        let before = picture(&g);
        let o = g.objects.remove(0);
        g.removed.push(ObjectRemoved { key: "k".into(), hex_id: g.hex_id, slot: o.slot, respawn_at: NOW });
        let s = spare(&g, t, NOW, tree_free).expect("the slot already came back");
        assert_eq!(s.removed, vec!["k".to_string()]);
        let mut g = after(g, &s);
        visit(&mut g, t, &tree_free);
        assert_eq!(picture(&g), before);
    }

    #[test]
    fn planted_placed_and_chipped_things_are_never_listed() {
        for change in 0..4 {
            for (q, r, t) in wild_tiles().into_iter().step_by(7) {
                let mut g = blank(q, r);
                let free = idlecore_core::slots::tile_slots(q, r).find(|s| tree_free(*s));
                let Some(cell) = free else { continue };
                let (offset_x, offset_y) = idlecore_core::slots::slot_offset_in_tile(cell.0, cell.1);
                let mine = WorldObject { object_id: 7, hex_id: g.hex_id, slot: 0, kind: "Campfire".into(), offset_x, offset_y, mature_at: 0, planted_by: None, hits: 0, hex_q: q, hex_r: r };
                g.objects.push(match change {
                    0 => WorldObject { planted_by: Some("ana".into()), ..mine },
                    1 => WorldObject { kind: "Tree".into(), mature_at: NOW + 50, planted_by: Some("ana".into()), ..mine },
                    2 => WorldObject { kind: "Rock".into(), hits: 1, ..mine },
                    _ => mine,
                });
                visit(&mut g, t, &tree_free);
                let before = picture(&g);
                let found = spare(&g, t, NOW, tree_free);
                if change == 3 {
                    assert!(found.is_none(), "an unknown object must keep the tile");
                    continue;
                }
                let s = found.expect("the wild part is untouched");
                assert!(!s.objects.contains(&7));
                let mut g = after(g, &s);
                assert_eq!(g.objects.len(), 1);
                visit(&mut g, t, &tree_free);
                assert_eq!(picture(&g), before);
            }
        }
    }

    #[test]
    fn ground_cleared_for_a_house_or_a_field_stays_as_it_is() {
        let (g, t) = rich();
        let slot = (g.deco[0].slot_x, g.deco[0].slot_y);
        let used = |s: Slot| tree_free(s) && s != slot;
        assert_eq!(spare(&g, t, NOW, used), None, "decoration standing on used ground is not what a visit makes");
        let mut g = g;
        g.deco.remove(0);
        let before = picture(&g);
        let s = spare(&g, t, NOW, used).unwrap();
        let mut g = after(g, &s);
        visit(&mut g, t, &used);
        assert_eq!(picture(&g), before);
        assert_eq!(spare(&g, t, NOW, tree_free), None, "once the house is gone the bare slot is a change");
    }

    #[test]
    fn a_tile_row_goes_only_when_every_field_is_the_computed_one() {
        let v = idlecore_core::villages::VILLAGES[1].center_tile();
        let base = crate::world::fresh_tile(v.0, v.1).unwrap();
        assert!(same_as_computed(&base));
        let changes: [fn(&mut HexTile); 10] = [
            |t| t.plots = Some("{}".into()),
            |t| t.plant = Some("{}".into()),
            |t| t.planted_by = Some("ana".into()),
            |t| t.cleaned_at = Some(1),
            |t| t.last_interaction = 1,
            |t| t.is_polluted = true,
            |t| t.eco_rating += 1,
            |t| t.elevation += 0.01,
            |t| t.terrain = "Water".into(),
            |t| t.hex_q += 1,
        ];
        for change in changes {
            let mut t = base.clone();
            change(&mut t);
            assert!(!same_as_computed(&t), "{t:?}");
        }
    }

    #[test]
    fn the_sweep_reaches_every_tile_once_per_lap() {
        let tables: [Vec<u64>; 3] = [(0..500).map(|i| i * 3).collect(), (0..90).map(|i| i * 40 + 1).collect(), (0..700).map(|i| i / 7).collect()];
        let mut at = 0;
        let mut seen = Vec::new();
        for turn in 0.. {
            assert!(turn < 200, "the sweep must end");
            let sources: Vec<Vec<u64>> = tables.iter().map(|t| t.iter().copied().filter(|v| *v >= at).take(20).collect()).collect();
            let (ids, next) = next_batch(&sources, 20);
            seen.extend(ids);
            if next == 0 {
                break;
            }
            assert!(next > at);
            at = next;
        }
        let mut want: Vec<u64> = tables.concat();
        want.sort_unstable();
        want.dedup();
        assert_eq!(seen, want);
        assert_eq!(next_batch(&[vec![u64::MAX; 20]], 20).1, 0);
    }

    #[test]
    fn tiles_near_people_are_left_alone() {
        assert!(KEEP_NEAR_TILES > 14 + 5);
        assert!(crowded(24, 0, &[(900, 900), (0, 0)]));
        assert!(!crowded(25, 0, &[(900, 900), (0, 0)]));
        assert!(!crowded(0, 0, &[]));
    }
}
