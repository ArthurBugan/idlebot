use super::*;

#[test]
fn old_plants_give_their_price_back() {
    assert_eq!(old_planting_cost(r#"{"plant_type":"RareHerb","planted_at":1,"growth_time":2}"#), 100);
    assert_eq!(old_planting_cost(r#"{"plant_type":"Wheat","planted_at":1}"#), 10);
    assert_eq!(old_planting_cost("not json"), 10);
}

#[test]
fn plots_go_back_to_nature_only_when_left_alone() {
    let day = 86_400;
    let now = 100 * day;
    assert!(!PlotState::fallow(now - 2 * day).reclaimed(0, now));
    assert!(PlotState::fallow(now - 3 * day).reclaimed(now, now));
    let old = PlotState { planted_at: 0, ..PlotState::fallow(0) };
    assert!(!old.reclaimed(now - day, now) && old.reclaimed(now - 4 * day, now));
    let crop = PlotState { kind: Some("Wheat".into()), planted_at: now - 20 * day, growth_time: 900, planted_by: Some("a".into()), ..PlotState::fallow(0) };
    assert!(crop.reclaimed(now, now), "never watered");
    let ripe = PlotState { watered_at: Some(now - 13 * day), ..crop };
    assert!(!ripe.reclaimed(0, now) && ripe.reclaimed(0, now + 2 * day));
}

#[test]
fn server_wire_strings_come_from_core() {
    use idlecore_core::combat_event::{CombatEventKind as K, PlayerStatus};
    use idlecore_core::world_object::ObjectKind;
    let server_kinds = [
        CE_SHOT, CE_MELEE, CE_BOMB, CE_SPLASH, CE_PLAYER_HIT, CE_PLAYER_HURT,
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
