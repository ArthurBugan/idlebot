use crate::makers::Shelter;

pub const FEED: &str = "Animal Feed";
pub const EGG: &str = "Egg";
pub const MILK: &str = "Milk";
pub const WOOL: &str = "Wool";
pub const MAX_FEED: u8 = 3;
pub const MAX_ANIMALS: usize = 8;
pub const HOME_SLOTS: i32 = 12;
pub const REACH: f64 = 7.0;

#[derive(Debug, PartialEq)]
pub struct Breed {
    pub item: &'static str,
    pub label: &'static str,
    pub product: &'static str,
    pub made_secs: u64,
    pub price: u64,
    pub level: u32,
}

pub const BREEDS: [Breed; 3] = [
    Breed { item: "Chicken", label: "Galinha", product: EGG, made_secs: 2 * 3_600, price: 400, level: 1 },
    Breed { item: "Sheep", label: "Ovelha", product: WOOL, made_secs: 6 * 3_600, price: 900, level: 5 },
    Breed { item: "Cow", label: "Vaca", product: MILK, made_secs: 4 * 3_600, price: 1_200, level: 8 },
];

pub fn breed(item: &str) -> Option<&'static Breed> {
    BREEDS.iter().find(|b| b.item == item)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trough {
    pub feed: u8,
    pub since: u64,
}

pub fn made(secs: u64, t: Trough, now: u64) -> u8 {
    (now.saturating_sub(t.since) / secs.max(1)).min(u64::from(t.feed)) as u8
}

pub fn left(secs: u64, t: Trough, now: u64) -> Option<u64> {
    let made = made(secs, t, now);
    (made < t.feed).then(|| (t.since + secs * (u64::from(made) + 1)).saturating_sub(now))
}

pub fn gather(secs: u64, t: Trough, now: u64) -> (Trough, u8) {
    let made = made(secs, t, now);
    let feed = t.feed - made;
    let since = if feed == 0 { now } else { t.since + secs * u64::from(made) };
    (Trough { feed, since }, made)
}

pub fn fill(cap: u8, t: Trough, portions: u64, now: u64) -> (Trough, u8) {
    let given = u64::from(cap.saturating_sub(t.feed)).min(portions) as u8;
    let since = if t.feed == 0 { now } else { t.since };
    (Trough { feed: t.feed + given, since }, given)
}

impl Breed {
    pub fn pace(&self, home: Shelter) -> u64 {
        home.secs(self.item, self.made_secs)
    }

    pub fn ready(&self, t: Trough, now: u64, home: Shelter) -> u8 {
        made(self.pace(home), t, now)
    }

    pub fn left_secs(&self, t: Trough, now: u64, home: Shelter) -> Option<u64> {
        left(self.pace(home), t, now)
    }

    pub fn collect(&self, t: Trough, now: u64, home: Shelter) -> (Trough, u8) {
        gather(self.pace(home), t, now)
    }

    pub fn serve(&self, t: Trough, portions: u64, now: u64, home: Shelter) -> (Trough, u8) {
        fill(home.max_feed(), t, portions, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: u64 = 3_600;
    const WILD: Shelter = Shelter { coop: false, barn: false, stable: false, silo: false };

    #[test]
    fn a_fed_animal_makes_one_product_per_portion_and_then_waits() {
        let hen = breed("Chicken").unwrap();
        let (t, given) = hen.serve(Trough { feed: 0, since: 0 }, 9, 100, WILD);
        assert_eq!((t, given), (Trough { feed: 3, since: 100 }, 3));
        assert_eq!(hen.ready(t, 100 + 2 * H - 1, WILD), 0);
        assert_eq!(hen.left_secs(t, 100 + H, WILD), Some(H));
        assert_eq!(hen.ready(t, 100 + 5 * H, WILD), 2);
        assert_eq!(hen.ready(t, 100 + 900 * H, WILD), 3);
        assert_eq!(hen.left_secs(t, 100 + 900 * H, WILD), None);
    }

    #[test]
    fn collecting_keeps_the_time_already_waited() {
        let hen = breed("Chicken").unwrap();
        let t = Trough { feed: 3, since: 0 };
        assert_eq!(hen.collect(t, 3 * H, WILD), (Trough { feed: 2, since: 2 * H }, 1));
        assert_eq!(hen.collect(t, 50 * H, WILD), (Trough { feed: 0, since: 50 * H }, 3));
        assert_eq!(hen.collect(Trough { feed: 0, since: 0 }, 50 * H, WILD).1, 0);
    }

    #[test]
    fn a_hungry_animal_only_starts_when_fed() {
        let cow = breed("Cow").unwrap();
        let (t, _) = cow.serve(Trough { feed: 0, since: 5 }, 1, 90 * H, WILD);
        assert_eq!(cow.ready(t, 91 * H, WILD), 0);
        assert_eq!(cow.serve(t, 0, 91 * H, WILD), (t, 0));
        let (more, given) = cow.serve(t, 5, 92 * H, WILD);
        assert_eq!((more.since, more.feed, given), (90 * H, 3, 2));
    }

    #[test]
    fn dearer_animals_ask_for_a_higher_level() {
        assert!(BREEDS.windows(2).all(|w| w[0].price < w[1].price && w[0].level < w[1].level));
        assert!(breed("Horse").is_none());
    }
}
