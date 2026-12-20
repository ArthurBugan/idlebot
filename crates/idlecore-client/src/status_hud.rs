use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::player::ClientPlayer;
use crate::ui::panel;

pub const HEARTS: usize = 10;
const HEART_W: f32 = 18.0;
const HEART_H: f32 = 16.0;

const HEART: [&str; 8] = [
    ".XX...XX.",
    "XHHX.XHHX",
    "XWHHXHHHX",
    "XHHHHHHHX",
    ".XSHHHSX.",
    "..XSHSX..",
    "...XSX...",
    "....X....",
];

#[derive(Resource, Clone)]
pub struct HeartImages {
    full: Handle<Image>,
    half: Handle<Image>,
    empty: Handle<Image>,
}

#[derive(Component)]
pub struct HeartSlot(pub usize);

#[derive(Component)]
pub struct GameHud;

pub fn hide_hud_until_login(net: Res<crate::net::plugin::Net>, mut q: Query<&mut Visibility, With<GameHud>>) {
    let want = if net.address.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut q {
        v.set_if_neq(want);
    }
}

#[derive(Component)]
pub struct HpNumber;

#[derive(Component)]
pub struct ActionChip(pub ChipKind);

#[derive(Component)]
pub struct ActionChipLabel(pub ChipKind);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChipKind {
    Special,
    Dodge,
    Ammo,
    Rested,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeartFill {
    Full,
    Half,
    Empty,
}

pub fn heart_fills(hp: u32, max: u32) -> [HeartFill; HEARTS] {
    let mut out = [HeartFill::Empty; HEARTS];
    if max == 0 {
        return out;
    }
    let halves = ((hp.min(max) as f32 / max as f32) * (HEARTS * 2) as f32).ceil() as usize;
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = match halves.saturating_sub(i * 2) {
            0 => HeartFill::Empty,
            1 => HeartFill::Half,
            _ => HeartFill::Full,
        };
    }
    out
}

fn paint_heart(fill: HeartFill) -> Image {
    let (w, h) = (9u32, 8u32);
    let mut data = vec![0u8; (w * h * 4) as usize];
    for (y, row) in HEART.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let filled = match fill {
                HeartFill::Full => true,
                HeartFill::Half => x <= 4,
                HeartFill::Empty => false,
            };
            let px: [u8; 4] = match (c, filled) {
                ('X', _) => [38, 10, 14, 255],
                ('H', true) => [222, 44, 56, 255],
                ('W', true) => [255, 178, 178, 255],
                ('S', true) => [168, 26, 42, 255],
                ('H' | 'W' | 'S', false) => [58, 34, 34, 235],
                _ => [0, 0, 0, 0],
            };
            let i = ((y as u32 * w + x as u32) * 4) as usize;
            data[i..i + 4].copy_from_slice(&px);
        }
    }
    let mut img = Image::new(
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::nearest();
    img
}

pub fn heart_images(images: &mut Assets<Image>) -> HeartImages {
    HeartImages {
        full: images.add(paint_heart(HeartFill::Full)),
        half: images.add(paint_heart(HeartFill::Half)),
        empty: images.add(paint_heart(HeartFill::Empty)),
    }
}

pub fn spawn_status_row(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, hearts: &HeartImages, width: f32) {
    parent
        .spawn((
            Name::new("status-row"),
            Node {
                width: Val::Px(width),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::End,
                ..default()
            },
        ))
        .with_children(|row| {
            row.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(1.0), ..default() })
                .with_children(|left| {
                    for i in 0..HEARTS {
                        left.spawn((
                            HeartSlot(i),
                            Node { width: Val::Px(HEART_W), height: Val::Px(HEART_H), ..default() },
                            ImageNode::new(hearts.full.clone()),
                        ));
                    }
                    left.spawn((
                        HpNumber,
                        Text::new(""),
                        TextFont { font: FontSource::Handle(font.clone()), font_size: 14.0.into(), ..default() },
                        TextColor(Color::srgb(1.0, 0.86, 0.86)),
                        panel::text_shadow(),
                        Node { margin: UiRect::left(Val::Px(6.0)), ..default() },
                    ));
                });
            row.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), ..default() })
                .with_children(|right| {
                    for (kind, key, label) in [
                        (ChipKind::Rested, "", "Descansado"),
                        (ChipKind::Ammo, "", ""),
                        (ChipKind::Special, "Q", "Especial"),
                        (ChipKind::Dodge, "Espaço", "Esquiva"),
                    ] {
                        right
                            .spawn((
                                ActionChip(kind),
                                Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(4.0),
                                    height: Val::Px(21.0),
                                    padding: UiRect::axes(Val::Px(4.0), Val::Px(2.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    display: if matches!(kind, ChipKind::Ammo | ChipKind::Rested) { Display::None } else { Display::Flex },
                                    position_type: if kind == ChipKind::Rested { PositionType::Absolute } else { PositionType::Relative },
                                    right: if kind == ChipKind::Rested { Val::Px(0.0) } else { Val::Auto },
                                    bottom: if kind == ChipKind::Rested { Val::Px(26.0) } else { Val::Auto },
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.09, 0.06, 0.05, 0.82)),
                                BorderColor::all(Color::srgba(0.62, 0.45, 0.27, 0.55)),
                            ))
                            .with_children(|chip| {
                                if !key.is_empty() {
                                    chip.spawn(panel::key_badge(font, key));
                                }
                                chip.spawn((
                                    ActionChipLabel(kind),
                                    Text::new(label),
                                    TextLayout::new(Justify::Left, bevy::text::LineBreak::NoWrap),
                                    TextFont { font: FontSource::Handle(font.clone()), font_size: 13.0.into(), ..default() },
                                    TextColor(panel::BODY_TEXT),
                                    panel::text_shadow(),
                                ));
                            });
                    }
                });
        });
}

pub fn announce_rest(player: Query<&ClientPlayer>, mut net: ResMut<crate::net::plugin::Net>, mut last: Local<Option<u64>>) {
    let Ok(p) = player.single() else { return };
    let prev = last.replace(p.rested_until_utc);
    if prev.is_some_and(|v| p.rested_until_utc > v + 5) {
        net.push(crate::net::plugin::NetEvent::ServerMessage(
            "Fogueira: ponto de retorno definido · Descansado por 10 min".to_string(),
        ));
    }
}

#[allow(clippy::type_complexity)]
pub fn update_status(
    time: Res<Time>,
    hearts: Option<Res<HeartImages>>,
    inv: Res<crate::inventory::Inventory>,
    player: Query<&ClientPlayer>,
    mut heart_q: Query<(&HeartSlot, &mut ImageNode, &mut Node)>,
    mut hp_text: Query<&mut Text, (With<HpNumber>, Without<ActionChipLabel>)>,
    mut chips: Query<(&ActionChip, &mut Node, &mut BorderColor), Without<HeartSlot>>,
    mut labels: Query<(&ActionChipLabel, &mut Text, &mut TextColor), Without<HpNumber>>,
    mut last_hp: Local<Option<u32>>,
    mut flash: Local<f32>,
) {
    let (Some(hearts), Ok(p)) = (hearts, player.single()) else { return };
    let max = idlecore_core::player_combat::player_max_hp(p.level) + p.gear_hp;
    let hp = if p.hp == 0 && p.death_until_utc == 0 { max } else { p.hp };
    if last_hp.is_some_and(|h| hp < h) {
        *flash = 0.35;
    }
    *last_hp = Some(hp);
    *flash = (*flash - time.delta_secs()).max(0.0);
    let fills = heart_fills(hp, max);
    let low = hp * 10 <= max * 3;
    let t = time.elapsed_secs();
    for (slot, mut img, mut node) in &mut heart_q {
        let want = match fills[slot.0] {
            HeartFill::Full => &hearts.full,
            HeartFill::Half => &hearts.half,
            HeartFill::Empty => &hearts.empty,
        };
        if img.image.id() != want.id() {
            img.image = want.clone();
        }
        let poisoned = p.poisoned_until_utc > crate::time_ext::now_unix_secs();
        let base = if poisoned { Color::srgb(0.55, 1.0, 0.45) } else { Color::WHITE };
        let tint = if *flash > 0.0 { base.mix(&Color::srgb(1.0, 0.55, 0.55), *flash / 0.35) } else { base };
        if img.color != tint {
            img.color = tint;
        }
        let bob = if low { ((t * 9.0 + slot.0 as f32 * 1.3).sin() * 1.5).round() } else { 0.0 };
        let top = Val::Px(bob);
        if node.top != top {
            node.top = top;
        }
    }
    if let Ok(mut text) = hp_text.single_mut() {
        let want = format!("{hp}/{max}");
        if text.0 != want {
            text.0 = want;
        }
    }
    let now_ms = crate::time_ext::now_unix_ms();
    let ammo = p.weapon_def().ammo.map(|a| (a, inv.counts.get(a).copied().unwrap_or(0)));
    let now_s = now_ms / 1000;
    let rested_left = p.rested_until_utc.saturating_sub(now_s);
    for (chip, mut node, mut border) in &mut chips {
        let show = match chip.0 {
            ChipKind::Ammo => ammo.is_some(),
            ChipKind::Rested => rested_left > 0,
            _ => true,
        };
        let want = if show { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
        let ready = match chip.0 {
            ChipKind::Special => p.special_cd_until_ms <= now_ms,
            ChipKind::Dodge => p.dodge_cd_until_ms <= now_ms,
            ChipKind::Ammo => ammo.is_some_and(|(_, n)| n > 0),
            ChipKind::Rested => true,
        };
        let want = if ready { Color::srgba(0.62, 0.45, 0.27, 0.55) } else { Color::srgba(0.35, 0.30, 0.28, 0.5) };
        if border.top != want {
            *border = BorderColor::all(want);
        }
    }
    for (label, mut text, mut color) in &mut labels {
        let (want, c) = match label.0 {
            ChipKind::Special if p.special_cd_until_ms > now_ms => {
                (format!("{:.1}s", (p.special_cd_until_ms - now_ms) as f32 / 1000.0), panel::MUTED_TEXT)
            }
            ChipKind::Special if p.combo_until_ms > now_ms => (format!("Combo {}/3", p.combo_step + 1), panel::TAB_TEXT_HOT),
            ChipKind::Special => ("Especial".to_string(), panel::BODY_TEXT),
            ChipKind::Dodge if p.dodge_cd_until_ms > now_ms => {
                (format!("{:.1}s", (p.dodge_cd_until_ms - now_ms) as f32 / 1000.0), panel::MUTED_TEXT)
            }
            ChipKind::Dodge => ("Esquiva".to_string(), panel::BODY_TEXT),
            ChipKind::Rested => (format!("Descansado {}:{:02}", rested_left / 60, rested_left % 60), Color::srgb(1.0, 0.78, 0.42)),
            ChipKind::Ammo => match ammo {
                Some((name, n)) => (format!("{n} {}", crate::inventory::normalize_item_name(name)), if n > 0 { panel::BODY_TEXT } else { Color::srgb(1.0, 0.45, 0.4) }),
                None => (String::new(), panel::BODY_TEXT),
            },
        };
        if text.0 != want {
            text.0 = want;
        }
        if color.0 != c {
            color.0 = c;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hearts_follow_hp_in_half_steps() {
        assert!(heart_fills(100, 100).iter().all(|h| *h == HeartFill::Full));
        assert!(heart_fills(0, 100).iter().all(|h| *h == HeartFill::Empty));
        let half = heart_fills(55, 100);
        assert_eq!(half[4], HeartFill::Full);
        assert_eq!(half[5], HeartFill::Half);
        assert_eq!(half[6], HeartFill::Empty);
        let sliver = heart_fills(1, 90);
        assert_eq!(sliver[0], HeartFill::Half);
        assert_eq!(sliver[1], HeartFill::Empty);
    }
}
