use std::collections::HashMap;

use bevy::prelude::*;
use spacetimedb_sdk::Table;

use idlecore_core::mastery as ms;

use crate::net::gen::WeaponMasteryTableAccess;
use crate::net::plugin::Net;
use crate::player::ClientPlayer;

pub const LEVEL_UP_COLOR: Color = Color::srgb(0.6, 0.85, 1.0);
pub const MILESTONE_COLOR: Color = Color::srgb(1.0, 0.82, 0.3);

#[derive(Component)]
pub struct MasteryText;

#[derive(Component)]
pub struct MasteryBarFill;

#[derive(Resource, Default)]
struct MasteryState {
    xp: HashMap<u8, u64>,
    levels: HashMap<u8, u32>,
}

pub struct MasteryHudPlugin;

impl Plugin for MasteryHudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MasteryState>()
            .add_systems(Update, (sync_mastery, update_mastery_panel).chain());
    }
}

pub fn panel_text(weapon_id: u8, xp: u64) -> String {
    let level = ms::level_for(xp);
    let head = ms::header_text(ms::weapon_type(weapon_id), level);
    if level >= ms::MAX_LEVEL {
        format!("{head} · MÁX")
    } else {
        format!("{head} · {}/{}", xp, ms::xp_for_level(level + 1))
    }
}

pub fn level_up_toast(weapon_type: u8, old: u32, new: u32) -> Option<(String, bool)> {
    if new <= old {
        return None;
    }
    let label = ms::type_label(weapon_type);
    match ms::milestone_crossed(old, new) {
        Some(m) => Some((format!("Maestria de {label} {m}: {}", ms::milestone_effect(m)), true)),
        None => Some((format!("Maestria de {label} subiu para Nv {new}!"), false)),
    }
}

pub fn track_levels(known: &mut HashMap<u8, u32>, rows: &[(u8, u64)]) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for (weapon_type, xp) in rows {
        let level = ms::level_for(*xp);
        match known.insert(*weapon_type, level) {
            Some(old) => out.extend(level_up_toast(*weapon_type, old, level)),
            None => {}
        }
    }
    out
}

fn sync_mastery(
    mut commands: Commands,
    net: Res<Net>,
    mut state: ResMut<MasteryState>,
    column: Query<Entity, With<crate::net::loot::ToastColumn>>,
    time: Res<Time>,
    mut timer: Local<f32>,
) {
    *timer -= time.delta_secs();
    if *timer > 0.0 {
        return;
    }
    *timer = 0.25;
    let Some(me) = net.address.clone() else { return };
    let rows: Vec<(u8, u64)> = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db
            .weapon_mastery()
            .iter()
            .filter(|r| r.player.eq_ignore_ascii_case(&me))
            .map(|r| (r.weapon_type, r.xp))
            .collect()
    };
    state.xp = rows.iter().copied().collect();
    let toasts = track_levels(&mut state.levels, &rows);
    let Ok(col) = column.single() else { return };
    for (text, milestone) in toasts {
        let color = if milestone { MILESTONE_COLOR } else { LEVEL_UP_COLOR };
        crate::net::loot::push_toast(&mut commands, col, text, color, if milestone { 5.0 } else { 3.0 });
    }
}

fn update_mastery_panel(
    state: Res<MasteryState>,
    player: Query<&ClientPlayer>,
    mut text: Query<&mut Text, With<MasteryText>>,
    mut fill: Query<&mut Node, With<MasteryBarFill>>,
) {
    let Ok(p) = player.single() else { return };
    let xp = state.xp.get(&ms::weapon_type(p.weapon)).copied().unwrap_or(0);
    if let Ok(mut t) = text.single_mut() {
        let want = panel_text(p.weapon, xp);
        if t.0 != want {
            t.0 = want;
        }
    }
    if let Ok(mut n) = fill.single_mut() {
        let want = Val::Percent(100.0 * ms::progress(xp));
        if n.width != want {
            n.width = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_text_shows_level_and_next_threshold() {
        assert_eq!(panel_text(1, 0), "Maestria Espada Nv 0 · 0/120");
        assert_eq!(panel_text(61, 500), "Maestria Arco Nv 2 · 500/1080");
        assert_eq!(panel_text(0, u64::MAX), "Maestria Punhos Nv 30 · MÁX");
    }

    #[test]
    fn plain_level_up_toast() {
        assert_eq!(
            level_up_toast(ms::TYPE_SWORD, 6, 7),
            Some(("Maestria de Espada subiu para Nv 7!".to_string(), false))
        );
        assert_eq!(level_up_toast(ms::TYPE_SWORD, 7, 7), None);
        assert_eq!(level_up_toast(ms::TYPE_SWORD, 8, 7), None);
    }

    #[test]
    fn milestone_toasts_name_the_effect() {
        assert_eq!(
            level_up_toast(ms::TYPE_SWORD, 9, 10),
            Some(("Maestria de Espada 10: ataques mais rápidos!".to_string(), true))
        );
        assert_eq!(
            level_up_toast(ms::TYPE_AXE, 24, 25),
            Some(("Maestria de Machado 25: chance de golpe crítico!".to_string(), true))
        );
    }

    #[test]
    fn first_sight_never_toasts() {
        let mut known = HashMap::new();
        assert!(track_levels(&mut known, &[(1, 50_000), (7, 0)]).is_empty());
        assert_eq!(known.get(&1), Some(&20));
        assert!(track_levels(&mut known, &[(1, 50_000)]).is_empty());
    }

    #[test]
    fn later_gains_toast_once() {
        let mut known = HashMap::new();
        track_levels(&mut known, &[(1, 11_990)]);
        let t = track_levels(&mut known, &[(1, 12_000)]);
        assert_eq!(t.len(), 1);
        assert!(t[0].1);
        assert!(track_levels(&mut known, &[(1, 12_005)]).is_empty());
    }

    #[test]
    fn new_weapon_type_row_starts_silent() {
        let mut known = HashMap::new();
        track_levels(&mut known, &[(1, 300)]);
        assert!(track_levels(&mut known, &[(1, 300), (2, 7)]).is_empty());
    }
}
