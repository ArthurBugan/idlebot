use bevy::prelude::*;

use std::collections::{HashMap, HashSet};

use idlecore_core::action_combat as ac;
use spacetimedb_sdk::Table;

use super::gen::combat_event_table::CombatEventTableAccess;
use super::gen::ground_item_table::GroundItemTableAccess;
use super::plugin::Net;
use crate::ui::theme;
use crate::world_floor::prop_depth;

pub struct LootPlugin;

impl Plugin for LootPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LootState>()
            .add_systems(Startup, spawn_loot_ui)
            .add_systems(
                Update,
                (
                    sync_ground_items,
                    bob_ground_items,
                    refresh_ground_icons,
                    pickup_toasts,
                ),
            );
    }
}

#[derive(Resource, Default)]
struct LootState {
    drops: HashMap<u64, Entity>,
    last_event: u64,
    glow: Handle<Image>,
}

fn glow_image() -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    const N: u32 = 64;
    let mut px = vec![0u8; (N * N * 4) as usize];
    let c = N as f32 / 2.0;
    for y in 0..N {
        for x in 0..N {
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt() / c;
            let a = (1.0 - d).clamp(0.0, 1.0).powf(1.6);
            let i = ((y * N + x) * 4) as usize;
            px[i] = 255;
            px[i + 1] = 255;
            px[i + 2] = 255;
            px[i + 3] = (a * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d { width: N, height: N, depth_or_array_layers: 1 },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

#[derive(Component)]
struct GroundDrop {
    base_y: f32,
    phase: f32,
    base: String,
    has_icon: bool,
}

#[derive(Component)]
pub(crate) struct ToastColumn;

#[derive(Component)]
struct Toast {
    age: f32,
    life: f32,
    color: Color,
}

#[derive(Component)]
struct ToastLabel;

pub const MAX_TOASTS: usize = 5;

pub(crate) fn push_toast(commands: &mut Commands, column: Entity, text: String, color: Color, secs: f32) {
    let child = commands
        .spawn((
            Toast { age: 0.0, life: secs, color },
            Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(theme::SPACE_3),
                padding: UiRect::new(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_4 + 2.0), Val::Px(theme::SPACE_2 + 1.0), Val::Px(theme::SPACE_2 + 1.0)),
                border: UiRect::new(Val::Px(3.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                ..default()
            },
            theme::hgrad(Color::srgba(0.06, 0.04, 0.03, 0.0), Color::srgba(0.06, 0.04, 0.03, 0.0)),
            BorderColor::all(Color::NONE),
            UiTransform::from_translation(Val2::px(0.0, theme::TOAST_RISE_PX)),
            Pickable::IGNORE,
        ))
        .with_children(|t| {
            t.spawn((
                Node { width: Val::Px(7.0), height: Val::Px(7.0), ..default() },
                BackgroundColor(color.with_alpha(0.0)),
                UiTransform::from_rotation(Rot2::degrees(45.0)),
            ));
            t.spawn((
                ToastLabel,
                Text::new(text),
                TextFont { font: crate::ui::panel::ui_font().into(), font_size: FontSize::Px(16.0), ..default() },
                TextColor(color.with_alpha(0.0)),
                TextShadow { color: Color::srgba(0.0, 0.0, 0.0, 0.0), offset: Vec2::new(1.0, 1.0) },
            ));
        })
        .id();
    commands.entity(column).add_child(child);
}

pub fn toast_paint(color: Color, alpha: f32) -> (BackgroundGradient, BorderColor) {
    let edge = color.with_alpha(0.28 * alpha);
    (
        theme::hgrad(Color::srgba(0.10, 0.07, 0.05, 0.92 * alpha), Color::srgba(0.06, 0.04, 0.03, 0.80 * alpha)),
        BorderColor { left: color.with_alpha(alpha), top: edge, right: edge, bottom: edge },
    )
}


pub(crate) fn rarity_color(r: u8, alpha: f32) -> Color {
    let [cr, cg, cb] = ac::rarity_color(r);
    Color::srgba(cr, cg, cb, alpha)
}

pub(crate) fn rarity_label(r: u8) -> &'static str {
    match r {
        ac::RARITY_RARE => "Raro",
        ac::RARITY_EPIC => "Épico",
        ac::RARITY_LEGENDARY => "Lendário",
        _ => "Comum",
    }
}

fn icon_for(icons: Option<&crate::inventory::ItemIcons>, base: &str) -> Option<Handle<Image>> {
    let icons = icons?;
    if let Some(h) = icons.by_item.get(base) {
        return Some(h.clone());
    }
    icons.by_item.get("SlimeGel").cloned()
}

fn refresh_ground_icons(
    icons: Option<Res<crate::inventory::ItemIcons>>,
    mut q: Query<(&mut GroundDrop, &mut Sprite)>,
) {
    let Some(icons) = icons else { return };
    for (mut d, mut sprite) in &mut q {
        if d.has_icon {
            continue;
        }
        if let Some(h) = icon_for(Some(&icons), &d.base) {
            sprite.image = h;
            d.has_icon = true;
        }
    }
}

fn sync_ground_items(
    mut commands: Commands,
    net: Res<Net>,
    mut state: ResMut<LootState>,
    icons: Option<Res<crate::inventory::ItemIcons>>,
    mut timer: Local<f32>,
    time: Res<Time>,
) {
    *timer -= time.delta_secs();
    if *timer > 0.0 {
        return;
    }
    *timer = 0.1;
    let rows: Vec<(u64, Vec2, String, u8, String)> = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db
            .ground_item()
            .iter()
            .map(|g| {
                (
                    g.drop_id,
                    crate::floating_origin::server_to_local(g.position_x, g.position_y),
                    g.base.clone(),
                    g.rarity,
                    g.kind.clone(),
                )
            })
            .collect()
    };
    let live: HashSet<u64> = rows.iter().map(|r| r.0).collect();
    state.drops.retain(|id, e| {
        if live.contains(id) {
            true
        } else {
            commands.entity(*e).despawn();
            false
        }
    });
    for (id, pos, base, rarity, kind) in rows {
        if state.drops.contains_key(&id) {
            continue;
        }
        let gear = kind == "gear";
        let glow = if gear { rarity_color(rarity, 0.8) } else { Color::srgba(1.0, 0.95, 0.7, 0.45) };
        let glow_img = state.glow.clone();
        let icon = icon_for(icons.as_deref(), &base);
        let e = commands
            .spawn((
                Name::new("ground-drop"),
                GroundDrop { base_y: pos.y, phase: (id % 628) as f32 / 100.0, has_icon: icon.is_some(), base: base.clone() },
                Sprite {
                    image: icon.unwrap_or_default(),
                    custom_size: Some(Vec2::splat(if gear { 1.5 } else { 1.1 })),
                    ..default()
                },
                Transform::from_xyz(pos.x, pos.y, prop_depth(pos.y) + 0.3),
            ))
            .with_children(|c| {
                c.spawn((
                    Sprite {
                        image: glow_img.clone(),
                        color: glow,
                        custom_size: Some(Vec2::new(2.6, 1.3)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, -0.7, -0.2),
                ));
                if gear && rarity >= ac::RARITY_EPIC {
                    c.spawn((
                        Sprite {
                            color: rarity_color(rarity, 0.35),
                            custom_size: Some(Vec2::new(0.35, 9.0)),
                            ..default()
                        },
                        Transform::from_xyz(0.0, 4.0, -0.1),
                    ));
                }
            })
            .id();
        state.drops.insert(id, e);
    }
}

fn bob_ground_items(time: Res<Time>, mut q: Query<(&GroundDrop, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (d, mut xf) in &mut q {
        xf.translation.y = d.base_y + 0.25 + (t * 2.6 + d.phase).sin() * 0.18;
    }
}

fn spawn_loot_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut state: ResMut<LootState>,
    mut images: ResMut<Assets<Image>>,
) {
    state.glow = images.add(glow_image());
    commands.spawn((
        Name::new("loot-toasts"),
        ToastColumn,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(150.0),
            left: Val::Percent(25.0),
            width: Val::Percent(50.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(theme::SPACE_2 + 1.0),
            ..default()
        },
        Pickable::IGNORE,
    ));
}

fn pickup_toasts(
    mut commands: Commands,
    net: Res<Net>,
    mut state: ResMut<LootState>,
    column: Query<Entity, With<ToastColumn>>,
    mut toasts: Query<(Entity, &mut Toast, &mut BackgroundGradient, &mut BorderColor, &mut UiTransform, &Children)>,
    mut labels: Query<(&mut TextColor, &mut TextShadow), With<ToastLabel>>,
    mut gems: Query<&mut BackgroundColor, Without<Toast>>,
    columns: Query<&Children, With<ToastColumn>>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    let crowd: Vec<Entity> = columns.iter().flat_map(|c| c.iter()).collect();
    let overflow = crowd.len().saturating_sub(MAX_TOASTS);
    for (e, mut t, mut grad, mut border, mut xf, children) in &mut toasts {
        t.age += dt;
        if crowd.iter().position(|c| *c == e).is_some_and(|i| i < overflow) {
            t.life = t.life.min(t.age + theme::TOAST_OUT_SECS * 0.5);
        }
        if t.age >= t.life {
            commands.entity(e).despawn();
            continue;
        }
        let (alpha, dy) = theme::toast_motion(t.age, t.life);
        let (g, b) = toast_paint(t.color, alpha);
        if *grad != g {
            *grad = g;
        }
        if *border != b {
            *border = b;
        }
        let want = UiTransform { translation: Val2::px(0.0, dy), ..*xf };
        if *xf != want {
            *xf = want;
        }
        for child in children.iter() {
            if let Ok((mut c, mut sh)) = labels.get_mut(child) {
                c.0 = t.color.with_alpha(alpha);
                sh.color = Color::srgba(0.0, 0.0, 0.0, 0.9 * alpha);
            } else if let Ok(mut bg) = gems.get_mut(child) {
                bg.0 = t.color.with_alpha(alpha);
            }
        }
    }
    let Some(me) = net.address.clone() else { return };
    let fresh: Vec<(u64, String)> = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db
            .combat_event()
            .iter()
            .filter(|e| e.kind == idlecore_core::combat_event::CE_PICKUP && e.event_id > state.last_event)
            .map(|e| (e.event_id, e.detail.clone()))
            .collect()
    };
    let first_pass = state.last_event == 0;
    for (id, detail) in fresh {
        state.last_event = state.last_event.max(id);
        if first_pass {
            continue;
        }
        let Some(pick) = idlecore_core::combat_event::parse_pickup(&detail) else { continue };
        if !pick.player.eq_ignore_ascii_case(&me) {
            continue;
        }
        let (rarity, qty) = (pick.rarity, pick.qty);
        let label = crate::net::forge::gear_label(&crate::net::forge::display_label(&pick.name));
        let mut text = if qty > 1 { format!("+{qty} {label}") } else { format!("+ {label}") };
        if pick.upgrade {
            text.push_str("  ↑ melhor que o equipado — [Tab]");
        }
        let Ok(col) = column.single() else { continue };
        push_toast(&mut commands, col, text, rarity_color(rarity, 1.0), 3.0);
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_paint_fades_with_alpha_and_keeps_rarity_stripe() {
        let gold = rarity_color(ac::RARITY_LEGENDARY, 1.0);
        let (_, full) = toast_paint(gold, 1.0);
        assert_eq!(full.left, gold);
        let (_, gone) = toast_paint(gold, 0.0);
        assert_eq!(gone.left.alpha(), 0.0);
        assert_eq!(gone.top.alpha(), 0.0);
        let (_, half) = toast_paint(gold, 0.5);
        assert!(half.left.alpha() > half.top.alpha());
    }

    #[test]
    fn rarity_labels_are_portuguese() {
        assert_eq!(rarity_label(ac::RARITY_COMMON), "Comum");
        assert_eq!(rarity_label(ac::RARITY_LEGENDARY), "Lendário");
    }
}
