use std::collections::HashSet;

use crate::slots::tile_slots;

pub type Plot = (i32, i32);

pub const MAX_PLOTS: usize = 40;
pub const MAX_SITES: usize = 3;
pub const MAX_BUY: usize = 16;
pub const CLEAR_TILES: i32 = 2;
pub const SPAWN_CLEARING: i32 = 3;
pub const BUY_REACH: f64 = 45.0;
pub const SITE_GAP: i32 = 2;

const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Mine,
    Party,
    Other,
}

impl Hold {
    pub fn of(owner: &str, me: &str, same_party: bool) -> Hold {
        match (owner == me, same_party) {
            (true, _) => Hold::Mine,
            (_, true) => Hold::Party,
            _ => Hold::Other,
        }
    }

    pub fn shared(self) -> bool {
        self != Hold::Other
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Soil {
    #[default]
    Dry,
    Water,
    City,
}

impl Soil {
    pub fn of(terrain: &str) -> Soil {
        match terrain {
            "Water" => Soil::Water,
            "City" => Soil::City,
            _ => Soil::Dry,
        }
    }

    pub fn natural(q: i32, r: i32) -> Soil {
        crate::earth::biome_at_tile(q, r).map_or(Soil::Water, |b| Soil::of(crate::earth::terrain_name(b.terrain())))
    }
}

pub fn price(owned: usize) -> u64 {
    let n = owned as u64;
    40 + 15 * n + 2 * n * n
}

pub fn total(owned: usize, pieces: usize) -> u64 {
    (owned..owned + pieces).map(price).sum()
}

pub fn resale(paid: u64) -> u64 {
    paid / 2
}

pub fn tile_gap(a: Plot, b: Plot) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

pub fn near_spawn(plot: Plot, spawn: Plot) -> bool {
    tile_gap(plot, spawn) <= SPAWN_CLEARING
}

pub fn sites(plots: &[Plot]) -> usize {
    let mut left: HashSet<Plot> = plots.iter().copied().collect();
    let mut count = 0;
    while let Some(first) = left.iter().next().copied() {
        left.remove(&first);
        count += 1;
        let mut todo = vec![first];
        while let Some((q, r)) = todo.pop() {
            todo.extend(SIDES.iter().map(|d| (q + d.0, r + d.1)).filter(|n| left.remove(n)));
        }
    }
    count
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Water,
    Village,
    Ancient,
    Mine,
    Taken,
    Near,
    Built,
    Far,
    Many,
    Scattered,
    Batch,
    Gold,
    Unowned,
    Busy,
    Split,
}

impl Refusal {
    pub fn text(self) -> String {
        match self {
            Refusal::Water => "Não dá para comprar terreno na água".into(),
            Refusal::Village => "Aqui é área da vila: escolha um terreno mais longe".into(),
            Refusal::Ancient => "Perto demais de um lugar antigo".into(),
            Refusal::Mine => "Este terreno já é seu".into(),
            Refusal::Taken => "Este terreno já tem dono".into(),
            Refusal::Near => "Perto demais do terreno de outro jogador".into(),
            Refusal::Built => "Há uma construção de outro jogador aqui".into(),
            Refusal::Far => "Longe demais: chegue mais perto".into(),
            Refusal::Many => format!("Limite de {MAX_PLOTS} terrenos por jogador"),
            Refusal::Scattered => format!("Você já tem terrenos em {MAX_SITES} lugares: compre ao lado de um deles"),
            Refusal::Batch => format!("Compre no máximo {MAX_BUY} terrenos por vez"),
            Refusal::Gold => "Ouro insuficiente para esse terreno".into(),
            Refusal::Unowned => "Este terreno não é seu".into(),
            Refusal::Busy => "Remova tudo o que está construído aqui antes de vender".into(),
            Refusal::Split => "Vender este terreno separaria os outros. Venda primeiro os da ponta".into(),
        }
    }
}

pub fn ground_refusal(plot: Plot, soil: Soil) -> Option<Refusal> {
    if soil == Soil::Water {
        return Some(Refusal::Water);
    }
    if soil == Soil::City || near_spawn(plot, crate::earth::resolve_spawn_tile()) || tile_slots(plot.0, plot.1).any(|s| crate::villages::no_building(s.0, s.1)) {
        return Some(Refusal::Village);
    }
    tile_slots(plot.0, plot.1).any(|s| crate::landmarks::site_at(s.0, s.1, SITE_GAP).is_some()).then_some(Refusal::Ancient)
}

pub trait Map {
    fn soil(&self, plot: Plot) -> Soil;
    fn hold(&self, plot: Plot) -> Option<Hold>;
    fn foreign_blocks(&self, plot: Plot) -> bool;
}

pub fn plot_refusal(map: &impl Map, me: (f64, f64), plot: Plot) -> Option<Refusal> {
    match map.hold(plot) {
        Some(Hold::Mine) => return Some(Refusal::Mine),
        Some(_) => return Some(Refusal::Taken),
        None => {}
    }
    let c = crate::grid::tile_center_global(plot.0, plot.1);
    if (c.0 - me.0).hypot(c.1 - me.1) > BUY_REACH {
        return Some(Refusal::Far);
    }
    if let Some(no) = ground_refusal(plot, map.soil(plot)) {
        return Some(no);
    }
    if map.foreign_blocks(plot) {
        return Some(Refusal::Built);
    }
    let around = (-CLEAR_TILES..=CLEAR_TILES).flat_map(|dq| (-CLEAR_TILES..=CLEAR_TILES).map(move |dr| (plot.0 + dq, plot.1 + dr)));
    around.into_iter().any(|p| map.hold(p) == Some(Hold::Other)).then_some(Refusal::Near)
}

pub fn purchase(map: &impl Map, me: (f64, f64), owned: &[Plot], want: &[Plot], gold: u64) -> Result<u64, Refusal> {
    let fresh: HashSet<Plot> = want.iter().copied().collect();
    if want.is_empty() || want.len() > MAX_BUY || fresh.len() != want.len() {
        return Err(Refusal::Batch);
    }
    if let Some(no) = want.iter().find_map(|p| plot_refusal(map, me, *p)) {
        return Err(no);
    }
    if owned.len() + want.len() > MAX_PLOTS {
        return Err(Refusal::Many);
    }
    let after: Vec<Plot> = owned.iter().chain(want).copied().collect();
    if sites(&after) > sites(owned).max(MAX_SITES) {
        return Err(Refusal::Scattered);
    }
    let cost = total(owned.len(), want.len());
    if gold < cost { Err(Refusal::Gold) } else { Ok(cost) }
}

pub fn sale(owned: &[Plot], plot: Plot, built: bool) -> Result<(), Refusal> {
    if !owned.contains(&plot) {
        return Err(Refusal::Unowned);
    }
    if built {
        return Err(Refusal::Busy);
    }
    let after: Vec<Plot> = owned.iter().copied().filter(|p| *p != plot).collect();
    if sites(&after) > sites(owned).max(MAX_SITES) { Err(Refusal::Split) } else { Ok(()) }
}

pub fn heir<'a>(blocks: impl Iterator<Item = (&'a str, u64)>) -> Option<&'a str> {
    let mut tally: Vec<(&str, usize, u64)> = Vec::new();
    for (owner, at) in blocks {
        match tally.iter_mut().find(|t| t.0 == owner) {
            Some(t) => (t.1, t.2) = (t.1 + 1, t.2.min(at)),
            None => tally.push((owner, 1, at)),
        }
    }
    tally.into_iter().min_by_key(|t| (std::cmp::Reverse(t.1), t.2, t.0)).map(|t| t.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Fake {
        holds: HashMap<Plot, Hold>,
        water: Vec<Plot>,
        blocks: Vec<Plot>,
    }

    impl Map for Fake {
        fn soil(&self, plot: Plot) -> Soil {
            if self.water.contains(&plot) { Soil::Water } else { Soil::Dry }
        }
        fn hold(&self, plot: Plot) -> Option<Hold> {
            self.holds.get(&plot).copied()
        }
        fn foreign_blocks(&self, plot: Plot) -> bool {
            self.blocks.contains(&plot)
        }
    }

    fn field() -> Plot {
        let s = crate::earth::spawn_tile();
        (20..400).map(|d| (s.0 + d, s.1)).find(|p| (0..6).all(|x| (0..6).all(|y| ground_refusal((p.0 + x, p.1 + y), Soil::Dry).is_none()))).unwrap()
    }

    fn at(p: Plot) -> (f64, f64) {
        crate::grid::tile_center_global(p.0, p.1)
    }

    #[test]
    fn a_new_player_buys_the_first_piece_at_once_and_each_one_costs_more() {
        assert_eq!(price(0), 40);
        assert!((0..MAX_PLOTS).all(|n| price(n + 1) > price(n) && price(n) > 0));
        assert_eq!(total(0, 4), price(0) + price(1) + price(2) + price(3));
        assert!(total(0, 4) < 300 && total(0, MAX_PLOTS) > 50_000);
    }

    #[test]
    fn selling_never_makes_gold() {
        for n in 0..MAX_PLOTS {
            assert!(resale(price(n)) < price(n));
        }
        assert_eq!(resale(0), 0);
    }

    #[test]
    fn pieces_that_touch_by_the_side_are_one_place() {
        assert_eq!(sites(&[]), 0);
        assert_eq!(sites(&[(0, 0), (1, 0), (1, 1)]), 1);
        assert_eq!(sites(&[(0, 0), (1, 1)]), 2);
    }

    #[test]
    fn land_needs_dry_free_ground_away_from_others() {
        let p = field();
        let mut m = Fake::default();
        assert_eq!(plot_refusal(&m, at(p), p), None);
        assert_eq!(plot_refusal(&m, (at(p).0 + BUY_REACH + 1.0, at(p).1), p), Some(Refusal::Far));
        m.water.push(p);
        assert_eq!(plot_refusal(&m, at(p), p), Some(Refusal::Water));
        m.water.clear();
        m.blocks.push(p);
        assert_eq!(plot_refusal(&m, at(p), p), Some(Refusal::Built));
        m.blocks.clear();
        m.holds.insert((p.0 + CLEAR_TILES, p.1), Hold::Other);
        assert_eq!(plot_refusal(&m, at(p), p), Some(Refusal::Near));
        m.holds.insert((p.0 + CLEAR_TILES, p.1), Hold::Party);
        assert_eq!(plot_refusal(&m, at(p), p), None);
        m.holds.insert(p, Hold::Mine);
        assert_eq!(plot_refusal(&m, at(p), p), Some(Refusal::Mine));
    }

    #[test]
    fn villages_and_ancient_places_are_never_for_sale() {
        let v = &crate::villages::VILLAGES[0];
        assert_eq!(ground_refusal(v.center_tile(), Soil::Dry), Some(Refusal::Village));
        assert_eq!(ground_refusal(crate::earth::resolve_spawn_tile(), Soil::Dry), Some(Refusal::Village));
        let s = crate::earth::spawn_tile();
        let site = crate::landmarks::sites_near(s.0 * 4, s.1 * 4, 12).find(|s| ground_refusal(crate::slots::slot_tile(s.origin.0, s.origin.1), Soil::Dry) != Some(Refusal::Village)).unwrap();
        assert_eq!(ground_refusal(crate::slots::slot_tile(site.origin.0, site.origin.1), Soil::Dry), Some(Refusal::Ancient));
    }

    #[test]
    fn a_purchase_checks_gold_limits_and_places() {
        let p = field();
        let m = Fake::default();
        let two = [p, (p.0 + 1, p.1)];
        assert_eq!(purchase(&m, at(p), &[], &two, 97), Ok(97));
        assert_eq!(purchase(&m, at(p), &[], &two, 96), Err(Refusal::Gold));
        assert_eq!(purchase(&m, at(p), &[], &[p, p], 999), Err(Refusal::Batch));
        assert_eq!(purchase(&m, at(p), &[], &[], 999), Err(Refusal::Batch));
        let far: Vec<Plot> = (0..MAX_SITES as i32).map(|i| (i * 9, 0)).collect();
        assert_eq!(purchase(&m, at(p), &far, &[p], 9_999), Err(Refusal::Scattered));
        assert!(purchase(&m, at(p), &far[1..], &[p], 9_999).is_ok());
        let full: Vec<Plot> = (0..MAX_PLOTS as i32).map(|i| (i, 0)).collect();
        assert_eq!(purchase(&m, at(p), &full, &[p], 99_999), Err(Refusal::Many));
    }

    #[test]
    fn only_an_empty_piece_of_mine_can_be_sold() {
        let mine = [(0, 0), (1, 0), (2, 0)];
        assert_eq!(sale(&mine, (0, 0), false), Ok(()));
        assert_eq!(sale(&mine, (0, 0), true), Err(Refusal::Busy));
        assert_eq!(sale(&mine, (9, 0), false), Err(Refusal::Unowned));
        assert_eq!(sale(&mine, (1, 0), false), Ok(()));
        let far = [(0, 0), (1, 0), (2, 0), (20, 0), (40, 0)];
        assert_eq!(sale(&far, (1, 0), false), Err(Refusal::Split));
    }

    #[test]
    fn old_houses_give_the_ground_to_who_built_most_of_it() {
        assert_eq!(heir([("ana", 5), ("bia", 1), ("ana", 9)].into_iter()), Some("ana"));
        assert_eq!(heir([("ana", 5), ("bia", 1)].into_iter()), Some("bia"));
        assert_eq!(heir(std::iter::empty()), None);
    }

    #[test]
    fn holds_tell_owner_party_and_stranger() {
        assert_eq!(Hold::of("ana", "ana", true), Hold::Mine);
        assert_eq!(Hold::of("ana", "bia", true), Hold::Party);
        assert!(!Hold::of("ana", "bia", false).shared());
    }

    #[test]
    fn every_refusal_speaks_to_the_player() {
        use Refusal::*;
        for no in [Water, Village, Ancient, Mine, Taken, Near, Built, Far, Many, Scattered, Batch, Gold, Unowned, Busy, Split] {
            assert!(no.text().len() > 10);
        }
    }
}
