use bevy::prelude::*;
use idlecore_core::crafting::Recipe;
use idlecore_core::professions::{self as pf, Prof};
use spacetimedb_sdk::Table;

use crate::net::gen::ProfessionXpTableAccess;
use crate::net::plugin::{Net, NetEvent};
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};

pub const REQ_UNMET: Color = Color::srgb(1.0, 0.42, 0.36);
pub const PRIME_AFTER_SECS: f64 = 6.0;

#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct ProfLevels {
    pub xp: [u64; 6],
    pub primed: bool,
}

impl ProfLevels {
    pub fn xp_of(&self, prof: Prof) -> u64 {
        self.xp[prof as usize]
    }

    pub fn level(&self, prof: Prof) -> u32 {
        pf::level_for(self.xp_of(prof))
    }
}

#[derive(Component)]
struct ProfList;

pub struct ProfessionsUiPlugin;

impl Plugin for ProfessionsUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ProfLevels>()
            .add_systems(Startup, spawn_professions_tab)
            .add_systems(Update, (professions_key, sync_prof_levels, rebuild_professions).chain());
    }
}

pub fn perk_line(prof: Prof, level: u32) -> String {
    format!("+{}% {}", pf::perk_pct(prof, level), prof.perk_label())
}

pub fn level_text(level: u32) -> String {
    if level >= pf::MAX_LEVEL {
        "Nv máx".to_string()
    } else {
        format!("Nv {level}")
    }
}

pub fn bar_fraction(xp: u64) -> f32 {
    let (_, into, span) = pf::progress(xp);
    if span == 0 {
        1.0
    } else {
        (into as f32 / span as f32).clamp(0.0, 1.0)
    }
}

pub fn xp_caption(xp: u64) -> String {
    let (_, into, span) = pf::progress(xp);
    if span == 0 {
        "Maestria completa".to_string()
    } else {
        format!("{into}/{span} xp")
    }
}

pub fn level_ups(prev: &[u64; 6], next: &[u64; 6]) -> Vec<(Prof, u32)> {
    pf::ALL
        .iter()
        .filter_map(|p| {
            let (a, b) = (pf::level_for(prev[*p as usize]), pf::level_for(next[*p as usize]));
            (b > a).then_some((*p, b))
        })
        .collect()
}

pub fn level_up_message(prof: Prof, level: u32) -> String {
    format!("{} subiu para nível {level}!", prof.label())
}

pub fn requirement_line(recipe: &Recipe, levels: &ProfLevels) -> Option<(String, bool)> {
    let (prof, need) = pf::requirement(recipe)?;
    Some((format!("Requer {} {need}", prof.label()), levels.level(prof) >= need))
}

pub fn requirement_met(recipe: &Recipe, levels: &ProfLevels) -> bool {
    requirement_line(recipe, levels).is_none_or(|(_, ok)| ok)
}

pub fn requirement_color(met: bool) -> Color {
    if met {
        panel::MUTED_TEXT
    } else {
        REQ_UNMET
    }
}

pub fn xp_from_rows(me: &str, rows: impl Iterator<Item = (String, u8, u64)>) -> [u64; 6] {
    let mut out = [0u64; 6];
    for (player, prof, xp) in rows {
        if player == me {
            if let Some(p) = Prof::from_u8(prof) {
                out[p as usize] = xp;
            }
        }
    }
    out
}

fn professions_key(keys: Res<ButtonInput<KeyCode>>, mut panel: ResMut<CommandPanel>, net: Res<Net>) {
    if net.address.is_some() && keys.just_pressed(KeyCode::KeyJ) {
        panel::on_key(&mut panel, Tab::Professions);
    }
}

fn sync_prof_levels(
    time: Res<Time>,
    net: Res<Net>,
    mut levels: ResMut<ProfLevels>,
    mut first_seen: Local<Option<f64>>,
    mut next: Local<f64>,
) {
    let now = time.elapsed_secs_f64();
    if now < *next {
        return;
    }
    *next = now + 0.3;
    let Some(me) = net.address.clone() else { return };
    let xp = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        xp_from_rows(&me, conn.db.profession_xp().iter().map(|r| (r.player, r.prof, r.xp)))
    };
    let started = *first_seen.get_or_insert(now);
    if levels.primed {
        for (prof, lvl) in level_ups(&levels.xp, &xp) {
            net.push(NetEvent::ServerMessage(level_up_message(prof, lvl)));
        }
    } else if xp.iter().any(|v| *v > 0) || now - started > PRIME_AFTER_SECS {
        levels.primed = true;
    }
    if levels.xp != xp {
        levels.xp = xp;
    }
}

fn spawn_professions_tab(mut commands: Commands) {
    let font = panel::ui_font();
    commands
        .spawn((
            Name::new("professions_tab"),
            TabContent(Tab::Professions),
            Node {
                width: Val::Px(452.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(12.0)),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|c| {
            c.spawn(label(&font, "Ofícios", 15.0, panel::HEAD_TEXT));
            c.spawn(label(&font, "Pratique um ofício para subir de nível e ganhar bônus.", 12.0, panel::MUTED_TEXT));
            c.spawn((
                ProfList,
                Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), max_height: Val::Px(420.0), overflow: Overflow::scroll_y(), ..default() },
                ScrollPosition::default(),
            ));
        });
}

fn label(font: &Handle<Font>, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), TextFont { font: font.clone().into(), font_size: size.into(), ..default() }, TextColor(color))
}

fn rebuild_professions(
    mut commands: Commands,
    panel_state: Res<CommandPanel>,
    levels: Res<ProfLevels>,
    list: Query<Entity, With<ProfList>>,
    mut shown: Local<Option<[u64; 6]>>,
) {
    if !panel_state.is_open(Tab::Professions) {
        *shown = None;
        return;
    }
    if *shown == Some(levels.xp) {
        return;
    }
    let Ok(list) = list.single() else { return };
    *shown = Some(levels.xp);
    commands.entity(list).despawn_children();
    let font = panel::ui_font();
    commands.entity(list).with_children(|col| {
        for prof in pf::ALL {
            let xp = levels.xp_of(prof);
            let lvl = pf::level_for(xp);
            col.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                    border_radius: BorderRadius::all(Val::Px(panel::ROW_RADIUS)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.25)),
            ))
            .with_children(|r| {
                r.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|h| {
                    h.spawn(label(&font, prof.label(), 14.0, panel::BODY_TEXT));
                    h.spawn(label(&font, level_text(lvl), 13.0, panel::GOLD_TEXT));
                });
                r.spawn((
                    Node { height: Val::Px(8.0), border_radius: BorderRadius::all(Val::Px(4.0)), overflow: Overflow::clip(), ..default() },
                    BackgroundColor(panel::KEY_BG),
                ))
                .with_children(|b| {
                    b.spawn((
                        Node { width: Val::Percent(100.0 * bar_fraction(xp)), height: Val::Percent(100.0), border_radius: BorderRadius::all(Val::Px(4.0)), ..default() },
                        BackgroundColor(Color::srgb(0.55, 0.80, 0.35)),
                    ));
                });
                r.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|f| {
                    f.spawn(label(&font, perk_line(prof, lvl), 12.0, panel::GOOD));
                    f.spawn(label(&font, xp_caption(xp), 11.0, panel::MUTED_TEXT));
                });
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use idlecore_core::crafting as cr;

    fn with(prof: Prof, xp: u64) -> ProfLevels {
        let mut l = ProfLevels::default();
        l.xp[prof as usize] = xp;
        l
    }

    #[test]
    fn perk_line_uses_pct_and_label() {
        assert_eq!(perk_line(Prof::Woodcutting, 12), "+12% madeira extra");
        assert_eq!(perk_line(Prof::Fishing, 10), "+5% peixe raro");
        assert_eq!(perk_line(Prof::Mining, 1), "+1% minério extra");
    }

    #[test]
    fn level_text_caps_at_max() {
        assert_eq!(level_text(7), "Nv 7");
        assert_eq!(level_text(pf::MAX_LEVEL), "Nv máx");
        assert_eq!(xp_caption(u64::MAX / 2), "Maestria completa");
        assert_eq!(xp_caption(20), "5/45 xp");
    }

    #[test]
    fn bar_fraction_tracks_progress() {
        assert_eq!(bar_fraction(0), 0.0);
        assert!((bar_fraction(20) - 5.0 / 45.0).abs() < 1e-6);
        assert_eq!(bar_fraction(u64::MAX / 2), 1.0);
    }

    #[test]
    fn level_ups_only_report_crossed_levels() {
        let prev = [0, 14, 15, 0, 0, 0];
        assert!(level_ups(&prev, &prev).is_empty());
        let mut next = prev;
        next[1] = 15;
        next[2] = 59;
        next[5] = pf::xp_to_reach(5);
        assert_eq!(level_ups(&prev, &next), vec![(Prof::Mining, 2), (Prof::Smithing, 5)]);
        assert!(level_ups(&next, &prev).is_empty());
        assert_eq!(level_up_message(Prof::Woodcutting, 5), "Lenhador subiu para nível 5!");
    }

    #[test]
    fn rows_of_other_players_and_bad_ids_are_ignored() {
        let rows = vec![
            ("me".to_string(), 0u8, 30u64),
            ("other".to_string(), 1u8, 99u64),
            ("me".to_string(), 5u8, 7u64),
            ("me".to_string(), 9u8, 1000u64),
        ];
        assert_eq!(xp_from_rows("me", rows.into_iter()), [30, 0, 0, 0, 0, 7]);
    }

    #[test]
    fn requirement_text_and_colour_follow_level() {
        let gold = cr::RECIPES.iter().find(|r| r.inputs.iter().any(|(i, _)| *i == cr::GOLD_INGOT)).unwrap();
        let low = ProfLevels::default();
        assert_eq!(requirement_line(gold, &low), Some(("Requer Forja 12".to_string(), false)));
        assert!(!requirement_met(gold, &low));
        let high = with(Prof::Smithing, pf::xp_to_reach(12));
        assert_eq!(requirement_line(gold, &high), Some(("Requer Forja 12".to_string(), true)));
        assert!(requirement_met(gold, &high));
        let rope = cr::recipe("rope").unwrap();
        assert_eq!(requirement_line(rope, &low), None);
        assert!(requirement_met(rope, &low));
        assert_eq!(requirement_color(false), REQ_UNMET);
        assert_eq!(requirement_color(true), panel::MUTED_TEXT);
    }
}
