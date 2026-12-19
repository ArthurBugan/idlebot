use bevy::prelude::*;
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
    "Colete 3 fibras: chegue perto do capim e aperte [E]",
    "Abra o crafting com [G] e faça uma Corda",
    "Pegue gravetos sacudindo árvores com [E] e faça um Porrete [G]",
    "Junte gravetos, pedrinhas (pedras com [E]) e faça uma Bancada [G]",
    "Clique na Bancada no inventário [I] para colocá-la no chão",
    "Perto da bancada, faça uma Picareta de madeira [G]",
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

fn spawn_hint(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = asset_server.load("fonts/FiraSans-Bold.ttf");
    commands.spawn((
        Name::new("onboarding-hint"),
        HintText,
        Text::new(""),
        TextFont { font: FontSource::Handle(font), font_size: 15.0.into(), ..default() },
        TextColor(Color::srgb(1.0, 0.93, 0.62)),
        TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, 1.0) },
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(14.0),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-240.0)),
            width: Val::Px(480.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        TextLayout::justify(Justify::Center),
        Visibility::Hidden,
    ));
}

fn update_hint(
    inv: Res<Inventory>,
    net: Option<Res<crate::net::plugin::Net>>,
    mut state: ResMut<Onboarding>,
    mut q: Query<(&mut Text, &mut Visibility), With<HintText>>,
) {
    let Ok((mut text, mut vis)) = q.single_mut() else { return };
    if net.as_ref().is_none_or(|n| n.address.is_none()) {
        *vis = Visibility::Hidden;
        return;
    }
    let h = Have::from_inventory(&inv);
    state.progress = advance(state.progress, &h);
    match STEPS.get(state.progress) {
        Some(step) => {
            let label = format!("Dica {}/{}: {step}", state.progress + 1, STEPS.len());
            if text.0 != label {
                text.0 = label;
            }
            *vis = Visibility::Inherited;
        }
        None => *vis = Visibility::Hidden,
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
