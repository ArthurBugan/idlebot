use crate::crafting as cr;
use crate::earth::{biome_at_tile, Biome};
use crate::scenery::slot_noise;
use crate::slots::{slot_tile, SLOTS_PER_TILE};

pub const CELL_SLOTS: i32 = 12 * SLOTS_PER_TILE;
pub const SPOT_PCT: u32 = 55;
pub const PERIOD_SECS: u64 = 8 * 3600;
pub const REACH: f64 = 4.5;
const TRIES: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub cell: (i32, i32),
    pub slot: (i32, i32),
}

pub fn epoch(now_secs: u64) -> u64 {
    now_secs / PERIOD_SECS
}

pub fn cell_of(sx: i32, sy: i32) -> (i32, i32) {
    (sx.div_euclid(CELL_SLOTS), sy.div_euclid(CELL_SLOTS))
}

fn hash(cell: (i32, i32), epoch: u64, salt: u32) -> u32 {
    slot_noise(cell.0, cell.1, (epoch as u32).wrapping_mul(0x9E37_79B9) ^ 0xD160_0000 ^ salt)
}

fn soft(sx: i32, sy: i32) -> bool {
    let (q, r) = slot_tile(sx, sy);
    biome_at_tile(q, r).is_some_and(|b| !matches!(b, Biome::Water | Biome::Lake | Biome::City))
        && !crate::landmarks::covers(sx, sy)
        && crate::scenery::tree_at_slot(sx, sy).is_none()
}

pub fn spot_in(cell: (i32, i32), epoch: u64) -> Option<Spot> {
    if hash(cell, epoch, 1) % 100 >= SPOT_PCT {
        return None;
    }
    (0..TRIES)
        .map(|i| {
            let at = |salt: u32| (hash(cell, epoch, salt + i * 2) % CELL_SLOTS as u32) as i32;
            (cell.0 * CELL_SLOTS + at(10), cell.1 * CELL_SLOTS + at(11))
        })
        .find(|s| soft(s.0, s.1))
        .map(|slot| Spot { cell, slot })
}

pub fn spots_around(sx: i32, sy: i32, epoch: u64) -> impl Iterator<Item = Spot> {
    let c = cell_of(sx, sy);
    (-1..=1).flat_map(move |dy| (-1..=1).filter_map(move |dx| spot_in((c.0 + dx, c.1 + dy), epoch)))
}

pub fn key(player: &str, cell: (i32, i32)) -> String {
    format!("{player}|{}|{}", cell.0, cell.1)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Find {
    pub items: Vec<(String, u32)>,
    pub gold: u64,
}

pub fn relic_pct(tier: u8) -> u64 {
    8 + 2 * u64::from(tier)
}

pub fn loot(zone_level: u32, relic: Option<&str>, tier: u8, mut roll: impl FnMut() -> u64) -> Find {
    let level = zone_level.max(1);
    let mut f = Find { items: Vec::new(), gold: 10 + u64::from(level) * 3 + roll() % 10 };
    f.items.push((cr::STONE.to_string(), 2 + u32::from(tier) / 3));
    f.items.push((cr::BONE.to_string(), 1 + (roll() % 3) as u32));
    if roll() % 100 < 40 + 5 * u64::from(tier) {
        f.items.push((crate::landmarks::chest_ore(level).to_string(), 1 + (roll() % 3) as u32));
    }
    if let Some(relic) = relic.filter(|_| roll() % 100 < relic_pct(tier)) {
        f.items.push((relic.to_string(), 1));
    }
    if roll() % 100 < 12 {
        f.items.push((crate::upgrade::drop_grade(level).item(), 1));
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    fn around() -> (i32, i32) {
        let (q, r) = crate::earth::spawn_tile();
        (q * SLOTS_PER_TILE, r * SLOTS_PER_TILE)
    }

    fn many(epoch: u64) -> Vec<Spot> {
        let c = cell_of(around().0, around().1);
        (-12..=12).flat_map(|y| (-12..=12).filter_map(move |x| spot_in((c.0 + x, c.1 + y), epoch))).collect()
    }

    #[test]
    fn spots_stay_in_their_cell_and_on_soft_ground() {
        let spots = many(5);
        assert!(spots.len() > 40, "{}", spots.len());
        for s in &spots {
            assert_eq!(cell_of(s.slot.0, s.slot.1), s.cell);
            assert!(soft(s.slot.0, s.slot.1));
        }
    }

    #[test]
    fn spots_hold_still_and_move_on_the_next_period() {
        assert_eq!(many(5), many(5));
        assert_ne!(many(5), many(6));
        assert_eq!(epoch(PERIOD_SECS - 1), 0);
        assert_eq!(epoch(PERIOD_SECS), 1);
    }

    #[test]
    fn a_spot_in_view_is_found_from_nearby() {
        let s = many(5)[0];
        assert!(spots_around(s.slot.0 + 3, s.slot.1 - 3, 5).any(|o| o == s));
    }

    #[test]
    fn digging_always_pays_and_a_better_shovel_finds_more_relics() {
        let relics = |tier| {
            let mut r = crate::action_combat::Roller::new(9);
            (0..2000).filter(|_| loot(40, Some("AncientIce"), tier, || r.next() >> 8).items.iter().any(|i| i.0 == "AncientIce")).count()
        };
        assert!(relics(0) > 80 && relics(9) > relics(0) * 2);
        let poor = loot(1, None, 0, || 99);
        assert!(poor.gold > 0 && poor.items.len() == 2);
    }
}
