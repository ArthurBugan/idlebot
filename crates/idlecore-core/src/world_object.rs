#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjectKind {
    Grass,
    Rock,
    Tree,
    Log,
    CraftBench,
    Furnace,
    Anvil,
    CookingPot,
    Campfire,
}

impl ObjectKind {
    pub const ALL: [ObjectKind; 9] = [
        ObjectKind::Grass,
        ObjectKind::Rock,
        ObjectKind::Tree,
        ObjectKind::Log,
        ObjectKind::CraftBench,
        ObjectKind::Furnace,
        ObjectKind::Anvil,
        ObjectKind::CookingPot,
        ObjectKind::Campfire,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            ObjectKind::Grass => "Grass",
            ObjectKind::Rock => "Rock",
            ObjectKind::Tree => "Tree",
            ObjectKind::Log => "Log",
            ObjectKind::CraftBench => "CraftBench",
            ObjectKind::Furnace => "Furnace",
            ObjectKind::Anvil => "Anvil",
            ObjectKind::CookingPot => "CookingPot",
            ObjectKind::Campfire => "Campfire",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

pub const OBJ_GRASS: &str = ObjectKind::Grass.as_str();
pub const OBJ_ROCK: &str = ObjectKind::Rock.as_str();
pub const OBJ_TREE: &str = ObjectKind::Tree.as_str();
pub const OBJ_LOG: &str = ObjectKind::Log.as_str();
pub const OBJ_CRAFT_BENCH: &str = ObjectKind::CraftBench.as_str();
pub const OBJ_FURNACE: &str = ObjectKind::Furnace.as_str();
pub const OBJ_ANVIL: &str = ObjectKind::Anvil.as_str();
pub const OBJ_COOKING_POT: &str = ObjectKind::CookingPot.as_str();
pub const OBJ_CAMPFIRE: &str = ObjectKind::Campfire.as_str();

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::Station;

    #[test]
    fn object_kinds_round_trip() {
        for k in ObjectKind::ALL {
            assert_eq!(ObjectKind::parse(k.as_str()), Some(k));
        }
        assert_eq!(ObjectKind::parse("Workbench"), None);
        assert_eq!(ObjectKind::parse(""), None);
    }

    #[test]
    fn wire_names_stay_stable() {
        assert_eq!(OBJ_GRASS, "Grass");
        assert_eq!(OBJ_ROCK, "Rock");
        assert_eq!(OBJ_TREE, "Tree");
        assert_eq!(OBJ_LOG, "Log");
        assert_eq!(OBJ_CRAFT_BENCH, "CraftBench");
        assert_eq!(OBJ_FURNACE, "Furnace");
        assert_eq!(OBJ_ANVIL, "Anvil");
        assert_eq!(OBJ_COOKING_POT, "CookingPot");
        assert_eq!(OBJ_CAMPFIRE, "Campfire");
    }

    #[test]
    fn every_station_object_is_a_known_kind() {
        for st in [Station::Hand, Station::Workbench, Station::Furnace, Station::Anvil, Station::Kitchen, Station::Campfire] {
            if let Some(kind) = st.object_kind() {
                assert!(ObjectKind::parse(kind).is_some(), "{st:?} -> {kind}");
                assert_eq!(Station::of_object(kind), Some(st));
            }
        }
    }
}
