use bevy::prelude::*;
use idlecore_core::crafting::Recipe;
use idlecore_core::professions::{self as pf, Prof};
use idlecore_core::stamina as st;
use spacetimedb_sdk::Table;

use crate::net::gen::ProfessionXpTableAccess;
use crate::net::plugin::{Net, NetEvent};
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::inventory::ItemIcons;
use crate::ui::{kit, theme};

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
            net.push(NetEvent::Notice(level_up_message(prof, lvl)));
        }
    } else if xp.iter().any(|v| *v > 0) || now - started > PRIME_AFTER_SECS {
        levels.primed = true;
    }
    if levels.xp != xp {
        levels.xp = xp;
    }
}

fn spawn_professions_tab(mut commands: Commands) {
    commands.spawn((Name::new("professions_tab"), TabContent(Tab::Professions), kit::tab_root())).with_child((ProfList, kit::fill_column(theme::SPACE_3)));
}

pub fn face(prof: Prof) -> (&'static str, &'static str) {
    match prof {
        Prof::Woodcutting => (idlecore_core::crafting::AXE, "Derrube árvores com o machado"),
        Prof::Mining => (idlecore_core::crafting::PICKAXE, "Quebre rochas e minérios com a picareta"),
        Prof::Farming => ("Wheat", "Plante, regue e colha"),
        Prof::Cooking => (idlecore_core::crafting::COOKING_POT, "Cozinhe na fogueira ou na panela"),
        Prof::Fishing => (idlecore_core::crafting::FISHING_ROD, "Pesque em rios, lagos e mares"),
        Prof::Smithing => (idlecore_core::crafting::ANVIL, "Funda metais e crie na bigorna"),
    }
}

pub fn next_perk(prof: Prof, level: u32) -> Option<(u32, u64)> {
    let now = pf::perk_pct(prof, level);
    (level + 1..=pf::MAX_LEVEL).map(|l| (l, pf::perk_pct(prof, l))).find(|(_, pct)| *pct > now)
}

pub fn next_recipes(prof: Prof, level: u32) -> Option<(u32, usize)> {
    let needs: Vec<u32> = idlecore_core::blueprints::all().filter_map(|b| pf::requirement(b.recipe)).filter(|(p, need)| *p == prof && *need > level).map(|(_, need)| need).collect();
    let first = needs.iter().min().copied()?;
    Some((first, needs.iter().filter(|n| **n == first).count()))
}

fn rebuild_professions(
    mut commands: Commands,
    panel_state: Res<CommandPanel>,
    levels: Res<ProfLevels>,
    stamina: Option<Res<crate::stamina_hud::StaminaPrediction>>,
    icons: Option<Res<ItemIcons>>,
    list: Query<Entity, With<ProfList>>,
    mut shown: Local<Option<([u64; 6], u64, bool)>>,
) {
    if !panel_state.is_open(Tab::Professions) {
        *shown = None;
        return;
    }
    let vigor_xp = stamina.map(|s| s.vigor_xp).unwrap_or(0);
    if *shown == Some((levels.xp, vigor_xp, icons.is_some())) {
        return;
    }
    let Ok(list) = list.single() else { return };
    *shown = Some((levels.xp, vigor_xp, icons.is_some()));
    let icons = icons.as_deref();
    commands.entity(list).despawn_children().with_children(|col| {
        spawn_vigor(col, vigor_xp, icons);
        for pair in pf::ALL.chunks(2) {
            col.spawn(kit::pane_row()).with_children(|row| {
                for prof in pair {
                    spawn_prof(row, *prof, levels.xp_of(*prof), icons);
                }
            });
        }
    });
}

fn split(col: &mut ChildSpawnerCommands, left: impl Bundle, right: impl Bundle) {
    col.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|r| {
        r.spawn(left);
        r.spawn(right);
    });
}

fn spawn_prof(row: &mut ChildSpawnerCommands, prof: Prof, xp: u64, icons: Option<&ItemIcons>) {
    let level = pf::level_for(xp);
    let (picture, how) = face(prof);
    row.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), ..kit::pane_node(1.0) }, theme::card_paint())).with_children(|c| {
        c.spawn(kit::well(64.0)).with_children(|w| kit::icon(w, icons, picture, 44.0, true));
        c.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), row_gap: Val::Px(theme::SPACE_2 + 1.0), ..default() }).with_children(|t| {
            split(t, theme::text(prof.label(), theme::FONT_TITLE, panel::HEAD_TEXT), kit::pill(level_text(level), theme::GOLD_BRIGHT));
            t.spawn(theme::bar_track(9.0)).with_child(theme::bar_fill(Color::srgb(0.70, 0.95, 0.40), Color::srgb(0.30, 0.62, 0.16), bar_fraction(xp)));
            split(t, theme::text(perk_line(prof, level), theme::FONT_BODY, panel::GOOD), theme::text(xp_caption(xp), theme::FONT_CAPTION, panel::MUTED_TEXT));
            let mut next = Vec::new();
            if let Some((at, pct)) = next_perk(prof, level) {
                next.push(format!("Nível {at}: +{pct}%"));
            }
            if let Some((at, n)) = next_recipes(prof, level) {
                next.push(format!("nível {at}: {n} receita{}", if n == 1 { "" } else { "s" }));
            }
            t.spawn(theme::text(if next.is_empty() { how.to_string() } else { format!("{how} · {}", next.join(" · ")) }, theme::FONT_CAPTION, panel::MUTED_TEXT));
        });
    });
}

pub fn vigor_caption(xp: u64) -> String {
    let level = st::level_for(xp);
    if level >= st::MAX_LEVEL {
        "Vigor completo".to_string()
    } else {
        format!("{}/{} xp", xp - st::xp_for_level(level), st::xp_for_level(level + 1) - st::xp_for_level(level))
    }
}

fn spawn_vigor(col: &mut ChildSpawnerCommands, xp: u64, icons: Option<&ItemIcons>) {
    let level = st::level_for(xp);
    col.spawn((
        Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), padding: UiRect::all(Val::Px(theme::SPACE_4 - 2.0)), flex_shrink: 0.0, ..theme::card_node() },
        theme::vgrad(Color::srgba(0.20, 0.26, 0.08, 0.55), Color::srgba(0.10, 0.13, 0.04, 0.55)),
        BorderColor::all(crate::stamina_hud::VIGOR_COLOR.with_alpha(0.6)),
    ))
    .with_children(|c| {
        c.spawn(kit::well(56.0)).with_children(|w| kit::icon(w, icons, idlecore_core::crafting::TONIC, 40.0, true));
        c.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), row_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|t| {
            split(t, theme::text("Vigor", theme::FONT_TITLE, panel::HEAD_TEXT), kit::pill(level_text(level), crate::stamina_hud::VIGOR_COLOR));
            t.spawn(theme::bar_track(9.0)).with_child(theme::bar_fill(crate::stamina_hud::VIGOR_COLOR, Color::srgb(0.40, 0.55, 0.12), st::progress(xp)));
            split(t, theme::text(st::bonus_line(level), theme::FONT_BODY, panel::GOOD), theme::text(format!("{} · sobe quando você gasta fôlego", vigor_caption(xp)), theme::FONT_CAPTION, panel::MUTED_TEXT));
        });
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
    fn vigor_caption_shows_progress_and_caps() {
        assert_eq!(vigor_caption(0), "0/200 xp");
        assert_eq!(vigor_caption(300), "100/600 xp");
        assert_eq!(vigor_caption(u64::MAX), "Vigor completo");
    }

    #[test]
    fn every_craft_shows_what_comes_next() {
        for p in pf::ALL {
            assert!(next_perk(p, 1).is_some_and(|(l, _)| l > 1), "{p:?}");
            assert_eq!(next_perk(p, pf::MAX_LEVEL), None);
        }
        assert_eq!(next_perk(Prof::Fishing, 1), Some((2, 1)));
        assert_eq!(next_recipes(Prof::Smithing, 0).map(|n| n.0), idlecore_core::blueprints::all().filter_map(|b| pf::requirement(b.recipe)).filter(|r| r.0 == Prof::Smithing).map(|r| r.1).min());
        assert_eq!(next_recipes(Prof::Mining, 1), None);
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
