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
];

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
        "Grassland" => &["Wheat", "Corn", "Tomato", "Pumpkin"],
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
    fn harvest_gives_at_least_one() {
        for r in 0..500 {
            let (q, _) = harvest_yield(&CROPS[0], r);
            assert!((1..=CROPS[0].yield_max).contains(&q));
        }
    }
}
