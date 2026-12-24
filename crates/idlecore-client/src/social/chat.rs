use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::text::{TextBounds, TextLayoutInfo};

use super::{Field, Line, Social, TextEntry, Voice};
use crate::net::plugin::{Net, RemotePlayerMarker};
use crate::ui::{panel, theme};

const FRESH_SECS: f64 = 14.0;
const TALL: usize = 9;
const SHORT: usize = 5;
const PHONE: usize = 2;
const INK: f32 = 0.034;
const BUBBLE_WIDTH: f32 = 440.0;
const OVER_ALL: f32 = 40.0;

#[derive(Component)]
struct ChatRoot;

const UNDER_PANEL: usize = 1;

#[derive(Component)]
struct Bubble(String);

#[derive(Component)]
struct BubbleText;

#[derive(Component)]
struct ChatClick;

pub fn register(app: &mut App) {
    app.add_systems(Startup, spawn).add_systems(Update, (place, rebuild, channel_click, bubbles, shape_bubbles).chain().after(super::submit));
}

fn spawn(mut commands: Commands) {
    let phone = crate::touch::is_touch_device();
    commands.spawn((
        Name::new("chat"),
        ChatRoot,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(if phone { 202.0 } else { 12.0 }),
            bottom: Val::Px(if phone { 166.0 } else { 204.0 }),
            width: Val::Px(if phone { 320.0 } else { 350.0 }),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(2.0),
            ..default()
        },
        GlobalZIndex(0),
        Pickable::IGNORE,
    ));
}

fn place(view: Res<crate::status_hud::HudView>, panel: Res<panel::CommandPanel>, map: Res<crate::minimap::MinimapState>, mut root: Query<(&mut Node, &mut Visibility, &mut GlobalZIndex), With<ChatRoot>>) {
    let Ok((mut node, mut seen, mut layer)) = root.single_mut() else { return };
    seen.set_if_neq(if view.talk() { Visibility::Inherited } else { Visibility::Hidden });
    let phone = crate::touch::is_touch_device();
    let (left, bottom, width, z) = match (panel.open, phone) {
        (true, true) => (12.0, 4.0, 520.0, 30),
        (true, false) => (62.0, 8.0, 900.0, 30),
        (false, true) => (202.0, 166.0, 320.0, 0),
        (false, false) => (12.0, map.above(), 350.0, 0),
    };
    let want = (Val::Px(left), Val::Px(bottom), Val::Px(width));
    if (node.left, node.bottom, node.width) != want {
        (node.left, node.bottom, node.width) = want;
    }
    layer.set_if_neq(GlobalZIndex(z));
}

pub fn shown(lines: &[Line], now: f64, typing: bool, phone: bool) -> Vec<Line> {
    let most = if typing { TALL } else if phone { PHONE } else { SHORT };
    let mut out: Vec<Line> = lines.iter().rev().filter(|l| typing || now - l.born < FRESH_SECS).take(most).cloned().collect();
    out.reverse();
    out
}

fn color(voice: Voice) -> Color {
    match voice {
        Voice::Near => theme::TEXT_GOLD,
        Voice::Party => Color::srgb(0.55, 0.80, 1.0),
        Voice::News => theme::GOLD_BRIGHT,
        Voice::Note => panel::MUTED_TEXT,
    }
}

fn channel_name(party: bool) -> &'static str {
    if party { "Grupo" } else { "Perto" }
}

#[allow(clippy::type_complexity)]
fn rebuild(
    mut commands: Commands,
    time: Res<Time<Real>>,
    social: Res<Social>,
    entry: Res<TextEntry>,
    open: Res<panel::CommandPanel>,
    mut opened: Local<(bool, f64)>,
    root: Query<Entity, With<ChatRoot>>,
    mut last: Local<Option<(Vec<Line>, Option<String>, bool, bool)>>,
) {
    let Ok(root) = root.single() else { return };
    let typing = entry.is(Field::Say);
    let all: Vec<Line> = social.lines.iter().cloned().collect();
    let mut lines = shown(&all, time.elapsed_secs_f64(), typing, crate::touch::is_touch_device());
    if open.is_changed() && open.open != opened.0 {
        *opened = (open.open, time.elapsed_secs_f64());
    }
    if open.open {
        lines.retain(|l| l.born >= opened.1);
        lines.drain(..lines.len().saturating_sub(UNDER_PANEL));
    }
    let now = Some((lines, typing.then(|| entry.buffer.clone()), social.party, social.grouped));
    if *last == now {
        return;
    }
    *last = now;
    let Some((lines, draft, party, grouped)) = last.as_ref() else { return };
    commands.entity(root).despawn_children();
    commands.entity(root).with_children(|col| {
        for l in lines {
            let voice = color(l.voice);
            let head = match l.voice {
                Voice::Near => format!("{}: ", l.name),
                Voice::Party => format!("[Grupo] {}: ", l.name),
                Voice::News => format!("[{}] ", l.name),
                Voice::Note => String::new(),
            };
            let body = if l.voice == Voice::Note { panel::BODY_TEXT } else { panel::HEAD_TEXT };
            col.spawn((
                Node { padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)), align_self: AlignSelf::Start, max_width: Val::Percent(100.0), ..default() },
                BackgroundColor(Color::srgba(0.05, 0.035, 0.03, 0.62)),
                Pickable::IGNORE,
            ))
            .with_children(|b| {
                b.spawn((Text::new(head), theme::font(13.0), TextColor(voice), theme::shadow(), TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter), Pickable::IGNORE))
                    .with_child((TextSpan::new(l.text.clone()), theme::font(13.0), TextColor(body)));
            });
        }
        let Some(draft) = draft else { return };
        col.spawn((
            Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), margin: UiRect::top(Val::Px(3.0)), padding: UiRect::all(Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)), ..default() },
            theme::vgrad(theme::HUD_PLATE_TOP.with_alpha(0.97), theme::HUD_PLATE_BOTTOM.with_alpha(0.97)),
            BorderColor::all(theme::GOLD.with_alpha(0.7)),
        ))
        .with_children(|r| {
            let kind = if *party { theme::ButtonKind::Arcane } else { theme::ButtonKind::Secondary };
            r.spawn(crate::market_ui::button_with(Node { flex_shrink: 0.0, ..theme::button_node() }, channel_name(*party), ChatClick, kind, *grouped));
            r.spawn((
                Text::new(format!("{draft}_")),
                theme::font(14.0),
                TextColor(panel::HEAD_TEXT),
                TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
                Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() },
            ));
        });
        if !crate::touch::is_touch_device() {
            let hint = if *grouped { "Enter envia · Tab troca o canal · Esc cancela" } else { "Enter envia · Esc cancela" };
            col.spawn((theme::text(hint, 11.0, panel::BODY_TEXT), Node { align_self: AlignSelf::Start, padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)), ..default() }, BackgroundColor(Color::srgba(0.05, 0.035, 0.03, 0.8)), Pickable::IGNORE));
        }
    });
}

fn channel_click(q: Query<&Interaction, (With<ChatClick>, Changed<Interaction>)>, mut entry: ResMut<TextEntry>) {
    if q.iter().any(|i| *i == Interaction::Pressed) {
        entry.switch = true;
    }
}

#[allow(clippy::type_complexity)]
fn bubbles(
    mut commands: Commands,
    social: Res<Social>,
    net: Res<Net>,
    me: Res<crate::player::PlayerTransform>,
    others: Query<(&RemotePlayerMarker, &Transform), Without<Bubble>>,
    mut shown: Query<(Entity, &Bubble, &mut Transform, &Children)>,
    mut texts: Query<&mut Text2d, With<BubbleText>>,
) {
    let spot = |who: &str| {
        let at = if net.address.as_deref() == Some(who) { Some(me.translation.truncate()) } else { others.iter().find(|(m, _)| m.0 == who).map(|(_, t)| t.translation.truncate()) };
        at.map(|p| (p + Vec2::Y * (crate::player::PLAYER_SIZE * 0.95 + 1.1)).extend(crate::world_floor::prop_depth(p.y) + OVER_ALL))
    };
    let mut have = Vec::new();
    for (e, b, mut t, children) in &mut shown {
        match (social.bubbles.get(&b.0), spot(&b.0)) {
            (Some((text, _)), Some(at)) => {
                t.translation = at;
                for c in children.iter() {
                    if let Ok(mut now) = texts.get_mut(c) {
                        if now.0 != *text {
                            now.0.clone_from(text);
                        }
                    }
                }
                have.push(b.0.clone());
            }
            _ => commands.entity(e).despawn(),
        }
    }
    for (who, (text, _)) in social.bubbles.iter().filter(|(w, _)| !have.contains(w)) {
        let Some(at) = spot(who) else { continue };
        commands
            .spawn((Bubble(who.clone()), Sprite { color: Color::srgba(0.08, 0.055, 0.045, 0.88), custom_size: Some(Vec2::ZERO), ..default() }, Anchor::BOTTOM_CENTER, Transform::from_translation(at)))
            .with_child((
                BubbleText,
                Text2d::new(text.clone()),
                TextFont { font: panel::ui_font().into(), font_size: 28.0.into(), ..default() },
                TextColor(panel::HEAD_TEXT),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
                TextBounds::new_horizontal(BUBBLE_WIDTH),
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, 0.3, 0.1).with_scale(Vec3::splat(INK)),
            ));
    }
}

fn shape_bubbles(texts: Query<(&TextLayoutInfo, &ChildOf), With<BubbleText>>, mut plates: Query<&mut Sprite, With<Bubble>>) {
    for (info, parent) in &texts {
        let want = Some(info.size * INK + Vec2::new(0.9, 0.6));
        if let Ok(mut s) = plates.get_mut(parent.parent()) {
            if info.size.x > 0.0 && s.custom_size != want {
                s.custom_size = want;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn talk_fades_but_comes_back_while_typing() {
        let all: Vec<Line> = (0..20).map(|i| Line { from: "a".into(), name: "A".into(), voice: Voice::Near, text: i.to_string(), born: i as f64 }).collect();
        assert_eq!(shown(&all, 100.0, false, false).len(), 0);
        assert_eq!(shown(&all, 100.0, true, false).len(), TALL);
        let now = shown(&all, 20.0, false, false);
        assert_eq!((now.len(), now.last().unwrap().text.as_str()), (SHORT, "19"));
        assert_eq!(shown(&all, 20.0, false, true).len(), PHONE);
    }
}
