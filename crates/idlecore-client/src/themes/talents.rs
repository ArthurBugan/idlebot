use bevy::prelude::*;
use idlecore_core::crafting as cr;
use idlecore_core::powers::Power;
use idlecore_core::talents as tl;

use super::stars::button;
use super::Themes;
use crate::net::gen::*;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::{Net, NetEvent};
use crate::ui::kit;
use crate::ui::panel::{self, CommandPanel, Tab};
use crate::ui::theme::{self, ButtonKind};

const CONFIRM_SECS: f64 = 4.0;
const LIST_W: f32 = 250.0;

#[derive(Component)]
pub struct Body;

#[derive(Component)]
pub struct Side(pub bool);

#[derive(Resource, Default)]
pub struct Choice {
    pub tier: Option<usize>,
    pub stars: bool,
}

#[derive(Component, Clone, Copy)]
pub enum Click {
    Show(bool),
    Tier(usize),
    Pick(u8, u8),
    Reset(u64),
}

pub fn power_art(p: Power) -> &'static str {
    match p {
        Power::Opener => "Iron Sword",
        Power::Execute => "Shadow Axe",
        Power::Berserk => "Crimson Sword",
        Power::KillBlast => cr::COAL,
        Power::Ricochet => cr::ARROW,
        Power::Storm => "Fairy Bow",
        Power::Frost => "Frost Sword",
        Power::FireTrail => cr::CAMPFIRE,
        Power::HealOnKill => cr::POTION,
        Power::BreathOnKill => cr::TONIC,
        Power::HasteOnKill | Power::SkillEmpower => crate::food_art::ARCANE_ICON,
        Power::LeechCrit => "Crimson Sickle",
        Power::Thorns => "Obsidian Chestplate",
        Power::LowGuard => "Iron Chestplate",
        Power::LastStand => cr::GREAT_POTION,
        Power::SkillHeal => cr::BANDAGE,
        Power::GoldFind => cr::GOLD_INGOT,
        Power::DoubleGather => "Gold Sickle",
        Power::SafePack => cr::LEATHER,
        Power::Vitality => "Gold Helmet",
        Power::LightStep => "Fairy Boots",
        Power::Might => "Gold Sword",
        Power::Precision => "Wood Bow",
        Power::GiantSlayer => "Obsidian Axe",
        Power::Finisher => "Obsidian Sword",
        Power::Guard => "Gold Chestplate",
        Power::Craftsman => cr::ANVIL,
        Power::GreenThumb => "Wheat",
        Power::QuickBite => cr::BAIT,
        Power::ExtraPortion => cr::COOKING_POT,
        Power::Homely => "Honey",
        Power::QuickGrowth => cr::WATERING_CAN,
        Power::DoubleCatch => "Salmon",
        Power::LongMeal => "Pumpkin Soup",
        Power::RareCatch => "Golden Fish",
        Power::HeartyMeal => "Golden Banquet",
        Power::LightWork => cr::PICKAXE,
    }
}

pub fn path_tint(p: tl::Path) -> Color {
    match p {
        tl::Path::Fury => Color::srgb(1.0, 0.56, 0.42),
        tl::Path::Guardian => Color::srgb(0.56, 0.78, 1.0),
        tl::Path::Craft => Color::srgb(0.66, 0.90, 0.46),
    }
}

pub fn path_line(p: tl::Path, picks: &[u8]) -> String {
    match (p.bonus(picks), p.next(picks)) {
        (Some((power, n)), None) => format!("Completo: {}", power.describe(n)),
        (Some((power, n)), Some((at, more))) => format!("{} ({at} talentos: {more}%)", power.describe(n)),
        (_, Some((at, n))) => format!("Com {at}: {}", p.power().describe(n)),
        _ => String::new(),
    }
}

fn path_heads(col: &mut ChildSpawnerCommands, t: &Themes, phone: bool) {
    col.spawn(Node { column_gap: Val::Px(theme::SPACE_3), flex_shrink: 0.0, ..default() }).with_children(|row| {
        for path in tl::PATHS {
            let tint = path_tint(path);
            let walked = path.walked(&t.picks);
            row.spawn((
                Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_2)), ..theme::card_node() },
                BackgroundColor(tint.with_alpha(0.08)),
                BorderColor::all(tint.with_alpha(0.6)),
            ))
            .with_children(|c| {
                c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|h| {
                    h.spawn(theme::text(path.label(), if phone { theme::FONT_LABEL } else { theme::FONT_TITLE }, tint));
                    h.spawn(theme::text(format!("{walked}/{}", tl::TIERS), theme::FONT_LABEL, panel::HEAD_TEXT));
                });
                if !phone {
                    c.spawn(theme::text(path.about(), theme::FONT_CAPTION, theme::TEXT_MUTED));
                }
                c.spawn(theme::bar_track(6.0)).with_child(theme::bar_fill(tint, tint.with_alpha(0.7), walked as f32 / tl::STEPS[2] as f32));
                c.spawn((theme::text(path_line(path, &t.picks), theme::FONT_CAPTION, if path.bonus(&t.picks).is_some() { panel::GOOD } else { panel::BODY_TEXT }), TextLayout::new(Justify::Left, bevy::text::LineBreak::WordBoundary)));
            });
        }
    });
}

pub fn shown_tier(choice: Option<usize>, level: u32, picks: &[u8]) -> usize {
    let open = tl::open_tiers(level);
    let first_free = (0..open).find(|t| tl::picked(picks, *t).is_none());
    choice.or(first_free).unwrap_or(open.min(tl::TIERS - 1))
}

pub fn waiting_line(n: usize, open: usize) -> String {
    match n {
        0 if open == 0 => "O primeiro talento abre no nível 5".to_string(),
        0 => "Todos os talentos do seu nível já foram escolhidos".to_string(),
        1 => "1 talento para escolher".to_string(),
        n => format!("{n} talentos para escolher"),
    }
}

pub fn spawn_switch(parent: &mut ChildSpawnerCommands) {
    parent.spawn(Node { column_gap: Val::Px(theme::SPACE_3), flex_shrink: 0.0, ..default() }).with_children(|r| {
        for (label, stars) in [("Talentos", false), ("Constelação", true)] {
            let kind = if stars { ButtonKind::Secondary } else { ButtonKind::Primary };
            r.spawn((theme::button_node(), theme::button_paint(kind, true), Interaction::default(), Click::Show(stars), children![theme::button_label(label, kind, true)]));
        }
    });
}

pub fn show(choice: Res<Choice>, mut sides: Query<(&Side, &mut Node)>, mut tabs: Query<(&Click, &mut BackgroundGradient, &mut BorderColor)>) {
    if !choice.is_changed() {
        return;
    }
    for (side, mut node) in &mut sides {
        node.display = if side.0 == choice.stars { Display::Flex } else { Display::None };
    }
    for (click, mut paint, mut edge) in &mut tabs {
        if let Click::Show(stars) = click {
            let on = *stars == choice.stars;
            let (top, bottom) = if on { (Color::srgb(0.46, 0.32, 0.16), Color::srgb(0.30, 0.20, 0.10)) } else { (theme::CARD_TOP, theme::CARD_BOTTOM) };
            *paint = theme::vgrad(top, bottom);
            *edge = BorderColor::all(if on { theme::GOLD } else { theme::CARD_BORDER });
        }
    }
}

pub fn nudge(t: Res<Themes>, mut net: ResMut<Net>, mut told: Local<Option<usize>>) {
    if t.player_level == 0 {
        return;
    }
    let n = tl::waiting(t.player_level, &t.picks);
    if n > told.unwrap_or(0) {
        net.push(NetEvent::Notice(crate::settings::hint(&format!("{}: abra com [U]", waiting_line(n, n)))));
    }
    *told = Some(n);
}

type Shown = (Vec<u8>, u32, usize, bool, idlecore_core::powers::Powers, bool);

pub fn rebuild(mut commands: Commands, p: Res<CommandPanel>, t: Res<Themes>, choice: Res<Choice>, body: Query<Entity, With<Body>>, icons: Option<Res<crate::inventory::ItemIcons>>, mut shown: Local<Option<Shown>>) {
    if !p.is_open(Tab::Stars) || choice.stars {
        *shown = None;
        return;
    }
    let tier = shown_tier(choice.tier, t.player_level, &t.picks);
    let cost = tl::reset_cost(&t.picks);
    let key = (t.picks.clone(), t.player_level, tier, t.gold >= cost, t.powers, icons.is_some());
    if shown.as_ref() == Some(&key) {
        return;
    }
    *shown = Some(key);
    let Ok(body) = body.single() else { return };
    let icons = icons.as_deref();
    let phone = crate::touch::is_touch_device();
    commands.entity(body).despawn_children().with_children(|col| {
        col.spawn(Node { flex_direction: if phone { FlexDirection::Column } else { FlexDirection::Row }, row_gap: Val::Px(theme::SPACE_3), ..kit::pane_row() }).with_children(|row| {
            row.spawn((if phone { kit::pane_node(0.0) } else { kit::fixed_pane(LIST_W) }, kit::pane_paint())).with_children(|list| {
                list.spawn(theme::text(waiting_line(tl::waiting(t.player_level, &t.picks), tl::open_tiers(t.player_level)), theme::FONT_LABEL, panel::GOLD_TEXT));
                if phone {
                    list.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(theme::SPACE_2), row_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|chips| {
                        for n in 0..tl::TIERS {
                            tier_chip(chips, n, tier, &t);
                        }
                    });
                } else {
                    for n in 0..tl::TIERS {
                        tier_row(list, n, tier, &t);
                    }
                }
            });
            row.spawn(Node { flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..kit::fill_column(theme::SPACE_3) }).with_children(|right| {
                path_heads(right, &t, phone);
                right.spawn(Node { flex_grow: 1.3, flex_basis: Val::Px(0.0), column_gap: Val::Px(theme::SPACE_3), min_height: Val::Px(if phone { 190.0 } else { 0.0 }), ..default() }).with_children(|cards| {
                    for i in 0..tl::OPTIONS {
                        card(cards, tier, i, &t, icons);
                    }
                });
                right.spawn((kit::pane_node(1.0), kit::pane_paint())).with_children(|b| active(b, &t, cost, icons));
            });
        });
    });
}

fn tier_chip(chips: &mut ChildSpawnerCommands, n: usize, on: usize, t: &Themes) {
    let open = n < tl::open_tiers(t.player_level);
    let color = if tl::picked(&t.picks, n).is_some() { theme::GOOD } else if open { theme::TEXT_GOLD } else { theme::TEXT_MUTED };
    chips
        .spawn((
            Node { width: Val::Px(58.0), height: Val::Px(40.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)), ..default() },
            BackgroundColor(if n == on { panel::TAB_ACTIVE_BG } else { Color::NONE }),
            BorderColor::all(if n == on { theme::GOLD } else { color.with_alpha(0.5) }),
            Interaction::default(),
            Click::Tier(n),
        ))
        .with_child(theme::text(format!("Nv {}", tl::level_of(n)), theme::FONT_LABEL, color));
}

fn tier_row(list: &mut ChildSpawnerCommands, n: usize, on: usize, t: &Themes) {
    let open = n < tl::open_tiers(t.player_level);
    let pick = tl::picked(&t.picks, n);
    let (text, color) = match pick {
        Some(i) => (tl::TALENTS[n][i].name, path_tint(tl::PATHS[i])),
        None if open => ("Escolha um", theme::TEXT_GOLD),
        None => ("Fechado", theme::TEXT_MUTED),
    };
    list.spawn((
        Node { flex_grow: 1.0, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), padding: UiRect::horizontal(Val::Px(theme::SPACE_3)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)), min_height: Val::Px(30.0), ..default() },
        BackgroundColor(if n == on { panel::TAB_ACTIVE_BG } else { Color::NONE }),
        BorderColor::all(if n == on { theme::GOLD } else { theme::CARD_BORDER.with_alpha(0.4) }),
        Interaction::default(),
        Click::Tier(n),
    ))
    .with_children(|r| {
        r.spawn((Node { width: Val::Px(58.0), ..default() }, children![theme::text(format!("Nível {}", tl::level_of(n)), theme::FONT_CAPTION, if open { panel::HEAD_TEXT } else { theme::TEXT_MUTED })]));
        r.spawn(theme::text(text, theme::FONT_LABEL, color));
    });
}

fn card(cards: &mut ChildSpawnerCommands, tier: usize, i: usize, t: &Themes, icons: Option<&crate::inventory::ItemIcons>) {
    let talent = tl::TALENTS[tier][i];
    let pick = tl::picked(&t.picks, tier);
    let mine = pick == Some(i);
    let open = tier < tl::open_tiers(t.player_level);
    let lit = mine || open && pick.is_none();
    let edge = if mine { theme::GOOD } else if lit { theme::GOLD.with_alpha(0.6) } else { theme::CARD_BORDER };
    cards.spawn((Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_4 + 4.0)), ..theme::card_node() }, theme::card_paint())).insert(BorderColor::all(edge)).with_children(|c| {
        c.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(theme::SPACE_4), ..default() }).with_children(|top| {
            let size = if crate::touch::is_touch_device() { 56.0 } else { 64.0 };
            top.spawn(kit::well(size)).with_children(|w| kit::icon(w, icons, power_art(talent.power), if size > 60.0 { 46.0 } else { 40.0 }, lit));
            top.spawn(theme::text(talent.name, theme::FONT_TITLE, if lit { panel::HEAD_TEXT } else { theme::TEXT_MUTED }));
            top.spawn((theme::text(talent.power.describe(talent.amount), theme::FONT_BODY, if lit { panel::BODY_TEXT } else { theme::TEXT_MUTED }), TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary)));
        });
        match pick {
            Some(p) if p == i => {
                c.spawn(kit::pill("Escolhido", theme::GOOD));
            }
            Some(_) => {
                c.spawn(theme::text("Outro caminho escolhido", theme::FONT_CAPTION, theme::TEXT_MUTED));
            }
            None if open => button(c, "Escolher", ButtonKind::Primary, true, Click::Pick(tier as u8, i as u8)),
            None => {
                c.spawn(theme::text(format!("Abre no nível {}", tl::level_of(tier)), theme::FONT_LABEL, theme::TEXT_MUTED));
            }
        }
    });
}

fn active(b: &mut ChildSpawnerCommands, t: &Themes, cost: u64, icons: Option<&crate::inventory::ItemIcons>) {
    b.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|h| {
        h.spawn(theme::text("Efeitos ativos", theme::FONT_HEADING, panel::HEAD_TEXT));
        if tl::count(&t.picks) > 0 {
            button(h, &format!("Refazer talentos · {cost} ouro"), ButtonKind::Danger, t.gold >= cost, Click::Reset(cost));
        }
    });
    let all = t.powers.list();
    if all.is_empty() {
        b.spawn(theme::text("Nenhum ainda. Eles vêm dos talentos e dos itens épicos e lendários que você veste.", theme::FONT_LABEL, theme::TEXT_MUTED));
        return;
    }
    b.spawn(kit::scroll_list()).with_children(|l| {
        for (power, n) in all {
            l.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), flex_shrink: 0.0, ..default() }).with_children(|r| {
                kit::icon(r, icons, power_art(power), 22.0, true);
                r.spawn(theme::text(power.describe(n), theme::FONT_LABEL, panel::BODY_TEXT));
            });
        }
    });
}

pub fn clicks(time: Res<Time>, q: Query<(&Interaction, &Click), Changed<Interaction>>, mut net: ResMut<Net>, mut choice: ResMut<Choice>, mut asked: Local<f64>) {
    let now = time.elapsed_secs_f64();
    for (_, click) in q.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        let tx = net.sender();
        match *click {
            Click::Show(stars) => choice.stars = stars,
            Click::Tier(n) => choice.tier = Some(n),
            Click::Pick(tier, option) => {
                choice.tier = None;
                send_reducer(&mut net, |r| r.pick_talent_then(tier, option, reducer_report("talent", tx, 0)));
            }
            Click::Reset(cost) if now - *asked > CONFIRM_SECS || *asked == 0.0 => {
                *asked = now;
                net.push(NetEvent::Notice(format!("Clique de novo para refazer os talentos por {cost} ouro")));
            }
            Click::Reset(_) => {
                *asked = 0.0;
                send_reducer(&mut net, |r| r.reset_talents_then(reducer_report("talent_reset", tx, 0)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tab_opens_on_the_first_free_choice() {
        assert_eq!(shown_tier(None, 12, &[1]), 1);
        assert_eq!(shown_tier(None, 12, &[1, 2]), 2);
        assert_eq!(shown_tier(None, 60, &[1; 12]), 11);
        assert_eq!(shown_tier(Some(7), 12, &[1]), 7);
    }

    #[test]
    fn waiting_talents_are_counted_in_words() {
        assert!(waiting_line(0, 2).starts_with("Todos"));
        assert_eq!(waiting_line(0, 0), "O primeiro talento abre no nível 5");
        assert_eq!(waiting_line(1, 1), "1 talento para escolher");
        assert_eq!(waiting_line(3, 4), "3 talentos para escolher");
    }

    #[test]
    fn each_path_tells_the_next_bonus() {
        assert_eq!(path_line(tl::Path::Fury, &[]), "Com 3: +3% de dano em todos os golpes");
        assert_eq!(path_line(tl::Path::Fury, &[1; 4]), "+3% de dano em todos os golpes (6 talentos: 6%)");
        assert!(path_line(tl::Path::Craft, &[3; 9]).starts_with("Completo: "));
    }

    #[test]
    fn every_power_has_a_picture() {
        assert!(idlecore_core::powers::ALL.iter().all(|p| !power_art(*p).is_empty()));
    }
}
