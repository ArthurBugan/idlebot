use bevy::prelude::*;
use idlecore_core::blueprints as bp;
use idlecore_core::collection::{Entry, Page, Seen, Set};
use idlecore_core::crafting as cr;
use idlecore_core::housing as hs;

use super::journal::button;
use super::{sets, QuestLog};
use crate::housing::art::{ArtKey, HouseArt};
use crate::inventory::ItemIcons;
use crate::net::forge::item_label;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::net::td::TdTextures;
use crate::ui::kit;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::ui::theme::{self, ButtonKind};

const ICON: f32 = 38.0;
const MOB_ZOOM: f32 = 1.6;

#[derive(Resource, Default)]
pub(super) struct BookView {
    set: usize,
}

#[derive(Component)]
pub(super) struct Side;

#[derive(Component)]
pub(super) struct Head;

#[derive(Component)]
pub(super) struct Grid;

#[derive(Component, Clone, Copy)]
pub(super) enum Click {
    Set(usize),
    Claim(usize),
}

pub(super) fn register(app: &mut App) {
    app.init_resource::<BookView>();
}

pub(super) fn spawn_tab(mut commands: Commands) {
    commands.spawn((Name::new("collection_tab"), TabContent(Tab::Collection), kit::tab_root())).with_children(|tab| {
        tab.spawn(kit::split_row()).with_children(|row| {
            row.spawn((Side, panel::scroll_area(), kit::side_pane(190.0), kit::pane_paint()));
            row.spawn((kit::pane_node(1.0), kit::pane_paint())).with_children(|c| {
                c.spawn((Head, Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_3 - 2.0), flex_shrink: 0.0, ..default() }));
                c.spawn((
                    Grid,
                    panel::scroll_area(),
                    Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_3 - 2.0), ..kit::scroll_list() },
                ));
            });
        });
    });
}

pub fn drops(kind: &str) -> String {
    cr::mob_drops(kind).iter().map(|d| item_label(d.item)).collect::<Vec<_>>().join(", ")
}

pub fn found_line(e: &Entry, seen: &Seen) -> String {
    let (count, elites) = e.tally_key().and_then(|k| seen.tallies.get(&k).copied()).unwrap_or_default();
    if e.is_boss() {
        return format!("Vencido {count} vez{} · {}", if count == 1 { "" } else { "es" }, e.info);
    }
    if let Some(kind) = e.mob() {
        return format!("Derrotados {count} ({elites} de elite) · {} · solta {}", e.info, drops(kind));
    }
    if let Some(b) = e.recipe().and_then(bp::get) {
        let parts: Vec<String> = b.inputs().iter().map(|(i, n)| format!("{n} {}", item_label(i))).collect();
        return format!("{} · nível {}", parts.join(", "), b.level());
    }
    match (e.item().is_some_and(idlecore_core::fishing::is_fish), count) {
        (_, 0) => e.info.clone(),
        (true, n) => format!("Pescados {n} · {}", e.info),
        (false, n) => format!("Colheitas {n} · {}", e.info),
    }
}

struct Art<'a> {
    items: Option<&'a ItemIcons>,
    mobs: Option<&'a TdTextures>,
    house: &'a mut HouseArt,
    images: &'a mut Assets<Image>,
}

impl Art<'_> {
    fn piece(&mut self, id: &str) -> Option<(ImageNode, Vec2)> {
        let p = hs::get(id)?;
        self.house.get(ArtKey::plain(p), self.images).map(|(i, s)| (ImageNode::new(i), s))
    }

    fn of(&mut self, e: &Entry) -> Option<(ImageNode, Vec2)> {
        if let Some(kind) = e.mob() {
            let a = self.mobs?.anims.by_kind.get(kind)?;
            let atlas = TextureAtlas { layout: a.idle.layout.clone(), index: a.idle.index(0, 0) };
            return Some((ImageNode::from_atlas_image(a.idle.image.clone(), atlas), Vec2::new(a.frame_w as f32, a.frame_px as f32)));
        }
        if let Some(id) = e.piece() {
            return self.piece(id);
        }
        let name = match e.recipe().and_then(bp::get) {
            Some(b) => b.recipe.name,
            None => match e.item() {
                Some(i) => i,
                None if e.key.contains("cave") => return self.piece(hs::CRYSTAL),
                None if e.key.contains("ruin") => return self.piece("pillar"),
                None => return self.piece(hs::OLD_CHEST),
            },
        };
        self.items?.by_item.get(name).map(|h| (ImageNode::new(h.clone()), Vec2::splat(1.0)))
    }
}

fn card(parent: &mut ChildSpawnerCommands, e: &Entry, seen: &Seen, art: &mut Art) {
    let known = seen.has(&e.key);
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_width: Val::Px(0.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(theme::SPACE_3 + 2.0),
                padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_3 - 2.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                ..default()
            },
            theme::card_paint(),
        ))
        .with_children(|c| {
            c.spawn((
                Node {
                    width: Val::Px(ICON + 6.0),
                    height: Val::Px(ICON + 6.0),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(if known { Color::srgba(0.0, 0.0, 0.0, 0.35) } else { Color::srgba(0.62, 0.52, 0.40, 0.28) }),
            ))
            .with_children(|slot| {
                if let Some((mut image, size)) = art.of(e) {
                    if !known {
                        image.color = Color::srgba(0.02, 0.01, 0.01, 0.92);
                    }
                    let size = size * (ICON / size.max_element().max(1.0));
                    let size = if size.max_element() < ICON { Vec2::splat(ICON) } else { size };
                    let size = if e.mob().is_some() { size * MOB_ZOOM } else { size };
                    slot.spawn((image, Node { width: Val::Px(size.x), height: Val::Px(size.y), flex_shrink: 0.0, ..default() }));
                }
            });
            c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_1), flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..default() }).with_children(|t| {
                let (name, line) = if known { (e.label.clone(), found_line(e, seen)) } else { ("???".to_string(), e.info.clone()) };
                t.spawn(theme::text(name, theme::FONT_BODY, if known { theme::TEXT_TITLE } else { theme::TEXT_MUTED }));
                t.spawn(theme::text(line, theme::FONT_CAPTION, if known { theme::TEXT_BODY } else { theme::TEXT_MUTED }));
            });
        });
}

fn side(parent: &mut ChildSpawnerCommands, at: usize, log: &QuestLog) {
    let all = sets();
    let pages = Page::ALL.len();
    for (title, range) in [("Páginas", 0..pages), ("Regiões", pages..all.len())] {
        parent.spawn(kit::title(title));
        for i in range {
            let (s, on) = (&all[i], i == at);
            let (have, need) = (log.seen.count(&s.entries), s.entries.len());
            parent
                .spawn((
                    Interaction::default(),
                    Click::Set(i),
                    Node {
                        flex_grow: 1.0,
                        flex_shrink: 0.0,
                        max_height: Val::Px(32.0),
                        min_height: Val::Px(20.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        padding: UiRect::horizontal(Val::Px(theme::SPACE_3)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM + 1.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(if on { panel::TAB_ACTIVE_BG } else { Color::srgba(0.0, 0.0, 0.0, 0.20) }),
                    BorderColor::all(if on { theme::GOLD } else { theme::CARD_BORDER }),
                ))
                .with_children(|r| {
                    r.spawn((
                        Node { position_type: PositionType::Absolute, left: Val::ZERO, bottom: Val::ZERO, height: Val::Px(2.0), width: Val::Percent(100.0 * have as f32 / need.max(1) as f32), ..default() },
                        BackgroundColor(if have == need { theme::GOOD } else { theme::GOLD }),
                    ));
                    r.spawn(theme::text(s.label.clone(), theme::FONT_LABEL, if on { panel::TAB_TEXT_HOT } else { theme::TEXT_BODY }));
                    r.spawn(theme::text(format!("{have}/{need}"), theme::FONT_CAPTION, if have == need { theme::GOOD } else { theme::TEXT_MUTED }));
                });
        }
    }
}

fn head(parent: &mut ChildSpawnerCommands, at: usize, log: &QuestLog) {
    let s = &sets()[at];
    let (have, need) = (log.seen.count(&s.entries), s.entries.len());
    parent.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), ..default() }).with_children(|r| {
        r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), flex_grow: 1.0, ..default() }).with_children(|t| {
            t.spawn(theme::text(format!("{} · {have} de {need}", s.label), theme::FONT_TITLE, theme::TEXT_TITLE));
            t.spawn(theme::text(format!("Bônus permanente ao completar: {}", s.perk.label()), theme::FONT_LABEL, theme::TEXT_GOLD));
        });
        if log.perks.contains(&s.id) {
            r.spawn(kit::pill("Bônus ativo", theme::GOOD));
        } else {
            button(r, "Receber bônus", ButtonKind::Primary, have == need, Click::Claim(at));
        }
    });
    parent.spawn(theme::bar_track(7.0)).with_child(theme::bar_fill(theme::GOLD_BRIGHT, Color::srgb(0.70, 0.46, 0.16), have as f32 / need.max(1) as f32));
}

type Shown = (usize, Seen, std::collections::HashSet<String>, [bool; 3]);

#[allow(clippy::too_many_arguments)]
pub(super) fn rebuild(
    mut commands: Commands,
    panel: Res<CommandPanel>,
    log: Res<QuestLog>,
    view: Res<BookView>,
    items: Option<Res<ItemIcons>>,
    mobs: Option<Res<TdTextures>>,
    mut house: ResMut<HouseArt>,
    mut images: ResMut<Assets<Image>>,
    side_q: Query<Entity, With<Side>>,
    head_q: Query<Entity, With<Head>>,
    mut grid: Query<(Entity, &mut ScrollPosition), With<Grid>>,
    mut shown: Local<Option<Shown>>,
) {
    if !panel.is_open(Tab::Collection) {
        *shown = None;
        return;
    }
    let mobs = mobs.filter(|m| m.ready);
    let ready = [items.is_some(), mobs.is_some(), house.sources.is_some()];
    if shown.as_ref().is_some_and(|s| s.0 == view.set && s.1 == log.seen && s.2 == log.perks && s.3 == ready) {
        return;
    }
    let (Ok(edge), Ok(top), Ok((list, mut scroll))) = (side_q.single(), head_q.single(), grid.single_mut()) else { return };
    if shown.as_ref().is_none_or(|s| s.0 != view.set) {
        scroll.y = 0.0;
    }
    *shown = Some((view.set, log.seen.clone(), log.perks.clone(), ready));
    commands.entity(edge).despawn_children().with_children(|c| side(c, view.set, &log));
    commands.entity(top).despawn_children();
    commands.entity(top).with_children(|h| head(h, view.set, &log));
    commands.entity(list).despawn_children();
    let mut art = Art { items: items.as_deref(), mobs: mobs.as_deref(), house: &mut house, images: &mut images };
    commands.entity(list).with_children(|g| {
        for pair in sets()[view.set].entries.chunks(2) {
            g.spawn(Node { column_gap: Val::Px(theme::SPACE_3 - 2.0), flex_shrink: 0.0, ..default() }).with_children(|row| {
                for e in pair {
                    card(row, e, &log.seen, &mut art);
                }
                if pair.len() == 1 {
                    row.spawn(Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() });
                }
            });
        }
    });
}

pub(super) fn clicks(q: Query<(&Interaction, &Click), Changed<Interaction>>, mut view: ResMut<BookView>, mut net: ResMut<Net>) {
    use crate::net::gen::claim_collection_reducer::claim_collection;
    for (i, c) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        match *c {
            Click::Set(n) => view.set = n,
            Click::Claim(n) => {
                let (tx, id) = (net.sender(), sets()[n].id.clone());
                send_reducer(&mut net, |r| r.claim_collection_then(id, reducer_report("claim_collection", tx, 0)));
            }
        }
        crate::audio::emit(crate::audio::Cue::UiConfirm, 0.25);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn found_entries_show_counts_and_drops() {
        let mut seen = Seen::default();
        seen.tallies.insert("kill:Slime".into(), (14, 2));
        seen.tallies.insert("fish:Carp".into(), (5, 0));
        let find = |p: Page, label: &str| p.entries().into_iter().find(|e| e.label == label).unwrap();
        let slime = found_line(&find(Page::Monsters, "Gosma verde"), &seen);
        assert!(slime.starts_with("Derrotados 14 (2 de elite)") && slime.contains("solta Gosma"), "{slime}");
        assert!(found_line(&find(Page::Fish, "Carpa"), &seen).starts_with("Pescados 5"));
        assert!(found_line(&find(Page::Recipes, "Corda"), &seen).starts_with("3 Fibra"));
        let old_fish = found_line(&find(Page::Fish, "Atum"), &seen);
        assert!(!old_fish.contains("Pescados"));
    }

    #[test]
    fn every_page_and_region_has_a_set() {
        assert_eq!(sets().len(), Page::ALL.len() + idlecore_core::landmarks::REGIONS.len());
    }
}
