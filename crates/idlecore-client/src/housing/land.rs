use bevy::prelude::*;
use idlecore_core::grid::TILE_SIZE;
use idlecore_core::land::{self as ld, Hold, Plot, Refusal};
use idlecore_core::slots::{slot_center, slot_tile, SLOT_SIZE};

use super::ask::{Asking, Question};
use super::build::HouseStatus;
use super::ground::Here;
use super::label::Pointed;
use super::{slot_of, HouseBuild, HouseMap};
use crate::net::plugin::Net;
use crate::player::PlayerTransform;
use crate::ui::{kit, theme};

pub const LAND_HINT: &str = "Clique ou arraste para escolher terrenos e [R] para comprar. Botão direito vende um terreno vazio. [Q] e [E] trocam a aba.";
const LINE: f32 = 0.35;
const MARK_Z: f32 = -34_000.0;
const REFRESH: f32 = 0.25;

#[derive(Resource, Default)]
pub struct LandPick {
    pub chosen: Vec<Plot>,
    hover: Option<Plot>,
    verdict: Option<Result<u64, Refusal>>,
    last: Option<Plot>,
    gold: u64,
}

impl LandPick {
    fn drop_all(&mut self) {
        if !self.chosen.is_empty() || self.hover.is_some() {
            *self = LandPick { gold: self.gold, ..default() };
        }
    }
}

pub fn verdict(here: &Here, me: (f64, f64), chosen: &[Plot], plot: Plot, gold: u64) -> Result<u64, Refusal> {
    let owned = here.map.own_plots();
    let mut want: Vec<Plot> = chosen.iter().copied().filter(|p| *p != plot).collect();
    let before = ld::total(owned.len(), want.len());
    want.push(plot);
    ld::purchase(here, me, &owned, &want, gold).map(|all| all - before)
}

fn lines(map: &HouseMap, plot: Plot, verdict: Result<u64, Refusal>, named: impl Fn(&str) -> String) -> Vec<String> {
    match (map.lots.get(&plot), verdict) {
        (Some(l), _) if map.hold(&l.owner) == Hold::Mine => {
            let back = ld::resale(l.paid);
            vec!["Seu terreno".into(), if back > 0 { format!("Vazio, vende por {back} de ouro") } else { "Veio de graça com a casa".into() }]
        }
        (Some(l), _) if map.hold(&l.owner) == Hold::Party => vec![format!("Terreno de {}", named(&l.owner)), "Seu grupo: você pode construir".into()],
        (Some(l), _) => vec![format!("Terreno de {}", named(&l.owner))],
        (None, Ok(price)) => vec!["Terreno livre".into(), format!("{price} de ouro")],
        (None, Err(no)) => vec!["Terreno livre".into(), no.text()],
    }
}

#[allow(clippy::too_many_arguments)]
pub fn land_cursor(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    aim: super::build::Aim,
    me: Res<PlayerTransform>,
    map: Res<HouseMap>,
    net: Res<Net>,
    clicks: Query<(&Interaction, &LandClick), Changed<Interaction>>,
    (mut build, mut pick, mut ask, mut pointed): (ResMut<HouseBuild>, ResMut<LandPick>, ResMut<Asking>, ResMut<Pointed>),
    mut status: Query<(&mut Text, &mut TextColor), With<HouseStatus>>,
    mut wait: Local<f32>,
    mut seen: Local<Option<(Plot, u64, usize)>>,
) {
    if !build.active || !build.land {
        pick.drop_all();
        return;
    }
    if ask.0.is_some() {
        return;
    }
    let here = crate::floating_origin::local_to_server(me.translation.truncate());
    let guard = net.conn.lock().unwrap();
    let ground = Here { map: &map, conn: guard.as_ref() };
    let gold = ground.gold();
    if pick.gold != gold {
        pick.gold = gold;
    }
    if pick.chosen.iter().any(|p| map.lots.contains_key(p)) {
        pick.chosen.retain(|p| !map.lots.contains_key(p));
    }
    let owned = map.own_plots();
    let pressed = |want: LandClick| clicks.iter().any(|(i, c)| *i == Interaction::Pressed && *c == want);
    if pressed(LandClick::Clear) {
        pick.chosen.clear();
    }
    if (keys.just_pressed(KeyCode::KeyR) || pressed(LandClick::Buy)) && !pick.chosen.is_empty() {
        ask.0 = Some(Question::Buy { plots: pick.chosen.clone(), price: ld::total(owned.len(), pick.chosen.len()), gold });
        return;
    }
    if build.wait_release {
        build.wait_release = mouse.pressed(MouseButton::Left) || mouse.pressed(MouseButton::Right);
        return;
    }
    let Some(cursor) = aim.world() else {
        if pick.hover.is_some() {
            pick.hover = None;
        }
        pick.last = None;
        return;
    };
    let slot = slot_of(cursor);
    let plot = slot_tile(slot.0, slot.1);
    *wait -= time.delta_secs();
    let key = (plot, map.version, pick.chosen.len());
    if *seen != Some(key) || *wait <= 0.0 || pick.verdict.is_none() {
        *seen = Some(key);
        *wait = REFRESH;
        let now = Some(verdict(&ground, here, &pick.chosen, plot, gold));
        if pick.verdict != now || pick.hover != Some(plot) {
            pick.verdict = now;
            pick.hover = Some(plot);
        }
    }
    let say = pick.verdict.unwrap_or(Err(Refusal::Far));
    let text = lines(&map, plot, say, |a| guard.as_ref().map_or_else(|| a.to_string(), |c| crate::social::name_of(c, a)));
    if let Ok((mut t, mut color)) = status.single_mut() {
        t.set_if_neq(Text(text.join(" · ")));
        color.set_if_neq(TextColor(if say.is_ok() || map.lots.get(&plot).is_some_and(|l| map.hold(&l.owner).shared()) { theme::GOOD } else { theme::BAD }));
    }
    pointed.point(text, time.elapsed_secs());
    let (left, right) = (mouse.pressed(MouseButton::Left), mouse.pressed(MouseButton::Right));
    if !left && !right {
        pick.last = None;
        return;
    }
    if pick.last == Some(plot) {
        return;
    }
    let first = pick.last.is_none();
    pick.last = Some(plot);
    let chosen = pick.chosen.contains(&plot);
    if chosen && (right || first) {
        pick.chosen.retain(|p| *p != plot);
        crate::audio::emit(crate::audio::Cue::UiClick, 0.25);
    } else if left && !chosen && say.is_ok() {
        pick.chosen.push(plot);
        crate::audio::emit(crate::audio::Cue::UiConfirm, 0.25);
    } else if right && first && owned.contains(&plot) {
        match ld::sale(&owned, plot, map.built_on(plot)) {
            Ok(()) => ask.0 = Some(Question::Sell { plot, back: ld::resale(map.lots[&plot].paid) }),
            Err(no) => refuse(&net, no),
        }
    } else if first && !chosen {
        if owned.contains(&plot) {
            return;
        }
        refuse(&net, say.err().unwrap_or(Refusal::Taken));
    }
}

fn refuse(net: &Net, no: Refusal) {
    crate::audio::emit(crate::audio::Cue::UiError, 0.3);
    let _ = net.sender().send(crate::net::plugin::NetEvent::Notice(no.text()));
}

#[derive(Component)]
pub struct LandMark;

fn corner(plot: Plot) -> Vec2 {
    Vec2::from(slot_center(plot.0 * 4, plot.1 * 4)) - SLOT_SIZE * 0.5
}

pub fn edges(plot: Plot, same: impl Fn(Plot) -> bool) -> Vec<(Vec2, Vec2)> {
    let half = TILE_SIZE * 0.5;
    let (long, wide) = (Vec2::new(TILE_SIZE, LINE), Vec2::new(LINE, TILE_SIZE));
    let inset = half - LINE * 0.5;
    [((0, 1), Vec2::new(half, half + inset), long), ((0, -1), Vec2::new(half, half - inset), long), ((1, 0), Vec2::new(half + inset, half), wide), ((-1, 0), Vec2::new(half - inset, half), wide)]
        .into_iter()
        .filter(|(d, ..)| !same((plot.0 + d.0, plot.1 + d.1)))
        .map(|(_, at, size)| (at, size))
        .collect()
}

fn paint(hold: Hold) -> Color {
    match hold {
        Hold::Mine => theme::GOLD_BRIGHT,
        Hold::Party => Color::srgb(0.45, 0.75, 1.0),
        Hold::Other => Color::srgb(0.95, 0.42, 0.34),
    }
}

type Drawn = (u64, (i32, i32), bool, Vec<Plot>, Option<(Plot, bool)>);

pub fn draw_land(mut commands: Commands, build: Res<HouseBuild>, map: Res<HouseMap>, pick: Res<LandPick>, marks: Query<Entity, With<LandMark>>, mut drawn: Local<Option<Drawn>>) {
    let hover = pick.hover.filter(|p| !map.lots.contains_key(p)).map(|p| (p, pick.verdict.is_some_and(|v| v.is_ok())));
    let want = build.active.then(|| (map.version, idlecore_core::grid::render_origin(), build.land, pick.chosen.clone(), hover));
    if *drawn == want {
        return;
    }
    for e in &marks {
        commands.entity(e).despawn();
    }
    *drawn = want;
    if !build.active {
        return;
    }
    let mut mark = |at: Vec2, size: Vec2, color: Color, z: f32| {
        commands.spawn((Name::new("land-mark"), LandMark, Sprite::from_color(color, size), Transform::from_translation(at.extend(MARK_Z + z))));
    };
    let whole = Vec2::splat(TILE_SIZE);
    for (plot, lot) in &map.lots {
        let color = paint(map.hold(&lot.owner));
        for (at, size) in edges(*plot, |n| map.lots.get(&n).is_some_and(|o| o.owner == lot.owner)) {
            mark(corner(*plot) + at, size, color.with_alpha(if build.land { 0.95 } else { 0.6 }), 1.0);
        }
        if build.land {
            mark(corner(*plot) + whole * 0.5, whole, color.with_alpha(0.12), 0.0);
        }
    }
    let picked = pick.chosen.iter().map(|p| (*p, theme::GOOD, 0.35)).chain(hover.filter(|h| !pick.chosen.contains(&h.0)).map(|(p, ok)| (p, if ok { theme::GOOD } else { theme::BAD }, 0.22)));
    for (plot, color, fill) in picked {
        mark(corner(plot) + whole * 0.5, whole, color.with_alpha(fill), 2.0);
        for (at, size) in edges(plot, |_| false) {
            mark(corner(plot) + at, size, color.with_alpha(0.9), 3.0);
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum LandClick {
    Buy,
    Clear,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    owned: usize,
    chosen: usize,
    gold: u64,
}

pub fn face(map: &HouseMap, pick: &LandPick) -> Face {
    Face { owned: map.own_plots().len(), chosen: pick.chosen.len(), gold: pick.gold }
}

pub fn panel(b: &mut ChildSpawnerCommands, f: &Face) {
    b.spawn(Node { column_gap: Val::Px(theme::SPACE_3), flex_shrink: 0.0, ..default() }).with_children(|r| {
        kit::fact(r, "Seus terrenos", format!("{} de {}", f.owned, ld::MAX_PLOTS), theme::TEXT_TITLE);
        kit::fact(r, "Seu ouro", f.gold.to_string(), theme::TEXT_GOLD);
    });
    if f.chosen > 0 {
        let cost = ld::total(f.owned, f.chosen);
        let what = if f.chosen == 1 { "1 terreno".to_string() } else { format!("{} terrenos", f.chosen) };
        b.spawn((LandClick::Buy, Interaction::default(), Node { min_height: Val::Px(36.0), flex_shrink: 0.0, ..theme::button_node() }, theme::button_paint(theme::ButtonKind::Primary, true), children![theme::button_label(format!("Comprar {what} · {cost} ouro"), theme::ButtonKind::Primary, true)]));
        b.spawn((LandClick::Clear, Interaction::default(), Node { min_height: Val::Px(28.0), flex_shrink: 0.0, ..theme::button_node() }, theme::button_paint(theme::ButtonKind::Secondary, true), children![theme::button_label("Limpar escolha", theme::ButtonKind::Secondary, true)]));
    }
    let left = ld::MAX_PLOTS.saturating_sub(f.owned + f.chosen);
    let next = if left == 0 { "Você chegou ao limite.".to_string() } else { format!("O próximo custa {} de ouro.", ld::price(f.owned + f.chosen)) };
    b.spawn((theme::card_node(), theme::card_paint())).with_children(|c| {
        c.spawn(theme::text("Escolha no chão", theme::FONT_HEADING, theme::TEXT_TITLE));
        c.spawn(theme::text(format!("Cada terreno tem 4 por 4 espaços. {next}"), theme::FONT_BODY, theme::TEXT_BODY));
        c.spawn(theme::text("O preço sobe a cada terreno seu. Só você e o seu grupo constroem nele.", theme::FONT_LABEL, theme::TEXT_MUTED));
    });
    b.spawn((theme::card_node(), theme::card_paint())).with_children(|c| {
        for (color, line) in [(paint(Hold::Mine), "Seu"), (paint(Hold::Party), "Do seu grupo"), (paint(Hold::Other), "De outro jogador")] {
            c.spawn(Node { column_gap: Val::Px(theme::SPACE_3), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn((Node { width: Val::Px(14.0), height: Val::Px(14.0), border: UiRect::all(Val::Px(2.0)), ..default() }, BorderColor::all(color), BackgroundColor(color.with_alpha(0.15))));
                r.spawn(theme::text(line, theme::FONT_LABEL, theme::TEXT_BODY));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> HouseMap {
        let mut m = HouseMap { me: "ana".into(), ..default() };
        m.friends.insert("bia".into());
        m.lots.insert((0, 0), super::super::Lot { owner: "ana".into(), paid: 40 });
        m.lots.insert((1, 0), super::super::Lot { owner: "ana".into(), paid: 0 });
        m.lots.insert((5, 0), super::super::Lot { owner: "bia".into(), paid: 40 });
        m.lots.insert((9, 0), super::super::Lot { owner: "caio".into(), paid: 40 });
        m
    }

    #[test]
    fn pointing_at_land_tells_price_and_owner() {
        let m = map();
        let say = |p, v| lines(&m, p, v, |a| a.to_uppercase()).join(" ");
        assert!(say((0, 0), Err(Refusal::Mine)).contains("vende por 20"));
        assert!(say((1, 0), Err(Refusal::Mine)).contains("de graça"));
        assert!(say((5, 0), Err(Refusal::Taken)).contains("BIA"));
        assert_eq!(say((9, 0), Err(Refusal::Taken)), "Terreno de CAIO");
        assert!(say((2, 0), Ok(70)).contains("70 de ouro"));
        assert!(say((2, 0), Err(Refusal::Water)).contains("água"));
    }

    #[test]
    fn a_border_is_drawn_only_where_the_owner_changes() {
        assert_eq!(edges((0, 0), |_| false).len(), 4);
        assert_eq!(edges((0, 0), |n| n == (1, 0)).len(), 3);
        for (at, size) in edges((0, 0), |_| false) {
            assert!(at.x - size.x * 0.5 >= -0.01 && at.x + size.x * 0.5 <= TILE_SIZE + 0.01);
            assert!(at.y - size.y * 0.5 >= -0.01 && at.y + size.y * 0.5 <= TILE_SIZE + 0.01);
        }
    }

    #[test]
    fn the_land_panel_is_drawn_and_sells_only_what_was_chosen() {
        for (chosen, buttons) in [(0, 0), (1, 2), (3, 2)] {
            let mut app = App::new();
            app.add_systems(Startup, move |mut commands: Commands| {
                commands.spawn(Node::default()).with_children(|b| panel(b, &Face { owned: 1, chosen, gold: 500 }));
            });
            app.update();
            assert_eq!(app.world_mut().query::<&LandClick>().iter(app.world()).count(), buttons);
        }
    }

    #[test]
    fn only_my_own_pieces_raise_my_price() {
        let m = map();
        let mut mine = m.own_plots();
        mine.sort_unstable();
        assert_eq!(mine, vec![(0, 0), (1, 0)]);
        assert_eq!(face(&m, &LandPick { chosen: vec![(2, 0)], gold: 7, ..default() }), Face { owned: 2, chosen: 1, gold: 7 });
    }
}
