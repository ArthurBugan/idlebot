use super::*;

#[derive(Component)]
pub(super) struct CompareCard;

#[derive(Component)]
pub(super) struct CompareBody;

#[derive(Component)]
pub(super) struct CompareRow(usize);

const ROWS: usize = 5;
const GAP: f32 = 6.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Power {
    dmg: u32,
    def: u32,
    hp: u32,
    crit: u32,
    pace: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub text: String,
    pub better: bool,
}

fn pace_tenths(weapon_id: u8) -> u32 {
    let anim = idlecore_core::player_combat::weapon(weapon_id).map_or(idlecore_core::player_combat::WeaponAnim::Fists, |w| w.anim);
    let combo: u64 = (0..ac::COMBO_LEN).map(|step| ac::weapon_swing(anim, step).recovery_ms).sum();
    (u64::from(ac::COMBO_LEN) * 10_000 / combo.max(1)) as u32
}

fn power(piece: Option<&GearInfo>, slot: u8) -> Power {
    let armed = slot == ac::SLOT_WEAPON;
    let weapon_id = piece.map_or(0, |g| g.weapon_id);
    let base = if armed { idlecore_core::player_combat::weapon(weapon_id).map_or(0, |w| w.dmg) } else { 0 };
    let pace = if armed { pace_tenths(weapon_id) } else { 0 };
    let Some(g) = piece else { return Power { dmg: base, pace, ..default() } };
    let (dmg, def) = idlecore_core::upgrade::apply(slot, base, g.dmg, g.def, g.plus);
    Power { dmg: base + dmg, def, hp: g.hp, crit: g.crit_pct, pace }
}

pub fn changes(new: &GearInfo, worn: Option<&GearInfo>) -> Vec<Change> {
    let (a, b) = (power(worn, new.slot), power(Some(new), new.slot));
    let plain = |v: u32| v.to_string();
    let percent = |v: u32| format!("{v}%");
    let tenths = |v: u32| format!("{},{}", v / 10, v % 10);
    let show: [(&str, u32, u32, &dyn Fn(u32) -> String); ROWS] = [
        ("Dano", a.dmg, b.dmg, &plain),
        ("Defesa", a.def, b.def, &plain),
        ("Vida", a.hp, b.hp, &plain),
        ("Crítico", a.crit, b.crit, &percent),
        ("Golpes por segundo", a.pace, b.pace, &tenths),
    ];
    show.into_iter()
        .filter(|(_, from, to, _)| from != to)
        .map(|(name, from, to, face)| {
            let sign = if to > from { '+' } else { '-' };
            Change { text: format!("{name}  {} → {}  ({sign}{})", face(from), face(to), face(from.abs_diff(to))), better: to > from }
        })
        .collect()
}

pub fn side_by_side(cursor: Vec2, tip: Vec2, card: Vec2, screen: Vec2) -> (Vec2, Vec2) {
    let block = tooltip_anchor(cursor, Vec2::new(tip.x + GAP + card.x, tip.y.max(card.y)), screen);
    if block.x < cursor.x {
        (Vec2::new(block.x + card.x + GAP, block.y), block)
    } else {
        (block, Vec2::new(block.x + tip.x + GAP, block.y))
    }
}

pub(super) fn spawn_compare_card(commands: &mut Commands) {
    let line = |size: f32, color: Color| {
        (
            Text::new(""),
            TextFont { font: FontSource::Handle(crate::ui::panel::ui_font()), font_size: size.into(), ..default() },
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordBoundary),
            TextColor(color),
            theme::shadow(),
        )
    };
    commands
        .spawn((
            Name::new("compare-card"),
            CompareCard,
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(theme::SPACE_1),
                max_width: Val::Px(320.0),
                padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3)),
                border: UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(3.0), Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                ..default()
            },
            theme::vgrad(Color::srgba(0.15, 0.105, 0.08, 0.98), Color::srgba(0.07, 0.05, 0.04, 0.98)),
            BorderColor::all(theme::GOLD),
            Outline::new(Val::Px(1.0), Val::ZERO, theme::INK),
            theme::drop_shadow(),
            Visibility::Hidden,
            GlobalZIndex(10_000),
        ))
        .with_children(|card| {
            let (_, font, layout, color, shadow) = line(theme::FONT_CAPTION, theme::TEXT_GOLD);
            card.spawn((Text::new("EQUIPADO AGORA"), font, layout, color, shadow));
            card.spawn((CompareBody, line(theme::FONT_BODY, theme::TEXT_BODY)));
            card.spawn(theme::divider());
            let (_, font, layout, color, shadow) = line(theme::FONT_CAPTION, theme::TEXT_GOLD);
            card.spawn((Text::new("SE VOCÊ TROCAR"), font, layout, color, shadow));
            for i in 0..ROWS {
                card.spawn((CompareRow(i), Node::default(), line(theme::FONT_BODY, theme::TEXT_BODY)));
            }
        });
}

pub(super) fn fill_card(
    new: &GearInfo,
    worn: Option<&GearInfo>,
    body: &mut Query<&mut Text, (With<CompareBody>, Without<CompareRow>, Without<SlotTooltip>)>,
    rows: &mut Query<(&CompareRow, &mut Text, &mut TextColor, &mut Node), (Without<CompareBody>, Without<SlotTooltip>, Without<CompareCard>)>,
) {
    if let Ok(mut text) = body.single_mut() {
        text.set_if_neq(Text(worn.map_or_else(|| format!("{}: nada equipado", ac::slot_name(new.slot)), |g| gear_facts(g).join("\n"))));
    }
    let list = changes(new, worn);
    for (row, mut text, mut color, mut node) in rows {
        let (want, paint) = match list.get(row.0) {
            Some(c) => (c.text.clone(), if c.better { theme::GOOD } else { theme::BAD }),
            None if row.0 == 0 => ("Mesmos atributos".to_string(), theme::TEXT_MUTED),
            None => (String::new(), theme::TEXT_MUTED),
        };
        let display = if want.is_empty() { Display::None } else { Display::Flex };
        text.set_if_neq(Text(want));
        color.set_if_neq(TextColor(paint));
        if node.display != display {
            node.display = display;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(slot: u8, dmg: u32, def: u32) -> GearInfo {
        GearInfo { id: 1, slot, weapon_id: 0, base: "x".into(), name: "x".into(), rarity: 0, item_level: 1, dmg, def, hp: 0, crit_pct: 0, equipped: false, plus: 0, progress: 0 }
    }

    #[test]
    fn gains_and_losses_are_told_apart_and_equal_stats_stay_out() {
        let worn = GearInfo { hp: 10, crit_pct: 4, ..piece(ac::SLOT_HELMET, 0, 8) };
        let new = GearInfo { hp: 6, crit_pct: 4, ..piece(ac::SLOT_HELMET, 0, 12) };
        let list = changes(&new, Some(&worn));
        assert_eq!(list, [Change { text: "Defesa  8 → 12  (+4)".into(), better: true }, Change { text: "Vida  10 → 6  (-4)".into(), better: false }]);
        assert!(changes(&new, Some(&new)).is_empty());
    }

    #[test]
    fn an_empty_place_compares_against_nothing() {
        assert_eq!(changes(&piece(ac::SLOT_BOOTS, 0, 5), None)[0].text, "Defesa  0 → 5  (+5)");
    }

    #[test]
    fn upgrades_and_the_base_of_the_weapon_count() {
        let worn = GearInfo { weapon_id: 1, ..piece(ac::SLOT_WEAPON, 3, 0) };
        let list = changes(&GearInfo { plus: 5, ..worn.clone() }, Some(&worn));
        let base = idlecore_core::player_combat::weapon(1).unwrap().dmg;
        let gain = idlecore_core::upgrade::damage_bonus(base, 3, 5);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].text, format!("Dano  {} → {}  (+{gain})", base + 3, base + 3 + gain));
    }

    #[test]
    fn heavy_weapons_show_their_slower_pace() {
        let of = |anim| idlecore_core::player_combat::weapons().iter().find(|w| w.anim == anim).unwrap().id;
        let sword = GearInfo { weapon_id: of(idlecore_core::player_combat::WeaponAnim::Sword), ..piece(ac::SLOT_WEAPON, 0, 0) };
        let axe = GearInfo { weapon_id: of(idlecore_core::player_combat::WeaponAnim::Axe), ..sword.clone() };
        assert!(changes(&axe, Some(&sword)).iter().any(|c| c.text.starts_with("Golpes por segundo") && !c.better));
    }

    #[test]
    fn the_two_cards_never_overlap_and_stay_on_screen() {
        let (tip, card, screen) = (Vec2::new(300.0, 150.0), Vec2::new(280.0, 220.0), Vec2::new(1280.0, 720.0));
        for cursor in [Vec2::new(50.0, 50.0), Vec2::new(1200.0, 700.0), Vec2::new(640.0, 360.0)] {
            let (a, b) = side_by_side(cursor, tip, card, screen);
            assert!(a.x + tip.x <= b.x || b.x + card.x <= a.x);
            assert!(a.x.min(b.x) >= 0.0 && (a.x + tip.x).max(b.x + card.x) <= screen.x);
            assert!(a.y + tip.y <= screen.y && b.y + card.y <= screen.y);
        }
    }
}
