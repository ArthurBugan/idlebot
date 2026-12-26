use bevy::prelude::*;
use bevy::picking::hover::Hovered;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

pub const INK: Color = Color::srgb(0.03, 0.02, 0.015);
pub const GOLD: Color = Color::srgb(0.80, 0.62, 0.36);
pub const GOLD_BRIGHT: Color = Color::srgb(1.0, 0.86, 0.50);
pub const GOLD_FAINT: Color = Color::srgba(0.90, 0.70, 0.40, 0.14);

pub const SURFACE_TOP: Color = Color::srgba(0.165, 0.118, 0.090, 0.99);
pub const SURFACE_BOTTOM: Color = Color::srgba(0.085, 0.060, 0.047, 0.99);
pub const RAIL_TOP: Color = Color::srgba(0.115, 0.080, 0.062, 0.98);
pub const RAIL_BOTTOM: Color = Color::srgba(0.070, 0.048, 0.038, 0.98);
pub const CARD_TOP: Color = Color::srgba(0.26, 0.19, 0.14, 0.50);
pub const CARD_BOTTOM: Color = Color::srgba(0.15, 0.11, 0.08, 0.50);
pub const CARD_BORDER: Color = Color::srgba(0.85, 0.65, 0.38, 0.16);
pub const WELL_TOP: Color = Color::srgba(0.0, 0.0, 0.0, 0.78);
pub const WELL_BOTTOM: Color = Color::srgba(0.10, 0.07, 0.05, 0.70);
pub const HUD_PLATE_TOP: Color = Color::srgba(0.10, 0.07, 0.055, 0.62);
pub const HUD_PLATE_BOTTOM: Color = Color::srgba(0.05, 0.035, 0.028, 0.9);

pub const TEXT_TITLE: Color = Color::srgb(1.0, 0.93, 0.78);
pub const TEXT_BODY: Color = Color::srgb(0.87, 0.80, 0.69);
pub const TEXT_MUTED: Color = Color::srgb(0.63, 0.57, 0.49);
pub const TEXT_GOLD: Color = Color::srgb(1.0, 0.84, 0.38);
pub const TEXT_ON_ACCENT: Color = Color::srgb(1.0, 0.98, 0.92);
pub const GOOD: Color = Color::srgb(0.48, 0.92, 0.56);
pub const BAD: Color = Color::srgb(1.0, 0.45, 0.40);
pub const ARCANE: Color = Color::srgb(0.74, 0.55, 1.0);

pub const SPACE_1: f32 = 2.0;
pub const SPACE_2: f32 = 4.0;
pub const SPACE_3: f32 = 8.0;
pub const SPACE_4: f32 = 12.0;
pub const SPACE_5: f32 = 16.0;

pub const RADIUS_SM: f32 = 4.0;
pub const RADIUS_MD: f32 = 7.0;
pub const RADIUS_LG: f32 = 12.0;

pub const FONT_DISPLAY: f32 = 30.0;
pub const FONT_TITLE: f32 = 17.0;
pub const FONT_HEADING: f32 = 14.0;
pub const FONT_BODY: f32 = 13.0;
pub const FONT_LABEL: f32 = 12.0;
pub const FONT_CAPTION: f32 = 11.0;

pub const TRAIL_DELAY_SECS: f32 = 0.45;
pub const PANEL_OPEN_SECS: f32 = 0.12;
pub const TOAST_IN_SECS: f32 = 0.18;
pub const TOAST_OUT_SECS: f32 = 0.5;
pub const TOAST_RISE_PX: f32 = 12.0;

pub fn show(node: &mut Mut<Node>, on: bool) {
    let want = if on { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
}

pub fn vgrad(top: Color, bottom: Color) -> BackgroundGradient {
    BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::auto(top), ColorStop::auto(bottom)]))
}

pub fn hgrad(left: Color, right: Color) -> BackgroundGradient {
    BackgroundGradient::from(LinearGradient::to_right(vec![ColorStop::auto(left), ColorStop::auto(right)]))
}

pub fn shadow() -> TextShadow {
    TextShadow { color: Color::srgba(0.0, 0.0, 0.0, 0.9), offset: Vec2::new(1.0, 1.0) }
}

pub fn deep_shadow() -> TextShadow {
    TextShadow { color: Color::srgba(0.0, 0.0, 0.0, 0.95), offset: Vec2::new(2.0, 2.0) }
}

pub fn font(size: f32) -> TextFont {
    TextFont { font: crate::ui::panel::ui_font().into(), font_size: size.into(), ..default() }
}

pub fn label(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), font(size), TextColor(color))
}

pub fn text(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), font(size), TextColor(color), shadow())
}

pub fn drop_shadow() -> BoxShadow {
    BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.55), Val::Px(0.0), Val::Px(8.0), Val::Px(0.0), Val::Px(22.0))
}

pub fn surface() -> impl Bundle {
    (
        BackgroundColor(SURFACE_BOTTOM),
        vgrad(SURFACE_TOP, SURFACE_BOTTOM),
        BorderColor::all(GOLD),
        Outline::new(Val::Px(2.0), Val::ZERO, INK),
        drop_shadow(),
    )
}

pub fn inner_rim(inset: f32, radius: f32) -> impl Bundle {
    (
        Name::new("inner-rim"),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(inset),
            right: Val::Px(inset),
            top: Val::Px(inset),
            bottom: Val::Px(inset),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(radius)),
            ..default()
        },
        BorderColor::all(GOLD_FAINT),
        Pickable::IGNORE,
    )
}

pub fn card_node() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(SPACE_1 + 1.0),
        padding: UiRect::axes(Val::Px(SPACE_3 + 2.0), Val::Px(SPACE_3 - 1.0)),
        border: UiRect::all(Val::Px(1.0)),
        border_radius: BorderRadius::all(Val::Px(RADIUS_MD)),
        ..default()
    }
}

pub fn card_paint() -> impl Bundle {
    (vgrad(CARD_TOP, CARD_BOTTOM), BorderColor::all(CARD_BORDER))
}

pub fn section_header_node() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: Val::Px(SPACE_3),
        margin: UiRect::top(Val::Px(SPACE_2)),
        ..default()
    }
}

pub fn section_header(title: impl Into<String>) -> impl Bundle {
    section_header_in(section_header_node(), title)
}

pub fn section_header_in(node: Node, title: impl Into<String>) -> impl Bundle {
    (
        node,
        children![
            (
                Node { width: Val::Px(6.0), height: Val::Px(6.0), ..default() },
                BackgroundColor(GOLD_BRIGHT),
                UiTransform::from_rotation(Rot2::degrees(45.0)),
            ),
            text(title, FONT_HEADING, TEXT_TITLE),
            (
                Node { flex_grow: 1.0, height: Val::Px(1.0), ..default() },
                hgrad(GOLD.with_alpha(0.7), GOLD.with_alpha(0.0)),
            ),
        ],
    )
}

pub fn divider() -> impl Bundle {
    (
        Node { height: Val::Px(1.0), margin: UiRect::vertical(Val::Px(SPACE_2)), ..default() },
        BackgroundGradient::from(LinearGradient::to_right(vec![
            ColorStop::auto(GOLD.with_alpha(0.0)),
            ColorStop::auto(GOLD.with_alpha(0.55)),
            ColorStop::auto(GOLD.with_alpha(0.0)),
        ])),
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Danger,
    Arcane,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonState {
    Idle,
    Hover,
    Pressed,
    Disabled,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ButtonLook {
    pub top: Color,
    pub bottom: Color,
    pub border: Color,
    pub text: Color,
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct ThemedButton {
    pub kind: ButtonKind,
    pub enabled: bool,
}

#[derive(Component)]
pub struct ThemedButtonLabel;

pub fn button_state(hovered: bool, pressed: bool, enabled: bool) -> ButtonState {
    match (enabled, pressed, hovered) {
        (false, _, _) => ButtonState::Disabled,
        (true, true, _) => ButtonState::Pressed,
        (true, false, true) => ButtonState::Hover,
        (true, false, false) => ButtonState::Idle,
    }
}

fn shade(c: Color, k: f32) -> Color {
    let s = c.to_srgba();
    Color::srgba((s.red * k).min(1.0), (s.green * k).min(1.0), (s.blue * k).min(1.0), s.alpha)
}

pub fn button_look(kind: ButtonKind, state: ButtonState) -> ButtonLook {
    let (top, bottom, border, label) = match kind {
        ButtonKind::Primary => (Color::srgb(0.40, 0.58, 0.24), Color::srgb(0.20, 0.34, 0.12), Color::srgb(0.66, 0.86, 0.42), TEXT_ON_ACCENT),
        ButtonKind::Secondary => (Color::srgb(0.30, 0.22, 0.15), Color::srgb(0.17, 0.12, 0.085), GOLD.with_alpha(0.75), TEXT_TITLE),
        ButtonKind::Danger => (Color::srgb(0.55, 0.18, 0.14), Color::srgb(0.30, 0.08, 0.07), Color::srgb(0.90, 0.42, 0.34), TEXT_ON_ACCENT),
        ButtonKind::Arcane => (Color::srgb(0.44, 0.28, 0.64), Color::srgb(0.22, 0.12, 0.36), Color::srgb(0.78, 0.60, 1.0), TEXT_ON_ACCENT),
    };
    match state {
        ButtonState::Idle => ButtonLook { top, bottom, border, text: label },
        ButtonState::Hover => ButtonLook { top: shade(top, 1.25), bottom: shade(bottom, 1.25), border: shade(border, 1.2), text: label },
        ButtonState::Pressed => ButtonLook { top: shade(bottom, 0.85), bottom: shade(top, 0.85), border, text: label },
        ButtonState::Disabled => ButtonLook {
            top: Color::srgba(0.17, 0.14, 0.12, 0.85),
            bottom: Color::srgba(0.11, 0.09, 0.08, 0.85),
            border: Color::srgba(0.45, 0.38, 0.30, 0.35),
            text: TEXT_MUTED,
        },
    }
}

pub fn button_node() -> Node {
    Node {
        min_height: Val::Px(24.0),
        padding: UiRect::axes(Val::Px(SPACE_3 + 2.0), Val::Px(SPACE_1 + 1.0)),
        border: UiRect::all(Val::Px(1.0)),
        border_radius: BorderRadius::all(Val::Px(RADIUS_MD - 1.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

pub fn button_paint(kind: ButtonKind, enabled: bool) -> impl Bundle {
    let look = button_look(kind, button_state(false, false, enabled));
    (
        Button,
        Hovered::default(),
        ThemedButton { kind, enabled },
        vgrad(look.top, look.bottom),
        BorderColor::all(look.border),
        BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.45), Val::Px(0.0), Val::Px(2.0), Val::Px(0.0), Val::Px(3.0)),
    )
}

pub fn button_label(label: impl Into<String>, kind: ButtonKind, enabled: bool) -> impl Bundle {
    let look = button_look(kind, button_state(false, false, enabled));
    (ThemedButtonLabel, Text::new(label.into()), font(FONT_BODY), TextColor(look.text), shadow(), TextLayout::new(Justify::Center, bevy::text::LineBreak::NoWrap))
}

pub fn button(label: impl Into<String>, kind: ButtonKind, enabled: bool) -> impl Bundle {
    (button_node(), button_paint(kind, enabled), children![button_label(label, kind, enabled)])
}

pub fn spawn_button(parent: &mut ChildSpawnerCommands, label: &str, kind: ButtonKind, enabled: bool, click: impl Bundle) {
    let mut b = parent.spawn((button_node(), button_paint(kind, enabled), children![button_label(label, kind, enabled)]));
    if enabled {
        b.insert((Interaction::default(), click));
    }
}

fn style_buttons(
    buttons: Query<(&ThemedButton, Option<&Hovered>, Has<Pressed>, &mut BackgroundGradient, &mut BorderColor, Option<&Children>)>,
    mut labels: Query<&mut TextColor, With<ThemedButtonLabel>>,
) {
    for (b, hovered, pressed, mut grad, mut border, children) in buttons {
        let look = button_look(b.kind, button_state(hovered.is_some_and(|h| h.get()), pressed, b.enabled));
        let want = vgrad(look.top, look.bottom);
        grad.set_if_neq(want);
        let want_border = BorderColor::all(look.border);
        border.set_if_neq(want_border);
        for child in children.into_iter().flat_map(|c| c.iter()) {
            if let Ok(mut c) = labels.get_mut(child) {
                c.set_if_neq(TextColor(look.text));
            }
        }
    }
}

pub fn rarity_frame(rarity: u8) -> Color {
    let [r, g, b] = idlecore_core::action_combat::rarity_color(rarity);
    match rarity {
        idlecore_core::action_combat::RARITY_COMMON => Color::srgb(0.46, 0.42, 0.38),
        _ => Color::srgb(r, g, b),
    }
}

pub fn rarity_glow(rarity: u8) -> Option<Color> {
    match rarity {
        idlecore_core::action_combat::RARITY_COMMON => None,
        idlecore_core::action_combat::RARITY_RARE => Some(rarity_frame(rarity).with_alpha(0.35)),
        idlecore_core::action_combat::RARITY_EPIC => Some(rarity_frame(rarity).with_alpha(0.45)),
        _ => Some(rarity_frame(rarity).with_alpha(0.6)),
    }
}

pub fn glow(color: Color, spread: f32, blur: f32) -> BoxShadow {
    BoxShadow::new(color, Val::Px(0.0), Val::Px(0.0), Val::Px(spread), Val::Px(blur))
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SmoothFill {
    pub target: f32,
    pub shown: f32,
    pub rate: f32,
}

impl SmoothFill {
    pub fn at(v: f32) -> Self {
        let v = v.clamp(0.0, 1.0);
        Self { target: v, shown: v, rate: 9.0 }
    }

    pub fn set(&mut self, v: f32) {
        let v = v.clamp(0.0, 1.0);
        if self.target != v {
            self.target = v;
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Default)]
pub struct TrailFill {
    pub target: f32,
    pub shown: f32,
    pub hold: f32,
}

pub fn approach(current: f32, target: f32, rate: f32, dt: f32) -> f32 {
    let k = 1.0 - (-rate * dt.max(0.0)).exp();
    let next = current + (target - current) * k;
    if (target - next).abs() < 0.001 { target } else { next }
}

impl TrailFill {
    pub fn set(&mut self, v: f32) {
        let v = v.clamp(0.0, 1.0);
        if v != self.target {
            self.hold = trail_retarget(self.target, v, self.hold);
            self.target = v;
        }
    }
}

pub fn trail_retarget(old_target: f32, new_target: f32, hold: f32) -> f32 {
    if new_target < old_target { 0.0 } else { hold }
}

pub fn trail_step(shown: f32, target: f32, hold: f32, dt: f32) -> (f32, f32) {
    if target >= shown {
        return (target, 0.0);
    }
    let hold = hold + dt;
    if hold < TRAIL_DELAY_SECS {
        (shown, hold)
    } else {
        (approach(shown, target, 6.0, dt), hold)
    }
}

pub fn bar_track_node(height: f32) -> Node {
    Node {
        height: Val::Px(height),
        border: UiRect::all(Val::Px(1.0)),
        border_radius: BorderRadius::all(Val::Px(height * 0.5)),
        overflow: Overflow::clip(),
        ..default()
    }
}

pub fn bar_track_paint() -> impl Bundle {
    (
        vgrad(WELL_TOP, WELL_BOTTOM),
        BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.75)),
        Outline::new(Val::Px(1.0), Val::ZERO, GOLD.with_alpha(0.22)),
    )
}

pub fn bar_track(height: f32) -> impl Bundle {
    (bar_track_node(height), bar_track_paint())
}

pub fn bar_fill(top: Color, bottom: Color, at: f32) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Percent(100.0 * at.clamp(0.0, 1.0)),
            ..default()
        },
        vgrad(top, bottom),
        SmoothFill::at(at),
        children![(
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                height: Val::Percent(42.0),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.22)),
        )],
    )
}

pub fn bar_trail(color: Color) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(color),
        TrailFill { target: 1.0, shown: 1.0, hold: 0.0 },
    )
}

fn animate_fills(time: Res<Time>, fills: Query<(&mut SmoothFill, &mut Node)>) {
    let dt = time.delta_secs();
    for (mut f, mut node) in fills {
        if f.shown != f.target {
            let next = approach(f.shown, f.target, f.rate, dt);
            f.shown = next;
        }
        let want = Val::Percent(100.0 * f.shown);
        if node.width != want {
            node.width = want;
        }
    }
}

fn animate_trails(time: Res<Time>, trails: Query<(&mut TrailFill, &mut Node)>) {
    let dt = time.delta_secs();
    for (mut t, mut node) in trails {
        if t.shown == t.target && t.hold == 0.0 {
            continue;
        }
        let (shown, hold) = trail_step(t.shown, t.target, t.hold, dt);
        t.shown = shown;
        t.hold = hold;
        let want = Val::Percent(100.0 * t.shown);
        if node.width != want {
            node.width = want;
        }
    }
}

pub fn cooldown_fraction(until_ms: u64, now_ms: u64, total_ms: u64) -> f32 {
    if total_ms == 0 || until_ms <= now_ms {
        return 0.0;
    }
    ((until_ms - now_ms) as f32 / total_ms as f32).clamp(0.0, 1.0)
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn toast_motion(age: f32, life: f32) -> (f32, f32) {
    let fade_in = (age / TOAST_IN_SECS).clamp(0.0, 1.0);
    let left = life - age;
    let fade_out = (left / TOAST_OUT_SECS).clamp(0.0, 1.0);
    let alpha = fade_in.min(fade_out);
    let rise = TOAST_RISE_PX * (1.0 - ease_out_cubic(fade_in));
    let lift = -6.0 * (1.0 - fade_out);
    (alpha, rise + lift)
}

pub fn open_scale(t: f32) -> f32 {
    0.94 + 0.06 * ease_out_cubic(t / PANEL_OPEN_SECS)
}

pub fn pulse(t: f32, hz: f32) -> f32 {
    0.5 + 0.5 * (t * hz * std::f32::consts::TAU).sin()
}

pub struct ThemePlugin;

impl Plugin for ThemePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (style_buttons, animate_fills, animate_trails));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use idlecore_core::action_combat as ac;

    #[test]
    fn rarity_frames_follow_the_classic_ladder() {
        let grey = rarity_frame(ac::RARITY_COMMON).to_srgba();
        assert!((grey.red - grey.blue).abs() < 0.1);
        let rare = rarity_frame(ac::RARITY_RARE).to_srgba();
        assert!(rare.blue > rare.red && rare.blue > rare.green);
        let epic = rarity_frame(ac::RARITY_EPIC).to_srgba();
        assert!(epic.blue > epic.green && epic.red > epic.green);
        let legend = rarity_frame(ac::RARITY_LEGENDARY).to_srgba();
        assert!(legend.red > legend.green && legend.green > legend.blue);
    }

    #[test]
    fn only_non_common_items_glow_and_glow_grows_with_rarity() {
        assert!(rarity_glow(ac::RARITY_COMMON).is_none());
        let a = |r| rarity_glow(r).unwrap().alpha();
        assert!(a(ac::RARITY_RARE) < a(ac::RARITY_EPIC));
        assert!(a(ac::RARITY_EPIC) < a(ac::RARITY_LEGENDARY));
    }

    #[test]
    fn button_states_map_from_interaction() {
        assert_eq!(button_state(false, false, true), ButtonState::Idle);
        assert_eq!(button_state(true, false, true), ButtonState::Hover);
        assert_eq!(button_state(true, true, true), ButtonState::Pressed);
        assert_eq!(button_state(false, true, true), ButtonState::Pressed);
        assert_eq!(button_state(true, true, false), ButtonState::Disabled);
    }

    #[test]
    fn hover_brightens_and_disabled_mutes() {
        for kind in [ButtonKind::Primary, ButtonKind::Secondary, ButtonKind::Danger, ButtonKind::Arcane] {
            let idle = button_look(kind, ButtonState::Idle).top.to_srgba();
            let hover = button_look(kind, ButtonState::Hover).top.to_srgba();
            assert!(hover.red + hover.green + hover.blue > idle.red + idle.green + idle.blue);
            assert_eq!(button_look(kind, ButtonState::Disabled).text, TEXT_MUTED);
        }
        assert_ne!(button_look(ButtonKind::Primary, ButtonState::Idle), button_look(ButtonKind::Danger, ButtonState::Idle));
    }

    #[test]
    fn approach_moves_toward_target_and_snaps() {
        let a = approach(0.0, 1.0, 9.0, 1.0 / 60.0);
        assert!(a > 0.0 && a < 1.0);
        assert_eq!(approach(0.9995, 1.0, 9.0, 1.0 / 60.0), 1.0);
        assert_eq!(approach(0.5, 0.5, 9.0, 0.1), 0.5);
        assert!(approach(1.0, 0.0, 9.0, 0.1) < 1.0);
    }

    #[test]
    fn trail_waits_then_drains_and_snaps_up_on_heal() {
        let (s, h) = trail_step(1.0, 0.6, 0.0, 0.1);
        assert_eq!(s, 1.0);
        assert!(h < TRAIL_DELAY_SECS);
        let (s2, _) = trail_step(s, 0.6, TRAIL_DELAY_SECS, 0.1);
        assert!(s2 < 1.0 && s2 > 0.6);
        assert_eq!(trail_step(0.5, 0.8, 1.0, 0.1), (0.8, 0.0));
    }

    #[test]
    fn new_hit_restarts_trail_delay() {
        assert_eq!(trail_retarget(0.8, 0.6, 0.4), 0.0);
        assert_eq!(trail_retarget(0.6, 0.9, 0.4), 0.4);
        let mut t = TrailFill { target: 0.8, shown: 1.0, hold: 0.3 };
        t.set(0.5);
        assert_eq!((t.target, t.hold), (0.5, 0.0));
    }

    #[test]
    fn cooldown_fraction_counts_down() {
        assert_eq!(cooldown_fraction(0, 1000, 6000), 0.0);
        assert_eq!(cooldown_fraction(7000, 1000, 6000), 1.0);
        assert!((cooldown_fraction(4000, 1000, 6000) - 0.5).abs() < 1e-6);
        assert_eq!(cooldown_fraction(99_999, 0, 6000), 1.0);
        assert_eq!(cooldown_fraction(5, 0, 0), 0.0);
    }

    #[test]
    fn toast_fades_in_rises_and_fades_out() {
        let (a0, y0) = toast_motion(0.0, 3.0);
        assert_eq!(a0, 0.0);
        assert!((y0 - TOAST_RISE_PX).abs() < 1e-4);
        let (a1, y1) = toast_motion(1.0, 3.0);
        assert_eq!(a1, 1.0);
        assert_eq!(y1, 0.0);
        let (a2, y2) = toast_motion(2.9, 3.0);
        assert!(a2 < 0.3);
        assert!(y2 < 0.0);
    }

    #[test]
    fn panel_opens_from_slightly_small_to_full() {
        assert!((open_scale(0.0) - 0.94).abs() < 1e-6);
        assert_eq!(open_scale(PANEL_OPEN_SECS), 1.0);
        assert_eq!(open_scale(5.0), 1.0);
        assert!(open_scale(PANEL_OPEN_SECS * 0.5) > 0.97);
    }

    #[test]
    fn pulse_stays_in_unit_range() {
        for i in 0..50 {
            let p = pulse(i as f32 * 0.037, 2.0);
            assert!((0.0..=1.0).contains(&p));
        }
    }
}
