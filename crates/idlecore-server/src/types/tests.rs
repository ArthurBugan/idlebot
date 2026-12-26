use super::*;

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
fn item_names_stored_in_rows_stay_stable() {
    assert_eq!(idlecore_core::crafting::AXE, "Axe");
    assert_eq!(idlecore_core::crafting::PICKAXE, "Pickaxe");
    assert_eq!(ITEM_SEED, "Seed");
    assert_eq!(ITEM_WORKBENCH, "Workbench");
}
