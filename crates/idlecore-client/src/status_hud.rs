use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::player::ClientPlayer;
use crate::ui::panel;
use crate::ui::theme;

const HP_TEXT: Color = Color::srgb(1.0, 0.88, 0.86);
const HP_LOW_TEXT: Color = Color::srgb(1.0, 0.42, 0.38);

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

#[derive(Component)]
pub struct StaminaSlot;

#[derive(Component)]
pub struct ChipCooldown(pub ChipKind);

pub const STAMINA_SLOT_H: f32 = 12.0;

fn chip_style(ready: bool) -> (Color, Color) {
    if ready {
        (theme::GOLD.with_alpha(0.75), theme::TEXT_BODY)
    } else {
        (Color::srgba(0.45, 0.40, 0.35, 0.45), theme::TEXT_MUTED)
    }
}

pub fn chip_min_width(kind: ChipKind) -> f32 {
    match kind {
        ChipKind::Dodge => 116.0,
        _ => 0.0,
    }
}

pub fn spawn_status_row(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, hearts: &HeartImages, width: f32) {
    parent.spawn((
        Name::new("stamina-slot"),
        StaminaSlot,
        Node { width: Val::Px(width), height: Val::Px(STAMINA_SLOT_H), ..default() },
        Pickable::IGNORE,
    ));
    crate::skills_ui::spawn_skill_dock(parent, font);
    parent
        .spawn((
            Name::new("status-row"),
            Node {
                width: Val::Px(width),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                position_type: PositionType::Relative,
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
                            UiTransform::default(),
                        ));
                    }
                    left.spawn((
                        HpNumber,
                        Text::new(""),
                        TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_BODY.into(), ..default() },
                        TextColor(HP_TEXT),
                        theme::shadow(),
                        Node { margin: UiRect::left(Val::Px(theme::SPACE_3)), ..default() },
                    ));
                });
            row.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_2 + 2.0), ..default() })
                .with_children(|right| {
                    for (kind, key, label) in [
                        (ChipKind::Rested, "", "Descansado"),
                        (ChipKind::Ammo, "", ""),
                        (ChipKind::Dodge, "Espaço", "Esquiva"),
                    ]
                    .into_iter()
                    .filter(|c| c.0 != ChipKind::Dodge || !crate::touch::is_touch_device())
                    {
                        let rested = kind == ChipKind::Rested;
                        right
                            .spawn((
                                ActionChip(kind),
                                Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(5.0),
                                    height: Val::Px(24.0),
                                    min_width: Val::Px(chip_min_width(kind)),
                                    padding: UiRect::new(Val::Px(4.0), Val::Px(8.0), Val::Px(0.0), Val::Px(0.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                                    overflow: Overflow::clip(),
                                    display: if matches!(kind, ChipKind::Ammo | ChipKind::Rested) { Display::None } else { Display::Flex },
                                    position_type: if rested { PositionType::Absolute } else { PositionType::Relative },
                                    right: if rested { Val::Px(0.0) } else { Val::Auto },
                                    top: if rested { Val::Px(-(STAMINA_SLOT_H + 40.0)) } else { Val::Auto },
                                    ..default()
                                },
                                theme::vgrad(Color::srgba(0.20, 0.15, 0.11, 0.92), Color::srgba(0.08, 0.06, 0.045, 0.92)),
                                BorderColor::all(chip_style(true).0),
                            ))
                            .with_children(|chip| {
                                if kind == ChipKind::Dodge {
                                    chip.spawn((
                                        ChipCooldown(kind),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.0),
                                            right: Val::Px(0.0),
                                            bottom: Val::Px(0.0),
                                            height: Val::Percent(0.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                                        Pickable::IGNORE,
                                    ));
                                }
                                if rested {
                                    chip.spawn((
                                        Node { width: Val::Px(6.0), height: Val::Px(6.0), margin: UiRect::left(Val::Px(4.0)), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() },
                                        BackgroundColor(Color::srgb(1.0, 0.70, 0.30)),
                                        theme::glow(Color::srgba(1.0, 0.6, 0.2, 0.8), 0.0, 5.0),
                                    ));
                                }
                                if kind == ChipKind::Ammo {
                                    chip.spawn(Node { width: Val::Px(4.0), ..default() });
                                }
                                if !key.is_empty() {
                                    chip.spawn(panel::key_badge(font, key));
                                }
                                chip.spawn((
                                    ActionChipLabel(kind),
                                    Text::new(label),
                                    TextLayout::new(Justify::Left, bevy::text::LineBreak::NoWrap),
                                    TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_BODY.into(), ..default() },
                                    TextColor(panel::BODY_TEXT),
                                    panel::text_shadow(),
                                ));
                            });
                    }
                });
        });
}

pub fn heart_beat(t: f32, low: bool, index: usize) -> f32 {
    if !low {
        return 1.0;
    }
    let phase = (t * 1.6 - index as f32 * 0.04).rem_euclid(1.0);
    let beat = if phase < 0.12 {
        (phase / 0.12 * std::f32::consts::PI).sin()
    } else if phase < 0.30 {
        0.6 * ((phase - 0.12) / 0.18 * std::f32::consts::PI).sin()
    } else {
        0.0
    };
    1.0 + 0.16 * beat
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
    mut heart_q: Query<(&HeartSlot, &mut ImageNode, &mut UiTransform)>,
    mut hp_text: Query<(&mut Text, &mut TextColor), (With<HpNumber>, Without<ActionChipLabel>)>,
    mut chips: Query<(&ActionChip, &mut Node, &mut BorderColor), (Without<HeartSlot>, Without<ChipCooldown>)>,
    mut labels: Query<(&ActionChipLabel, &mut Text, &mut TextColor), Without<HpNumber>>,
    mut veils: Query<(&ChipCooldown, &mut Node), Without<ActionChip>>,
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
    for (slot, mut img, mut xf) in &mut heart_q {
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
        let k = heart_beat(t, low && fills[slot.0] != HeartFill::Empty, slot.0);
        let want = UiTransform::from_scale(Vec2::splat(k));
        if *xf != want {
            *xf = want;
        }
    }
    if let Ok((mut text, mut color)) = hp_text.single_mut() {
        let want = format!("{hp}/{max}");
        if text.0 != want {
            text.0 = want;
        }
        let c = if low { HP_TEXT.mix(&HP_LOW_TEXT, 0.55 + 0.45 * theme::pulse(t, 1.6)) } else { HP_TEXT };
        color.set_if_neq(TextColor(c));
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
            ChipKind::Dodge => p.dodge_cd_until_ms <= now_ms,
            ChipKind::Ammo => ammo.is_some_and(|(_, n)| n > 0),
            ChipKind::Rested => true,
        };
        let want = chip_style(ready).0;
        if border.top != want {
            *border = BorderColor::all(want);
        }
    }
    for (veil, mut node) in &mut veils {
        let frac = match veil.0 {
            ChipKind::Dodge => theme::cooldown_fraction(p.dodge_cd_until_ms, now_ms, idlecore_core::action_combat::DODGE_CD_MS),
            _ => 0.0,
        };
        let want = Val::Percent(100.0 * frac);
        if node.height != want {
            node.height = want;
        }
    }
    for (label, mut text, mut color) in &mut labels {
        let (want, c) = match label.0 {
            ChipKind::Dodge if p.dodge_cd_until_ms > now_ms => {
                (format!("{:.1}s", (p.dodge_cd_until_ms - now_ms) as f32 / 1000.0), chip_style(false).1)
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

    #[test]
    fn hearts_only_beat_when_low() {
        for i in 0..40 {
            assert_eq!(heart_beat(i as f32 * 0.05, false, 3), 1.0);
        }
        let peak = (0..200).map(|i| heart_beat(i as f32 * 0.005, true, 0)).fold(0.0, f32::max);
        assert!(peak > 1.1 && peak <= 1.16 + 1e-4);
        assert!((0..200).all(|i| heart_beat(i as f32 * 0.005, true, 2) >= 1.0));
    }

    #[test]
    fn countdown_chips_keep_a_stable_width() {
        assert!(chip_min_width(ChipKind::Dodge) > 0.0);
        assert_eq!(chip_min_width(ChipKind::Ammo), 0.0);
        assert_eq!(chip_min_width(ChipKind::Rested), 0.0);
    }

    #[test]
    fn chips_dim_while_cooling_down() {
        assert_eq!(chip_style(false).1, theme::TEXT_MUTED);
        assert_ne!(chip_style(true).0, chip_style(false).0);
    }
}
