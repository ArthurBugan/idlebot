use bevy::prelude::*;
use idlecore_core::housing::{self as hs, Layer, Piece};
use idlecore_core::land::Plot;

use super::{HouseBuild, HouseMap, Slot};
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::ui::theme;

#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    Take { slot: Slot, layer: Layer, kinds: usize },
    Swap { slot: Slot, kind: String, kinds: usize },
    Buy { plots: Vec<Plot>, price: u64, gold: u64 },
    Sell { plot: Plot, back: u64 },
}

impl Question {
    pub fn words(&self) -> (String, String, &'static str) {
        let stored = |n: usize| if n == 1 { "Ele guarda 1 tipo de item, que volta para a sua mochila.".to_string() } else { format!("Ele guarda {n} tipos de itens, que voltam para a sua mochila.") };
        match self {
            Question::Take { kinds, .. } => ("Remover este baú?".into(), stored(*kinds), "Remover"),
            Question::Swap { kinds, .. } => ("Trocar este baú por outro móvel?".into(), stored(*kinds), "Trocar"),
            Question::Buy { plots, price, gold } => {
                let head = if plots.len() == 1 { "Comprar este terreno?".to_string() } else { format!("Comprar {} terrenos?", plots.len()) };
                (head, format!("Custa {price} de ouro. Você tem {gold}."), "Comprar")
            }
            Question::Sell { back: 0, .. } => ("Vender este terreno?".into(), "Ele veio de graça com a sua casa, então não devolve ouro.".into(), "Vender"),
            Question::Sell { back, .. } => ("Vender este terreno?".into(), format!("Você recebe {back} de ouro, metade do que pagou."), "Vender"),
        }
    }

    fn send(self, net: &mut Net) {
        let tx = net.sender();
        match self {
            Question::Take { slot, layer, .. } => {
                use crate::net::gen::remove_block_reducer::remove_block;
                send_reducer(net, |r| r.remove_block_then(slot.0, slot.1, layer as u8, reducer_report("remove_block", tx, 0)));
            }
            Question::Swap { slot, kind, .. } => {
                use crate::net::gen::place_block_reducer::place_block;
                send_reducer(net, |r| r.place_block_then(slot.0, slot.1, kind, reducer_report("place_block", tx, 0)));
            }
            Question::Buy { plots, price, .. } => {
                use crate::net::gen::buy_land_reducer::buy_land;
                let (qs, rs) = plots.into_iter().unzip();
                send_reducer(net, |r| r.buy_land_then(qs, rs, price, reducer_report("buy_land", tx, 0)));
            }
            Question::Sell { plot, .. } => {
                use crate::net::gen::sell_land_reducer::sell_land;
                send_reducer(net, |r| r.sell_land_then(plot.0, plot.1, reducer_report("sell_land", tx, 0)));
            }
        }
    }
}

pub fn about_chest(map: &HouseMap, slot: Slot, layer: Layer, new: Option<(&Piece, u8)>, stored: impl Fn(Slot) -> usize) -> Option<Question> {
    if layer != Layer::Solid || map.get(slot, layer).is_none_or(|p| p.id != hs::CHEST) {
        return None;
    }
    let kinds = stored(slot);
    (kinds > 0).then(|| match new {
        Some((p, look)) => Question::Swap { slot, kind: hs::kind_of(p.id, look), kinds },
        None => Question::Take { slot, layer, kinds },
    })
}

#[derive(Resource, Default)]
pub struct Asking(pub Option<Question>);

#[derive(Component)]
pub struct AskRoot;

#[derive(Component, Clone, Copy, PartialEq)]
pub struct Answer(bool);

#[allow(clippy::too_many_arguments)]
pub fn answer(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pad: Res<crate::pad::Pad>,
    clicks: Query<(&Interaction, &Answer), Changed<Interaction>>,
    mut build: ResMut<HouseBuild>,
    mut ask: ResMut<Asking>,
    mut net: ResMut<Net>,
) {
    if ask.0.is_none() {
        return;
    }
    let picked = clicks.iter().find(|(i, _)| **i == Interaction::Pressed).map(|(_, a)| a.0);
    let button = pad.active && mouse.just_pressed(MouseButton::Left);
    let left = keys.just_pressed(KeyCode::Escape) || !build.active;
    let Some(yes) = picked.or(button.then_some(true)).or(left.then_some(false)) else { return };
    build.wait_release = true;
    let Some(q) = ask.0.take().filter(|_| yes) else { return };
    crate::audio::emit(crate::audio::Cue::UiConfirm, 0.3);
    q.send(&mut net);
}

pub fn draw_ask(mut commands: Commands, ask: Res<Asking>, pad: Res<crate::pad::Pad>, roots: Query<Entity, With<AskRoot>>, mut shown: Local<Option<Question>>) {
    if *shown == ask.0 {
        return;
    }
    shown.clone_from(&ask.0);
    for e in &roots {
        commands.entity(e).despawn();
    }
    let Some(q) = &ask.0 else { return };
    let (head, line, yes) = q.words();
    let danger = !matches!(q, Question::Buy { .. });
    commands
        .spawn((
            Name::new("house-ask"),
            AskRoot,
            Interaction::default(),
            Node { position_type: PositionType::Absolute, left: Val::ZERO, right: Val::ZERO, top: Val::ZERO, bottom: Val::ZERO, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
            GlobalZIndex(60),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: Val::Px(360.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(theme::SPACE_4),
                    padding: UiRect::all(Val::Px(theme::SPACE_5)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)),
                    ..default()
                },
                theme::vgrad(theme::SURFACE_TOP, theme::SURFACE_BOTTOM),
                BorderColor::all(theme::GOLD.with_alpha(0.6)),
                theme::drop_shadow(),
            ))
            .with_children(|c| {
                c.spawn(theme::text(head, theme::FONT_TITLE, theme::TEXT_TITLE));
                c.spawn(theme::text(line, theme::FONT_BODY, theme::TEXT_BODY));
                c.spawn(Node { column_gap: Val::Px(theme::SPACE_3), margin: UiRect::top(Val::Px(theme::SPACE_2)), ..default() }).with_children(|r| {
                    let kinds = [(false, "Cancelar", theme::ButtonKind::Secondary), (true, yes, if danger { theme::ButtonKind::Danger } else { theme::ButtonKind::Primary })];
                    for (is, label, kind) in kinds {
                        let label = if pad.active { crate::pad::fill(if is { "[{A}] " } else { "[{B}] " }, pad.brand) + label } else { label.to_string() };
                        r.spawn((Interaction::default(), Answer(is), Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), min_height: Val::Px(34.0), ..theme::button_node() }, theme::button_paint(kind, true), children![theme::button_label(label, kind, true)]));
                    }
                });
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_chest_with_items_asks_first() {
        let mut m = HouseMap::default();
        m.put((0, 0), hs::get(hs::CHEST).unwrap());
        m.put((1, 0), hs::get("table").unwrap());
        let table = hs::get("table").unwrap();
        assert_eq!(about_chest(&m, (0, 0), Layer::Solid, None, |_| 0), None);
        assert_eq!(about_chest(&m, (1, 0), Layer::Solid, None, |_| 9), None);
        assert_eq!(about_chest(&m, (0, 0), Layer::Floor, None, |_| 9), None);
        assert_eq!(about_chest(&m, (0, 0), Layer::Solid, None, |_| 3), Some(Question::Take { slot: (0, 0), layer: Layer::Solid, kinds: 3 }));
        assert_eq!(about_chest(&m, (0, 0), Layer::Solid, Some((table, 0)), |_| 1), Some(Question::Swap { slot: (0, 0), kind: "table".into(), kinds: 1 }));
    }

    #[test]
    fn every_question_is_drawn_and_goes_away_when_answered() {
        let mut app = App::new();
        app.init_resource::<Asking>().init_resource::<crate::pad::Pad>().add_systems(Update, draw_ask);
        for q in [
            Question::Take { slot: (0, 0), layer: Layer::Solid, kinds: 2 },
            Question::Swap { slot: (0, 0), kind: "table".into(), kinds: 1 },
            Question::Buy { plots: vec![(0, 0)], price: 40, gold: 100 },
            Question::Sell { plot: (0, 0), back: 20 },
        ] {
            app.world_mut().resource_mut::<Asking>().0 = Some(q);
            app.update();
            assert_eq!(app.world_mut().query::<&AskRoot>().iter(app.world()).count(), 1);
            assert_eq!(app.world_mut().query::<&Answer>().iter(app.world()).count(), 2);
        }
        app.world_mut().resource_mut::<Asking>().0 = None;
        app.update();
        assert_eq!(app.world_mut().query::<&AskRoot>().iter(app.world()).count(), 0);
    }

    #[test]
    fn questions_say_what_is_gained_and_lost() {
        assert!(Question::Take { slot: (0, 0), layer: Layer::Solid, kinds: 1 }.words().1.contains("1 tipo de item"));
        let buy = Question::Buy { plots: vec![(0, 0), (1, 0)], price: 97, gold: 100 }.words();
        assert!(buy.0.contains("2 terrenos") && buy.1.contains("97 de ouro"));
        assert!(Question::Sell { plot: (0, 0), back: 20 }.words().1.contains("20 de ouro"));
        assert!(Question::Sell { plot: (0, 0), back: 0 }.words().1.contains("não devolve"));
    }
}
