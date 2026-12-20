use idlecore_core::world_detail::CityCellKind;

pub struct VillageSprite {
    pub key: &'static str,
    pub path: &'static str,
    pub rect: (u32, u32, u32, u32),
}

const fn s(key: &'static str, path: &'static str, x: u32, y: u32, w: u32, h: u32) -> VillageSprite {
    VillageSprite { key, path, rect: (x, y, w, h) }
}

pub const HOUSES: [VillageSprite; 7] = [
    s("vil_house_3", "models/Objects/Exterior/Houses/3.png", 0, 0, 128, 112),
    s("vil_house_7", "models/Objects/Exterior/Houses/7.png", 0, 0, 128, 96),
    s("vil_house_8", "models/Objects/Exterior/Houses/8.png", 0, 0, 128, 128),
    s("vil_house_11", "models/Objects/Exterior/Houses/11.png", 0, 0, 128, 112),
    s("vil_house_10", "models/Objects/Exterior/Houses/10.png", 0, 0, 80, 112),
    s("vil_house_2", "models/Objects/Exterior/Houses/2.png", 0, 0, 80, 112),
    s("vil_house_9", "models/Objects/Exterior/Houses/9.png", 0, 0, 80, 112),
];

pub const FOUNTAIN: [VillageSprite; 4] = [
    s("vil_fountain_0", "models/Objects/Exterior/Water fountain.png", 0, 0, 48, 64),
    s("vil_fountain_1", "models/Objects/Exterior/Water fountain.png", 48, 0, 48, 64),
    s("vil_fountain_2", "models/Objects/Exterior/Water fountain.png", 96, 0, 48, 64),
    s("vil_fountain_3", "models/Objects/Exterior/Water fountain.png", 144, 0, 48, 64),
];

pub const STALL: [VillageSprite; 4] = [
    s("vil_stall_0", "models/Enemy/Goblins/Goblin merchant/1.png", 0, 0, 96, 64),
    s("vil_stall_1", "models/Enemy/Goblins/Goblin merchant/1.png", 96, 0, 96, 64),
    s("vil_stall_2", "models/Enemy/Goblins/Goblin merchant/1.png", 192, 0, 96, 64),
    s("vil_stall_3", "models/Enemy/Goblins/Goblin merchant/1.png", 288, 0, 96, 64),
];

pub const PROPS: [VillageSprite; 8] = [
    s("vil_well", "models/Objects/Exterior/Well .png", 0, 0, 32, 48),
    s("vil_statue", "models/Objects/Exterior/Stone Statue.png", 0, 0, 32, 48),
    s("vil_lamp", "models/Objects/Exterior/Street Lamp.png", 32, 0, 32, 48),
    s("vil_barrel_0", "models/Objects/Exterior/Village Barrels.png", 0, 0, 32, 32),
    s("vil_barrel_1", "models/Objects/Exterior/Village Barrels.png", 32, 0, 32, 32),
    s("vil_stack", "models/Objects/Exterior/Stacked Barrels.png", 0, 0, 48, 48),
    s("vil_board", "models/Objects/Exterior/Notice Boards.png", 0, 0, 32, 32),
    s("vil_news", "models/Objects/Exterior/Newsstand.png", 0, 0, 32, 48),
];

pub fn all_sprites() -> impl Iterator<Item = &'static VillageSprite> {
    HOUSES.iter().chain(FOUNTAIN.iter()).chain(STALL.iter()).chain(PROPS.iter())
}

pub fn prop(key: &str) -> &'static VillageSprite {
    PROPS.iter().find(|p| p.key == key).unwrap_or(&PROPS[0])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    House(usize),
    Fountain,
    Stall,
    Prop(&'static str),
}

fn hash(sx: i32, sy: i32, salt: u32) -> u32 {
    let mut x = (sx as u32).wrapping_mul(0x9E37_79B9) ^ (sy as u32).wrapping_mul(0x85EB_CA6B) ^ salt.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lot {
    Empty,
    House(i32, i32, usize),
    Plaza(i32, i32, Piece),
}

const MAX_LOT_SLOTS: usize = 160;

pub fn lot_at(
    seed: (i32, i32),
    kind: impl Fn(i32, i32) -> CityCellKind,
    block: impl Fn(i32, i32) -> (i64, i64),
) -> Lot {
    if kind(seed.0, seed.1) == CityCellKind::Road {
        return Lot::Empty;
    }
    let id = block(seed.0, seed.1);
    let mut cells = std::collections::HashSet::from([seed]);
    let mut queue = std::collections::VecDeque::from([seed]);
    while let Some((x, y)) = queue.pop_front() {
        if cells.len() >= MAX_LOT_SLOTS {
            break;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (x + dx, y + dy);
            if !cells.contains(&n) && kind(n.0, n.1) != CityCellKind::Road && block(n.0, n.1) == id {
                cells.insert(n);
                queue.push_back(n);
            }
        }
    }
    let open = |ax: i32, ay: i32, half: i32, up: i32| (-half..=half).all(|dx| (0..=up).all(|dy| cells.contains(&(ax + dx, ay + dy))));
    let n = cells.len() as i32;
    let (cx2, cy2) = cells.iter().fold((0, 0), |(a, b), (x, y)| (a + x * 2, b + y * 2));
    let (cx2, cy2) = (cx2 / n.max(1), cy2 / n.max(1) - 3);
    let mut spots: Vec<(i32, i32)> = cells.iter().copied().collect();
    spots.sort_by_key(|&(x, y)| ((x * 2 - cx2).pow(2) + (y * 2 - cy2).pow(2), x, y));
    let roll = hash(id.0 as i32, id.1 as i32, 1) as usize;
    if roll % 10 >= 7 {
        let landmark = [Piece::Fountain, Piece::Stall, Piece::Prop("vil_well"), Piece::Fountain, Piece::Prop("vil_statue")][roll / 10 % 5];
        let half = if landmark == Piece::Stall { 2 } else { 1 };
        return spots
            .into_iter()
            .find(|&(ax, ay)| open(ax, ay, half, 1))
            .map_or(Lot::Empty, |(ax, ay)| Lot::Plaza(ax, ay, landmark));
    }
    let wide: Vec<usize> = (0..HOUSES.len()).filter(|i| HOUSES[*i].rect.2 > 80).collect();
    let narrow: Vec<usize> = (0..HOUSES.len()).filter(|i| HOUSES[*i].rect.2 <= 80).collect();
    let pick_narrow = |r: usize| if r % 5 == 0 { narrow[(r / 5) % narrow.len()] } else { narrow[0] };
    for &(ax, ay) in &spots {
        if open(ax, ay, 2, 2) {
            let v = if roll / 10 % 6 == 0 { pick_narrow(roll / 60) } else { wide[roll / 10 % wide.len()] };
            return Lot::House(ax, ay, v);
        }
    }
    for &(ax, ay) in &spots {
        if open(ax, ay, 1, 2) {
            return Lot::House(ax, ay, pick_narrow(roll / 10));
        }
    }
    Lot::Empty
}

fn covered(sx: i32, sy: i32, lot: Lot) -> bool {
    let (ax, ay, half, up) = match lot {
        Lot::Empty => return false,
        Lot::House(ax, ay, v) => (ax, ay, if HOUSES[v].rect.2 > 80 { 2 } else { 1 }, 4),
        Lot::Plaza(ax, ay, Piece::Stall) => (ax, ay, 2, 2),
        Lot::Plaza(ax, ay, _) => (ax, ay, 1, 2),
    };
    (sx - ax).abs() <= half && (0..=up).contains(&(sy - ay))
}

pub fn piece_at(sx: i32, sy: i32, lot: Lot, kind: impl Fn(i32, i32) -> CityCellKind) -> Option<Piece> {
    match lot {
        Lot::House(ax, ay, v) if (sx, sy) == (ax, ay) => return Some(Piece::House(v)),
        Lot::Plaza(ax, ay, p) if (sx, sy) == (ax, ay) => return Some(p),
        _ => {}
    }
    if covered(sx, sy, lot) {
        return None;
    }
    let h = hash(sx, sy, 7);
    if kind(sx, sy) == CityCellKind::Road {
        let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| kind(sx + dx, sy + dy) != CityCellKind::Road);
        return (edge && h % 13 == 0).then_some(Piece::Prop("vil_lamp"));
    }
    match (lot, h % 29) {
        (Lot::Plaza(..), 0) => Some(Piece::Prop("vil_board")),
        (Lot::Plaza(..), 1) => Some(Piece::Prop("vil_news")),
        (Lot::Plaza(..), 2) => Some(Piece::Prop("vil_barrel_0")),
        (Lot::House(..), 3 | 4) => Some(Piece::Prop("vil_barrel_0")),
        (Lot::House(..), 5) => Some(Piece::Prop("vil_barrel_1")),
        (Lot::House(..), 6) => Some(Piece::Prop("vil_stack")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOT: i32 = 8;

    #[test]
    fn sprites_exist_with_exact_case() {
        for s in all_sprites() {
            assert!(crate::skins::exists_exact_case(s.path), "{}", s.path);
        }
    }

    fn grid_block(x: i32, y: i32) -> (i64, i64) {
        (x.div_euclid(LOT) as i64, y.div_euclid(LOT) as i64)
    }

    fn first_house_lot(kind: impl Fn(i32, i32) -> CityCellKind + Copy) -> (Lot, i32, i32, usize) {
        (0..60)
            .find_map(|lx| match lot_at((lx * LOT + 3, 3), kind, grid_block) {
                l @ Lot::House(ax, ay, v) => Some((l, ax, ay, v)),
                _ => None,
            })
            .expect("some lot gets a house")
    }

    #[test]
    fn a_built_lot_gets_one_house_and_no_props_inside_it() {
        let all_built = |_: i32, _: i32| CityCellKind::Building;
        let (lot, ax, ay, _) = first_house_lot(all_built);
        assert!(matches!(piece_at(ax, ay, lot, all_built), Some(Piece::House(_))));
        assert_eq!(grid_block(ax, ay), grid_block(ax + 1, ay + 2));
        for dx in -1..=1 {
            for dy in 1..=4 {
                assert_eq!(piece_at(ax + dx, ay + dy, lot, all_built), None);
            }
        }
    }

    #[test]
    fn the_same_block_gives_the_same_lot_from_any_of_its_slots() {
        let all_built = |_: i32, _: i32| CityCellKind::Building;
        let a = lot_at((1, 1), all_built, grid_block);
        let b = lot_at((6, 5), all_built, grid_block);
        assert_eq!(a, b);
    }

    #[test]
    fn a_narrow_lot_gets_a_narrow_house() {
        let strip = |x: i32, _: i32| if (2..=4).contains(&x.rem_euclid(LOT)) { CityCellKind::Building } else { CityCellKind::Road };
        let (_, _, _, v) = first_house_lot(strip);
        assert!(HOUSES[v].rect.2 <= 80);
        assert_eq!(lot_at((0, 0), |_: i32, _: i32| CityCellKind::Road, grid_block), Lot::Empty);
    }

    #[test]
    fn roads_get_no_pieces_and_plazas_get_landmarks() {
        let road = |_: i32, _: i32| CityCellKind::Road;
        for sx in -40..40 {
            for sy in -40..40 {
                assert_eq!(piece_at(sx, sy, Lot::Empty, road), None);
            }
        }
        let plaza = |_: i32, _: i32| CityCellKind::Block;
        let lots: Vec<Lot> = (0..200).map(|i| lot_at((i * LOT + 2, i * 3 * LOT + 2), plaza, grid_block)).collect();
        assert!(lots.iter().any(|l| matches!(l, Lot::Plaza(_, _, Piece::Fountain))));
        assert!(lots.iter().any(|l| matches!(l, Lot::Plaza(_, _, Piece::Stall))));
        assert!(lots.iter().filter(|l| matches!(l, Lot::House(..))).count() > 100);
    }
}
