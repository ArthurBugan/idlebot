use bevy::prelude::*;
use crate::ui::theme;
use idlecore_core::crafting as cr;

use crate::inventory::Inventory;

pub struct OnboardingPlugin;

impl Plugin for OnboardingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Onboarding>()
            .add_systems(Startup, spawn_hint)
            .add_systems(Update, update_hint);
    }
}

#[derive(Resource, Default)]
pub struct Onboarding {
    progress: usize,
}

impl Onboarding {
    pub fn done(&self) -> bool {
        self.progress >= STEPS.len()
    }
}

#[derive(Component)]
struct HintText;

pub struct Have {
    pub fiber: u64,
    pub rope: u64,
    pub workbench: u64,
    pub weapon: bool,
    pub pickaxe: bool,
    pub armor: bool,
}

impl Have {
    pub fn from_inventory(inv: &Inventory) -> Self {
        let c = |k: &str| inv.counts.get(k).copied().unwrap_or(0);
        let bases = || inv.gear.values();
        Self {
            fiber: c(cr::FIBER),
            rope: c(cr::ROPE),
            workbench: c(cr::WORKBENCH),
            weapon: bases().any(|g| g.slot == 0),
            pickaxe: bases().any(|g| g.base.contains("Pickaxe")),
            armor: bases().any(|g| g.slot != 0 && g.slot != 2),
        }
    }
}

pub const STEPS: &[&str] = &[
    "Colete 3 fibras: ache capim fora da vila e aperte [T] perto dele",
    "Coletar materiais faz você descobrir receitas. Descubra a Corda e faça uma [G]",
    "Pegue gravetos sacudindo árvores com [T]; descubra e faça uma Espada de madeira [G]",
    "Junte gravetos e pedrinhas (pedras com [T]) até descobrir a Bancada [G]",
    "Clique na Bancada no inventário [I] para colocá-la no chão",
    "Continue coletando para descobrir a Picareta de madeira [G]",
    "Derrote inimigos, junte couro e faça uma armadura de couro",
];

fn step_done(i: usize, h: &Have) -> bool {
    match i {
        0 => h.fiber >= 3 || h.rope > 0 || h.weapon,
        1 => h.rope > 0 || h.weapon,
        2 => h.weapon,
        3 => h.workbench > 0 || h.pickaxe,
        4 => h.workbench == 0 || h.pickaxe,
        5 => h.pickaxe,
        6 => h.armor,
        _ => true,
    }
}

pub fn advance(progress: usize, h: &Have) -> usize {
    let first_open = (0..STEPS.len()).find(|&i| !step_done(i, h)).unwrap_or(STEPS.len());
    let mut p = progress.max(first_open);
    while p < STEPS.len() && step_done(p, h) {
        p += 1;
    }
    p
}

#[derive(Component)]
struct HintCard;

#[derive(Component)]
struct HintStep;

fn spawn_hint(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    commands
        .spawn((
            Name::new("onboarding-hint"),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|wrap| {
            wrap.spawn((
                HintCard,
                Node {
                    max_width: Val::Px(if crate::touch::is_touch_device() { 440.0 } else { 540.0 }),
                    margin: UiRect::right(Val::Px(if crate::touch::is_touch_device() { 18.0 } else { 0.0 })),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(theme::SPACE_4),
                    padding: UiRect::new(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_5), Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_3)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)),
                    ..default()
                },
                theme::vgrad(Color::srgba(0.15, 0.105, 0.08, 0.93), Color::srgba(0.08, 0.055, 0.045, 0.93)),
                BorderColor { top: theme::GOLD.with_alpha(0.8), left: theme::GOLD.with_alpha(0.5), right: theme::GOLD.with_alpha(0.5), bottom: theme::GOLD.with_alpha(0.35) },
                Outline::new(Val::Px(1.0), Val::ZERO, Color::srgba(0.0, 0.0, 0.0, 0.6)),
                BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.4), Val::Px(0.0), Val::Px(4.0), Val::Px(0.0), Val::Px(12.0)),
                Visibility::Hidden,
            ))
            .with_children(|card| {
                card.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(3.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM + 2.0)),
                        ..default()
                    },
                    theme::vgrad(Color::srgb(0.62, 0.44, 0.18), Color::srgb(0.38, 0.25, 0.09)),
                    BorderColor::all(theme::GOLD_BRIGHT.with_alpha(0.7)),
                ))
                .with_child((
                    HintStep,
                    TextLayout::new(Justify::Left, bevy::text::LineBreak::NoWrap),
                    Text::new(""),
                    TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_LABEL.into(), ..default() },
                    TextColor(Color::srgb(1.0, 0.96, 0.86)),
                    theme::shadow(),
                ));
                card.spawn((
                    HintText,
                    Text::new(""),
                    TextFont { font: FontSource::Handle(font), font_size: 14.0.into(), ..default() },
                    TextColor(theme::TEXT_TITLE),
                    theme::shadow(),
                ));
            });
    });
}

fn update_hint(
    view: Res<crate::status_hud::HudView>,
    inv: Res<Inventory>,
    log: Res<crate::quests::QuestLog>,
    mut state: ResMut<Onboarding>,
    mut card: Query<&mut Visibility, With<HintCard>>,
    mut q: Query<&mut Text, (With<HintText>, Without<HintStep>)>,
    mut step_q: Query<&mut Text, (With<HintStep>, Without<HintText>)>,
    plates: Query<&Node, Or<(With<crate::boss_hud::BossBar>, With<crate::event_hud::EventPlate>)>>,
    party: Query<(), (With<crate::party_hud::PartyFrame>, With<Children>)>,
) {
    let (Ok(mut vis), Ok(mut text), Ok(mut step_text)) = (card.single_mut(), q.single_mut(), step_q.single_mut()) else { return };
    let plate = plates.iter().any(|n| n.display != Display::None);
    if !view.hud() || !crate::status_hud::tip_fits(crate::touch::is_touch_device(), plate, !party.is_empty()) {
        vis.set_if_neq(Visibility::Hidden);
        return;
    }
    let h = Have::from_inventory(&inv);
    state.progress = if log.past_tips() { STEPS.len() } else { advance(state.progress, &h) };
    match STEPS.get(state.progress) {
        Some(step) => {
            let step = crate::settings::hint(step);
            if text.0 != step {
                text.0 = step;
            }
            let label = format!("Dica {}/{}", state.progress + 1, STEPS.len());
            if step_text.0 != label {
                step_text.0 = label;
            }
            vis.set_if_neq(Visibility::Inherited);
        }
        None => {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn have() -> Have {
        Have { fiber: 0, rope: 0, workbench: 0, weapon: false, pickaxe: false, armor: false }
    }

    #[test]
    fn walks_the_early_progression() {
        let mut h = have();
        assert_eq!(advance(0, &h), 0);
        h.fiber = 3;
        assert_eq!(advance(0, &h), 1);
        h.fiber = 0;
        h.rope = 1;
        assert_eq!(advance(1, &h), 2);
        h.rope = 0;
        h.weapon = true;
        assert_eq!(advance(2, &h), 3);
        h.workbench = 1;
        assert_eq!(advance(3, &h), 4);
        h.workbench = 0;
        assert_eq!(advance(4, &h), 5);
        h.pickaxe = true;
        assert_eq!(advance(5, &h), 6);
        h.armor = true;
        assert_eq!(advance(6, &h), STEPS.len());
    }

    #[test]
    fn placed_bench_does_not_rewind_to_crafting_it() {
        let h = Have { weapon: true, ..have() };
        assert_eq!(advance(0, &h), 3);
        assert_eq!(advance(4, &h), 5);
    }
}
