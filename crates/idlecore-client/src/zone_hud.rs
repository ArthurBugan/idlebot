use bevy::prelude::*;
use idlecore_core::zones;

use crate::net::gen::player_table::PlayerTableAccess;
use crate::net::plugin::Net;

pub struct ZoneHudPlugin;

impl Plugin for ZoneHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_zone_hud).add_systems(Update, update_zone_hud);
    }
}

#[derive(Component)]
struct ZoneLabel;

#[derive(Component)]
struct ZoneToast;

#[derive(Component)]
struct LevelLabel;

#[derive(Component)]
struct XpFill;

#[derive(Component)]
struct ZoneHudRoot;

#[derive(Default)]
struct ZoneMemory {
    name: Option<&'static str>,
    toast_left: f32,
}

pub fn zone_line(name: &str, level: u32, player_level: u32) -> String {
    let warn = if level > player_level + 4 { "  ! perigoso" } else { "" };
    format!("{name} · Nv {level}{warn}")
}

pub fn danger_color(level: u32, player_level: u32) -> Color {
    let gap = level as i32 - player_level as i32;
    match gap {
        g if g >= 5 => Color::srgb(1.0, 0.35, 0.3),
        g if g >= 2 => Color::srgb(1.0, 0.72, 0.3),
        g if g <= -6 => Color::srgb(0.6, 0.6, 0.6),
        _ => Color::srgb(0.75, 0.95, 0.7),
    }
}

fn spawn_zone_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = asset_server.load("fonts/PixelifySans.ttf");
    let tf = |size: f32| TextFont { font: FontSource::Handle(font.clone()), font_size: size.into(), ..default() };
    commands
        .spawn((
            Name::new("zone-hud"),
            ZoneHudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(40.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-130.0)),
                width: Val::Px(260.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(3.0),
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|p| {
            p.spawn((ZoneLabel, Text::new(""), tf(14.0), TextColor(Color::WHITE), TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, 1.0) }));
            p.spawn((LevelLabel, Text::new(""), tf(12.0), TextColor(Color::srgb(0.95, 0.9, 0.7)), TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, 1.0) }));
            p.spawn((
                Node { width: Val::Px(200.0), height: Val::Px(5.0), ..default() },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
            ))
            .with_children(|bar| {
                bar.spawn((XpFill, Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(0.55, 0.8, 1.0))));
            });
            p.spawn((
                ZoneToast,
                Text::new(""),
                tf(22.0),
                TextColor(Color::WHITE),
                TextShadow { color: Color::BLACK, offset: Vec2::new(2.0, 2.0) },
                Node { margin: UiRect::top(Val::Px(18.0)), ..default() },
                Visibility::Hidden,
            ));
        });
}

#[allow(clippy::type_complexity)]
fn update_zone_hud(
    time: Res<Time>,
    net: Res<Net>,
    mut memory: Local<ZoneMemory>,
    mut root: Query<&mut Visibility, (With<ZoneHudRoot>, Without<ZoneToast>)>,
    mut zone_q: Query<(&mut Text, &mut TextColor), (With<ZoneLabel>, Without<LevelLabel>, Without<ZoneToast>)>,
    mut level_q: Query<&mut Text, (With<LevelLabel>, Without<ZoneLabel>, Without<ZoneToast>)>,
    mut toast_q: Query<(&mut Text, &mut TextColor, &mut Visibility), (With<ZoneToast>, Without<ZoneLabel>, Without<LevelLabel>, Without<ZoneHudRoot>)>,
    mut fill_q: Query<&mut Node, With<XpFill>>,
) {
    let Ok(mut root_vis) = root.single_mut() else { return };
    let me = {
        let guard = net.conn.lock().unwrap();
        let (Some(conn), Some(addr)) = (guard.as_ref(), net.address.as_ref()) else {
            root_vis.set_if_neq(Visibility::Hidden);
            return;
        };
        conn.db.player().address().find(addr)
    };
    let Some(me) = me else {
        root_vis.set_if_neq(Visibility::Hidden);
        return;
    };
    root_vis.set_if_neq(Visibility::Inherited);
    let player_level = me.level.max(1);
    let biome = idlecore_core::earth::biome_at_tile(me.hex_q, me.hex_r);
    let level = zones::zone_level(me.hex_q, me.hex_r);
    let name = biome.map(zones::zone_name).unwrap_or("Ermos");
    if let Ok((mut t, mut c)) = zone_q.single_mut() {
        let line = zone_line(name, level, player_level);
        if t.0 != line {
            t.0 = line;
        }
        c.set_if_neq(TextColor(danger_color(level, player_level)));
    }
    let (_, into, need, frac) = idlecore_core::progression::level_progress(me.total_xp);
    let capped = player_level >= zones::LEVEL_CAP;
    if let Ok(mut t) = level_q.single_mut() {
        let line = if capped { format!("Nível {player_level} (máximo)") } else { format!("Nível {player_level} · {into}/{need} XP") };
        if t.0 != line {
            t.0 = line;
        }
    }
    if let Ok(mut n) = fill_q.single_mut() {
        let w = Val::Percent(if capped { 100.0 } else { frac * 100.0 });
        if n.width != w {
            n.width = w;
        }
    }
    let Ok((mut t, mut c, mut vis)) = toast_q.single_mut() else { return };
    if memory.name != Some(name) {
        let first = memory.name.is_none();
        memory.name = Some(name);
        if !first {
            let (lo, hi) = biome.map(zones::band).unwrap_or((1, 1));
            t.0 = format!("{name}  (Nv {lo}–{hi})");
            memory.toast_left = 3.0;
        }
    }
    if memory.toast_left > 0.0 {
        memory.toast_left -= time.delta_secs();
        c.0 = danger_color(level, player_level).with_alpha((memory.toast_left / 0.8).clamp(0.0, 1.0));
        vis.set_if_neq(Visibility::Inherited);
    } else if *vis != Visibility::Hidden {
        vis.set_if_neq(Visibility::Hidden);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zone_line_warns_only_when_far_above_you() {
        assert!(zone_line("Deserto", 25, 10).contains("perigoso"));
        assert!(!zone_line("Campos", 5, 4).contains("perigoso"));
    }
}
