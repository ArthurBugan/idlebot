use bevy::asset::{LoadState, UntypedAssetLoadFailedEvent};
use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use crate::art::{HOUSE_PNG, ITEMS_PNG, WORLD_PNG};
use crate::net::plugin::{Net, NetEvent};
use crate::ui::theme::{self, ButtonKind};

const ESSENTIAL: [(&str, &str); 5] = [
    ("models/cf/UI/Scene.png", "tela de entrada"),
    ("models/cf/UI/Logo.png", "logotipo"),
    (WORLD_PNG, "mundo"),
    (ITEMS_PNG, "itens"),
    (HOUSE_PNG, "casas"),
];
pub const QUIET_SECS: f32 = 0.3;
pub const SKIP_SECS: f32 = 10.0;
pub const LIMIT_SECS: f32 = 30.0;
const BAR: f32 = 280.0;
const MAX_STEP: f32 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Loading { slow: bool },
    Broken,
    Open,
}

pub fn stage(total: usize, ready: usize, broken: usize, secs: f32, skipped: bool) -> Stage {
    if skipped || ready >= total || secs >= LIMIT_SECS {
        Stage::Open
    } else if broken > 0 {
        Stage::Broken
    } else {
        Stage::Loading { slow: secs >= SKIP_SECS }
    }
}

pub fn line(stage: Stage, broken: &[&str]) -> String {
    match stage {
        Stage::Broken => format!("Não deu para carregar: {}. Confira a conexão e tente de novo", broken.join(", ")),
        Stage::Loading { slow: true } => "Está demorando mais que o normal...".to_string(),
        _ => "Carregando...".to_string(),
    }
}

#[derive(Resource, Default)]
struct Loading {
    files: Vec<(&'static str, &'static str, Handle<Image>)>,
    secs: f32,
    skipped: bool,
}

#[derive(Component)]
struct Page;

#[derive(Component)]
struct Card;

#[derive(Component)]
struct Fill;

#[derive(Component)]
struct Line;

#[derive(Component, Clone, Copy, PartialEq)]
enum Press {
    Again,
    Skip,
}

pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Loading>().add_systems(Startup, open).add_systems(Update, (press, follow).chain()).add_systems(Update, tell_failures);
    }
}

fn open(mut commands: Commands, assets: Res<AssetServer>, mut loading: ResMut<Loading>) {
    loading.files = ESSENTIAL.iter().map(|(path, label)| (*path, *label, assets.load(*path))).collect();
    commands
        .spawn((
            Name::new("loading-page"),
            Page,
            Interaction::default(),
            FocusPolicy::Block,
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgb(0.07, 0.06, 0.12)),
            GlobalZIndex(9_000),
        ))
        .with_children(|root| {
            root.spawn((
                Card,
                Visibility::Hidden,
                Node { max_width: Val::Percent(90.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(theme::SPACE_4), ..default() },
            ))
            .with_children(|card| {
                card.spawn((Line, theme::text("Carregando...", theme::FONT_HEADING, theme::TEXT_TITLE), TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary)));
                card.spawn((
                    Node { width: Val::Px(BAR), height: Val::Px(12.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(6.0)), overflow: Overflow::clip(), ..default() },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                    BorderColor::all(theme::GOLD.with_alpha(0.7)),
                ))
                .with_child((Fill, Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(theme::GOLD_BRIGHT)));
                card.spawn(Node { column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|r| {
                    for (label, kind, press) in [("Tentar de novo", ButtonKind::Primary, Press::Again), ("Continuar assim mesmo", ButtonKind::Secondary, Press::Skip)] {
                        r.spawn((press, Interaction::default(), Node { display: Display::None, ..theme::button_node() }, theme::button_paint(kind, true), children![theme::button_label(label, kind, true)]));
                    }
                });
            });
        });
}

fn press(q: Query<(&Interaction, &Press), Changed<Interaction>>, assets: Res<AssetServer>, mut loading: ResMut<Loading>) {
    for (_, press) in q.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        match press {
            Press::Skip => loading.skipped = true,
            Press::Again => {
                loading.secs = 0.0;
                for (path, _, handle) in &loading.files {
                    if matches!(assets.load_state(handle), LoadState::Failed(_)) {
                        assets.reload(*path);
                    }
                }
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn follow(
    mut commands: Commands,
    time: Res<Time<Real>>,
    assets: Res<AssetServer>,
    mut loading: ResMut<Loading>,
    page: Query<Entity, With<Page>>,
    mut card: Query<&mut Visibility, With<Card>>,
    mut nodes: ParamSet<(Query<&mut Node, With<Fill>>, Query<(&Press, &mut Node)>)>,
    mut text: Query<&mut Text, With<Line>>,
) {
    let Ok(page) = page.single() else { return };
    loading.secs += time.delta_secs().min(MAX_STEP);
    let states: Vec<LoadState> = loading.files.iter().map(|(_, _, h)| assets.load_state(h)).collect();
    let ready = states.iter().filter(|s| matches!(s, LoadState::Loaded)).count();
    let broken: Vec<&str> = loading.files.iter().zip(&states).filter(|(_, s)| matches!(s, LoadState::Failed(_))).map(|(f, _)| f.1).collect();
    let now = stage(states.len(), ready, broken.len(), loading.secs, loading.skipped);
    if now == Stage::Open {
        commands.entity(page).despawn();
        return;
    }
    if loading.secs >= QUIET_SECS || now == Stage::Broken {
        card.iter_mut().for_each(|mut v| { v.set_if_neq(Visibility::Inherited); });
    }
    let width = Val::Percent(100.0 * ready as f32 / states.len().max(1) as f32);
    for mut n in &mut nodes.p0() {
        if n.width != width {
            n.width = width;
        }
    }
    for (press, mut n) in &mut nodes.p1() {
        let on = now == Stage::Broken || (now == Stage::Loading { slow: true } && *press == Press::Skip);
        let want = if on { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    }
    text.iter_mut().for_each(|mut t| { t.set_if_neq(Text(line(now, &broken))); });
}

fn tell_failures(mut failed: MessageReader<UntypedAssetLoadFailedEvent>, net: Res<Net>, mut told: Local<bool>, mut seen: Local<bevy::platform::collections::HashSet<String>>) {
    for f in failed.read() {
        if !seen.insert(f.path.to_string()) {
            continue;
        }
        error!("asset failed: {} ({})", f.path, f.error);
        if !*told && !ESSENTIAL.iter().any(|(p, _)| f.path.path() == std::path::Path::new(p)) {
            *told = true;
            net.push(NetEvent::Notice("Uma imagem ou som do jogo não carregou. Recarregue o jogo se algo faltar na tela".to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_opens_as_soon_as_everything_is_ready() {
        assert_eq!(stage(5, 4, 0, 1.0, false), Stage::Loading { slow: false });
        assert_eq!(stage(5, 5, 0, 0.0, false), Stage::Open);
        assert_eq!(stage(0, 0, 0, 0.0, false), Stage::Open);
    }

    #[test]
    fn it_never_waits_forever() {
        assert_eq!(stage(5, 4, 0, SKIP_SECS, false), Stage::Loading { slow: true });
        assert_eq!(stage(5, 0, 0, LIMIT_SECS, false), Stage::Open);
        assert_eq!(stage(5, 0, 2, LIMIT_SECS, false), Stage::Open);
        assert_eq!(stage(5, 0, 0, 0.0, true), Stage::Open);
    }

    #[test]
    fn a_broken_file_is_named_and_can_be_skipped() {
        let s = stage(5, 4, 1, 1.0, false);
        assert_eq!(s, Stage::Broken);
        assert!(line(s, &["itens"]).contains("itens"));
        assert_eq!(stage(5, 4, 1, 1.0, true), Stage::Open);
    }

    #[test]
    fn every_essential_file_is_in_the_game_folder() {
        for (path, label) in ESSENTIAL {
            assert!(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(path).exists(), "{path}");
            assert!(!label.is_empty());
        }
    }
}
