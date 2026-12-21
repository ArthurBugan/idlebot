use super::*;

#[test]
fn plant_json_round_trip() {
    let p = Plant {
        plant_type: "Wheat".into(),
        planted_at: 1234,
        growth_time: 3600,
    };
    let s = p.to_json();
    let back = Plant::from_json(&s).expect("parse own output");
    assert_eq!(back.plant_type, "Wheat");
    assert_eq!(back.planted_at, 1234);
    assert_eq!(back.growth_time, 3600);
}

#[test]
fn plant_json_tolerates_legacy_missing_growth_time() {
    let s = r#"{"plant_type":"Tree","planted_at":42}"#;
    let p = Plant::from_json(s).expect("tolerant parse");
    assert_eq!(p.plant_type, "Tree");
    assert_eq!(p.growth_time, Plant::growth_seconds("Tree"));
}

#[test]
fn plant_json_rejects_garbage() {
    assert!(Plant::from_json("not json").is_none());
    assert!(Plant::from_json(r#"{"planted_at":1}"#).is_none());
}

#[test]
fn plant_maturity_window() {
    let p = Plant {
        plant_type: "Wheat".into(),
        planted_at: 1000,
        growth_time: 3600,
    };
    assert!(!p.is_mature(3000), "not yet grown");
    assert!(p.is_mature(1000 + 3600), "fully grown");
    assert!(p.is_mature(9000), "overgrown stays mature");
    assert_eq!(p.time_remaining(1000), 3600);
}

#[test]
fn server_wire_strings_come_from_core() {
    use idlecore_core::combat_event::{CombatEventKind as K, PlayerStatus};
    use idlecore_core::world_object::ObjectKind;
    let server_kinds = [
        CE_SHOT, CE_MELEE, CE_BOMB, CE_SPLASH, CE_STRUCT_FELL, CE_CAPITAL_HIT, CE_TRAP, CE_PLAYER_HIT, CE_PLAYER_HURT,
        CE_MOB_FELL, CE_MOB_WIND, CE_PLAYER_DODGE, CE_PICKUP,
    ];
    for (s, k) in server_kinds.iter().zip(K::ALL) {
        assert_eq!(*s, k.as_str());
        assert_eq!(K::parse(s), Some(k));
    }
    for s in [OBJ_GRASS, OBJ_ROCK, OBJ_TREE, OBJ_LOG, OBJ_CRAFT_BENCH] {
        assert!(ObjectKind::parse(s).is_some(), "{s}");
    }
    assert_eq!(idlecore_core::combat_event::STATUS_ONLINE, PlayerStatus::Online.as_str());
    assert_eq!(ITEM_AXE, "Axe");
    assert_eq!(ITEM_PICKAXE, "Pickaxe");
    assert_eq!(ITEM_SEED, "Seed");
    assert_eq!(ITEM_WORKBENCH, "Workbench");
}
