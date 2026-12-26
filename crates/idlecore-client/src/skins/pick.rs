use bevy::prelude::*;
use idlecore_core::social::{self as so, HEROES};

use super::portrait;
use crate::audio::{emit, Cue};
use crate::market_ui::button_with;
use crate::net::gen::change_hero_reducer::change_hero;
use crate::net::gen::choose_hero_reducer::choose_hero;
use crate::net::gen::PlayerTableAccess;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::settings::PhysicalKeys;
use crate::social::TextEntry;
use crate::ui::theme::{self, ButtonKind};
use crate::ui::{kit, panel};

const WAIT_SECS: f32 = 3.0;
const CARD: f32 = 112.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mine {
    pub hero: usize,
    pub chosen: bool,
    pub gold: u64,
    pub new: bool,
}

#[derive(Resource, Default, Debug)]
pub struct HeroPick {
    pub open: bool,
    choice: usize,
    mine: Mine,
    wait: f32,
    offered: Option<String>,
}

#[derive(Component)]
pub struct PickRoot;

#[derive(Component)]
struct HeroCard(usize);

#[derive(Component)]
struct Foot;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Btn {
    Confirm,
    Leave,
}

impl HeroPick {
    pub fn show(&mut self) {
        self.open = true;
        self.choice = self.mine.hero;
        self.wait = 0.0;
    }

    fn step(&mut self, by: i32) {
        self.choice = (self.choice as i32 + by).rem_euclid(HEROES.len() as i32) as usize;
    }

    fn may_leave(&self) -> bool {
        self.mine.chosen || !self.mine.new
    }

    fn refusal(&self) -> Option<String> {
        so::hero_refusal(HEROES[self.choice], HEROES[self.mine.hero], self.mine.chosen, self.mine.gold)
    }

    fn settle(&mut self, now: Mine) {
        let done = self.wait > 0.0 && now.chosen && now.hero == self.choice;
        self.mine = now;
        if done {
            self.open = false;
            self.wait = 0.0;
        }
    }

    fn label(&self) -> String {
        if self.wait > 0.0 {
            "Um instante...".into()
        } else if self.mine.chosen {
            format!("Trocar por {} de ouro", so::HERO_PRICE)
        } else {
            format!("Escolher {}", HEROES[self.choice])
        }
    }

    fn note(&self) -> String {
        if !self.mine.chosen {
            return format!("A primeira escolha é grátis. Depois, cada troca custa {} de ouro.", so::HERO_PRICE);
        }
        self.refusal().unwrap_or_else(|| format!("Você tem {} de ouro.", self.mine.gold))
    }
}

fn offers_itself() -> bool {
    !crate::stream::on() && (std::env::var("IDLEBOT_AUTOLOGIN").is_err() || std::env::var("IDLEBOT_PICK").is_ok())
}

pub fn register(app: &mut App) {
    app.init_resource::<HeroPick>().add_systems(Update, (read, keys, clicks, draw, paint).chain()).add_systems(PostUpdate, hold);
}

fn hold(pick: Res<HeroPick>, mut entry: ResMut<TextEntry>) {
    if entry.held != pick.open {
        entry.held = pick.open;
    }
}

fn read(time: Res<Time<Real>>, net: Res<Net>, mut pick: ResMut<HeroPick>, mut tick: Local<f32>) {
    let Some(me) = net.address.clone() else {
        if pick.open || pick.offered.is_some() {
            *pick = HeroPick::default();
        }
        return;
    };
    if pick.wait > 0.0 {
        pick.wait = (pick.wait - time.delta_secs()).max(0.0);
    }
    *tick -= time.delta_secs();
    if *tick > 0.0 {
        return;
    }
    *tick = 0.2;
    let row = net.conn.lock().unwrap().as_ref().and_then(|c| c.db.player().address().find(&me));
    let Some(row) = row else { return };
    let hero = so::hero_of(&me, &row.avatar);
    let now = Mine { hero: HEROES.iter().position(|h| *h == hero).unwrap_or(0), chosen: row.hero_set, gold: row.gold, new: row.total_xp == 0 };
    if pick.mine != now {
        pick.settle(now);
    }
    if pick.offered.as_ref() != Some(&me) {
        pick.offered = Some(me);
        if !row.hero_set && offers_itself() {
            pick.show();
        }
    }
}

fn confirm(pick: &mut HeroPick, net: &mut Net) {
    if pick.wait > 0.0 || pick.refusal().is_some() {
        emit(Cue::UiError, 0.3);
        return;
    }
    pick.wait = WAIT_SECS;
    let (hero, tx) = (HEROES[pick.choice].to_string(), net.sender());
    if pick.mine.chosen {
        send_reducer(net, |r| r.change_hero_then(hero, reducer_report("choose_hero", tx, 0)));
    } else {
        send_reducer(net, |r| r.choose_hero_then(hero, reducer_report("choose_hero", tx, 0)));
    }
    emit(Cue::UiConfirm, 0.4);
}

fn leave(pick: &mut HeroPick) {
    if pick.may_leave() {
        pick.open = false;
        emit(Cue::UiClose, 0.4);
    }
}

fn keys(real: Res<PhysicalKeys>, pad: Res<crate::pad::Pad>, mut pick: ResMut<HeroPick>, mut net: ResMut<Net>, entry: Res<TextEntry>) {
    if !pick.open || !entry.held {
        return;
    }
    let real = &real.0;
    let by = i32::from(real.any_just_pressed([KeyCode::ArrowRight, KeyCode::KeyD])) - i32::from(real.any_just_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]));
    if by != 0 {
        pick.step(by);
        emit(Cue::UiClick, 0.3);
    }
    let digits = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5];
    if let Some(i) = digits.iter().position(|d| real.just_pressed(*d)) {
        pick.choice = i;
        emit(Cue::UiClick, 0.3);
    }
    if real.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        confirm(&mut pick, &mut net);
    } else if real.just_pressed(KeyCode::Escape) || pad.back {
        leave(&mut pick);
    }
}

#[allow(clippy::type_complexity)]
fn clicks(cards: Query<(&Interaction, &HeroCard), Changed<Interaction>>, buttons: Query<(&Interaction, &Btn), Changed<Interaction>>, mut pick: ResMut<HeroPick>, mut net: ResMut<Net>) {
    for (_, card) in cards.iter().filter(|c| *c.0 == Interaction::Pressed) {
        pick.choice = card.0;
        emit(Cue::UiClick, 0.3);
    }
    for (_, b) in buttons.iter().filter(|b| *b.0 == Interaction::Pressed) {
        match b {
            Btn::Confirm => confirm(&mut pick, &mut net),
            Btn::Leave => leave(&mut pick),
        }
    }
}

fn build(commands: &mut Commands, first: bool) {
    commands
        .spawn((
            Name::new("hero-pick"),
            PickRoot,
            crate::plugins::camera::WheelBlocker,
            Interaction::default(),
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
            BackgroundColor(Color::srgba(0.03, 0.02, 0.05, 0.72)),
            GlobalZIndex(39),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    max_width: Val::Percent(96.0),
                    row_gap: Val::Px(theme::SPACE_4),
                    padding: UiRect::axes(Val::Px(26.0), Val::Px(20.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(panel::FRAME_RADIUS)),
                    ..default()
                },
                theme::surface(),
            ))
            .with_children(|c| {
                c.spawn(theme::inner_rim(4.0, panel::FRAME_RADIUS - 4.0));
                c.spawn(theme::text(if first { "Quem é você nesta história?" } else { "Trocar de personagem" }, 22.0, theme::GOLD_BRIGHT));
                c.spawn(Node { flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, column_gap: Val::Px(theme::SPACE_3), row_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|r| {
                    for (i, hero) in HEROES.iter().enumerate() {
                        r.spawn((
                            HeroCard(i),
                            Interaction::default(),
                            Node {
                                width: Val::Px(CARD),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(theme::SPACE_2),
                                padding: UiRect::all(Val::Px(theme::SPACE_3)),
                                border: UiRect::all(Val::Px(2.0)),
                                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            BorderColor::all(Color::NONE),
                        ))
                        .with_children(|k| {
                            k.spawn(kit::well(90.0)).with_children(|w| portrait::spawn(w, Some(hero.to_string()), 116.0));
                            k.spawn(theme::text(*hero, theme::FONT_TITLE, theme::TEXT_TITLE));
                        });
                    }
                });
                c.spawn((Foot, Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(theme::SPACE_3), ..default() }));
            });
        });
}

type Shown = (String, String, bool, bool);

fn draw(mut commands: Commands, pick: Res<HeroPick>, roots: Query<Entity, With<PickRoot>>, foot: Query<Entity, With<Foot>>, mut last: Local<Option<Shown>>) {
    if !pick.open {
        *last = None;
        for e in &roots {
            commands.entity(e).despawn();
        }
        return;
    }
    if roots.is_empty() {
        build(&mut commands, !pick.mine.chosen);
        *last = None;
        return;
    }
    let ready = pick.wait <= 0.0 && pick.refusal().is_none();
    let now = Some((pick.label(), pick.note(), ready, pick.may_leave()));
    let Ok(foot) = foot.single() else { return };
    if *last == now {
        return;
    }
    commands.entity(foot).despawn_children().with_children(|f| {
        f.spawn(theme::text(pick.note(), theme::FONT_LABEL, if ready { theme::TEXT_BODY } else { theme::TEXT_GOLD }));
        f.spawn(Node { column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|r| {
            if pick.may_leave() {
                r.spawn(button_with(theme::button_node(), if pick.mine.chosen { "Cancelar" } else { "Decidir depois" }, Btn::Leave, ButtonKind::Secondary, true));
            }
            r.spawn(button_with(theme::button_node(), &pick.label(), Btn::Confirm, ButtonKind::Primary, ready));
        });
    });
    *last = now;
}

fn paint(pick: Res<HeroPick>, mut cards: Query<(&HeroCard, &Interaction, &mut BackgroundColor, &mut BorderColor)>) {
    for (card, touch, mut back, mut edge) in &mut cards {
        let (fill, line) = match (card.0 == pick.choice, *touch) {
            (true, _) => (theme::GOLD.with_alpha(0.22), theme::GOLD_BRIGHT),
            (_, Interaction::None) => (theme::CARD_BOTTOM, theme::CARD_BORDER),
            _ => (theme::CARD_TOP, theme::GOLD.with_alpha(0.6)),
        };
        back.set_if_neq(BackgroundColor(fill));
        edge.set_if_neq(BorderColor::all(line));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mine(chosen: bool, gold: u64, new: bool) -> Mine {
        Mine { hero: 1, chosen, gold, new }
    }

    #[test]
    fn a_new_account_must_choose_and_an_old_one_may_wait() {
        let mut p = HeroPick { mine: mine(false, 0, true), ..default() };
        p.show();
        leave(&mut p);
        assert!(p.open && p.choice == 1 && p.refusal().is_none());
        p.mine.new = false;
        leave(&mut p);
        assert!(!p.open);
    }

    #[test]
    fn a_change_needs_gold_and_another_hero() {
        let mut p = HeroPick { mine: mine(true, so::HERO_PRICE, false), ..default() };
        p.show();
        assert!(p.refusal().is_some());
        p.step(1);
        assert!(p.refusal().is_none() && p.label().contains("500"));
        p.mine.gold -= 1;
        assert!(p.refusal().is_some() && p.may_leave());
    }

    #[test]
    fn the_arrows_go_around_every_hero() {
        let mut p = HeroPick::default();
        p.step(-1);
        assert_eq!(p.choice, HEROES.len() - 1);
        p.step(1);
        assert_eq!(p.choice, 0);
    }

    #[test]
    fn the_window_closes_only_when_the_server_agrees() {
        let mut p = HeroPick { mine: mine(false, 0, true), ..default() };
        p.show();
        p.step(1);
        p.wait = WAIT_SECS;
        p.settle(mine(false, 9, true));
        assert!(p.open);
        p.settle(Mine { hero: 2, ..mine(true, 9, true) });
        assert!(!p.open);
    }
}
