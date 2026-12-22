use std::collections::BTreeMap;

use crate::crafting::{input_items, Recipe};

pub const CHEST_REACH: f64 = 30.0;
pub const CHEST_REACH_TILES: i32 = 2;
pub const MAX_CRAFT_BATCH: u32 = 99;

pub type Need = (&'static str, u64);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chest {
    pub id: u64,
    pub distance: f64,
    pub items: BTreeMap<String, u64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stock {
    pub bag: BTreeMap<String, u64>,
    pub chests: Vec<Chest>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    Bag,
    Chest(u64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Take {
    pub from: Source,
    pub item: &'static str,
    pub count: u64,
}

pub fn chest_in_reach(player: (f64, f64), chest: (f64, f64)) -> bool {
    (player.0 - chest.0).hypot(player.1 - chest.1) <= CHEST_REACH
}

pub fn needs(inputs: &[(&'static str, u32)], times: u32) -> Vec<Need> {
    let mut out: Vec<Need> = Vec::new();
    for (item, n) in inputs {
        let count = u64::from(*n) * u64::from(times);
        match out.iter_mut().find(|(i, _)| i == item) {
            Some(row) => row.1 = row.1.saturating_add(count),
            None => out.push((item, count)),
        }
    }
    out.retain(|(_, n)| *n > 0);
    out
}

pub fn check_batch(times: u32) -> Result<u32, String> {
    match times {
        0 => Err("Escolha uma quantidade".to_string()),
        t if t > MAX_CRAFT_BATCH => Err(format!("No máximo {MAX_CRAFT_BATCH} por vez")),
        t => Ok(t),
    }
}

pub fn max_times(inputs: &[(&'static str, u32)], have: impl Fn(&str) -> u64) -> u32 {
    needs(inputs, 1)
        .into_iter()
        .map(|(item, n)| input_items(item).into_iter().map(&have).fold(0u64, u64::saturating_add) / n)
        .min()
        .unwrap_or(0)
        .min(u64::from(MAX_CRAFT_BATCH)) as u32
}

pub fn recipe_items(inputs: &[(&'static str, u32)]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = inputs.iter().flat_map(|(i, _)| input_items(i)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

pub fn eats_its_own_output(recipe: &Recipe) -> bool {
    recipe_items(recipe.inputs).contains(&recipe.name)
}

fn draw(left: &mut BTreeMap<String, u64>, from: Source, options: &[&'static str], missing: &mut u64, plan: &mut Vec<Take>) {
    for item in options {
        if *missing == 0 {
            return;
        }
        let Some(have) = left.get_mut(*item) else { continue };
        let count = (*have).min(*missing);
        if count == 0 {
            continue;
        }
        *have -= count;
        *missing -= count;
        match plan.iter_mut().find(|t| t.from == from && t.item == *item) {
            Some(t) => t.count += count,
            None => plan.push(Take { from, item, count }),
        }
    }
}

pub fn plan(wanted: &[Need], stock: &Stock) -> Result<Vec<Take>, Vec<Need>> {
    let mut merged: Vec<Need> = Vec::new();
    for (item, n) in wanted {
        match merged.iter_mut().find(|(i, _)| i == item) {
            Some(row) => row.1 = row.1.saturating_add(*n),
            None => merged.push((item, *n)),
        }
    }
    let mut order: Vec<usize> = (0..merged.len()).collect();
    order.sort_by_key(|i| input_items(merged[*i].0).len());
    let mut bag = stock.bag.clone();
    let mut chests: Vec<Chest> = stock.chests.clone();
    chests.sort_by(|a, b| a.distance.total_cmp(&b.distance).then(a.id.cmp(&b.id)));
    let mut out = Vec::new();
    for i in order {
        let (item, count) = merged[i];
        let options = input_items(item);
        let mut missing = count;
        draw(&mut bag, Source::Bag, &options, &mut missing, &mut out);
        for chest in &mut chests {
            draw(&mut chest.items, Source::Chest(chest.id), &options, &mut missing, &mut out);
        }
        merged[i].1 = missing;
    }
    merged.retain(|(_, n)| *n > 0);
    if merged.is_empty() {
        Ok(out)
    } else {
        Err(merged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::{ANY_FISH, FIBER, RECIPES, STONE, WOOD};

    fn items(rows: &[(&str, u64)]) -> BTreeMap<String, u64> {
        rows.iter().map(|(i, n)| (i.to_string(), *n)).collect()
    }

    fn chest(id: u64, distance: f64, rows: &[(&str, u64)]) -> Chest {
        Chest { id, distance, items: items(rows) }
    }

    fn stock(bag: &[(&str, u64)], chests: &[Chest]) -> Stock {
        Stock { bag: items(bag), chests: chests.to_vec() }
    }

    fn take(from: Source, item: &'static str, count: u64) -> Take {
        Take { from, item, count }
    }

    #[test]
    fn the_bag_pays_first_then_the_nearest_chest() {
        let s = stock(&[(WOOD, 3)], &[chest(1, 20.0, &[(WOOD, 50)]), chest(2, 5.0, &[(WOOD, 4)])]);
        assert_eq!(plan(&[(WOOD, 2)], &s).unwrap(), vec![take(Source::Bag, WOOD, 2)]);
        assert_eq!(
            plan(&[(WOOD, 10)], &s).unwrap(),
            vec![take(Source::Bag, WOOD, 3), take(Source::Chest(2), WOOD, 4), take(Source::Chest(1), WOOD, 3)]
        );
    }

    #[test]
    fn exact_amounts_empty_every_source_and_one_more_is_a_shortage() {
        let s = stock(&[(WOOD, 3)], &[chest(1, 1.0, &[(WOOD, 4)]), chest(2, 2.0, &[(WOOD, 5)])]);
        let p = plan(&[(WOOD, 12)], &s).unwrap();
        assert_eq!(p.iter().map(|t| t.count).sum::<u64>(), 12);
        assert_eq!(plan(&[(WOOD, 13)], &s), Err(vec![(WOOD, 1)]));
    }

    #[test]
    fn duplicated_ingredients_do_not_count_the_same_unit_twice() {
        let s = stock(&[(WOOD, 3)], &[chest(1, 1.0, &[(WOOD, 2)])]);
        assert_eq!(plan(&[(WOOD, 3), (WOOD, 3)], &s), Err(vec![(WOOD, 1)]));
        assert_eq!(
            plan(&[(WOOD, 2), (STONE, 0), (WOOD, 3)], &s).unwrap(),
            vec![take(Source::Bag, WOOD, 3), take(Source::Chest(1), WOOD, 2)]
        );
        assert_eq!(needs(&[(WOOD, 2), (WOOD, 1), (STONE, 1)], 4), vec![(WOOD, 12), (STONE, 4)]);
        assert_eq!(max_times(&[(WOOD, 2), (WOOD, 1)], |_| 8), 2);
    }

    #[test]
    fn shortage_lists_everything_that_is_missing() {
        let s = stock(&[(WOOD, 1)], &[chest(1, 1.0, &[(FIBER, 2)])]);
        assert_eq!(plan(&[(WOOD, 5), (FIBER, 2), (STONE, 3)], &s), Err(vec![(WOOD, 4), (STONE, 3)]));
        assert_eq!(plan(&[(WOOD, 1)], &Stock::default()), Err(vec![(WOOD, 1)]));
    }

    #[test]
    fn a_specific_fish_is_reserved_before_any_fish() {
        let s = stock(&[("Carp", 1)], &[chest(1, 1.0, &[("Tuna", 1)])]);
        let p = plan(&[(ANY_FISH, 1), ("Carp", 1)], &s).unwrap();
        assert_eq!(p, vec![take(Source::Bag, "Carp", 1), take(Source::Chest(1), "Tuna", 1)]);
        assert!(plan(&[(ANY_FISH, 2), ("Carp", 1)], &s).is_err());
    }

    #[test]
    fn any_fish_in_the_bag_goes_before_fish_in_chests() {
        let s = stock(&[("Tuna", 1)], &[chest(1, 1.0, &[("Carp", 3)])]);
        assert_eq!(plan(&[(ANY_FISH, 2)], &s).unwrap(), vec![take(Source::Bag, "Tuna", 1), take(Source::Chest(1), "Carp", 1)]);
    }

    #[test]
    fn huge_amounts_never_wrap_around() {
        let s = stock(&[(WOOD, u64::MAX)], &[chest(1, 1.0, &[(WOOD, u64::MAX)])]);
        assert!(plan(&[(WOOD, u64::MAX), (WOOD, u64::MAX)], &s).is_ok());
        assert_eq!(needs(&[(WOOD, u32::MAX)], u32::MAX), vec![(WOOD, u32::MAX as u64 * u32::MAX as u64)]);
        assert_eq!(max_times(&[(ANY_FISH, 1)], |_| u64::MAX), MAX_CRAFT_BATCH);
    }

    #[test]
    fn batch_size_is_bounded() {
        assert!(check_batch(0).is_err());
        assert_eq!(check_batch(1), Ok(1));
        assert_eq!(check_batch(MAX_CRAFT_BATCH), Ok(MAX_CRAFT_BATCH));
        assert!(check_batch(MAX_CRAFT_BATCH + 1).is_err());
        assert!(check_batch(u32::MAX).is_err());
    }

    #[test]
    fn max_times_is_exactly_what_the_plan_accepts() {
        for r in RECIPES {
            let have = |i: &str| (i.len() as u64 * 7) % 23 + 1;
            let bag: BTreeMap<String, u64> = recipe_items(r.inputs).into_iter().map(|i| (i.to_string(), have(i))).collect();
            let s = Stock { bag, chests: Vec::new() };
            let n = max_times(r.inputs, have);
            assert!(plan(&needs(r.inputs, n), &s).is_ok(), "{}", r.id);
            if n < MAX_CRAFT_BATCH {
                assert!(plan(&needs(r.inputs, n + 1), &s).is_err(), "{}", r.id);
            }
        }
    }

    #[test]
    fn no_recipe_can_feed_itself() {
        for r in RECIPES {
            assert!(!eats_its_own_output(r), "{}", r.id);
        }
    }

    #[test]
    fn reach_covers_a_whole_tile_and_fits_the_search_window() {
        let tile = f64::from(crate::world_gen::WorldGenConfig::TILE_SIZE);
        assert!(CHEST_REACH >= tile * std::f64::consts::SQRT_2);
        assert!(CHEST_REACH <= tile * f64::from(CHEST_REACH_TILES));
        assert!(chest_in_reach((0.0, 0.0), (CHEST_REACH, 0.0)));
        assert!(!chest_in_reach((0.0, 0.0), (CHEST_REACH, 1.0)));
    }

    #[test]
    fn random_plans_conserve_every_item() {
        let kinds = [WOOD, STONE, FIBER, "Carp", "Tuna"];
        let mut seed = 7u64;
        let mut rnd = |n: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let (mut paid, mut refused) = (0, 0);
        for _ in 0..4000 {
            let mut some = |max: u64| kinds.iter().map(|k| (k.to_string(), rnd(max))).collect::<BTreeMap<_, _>>();
            let bag = some(6);
            let boxes = [some(5), some(5), some(5)];
            let chests: Vec<Chest> = boxes.into_iter().enumerate().map(|(i, items)| Chest { id: i as u64, distance: rnd(4) as f64, items }).collect();
            let s = Stock { bag, chests };
            let wanted: Vec<Need> = (0..1 + rnd(4)).map(|_| ([WOOD, STONE, FIBER, ANY_FISH, "Carp"][rnd(5) as usize], rnd(9))).collect();
            let held = |i: &str| s.bag.get(i).copied().unwrap_or(0) + s.chests.iter().map(|c| c.items.get(i).copied().unwrap_or(0)).sum::<u64>();
            let ask = |i: &str| wanted.iter().filter(|w| w.0 == i).map(|w| w.1).sum::<u64>();
            let fish = ask(ANY_FISH) + ask("Carp");
            let possible = [WOOD, STONE, FIBER].iter().all(|i| ask(i) <= held(i)) && ask("Carp") <= held("Carp") && fish <= held("Carp") + held("Tuna");
            match plan(&wanted, &s) {
                Ok(p) => {
                    paid += 1;
                    assert!(possible);
                    for (n, t) in p.iter().enumerate() {
                        assert!(t.count > 0);
                        assert!(!p[..n].iter().any(|o| o.from == t.from && o.item == t.item));
                        let there = match t.from {
                            Source::Bag => &s.bag,
                            Source::Chest(id) => &s.chests.iter().find(|c| c.id == id).unwrap().items,
                        };
                        assert!(there.get(t.item).copied().unwrap_or(0) >= t.count);
                    }
                    let drawn = |i: &str| p.iter().filter(|t| t.item == i).map(|t| t.count).sum::<u64>();
                    for i in [WOOD, STONE, FIBER] {
                        assert_eq!(drawn(i), ask(i));
                    }
                    assert_eq!(drawn("Carp") + drawn("Tuna"), fish);
                }
                Err(short) => {
                    refused += 1;
                    assert!(!possible);
                    assert!(!short.is_empty() && short.iter().all(|s| s.1 > 0));
                }
            }
        }
        assert!(paid > 300 && refused > 300, "{paid} {refused}");
    }
}
