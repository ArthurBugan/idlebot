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
struct ZoneBanner;

#[derive(Component)]
struct ZoneBannerTitle;

#[derive(Component)]
struct ZoneBannerSub;

#[derive(Component)]
struct ZoneBannerCard;

#[derive(Component)]
struct ZoneOrnament(u8);

#[derive(Default)]
struct ZoneMemory {
    name: Option<String>,
    zone: Option<&'static str>,
    toast_left: f32,
    duel: bool,
    duel_told: f32,
}

const BANNER_SECS: f32 = 4.5;

pub fn zone_line(name: &str, level: u32, player_level: u32) -> String {
    let warn = if level > player_level + 4 { " !" } else { "" };
    format!("{name} · Nv {level}{warn}")
}

const DUEL_QUIET_SECS: f32 = 12.0;
const DUEL_RED: Color = Color::srgb(1.0, 0.45, 0.38);

pub fn duel_line(line: String, duel: bool) -> String {
    if duel { format!("{line} · PvP") } else { line }
}

pub fn duel_title(duel: bool) -> &'static str {
    if duel { "Zona de PvP" } else { "Fora da zona de PvP" }
}

pub fn duel_note(duel: bool) -> &'static str {
    if duel { "Outros jogadores podem atacar você aqui" } else { "Outros jogadores não podem mais atacar você" }
}

pub const HEADER_FIT_CHARS: usize = 18;
pub const HEADER_MIN_FONT: f32 = 9.0;

pub fn header_font_size(line: &str) -> f32 {
    let n = line.chars().count();
    let base = crate::ui::theme::FONT_LABEL;
    if n <= HEADER_FIT_CHARS {
        base
    } else {
        (base * HEADER_FIT_CHARS as f32 / n as f32).max(HEADER_MIN_FONT)
    }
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

fn danger_word(level: u32, player_level: u32) -> &'static str {
    let gap = level as i32 - player_level as i32;
    match gap {
        g if g >= 5 => "Perigoso para o seu nível",
        g if g >= 2 => "Desafiador",
        g if g <= -6 => "Tranquilo",
        _ => "Na medida",
    }
}

fn spawn_zone_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    let tf = |size: f32| TextFont { font: FontSource::Handle(font.clone()), font_size: size.into(), ..default() };
    commands
        .spawn((
            Name::new("zone-banner"),
            ZoneBanner,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(18.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(2.0),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                ZoneBannerCard,
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(2.0),
                    padding: UiRect::axes(Val::Px(48.0), Val::Px(12.0)),
                    border_radius: BorderRadius::all(Val::Px(40.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.04, 0.03, 0.0)),
            ))
            .with_children(|c| {
                c.spawn((ZoneBannerTitle, Text::new(""), tf(crate::ui::theme::FONT_DISPLAY + 4.0), TextColor(Color::WHITE), TextShadow { color: Color::srgba(0.0, 0.0, 0.0, 0.9), offset: Vec2::new(2.0, 3.0) }));
                c.spawn(Node { width: Val::Px(360.0), align_items: AlignItems::Center, column_gap: Val::Px(crate::ui::theme::SPACE_3), ..default() }).with_children(|o| {
                    o.spawn((ZoneOrnament(0), Node { flex_grow: 1.0, height: Val::Px(1.0), ..default() }, BackgroundColor(Color::NONE)));
                    o.spawn((ZoneOrnament(1), Node { width: Val::Px(6.0), height: Val::Px(6.0), ..default() }, BackgroundColor(Color::NONE), UiTransform::from_rotation(Rot2::degrees(45.0))));
                    o.spawn((ZoneOrnament(0), Node { flex_grow: 1.0, height: Val::Px(1.0), ..default() }, BackgroundColor(Color::NONE)));
                });
                c.spawn((ZoneBannerSub, Text::new(""), tf(15.0), TextColor(Color::WHITE), TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, 1.0) }));
            });
        });
}

#[allow(clippy::type_complexity)]
fn update_zone_hud(
    time: Res<Time>,
    net: Res<Net>,
    themes: Res<crate::themes::Themes>,
    mut memory: Local<ZoneMemory>,
    mut banner: Query<&mut Visibility, With<ZoneBanner>>,
    mut title: Query<(&mut Text, &mut TextColor), (With<ZoneBannerTitle>, Without<ZoneBannerSub>, Without<crate::minimap::MinimapZoneText>)>,
    mut sub: Query<(&mut Text, &mut TextColor), (With<ZoneBannerSub>, Without<ZoneBannerTitle>, Without<crate::minimap::MinimapZoneText>)>,
    mut header: Query<(&mut Text, &mut TextColor, &mut TextFont), (With<crate::minimap::MinimapZoneText>, Without<ZoneBannerTitle>, Without<ZoneBannerSub>)>,
    mut card: Query<&mut BackgroundColor, (With<ZoneBannerCard>, Without<ZoneOrnament>)>,
    mut ornaments: Query<(&ZoneOrnament, &mut BackgroundColor), Without<ZoneBannerCard>>,
) {
    let Ok(mut banner_vis) = banner.single_mut() else { return };
    let me = {
        let guard = net.conn.lock().unwrap();
        let (Some(conn), Some(addr)) = (guard.as_ref(), net.address.as_ref()) else { return };
        conn.db.player().address().find(addr)
    };
    let Some(me) = me else { return };
    let player_level = me.level.max(1);
    let biome = idlecore_core::earth::biome_at_tile(me.hex_q, me.hex_r);
    let floor = themes.dive.as_ref().map(|d| d.floor);
    let level = floor.map_or_else(|| zones::zone_level(me.hex_q, me.hex_r), idlecore_core::depths::level_of);
    let name = if floor.is_some() { "Profundezas" } else { biome.map(zones::zone_name).unwrap_or("Ermos") };
    let color = danger_color(level, player_level);
    let duel = idlecore_core::fight::pvp_at(me.position_x, me.position_y);
    if let Ok((mut t, mut c, mut f)) = header.single_mut() {
        let line = idlecore_core::villages::here(me.position_x, me.position_y).map_or_else(|| duel_line(zone_line(name, level, player_level), duel), |v| v.name.to_string());
        if t.0 != line {
            f.font_size = header_font_size(&line).into();
            t.0 = line;
        }
        c.set_if_neq(TextColor(color));
    }
    let slot = idlecore_core::housing::slot_at_global(me.position_x, me.position_y);
    let site = idlecore_core::landmarks::site_at(slot.0, slot.1, 1);
    let village = idlecore_core::villages::here(me.position_x, me.position_y);
    let place = floor.map(|f| format!("Profundezas · Andar {f}")).or(site.map(|s| s.title()).or(village.map(|v| v.name.to_string()))).unwrap_or_else(|| name.to_string());
    if memory.name.as_ref() != Some(&place) {
        let left_site = floor.is_none() && site.is_none() && village.is_none() && memory.zone == Some(name);
        memory.name = Some(place.clone());
        memory.zone = Some(name);
        if left_site {
            return;
        }
        let (lo, hi) = biome.map(zones::band).unwrap_or((1, 1));
        if let Ok((mut t, _)) = title.single_mut() {
            t.0 = place;
        }
        if let Ok((mut t, _)) = sub.single_mut() {
            t.0 = match site {
                _ if floor.is_some() => format!("Nível {level} · {}", if floor.is_some_and(idlecore_core::depths::is_boss) { "Um chefe espera aqui" } else { danger_word(level, player_level) }),
                None if village.is_some() => "Vila segura · monstros não entram".to_string(),
                Some(s) => format!("Nível {} · {}", s.level, danger_word(s.level, player_level)),
                None if duel => format!("Nível {lo}–{hi} · PvP: outros jogadores podem atacar você"),
                None if themes.level > 0 => format!("Nível {lo}–{hi} · {}", idlecore_core::corruption::mood(themes.level)),
                None => format!("Nível {lo}–{hi} · {}", danger_word(level, player_level)),
            };
        }
        memory.toast_left = BANNER_SECS;
        memory.duel = duel;
    }
    memory.duel_told = (memory.duel_told - time.delta_secs()).max(0.0);
    if memory.duel != duel && memory.duel_told <= 0.0 {
        memory.duel = duel;
        if let Ok((mut t, _)) = title.single_mut() {
            t.0 = duel_title(duel).to_string();
        }
        if let Ok((mut t, _)) = sub.single_mut() {
            t.0 = duel_note(duel).to_string();
        }
        memory.duel_told = DUEL_QUIET_SECS;
        memory.toast_left = BANNER_SECS;
    }
    if memory.toast_left > 0.0 {
        memory.toast_left -= time.delta_secs();
        let elapsed = BANNER_SECS - memory.toast_left;
        let alpha = (elapsed / 0.4).min(memory.toast_left / 0.8).clamp(0.0, 1.0);
        if let Ok((_, mut c)) = title.single_mut() {
            c.0 = Color::srgb(1.0, 0.95, 0.82).with_alpha(alpha);
        }
        if let Ok((_, mut c)) = sub.single_mut() {
            c.0 = if duel { DUEL_RED } else { color }.with_alpha(alpha);
        }
        if let Ok(mut bg) = card.single_mut() {
            bg.0 = Color::srgba(0.06, 0.04, 0.03, 0.5 * alpha);
        }
        for (o, mut bg) in &mut ornaments {
            let base = if o.0 == 1 { crate::ui::theme::GOLD_BRIGHT } else { crate::ui::theme::GOLD.with_alpha(0.75) };
            bg.0 = base.with_alpha(base.alpha() * alpha);
        }
        banner_vis.set_if_neq(Visibility::Inherited);
    } else {
        banner_vis.set_if_neq(Visibility::Hidden);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_marks_lands_where_players_fight() {
        assert_eq!(duel_line("Tundra · Nv 44".into(), true), "Tundra · Nv 44 · PvP");
        assert_eq!(duel_line("Campos · Nv 3".into(), false), "Campos · Nv 3");
        assert_ne!(duel_title(true), duel_title(false));
        assert_ne!(duel_note(true), duel_note(false));
    }

    #[test]
    fn zone_line_warns_only_when_far_above_you() {
        assert!(zone_line("Deserto", 25, 10).ends_with(" !"));
        assert!(!zone_line("Campos", 5, 4).contains('!'));
    }

    #[test]
    fn every_zone_header_fits_the_minimap() {
        let biomes = [
            idlecore_core::earth::Biome::Grass,
            idlecore_core::earth::Biome::Forest,
            idlecore_core::earth::Biome::Desert,
            idlecore_core::earth::Biome::City,
            idlecore_core::earth::Biome::Taiga,
            idlecore_core::earth::Biome::Tundra,
            idlecore_core::earth::Biome::Mountain,
            idlecore_core::earth::Biome::Rainforest,
            idlecore_core::earth::Biome::PolarIce,
            idlecore_core::earth::Biome::Water,
        ];
        let budget = crate::minimap::HEADER_TEXT_WIDTH;
        for b in biomes {
            let line = zone_line(zones::zone_name(b), 60, 1);
            let size = header_font_size(&line);
            let width = line.chars().count() as f32 * size * 0.6;
            assert!(width <= budget, "{line} needs {width}px at {size}px");
        }
    }

    #[test]
    fn header_font_shrinks_only_for_long_lines() {
        assert_eq!(header_font_size("Campos · Nv 3"), crate::ui::theme::FONT_LABEL);
        let long = "Gelo Eterno Distante · Nv 60 !";
        assert!(header_font_size(long) < crate::ui::theme::FONT_LABEL);
        assert!(header_font_size(&"x".repeat(200)) >= HEADER_MIN_FONT);
    }
}
