use std::collections::HashMap;

use bevy::prelude::*;
use bevy::ui_widgets::Button;
use idlecore_core::action_combat as ac;
use idlecore_core::upgrade as up;

use crate::inventory::{EquipSlot, GearInfo, Inventory};
use crate::net::gen::combine_arcane_reducer::combine_arcane;
use crate::net::gen::upgrade_gear_reducer::upgrade_gear;
use crate::net::plugin::{Net, NetEvent};
use crate::player::ClientPlayer;
use crate::ui::panel;

#[derive(Component)]
pub struct UpgradeBox;

#[derive(Component, Clone)]
enum UpgradeBtn {
    Attempt(u64),
    Combine(String),
}

#[derive(Resource)]
struct UpgradeSel {
    slot: u8,
    pending: Option<Pending>,
}

impl Default for UpgradeSel {
    fn default() -> Self {
        Self { slot: ac::SLOT_WEAPON, pending: None }
    }
}

#[derive(Clone)]
struct Pending {
    id: u64,
    slot: u8,
    plus: u8,
    progress: u32,
    since: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub level: u8,
    pub grade: up::Grade,
    pub owned: u64,
    pub cost: u64,
    pub pct: u32,
    pub progress: u32,
    pub blocker: Option<String>,
    pub fuse_from: Option<up::Grade>,
}

pub fn plan(g: &GearInfo, counts: &HashMap<String, u64>, gold: u64) -> Plan {
    let grade = up::grade_for_rarity(g.rarity);
    let owned = counts.get(&grade.item()).copied().unwrap_or(0);
    let cost = up::gold_cost(g.plus);
    let pct = if up::guaranteed(g.progress) { 100 } else { up::success_pct(g.plus) };
    let blocker = if g.plus >= up::MAX_LEVEL {
        Some(format!("Nível máximo (+{})", up::MAX_LEVEL))
    } else if owned == 0 {
        Some(format!("Falta {}", grade.label()))
    } else if gold < cost {
        Some(format!("Falta ouro ({cost})"))
    } else {
        None
    };
    let fuse_from = grade
        .prev()
        .filter(|p| owned == 0 && counts.get(&p.item()).copied().unwrap_or(0) >= up::COMBINE_COST);
    Plan { level: g.plus, grade, owned, cost, pct, progress: g.progress, blocker, fuse_from }
}

pub fn button_text(level: u8) -> String {
    if level >= up::MAX_LEVEL {
        format!("Máximo +{}", up::MAX_LEVEL)
    } else {
        format!("Aprimorar (+{level} → +{})", level + 1)
    }
}

fn upgraded_word(slot: u8) -> &'static str {
    match slot {
        ac::SLOT_WEAPON => "aprimorada",
        ac::SLOT_LEGS | ac::SLOT_BOOTS => "aprimoradas",
        _ => "aprimorado",
    }
}

pub fn outcome_toast(slot: u8, before: (u8, u32), after: (u8, u32)) -> Option<String> {
    if after.0 > before.0 {
        Some(format!("{} {} para +{}!", ac::slot_name(slot), upgraded_word(slot), after.0))
    } else if after.0 == before.0 && after.1 != before.1 {
        Some(format!("Falhou — progresso {}%", after.1))
    } else {
        None
    }
}

pub struct UpgradeUiPlugin;

impl Plugin for UpgradeUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UpgradeSel>()
            .add_systems(Update, (select_slot, rebuild_box, upgrade_buttons, watch_outcome));
    }
}

pub fn spawn_box(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Name::new("upgrade-box"),
        UpgradeBox,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(3.0),
            padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
            margin: UiRect::bottom(Val::Px(6.0)),
            border_radius: BorderRadius::all(Val::Px(panel::ROW_RADIUS)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.25)),
    ));
}

fn select_slot(q: Query<(&Interaction, &EquipSlot), Changed<Interaction>>, mut sel: ResMut<UpgradeSel>) {
    for (i, s) in &q {
        if *i == Interaction::Pressed && sel.slot != s.0 {
            sel.slot = s.0;
        }
    }
}

fn label(font: &Handle<Font>, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), TextFont { font: font.clone().into(), font_size: size.into(), ..default() }, TextColor(color))
}

fn button(font: &Handle<Font>, text: String, btn: UpgradeBtn, enabled: bool) -> impl Bundle {
    (
        Button,
        Interaction::default(),
        btn,
        Node {
            padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(panel::ROW_RADIUS)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(if enabled { Color::srgb(0.36, 0.22, 0.52) } else { panel::CHIP_BG }),
        BorderColor::all(if enabled { Color::srgb(0.72, 0.52, 1.0) } else { panel::FRAME_BORDER }),
        children![label(font, text, 13.0, Color::srgb(0.97, 0.95, 0.9))],
    )
}

#[allow(clippy::too_many_arguments)]
fn rebuild_box(
    mut commands: Commands,
    inv: Res<Inventory>,
    sel: Res<UpgradeSel>,
    player: Query<&ClientPlayer>,
    boxes: Query<Entity, With<UpgradeBox>>,
    mut shown: Local<Option<(u8, Option<u64>, Option<Plan>, String)>>,
) {
    let Ok(root) = boxes.single() else { return };
    let gold = player.iter().next().map(|p| p.gold).unwrap_or(0);
    let worn = inv.equipped_in(sel.slot).cloned();
    let p = worn.as_ref().map(|g| plan(g, &inv.counts, gold));
    let name = worn.as_ref().map(|g| up::plus_name(&g.name, g.plus)).unwrap_or_default();
    let sig = (sel.slot, worn.as_ref().map(|g| g.id), p.clone(), name.clone());
    if shown.as_ref() == Some(&sig) {
        return;
    }
    *shown = Some(sig);
    commands.entity(root).despawn_children();
    let font = panel::ui_font();
    commands.entity(root).with_children(|c| {
        c.spawn(label(&font, format!("Aprimoramento · {}", ac::slot_name(sel.slot)), 13.0, panel::HEAD_TEXT));
        let (Some(g), Some(p)) = (worn, p) else {
            c.spawn(label(&font, "Clique num espaço equipado para escolher o item.", 12.0, panel::MUTED_TEXT));
            return;
        };
        c.spawn(label(&font, name, 13.0, crate::net::loot::rarity_color(g.rarity, 1.0)));
        if p.level < up::MAX_LEVEL {
            let [r, gr, b] = p.grade.tint();
            c.spawn(label(&font, format!("{} · você tem {}", p.grade.label(), p.owned), 12.0, Color::srgb(r, gr, b)));
            c.spawn(label(&font, format!("Custo {} ouro · chance {}%", p.cost, p.pct), 12.0, panel::GOLD_TEXT));
            c.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(6.0),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            ))
            .with_child((
                Node {
                    width: Val::Percent(p.progress.min(up::FULL_PROGRESS) as f32),
                    height: Val::Percent(100.0),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.72, 0.52, 1.0)),
            ));
            c.spawn(label(&font, format!("Progresso arcano {}% · 100% garante o sucesso", p.progress), 11.0, panel::MUTED_TEXT));
        }
        c.spawn(Node { column_gap: Val::Px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|row| {
            row.spawn(button(&font, button_text(p.level), UpgradeBtn::Attempt(g.id), p.blocker.is_none()));
            if let Some(from) = p.fuse_from {
                row.spawn(button(&font, format!("Fundir {} {} → 1 {}", up::COMBINE_COST, from.adjective(), p.grade.adjective()), UpgradeBtn::Combine(from.item()), true));
            }
            if let Some(b) = &p.blocker {
                row.spawn(label(&font, b.clone(), 11.0, panel::MUTED_TEXT));
            }
        });
    });
}

fn upgrade_buttons(
    q: Query<(&Interaction, &UpgradeBtn), Changed<Interaction>>,
    inv: Res<Inventory>,
    time: Res<Time>,
    mut sel: ResMut<UpgradeSel>,
    mut net: ResMut<Net>,
) {
    for (i, btn) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        let tx = net.sender();
        match btn.clone() {
            UpgradeBtn::Attempt(id) => {
                if let Some(g) = inv.gear.values().find(|g| g.id == id) {
                    sel.pending = Some(Pending { id, slot: g.slot, plus: g.plus, progress: g.progress, since: time.elapsed_secs_f64() });
                }
                crate::net::hud::send_reducer(&mut net, |r| r.upgrade_gear_then(id, crate::net::hud::reducer_report("upgrade_gear", tx.clone(), 0)));
            }
            UpgradeBtn::Combine(item) => {
                crate::net::hud::send_reducer(&mut net, |r| r.combine_arcane_then(item, crate::net::hud::reducer_report("combine_arcane", tx.clone(), 0)));
            }
        }
    }
}

fn watch_outcome(inv: Res<Inventory>, time: Res<Time>, mut sel: ResMut<UpgradeSel>, net: Res<Net>) {
    let Some(p) = sel.pending.clone() else { return };
    if time.elapsed_secs_f64() - p.since > 6.0 {
        sel.pending = None;
        return;
    }
    let Some(g) = inv.gear.values().find(|g| g.id == p.id) else { return };
    if let Some(msg) = outcome_toast(p.slot, (p.plus, p.progress), (g.plus, g.progress)) {
        net.push(NetEvent::ServerMessage(msg));
        sel.pending = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gear(rarity: u8, plus: u8, progress: u32) -> GearInfo {
        GearInfo {
            id: 1,
            slot: ac::SLOT_WEAPON,
            weapon_id: 1,
            base: "Iron Sword".into(),
            name: "Iron Sword".into(),
            rarity,
            item_level: 5,
            dmg: 10,
            def: 0,
            hp: 0,
            crit_pct: 0,
            equipped: true,
            plus,
            progress,
        }
    }

    #[test]
    fn plan_reports_grade_cost_and_chance() {
        let mut counts = HashMap::new();
        counts.insert("Arcane:medio".to_string(), 2);
        let p = plan(&gear(ac::RARITY_RARE, 4, 30), &counts, 10_000);
        assert_eq!(p.grade, up::Grade::Medio);
        assert_eq!(p.owned, 2);
        assert_eq!(p.cost, up::gold_cost(4));
        assert_eq!(p.pct, up::success_pct(4));
        assert_eq!(p.progress, 30);
        assert!(p.blocker.is_none());
        assert!(p.fuse_from.is_none());
    }

    #[test]
    fn plan_blocks_without_items_gold_or_at_max() {
        let counts = HashMap::new();
        assert!(plan(&gear(0, 0, 0), &counts, 10_000).blocker.unwrap().contains("Aprimoramento Arcano (baixo)"));
        let mut counts = HashMap::new();
        counts.insert("Arcane:baixo".to_string(), 1);
        assert!(plan(&gear(0, 3, 0), &counts, 1).blocker.unwrap().contains("ouro"));
        assert!(plan(&gear(0, up::MAX_LEVEL, 0), &counts, 1_000_000).blocker.unwrap().contains("+15"));
    }

    #[test]
    fn full_progress_shows_certain_success() {
        assert_eq!(plan(&gear(0, 14, up::FULL_PROGRESS), &HashMap::new(), 0).pct, 100);
    }

    #[test]
    fn offers_fusion_from_lower_grade() {
        let mut counts = HashMap::new();
        counts.insert("Arcane:medio".to_string(), 3);
        assert_eq!(plan(&gear(ac::RARITY_EPIC, 0, 0), &counts, 0).fuse_from, Some(up::Grade::Medio));
        counts.insert("Arcane:medio".to_string(), 2);
        assert_eq!(plan(&gear(ac::RARITY_EPIC, 0, 0), &counts, 0).fuse_from, None);
    }

    #[test]
    fn button_text_shows_next_level() {
        assert_eq!(button_text(4), "Aprimorar (+4 → +5)");
        assert_eq!(button_text(15), "Máximo +15");
    }

    #[test]
    fn toasts_for_success_and_failure() {
        assert_eq!(outcome_toast(ac::SLOT_WEAPON, (4, 20), (5, 0)).as_deref(), Some("Arma aprimorada para +5!"));
        assert_eq!(outcome_toast(ac::SLOT_BOOTS, (0, 0), (1, 0)).as_deref(), Some("Botas aprimoradas para +1!"));
        assert_eq!(outcome_toast(ac::SLOT_HELMET, (6, 0), (6, 40)).as_deref(), Some("Falhou — progresso 40%"));
        assert_eq!(outcome_toast(ac::SLOT_HELMET, (6, 40), (6, 40)), None);
    }
}
