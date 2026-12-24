pub const TILLABLE: [&str; 7] = ["Grass", "Forest", "Grassland", "TropicalRainforest", "Tundra", "Taiga", "Desert"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crop {
    pub name: &'static str,
    pub label: &'static str,
    pub seed: &'static str,
    pub sheet: &'static str,
    pub frame_h: u32,
    pub stages: &'static [u32],
    pub produce_frame: u32,
    pub growth_secs: u64,
    pub yield_max: u32,
    pub seed_back_pct: u64,
    pub heal: u32,
}

const fn c(
    name: &'static str,
    label: &'static str,
    seed: &'static str,
    sheet: &'static str,
    frame_h: u32,
    stages: &'static [u32],
    produce_frame: u32,
    growth_secs: u64,
    yield_max: u32,
    heal: u32,
) -> Crop {
    Crop { name, label, seed, sheet, frame_h, stages, produce_frame, growth_secs, yield_max, seed_back_pct: 45, heal }
}

pub const CROPS: &[Crop] = &[
    c("Wheat", "Trigo", "Wheat Seeds", "Summer/Wheat", 16, &[1, 2, 3, 4, 5], 9, 900, 3, 0),
    c("Carrot", "Cenoura", "Carrot Seeds", "Spring/Carrot", 16, &[1, 2, 3, 4, 5], 7, 1200, 2, 5),
    c("Potato", "Batata", "Potato Seeds", "Spring/Potato", 16, &[1, 2, 3, 4, 5], 7, 1500, 3, 4),
    c("Onion", "Cebola", "Onion Seeds", "Spring/Onion", 16, &[1, 2, 3, 4, 5], 7, 1200, 2, 3),
    c("Cabbage", "Repolho", "Cabbage Seeds", "Spring/Cabbage", 16, &[1, 2, 3, 4, 5, 6], 7, 1800, 1, 6),
    c("Strawberry", "Morango", "Strawberry Seeds", "Spring/Strawberry", 16, &[1, 2, 3, 4, 5], 7, 1800, 3, 6),
    c("Blueberry", "Mirtilo", "Blueberry Seeds", "Spring/Blueberry", 32, &[1, 2, 3, 4, 5], 7, 2400, 3, 6),
    c("Rice", "Arroz", "Rice Seeds", "Spring/Rice", 16, &[1, 2, 3, 4, 5], 7, 1800, 3, 0),
    c("Tomato", "Tomate", "Tomato Seeds", "Summer/Tomato", 16, &[1, 2, 3, 4, 5, 6], 9, 2100, 3, 5),
    c("Corn", "Milho", "Corn Seeds", "Fall/Corn", 32, &[1, 2, 3, 4, 5, 6, 7], 9, 2400, 2, 4),
    c("Pumpkin", "Abóbora", "Pumpkin Seeds", "Fall/Pumpkin", 16, &[2, 3, 4, 5], 7, 3600, 1, 8),
    c("Beetroot", "Beterraba", "Beetroot Seeds", "Fall/Beetroot", 16, &[1, 2, 3, 4, 5], 7, 1500, 2, 4),
    c("Sunflower", "Girassol", "Sunflower Seeds", "Summer/Sunflower", 32, &[1, 2, 3, 4, 5], 9, 5400, 2, 6),
    c("RareHerb", "Erva rara", "RareHerb Seeds", "Fall/Aloe", 16, &[1, 2, 3, 4, 5], 9, 10800, 2, 35),
];

pub const FALLOW_SECS: u64 = 3 * 86_400;
pub const FORGOTTEN_SECS: u64 = 14 * 86_400;
const SECS_PER_GOLD: u64 = 100;
const SECS_PER_XP: u64 = 150;

pub fn reward(crop: &Crop) -> (u64, u64) {
    ((crop.growth_secs / SECS_PER_GOLD).max(1), (crop.growth_secs / SECS_PER_XP).max(1))
}

pub fn reclaimed(planted: bool, since: u64, now: u64) -> bool {
    now.saturating_sub(since) >= if planted { FORGOTTEN_SECS } else { FALLOW_SECS }
}

pub const WILD_SEED: &str = "Seed";

pub fn crop(name: &str) -> Option<&'static Crop> {
    CROPS.iter().find(|c| c.name == name)
}

pub fn crop_of_seed(item: &str) -> Option<&'static Crop> {
    CROPS.iter().find(|c| c.seed == item)
}

pub fn wild_pool(terrain: &str) -> &'static [&'static str] {
    match terrain {
        "Grass" => &["Wheat", "Carrot", "Potato", "Cabbage", "Onion"],
        "Grassland" => &["Wheat", "Corn", "Tomato", "Pumpkin", "Sunflower"],
        "Forest" => &["Strawberry", "Blueberry", "Potato", "Onion"],
        "TropicalRainforest" => &["Rice", "Tomato", "Strawberry", "Corn"],
        "Taiga" | "Tundra" => &["Potato", "Cabbage", "Beetroot"],
        "Desert" => &["Corn", "Tomato", "Onion"],
        _ => &["Wheat"],
    }
}

pub fn wild_crop(terrain: &str, roll: u64) -> &'static Crop {
    let pool = wild_pool(terrain);
    crop(pool[(roll % pool.len() as u64) as usize]).unwrap_or(&CROPS[0])
}

pub fn stage_of(crop: &Crop, progress: f64) -> u32 {
    let n = crop.stages.len();
    let i = ((progress.clamp(0.0, 1.0) * (n - 1) as f64).floor() as usize).min(n - 1);
    crop.stages[i]
}

pub fn harvest_yield(crop: &Crop, roll: u64) -> (u32, bool) {
    let qty = 1 + (roll % crop.yield_max.max(1) as u64) as u32;
    let seed_back = (roll / 7) % 100 < crop.seed_back_pct;
    (qty, seed_back)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_crop_is_reachable_and_unique() {
        let mut names = std::collections::HashSet::new();
        for c in CROPS {
            assert!(names.insert(c.name));
            assert!(names.insert(c.seed));
            assert!(!c.stages.is_empty() && c.yield_max >= 1);
            assert!(c.stages.iter().all(|s| *s < c.produce_frame));
            assert_eq!(crop_of_seed(c.seed).map(|x| x.name), Some(c.name));
        }
        for t in ["Grass", "Grassland", "Forest", "TropicalRainforest", "Taiga", "Tundra", "Desert", "Mountain"] {
            for n in wild_pool(t) {
                assert!(crop(n).is_some(), "{n}");
            }
        }
    }

    #[test]
    fn stages_cover_the_whole_growth() {
        let corn = crop("Corn").unwrap();
        assert_eq!(stage_of(corn, 0.0), corn.stages[0]);
        assert_eq!(stage_of(corn, 1.0), *corn.stages.last().unwrap());
        assert_eq!(stage_of(corn, 5.0), *corn.stages.last().unwrap());
    }

    #[test]
    fn slow_crops_pay_more_at_the_same_pace() {
        let pay = |n| reward(crop(n).unwrap());
        assert_eq!((pay("Wheat"), pay("Pumpkin"), pay("RareHerb")), ((9, 6), (36, 24), (108, 72)));
        for c in CROPS {
            assert_eq!(reward(c).0, c.growth_secs / 100, "{}", c.name);
        }
    }

    #[test]
    fn empty_soil_goes_back_before_a_forgotten_crop() {
        let day = 86_400;
        assert!(!reclaimed(false, 10, 10 + 3 * day - 1) && reclaimed(false, 10, 10 + 3 * day));
        assert!(!reclaimed(true, 10, 10 + 13 * day) && reclaimed(true, 10, 10 + 14 * day));
        assert!(!reclaimed(false, 50, 10));
    }

    #[test]
    fn harvest_gives_at_least_one() {
        for r in 0..500 {
            let (q, _) = harvest_yield(&CROPS[0], r);
            assert!((1..=CROPS[0].yield_max).contains(&q));
        }
    }
}
