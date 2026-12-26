use idlecore_core::world_object::{OBJ_ANVIL, OBJ_FURNACE, OBJ_GRASS, OBJ_LOG, OBJ_ROCK, OBJ_TREE};
use idlecore_core::combat_event::{detail_actor, detail_is_crit, pickup_player, CombatEventKind};
use std::f32::consts::{FRAC_PI_2, PI};

use idlecore_core::action_combat::Shape as AreaShape;
use idlecore_core::glow::GlowTier;
use idlecore_core::skills::{Kind, Skill};

use super::sim::{Blend, EmitterSpec, Layer, Shape};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    HitSpark,
    CritBurst,
    Gore([f32; 3]),
    Hurt,
    MobDeath([f32; 3]),
    Dodge,
    RunDust,
    WoodChips,
    LeafBurst,
    LeafFall,
    RockChips,
    GrassBits,
    Splash,
    BigSplash,
    ForgeSparks,
    CraftPuff,
    LevelUp,
    Travel,
    Skill(SkillFx),
    Embers,
    FurnaceGlow,
    BossAura,
    LootTwinkle,
    UpgradeSuccess(GlowTier),
    UpgradeFail,
    GlowMote(GlowTier, [f32; 3]),
    SwingShimmer([f32; 3]),
    WindGlint,
    Blast,
    Firework([f32; 3]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillFx {
    Slash,
    Surge,
    Nova,
    Dash,
    Heal,
    Volley,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Spark,
    Crit,
    Gore,
    Hurt,
    Death,
    Dodge,
    Pickup,
    Wind,
    Blast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Mob,
    Player,
    Spot,
}

pub fn cues_for_event(kind: &str, detail: &str) -> Vec<Cue> {
    match CombatEventKind::parse(kind) {
        Some(CombatEventKind::PlayerHit) if detail_is_crit(detail) => vec![Cue::Crit, Cue::Gore],
        Some(CombatEventKind::PlayerHit) => vec![Cue::Spark, Cue::Gore],
        Some(CombatEventKind::PlayerHurt) => vec![Cue::Hurt],
        Some(CombatEventKind::PlayerDodge) => vec![Cue::Dodge],
        Some(CombatEventKind::MobFell) => vec![Cue::Death],
        Some(CombatEventKind::Pickup) => vec![Cue::Pickup],
        Some(CombatEventKind::MobWind) => vec![Cue::Wind],
        Some(CombatEventKind::Bomb | CombatEventKind::Splash) => vec![Cue::Blast],
        _ => Vec::new(),
    }
}

pub fn cue_target(cue: Cue) -> Target {
    match cue {
        Cue::Spark | Cue::Crit | Cue::Gore | Cue::Death | Cue::Wind => Target::Mob,
        Cue::Hurt | Cue::Dodge | Cue::Pickup => Target::Player,
        Cue::Blast => Target::Spot,
    }
}

pub fn effect_for_cue(cue: Cue, ichor: [f32; 3]) -> Effect {
    match cue {
        Cue::Spark => Effect::HitSpark,
        Cue::Crit => Effect::CritBurst,
        Cue::Gore => Effect::Gore(ichor),
        Cue::Hurt => Effect::Hurt,
        Cue::Death => Effect::MobDeath(ichor),
        Cue::Dodge => Effect::Dodge,
        Cue::Pickup => Effect::LootTwinkle,
        Cue::Wind => Effect::WindGlint,
        Cue::Blast => Effect::Blast,
    }
}

pub fn event_player(kind: &str, detail: &str) -> Option<String> {
    match CombatEventKind::parse(kind) {
        Some(CombatEventKind::Pickup) => pickup_player(detail).map(str::to_string),
        _ => detail_actor(detail).map(str::to_string),
    }
}

pub fn ichor_for_mob(kind: &str) -> [f32; 3] {
    let k = kind.to_ascii_lowercase();
    if k.contains("golden") {
        [1.0, 0.82, 0.25]
    } else if ["goblin", "wolf", "boar", "hippo", "crow", "pirate"].iter().any(|b| k.contains(b)) {
        [0.72, 0.08, 0.10]
    } else if k.contains("venom") {
        [0.62, 0.22, 0.85]
    } else if k.contains("spike") {
        [0.62, 0.60, 0.58]
    } else if k.contains("myconid") {
        [0.86, 0.78, 0.55]
    } else if k.contains("black") {
        [0.22, 0.18, 0.28]
    } else if k.contains("pink") {
        [1.0, 0.52, 0.78]
    } else if k.contains("purple") || k.contains("pupple") {
        [0.66, 0.36, 0.95]
    } else if k.contains("blue") {
        [0.35, 0.62, 1.0]
    } else {
        [0.45, 0.88, 0.38]
    }
}

pub fn skill_fx(skill: &Skill, ranged: bool) -> SkillFx {
    if skill.heal_pct > 0 {
        SkillFx::Heal
    } else if skill.dash {
        SkillFx::Dash
    } else if ranged {
        SkillFx::Volley
    } else if matches!(skill.shape, AreaShape::Circle | AreaShape::Ring) {
        SkillFx::Nova
    } else if skill.kind == Kind::Special {
        SkillFx::Surge
    } else {
        SkillFx::Slash
    }
}

pub fn object_hit_effect(kind: &str) -> Option<Effect> {
    match kind {
        OBJ_TREE | OBJ_LOG => Some(Effect::WoodChips),
        OBJ_ROCK => Some(Effect::RockChips),
        OBJ_GRASS => Some(Effect::GrassBits),
        OBJ_ANVIL | OBJ_FURNACE => Some(Effect::ForgeSparks),
        _ => None,
    }
}

pub fn station_effect(kind: &str) -> Effect {
    match kind {
        "Anvil" | "Furnace" => Effect::ForgeSparks,
        _ => Effect::CraftPuff,
    }
}

fn rgba(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

const UP: f32 = FRAC_PI_2;
const DOWN: f32 = -FRAC_PI_2;
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const GOLD: [f32; 3] = [1.0, 0.82, 0.3];
const DUST: [f32; 3] = [0.78, 0.68, 0.52];

fn streaks(n: (u16, u16), speed: (f32, f32), c0: [f32; 3], c1: [f32; 3]) -> EmitterSpec {
    EmitterSpec {
        burst: n,
        life: (0.12, 0.26),
        speed,
        spread: PI,
        drag: 6.0,
        size: (0.22, 0.05),
        color: (rgba(c0, 1.0), rgba(c1, 0.0)),
        blend: Blend::Add,
        shape: Shape::Streak,
        ..Default::default()
    }
}

fn flash(size: f32, life: f32, c: [f32; 3], a: f32) -> EmitterSpec {
    EmitterSpec {
        burst: (1, 1),
        life: (life, life),
        speed: (0.0, 0.0),
        size: (size, size * 0.35),
        color: (rgba(c, a), rgba(c, 0.0)),
        blend: Blend::Add,
        shape: Shape::Soft,
        ..Default::default()
    }
}

fn droplets(n: (u16, u16), c: [f32; 3], speed: (f32, f32), size: f32) -> EmitterSpec {
    EmitterSpec {
        burst: n,
        life: (0.35, 0.65),
        speed,
        angle: UP,
        spread: 1.25,
        gravity: 18.0,
        drag: 0.6,
        size: (size, size * 0.7),
        color: (rgba(c, 1.0), rgba(mix(c, [0.0; 3], 0.35), 0.0)),
        ..Default::default()
    }
}

fn puff(n: (u16, u16), c: [f32; 3], a: f32, size: (f32, f32), life: (f32, f32)) -> EmitterSpec {
    EmitterSpec {
        burst: n,
        life,
        speed: (0.4, 1.4),
        angle: UP,
        spread: 1.1,
        radius: 0.35,
        drag: 2.0,
        size,
        color: (rgba(c, a), rgba(c, 0.0)),
        fade_in: 0.15,
        shape: Shape::Soft,
        ..Default::default()
    }
}

fn ground_ring(n: (u16, u16), c: [f32; 3], a: f32, speed: (f32, f32), blend: Blend) -> EmitterSpec {
    EmitterSpec {
        burst: n,
        life: (0.35, 0.6),
        speed,
        spread: PI,
        squash: 0.45,
        drag: 5.0,
        size: (0.45, 1.1),
        color: (rgba(c, a), rgba(c, 0.0)),
        blend,
        layer: Layer::Ground,
        shape: Shape::Soft,
        ..Default::default()
    }
}

fn leaf(n: (u16, u16), c: [f32; 3], radius: f32, lift: f32) -> EmitterSpec {
    EmitterSpec {
        burst: n,
        life: (1.4, 2.4),
        speed: (0.3, 1.6),
        angle: DOWN,
        spread: 1.4,
        radius,
        lift,
        gravity: 0.9,
        drag: 1.4,
        size: (0.26, 0.2),
        color: (rgba(c, 1.0), rgba(mix(c, [0.4, 0.3, 0.1], 0.5), 0.0)),
        fade_in: 0.08,
        ..Default::default()
    }
}

pub const FX_SCALE: f32 = 1.5;

pub fn scaled(spec: EmitterSpec, k: f32) -> EmitterSpec {
    EmitterSpec {
        speed: (spec.speed.0 * k, spec.speed.1 * k),
        radius: spec.radius * k,
        gravity: spec.gravity * k,
        size: (spec.size.0 * k, spec.size.1 * k),
        ..spec
    }
}

fn solid(spec: EmitterSpec, c: [f32; 3], n: (u16, u16)) -> EmitterSpec {
    EmitterSpec { burst: n, blend: Blend::Alpha, shape: Shape::Pixel, color: (rgba(c, 1.0), rgba(c, 0.0)), ..spec }
}

pub fn recipe(effect: Effect) -> Vec<EmitterSpec> {
    let k = if matches!(effect, Effect::GlowMote(..)) { 1.0 } else { FX_SCALE };
    base_recipe(effect).into_iter().map(|s| scaled(s, k)).collect()
}

fn base_recipe(effect: Effect) -> Vec<EmitterSpec> {
    match effect {
        Effect::HitSpark => vec![streaks((6, 9), (6.0, 11.0), [1.0, 0.95, 0.75], [1.0, 0.55, 0.2]), flash(1.5, 0.1, [1.0, 0.9, 0.6], 0.85)],
        Effect::CritBurst => vec![
            solid(EmitterSpec { life: (0.25, 0.45), speed: (4.0, 7.0), spread: PI, drag: 4.0, size: (0.3, 0.12), ..Default::default() }, [1.0, 0.62, 0.1], (8, 10)),
            streaks((14, 18), (9.0, 16.0), [1.0, 0.98, 0.8], [1.0, 0.45, 0.1]),
            flash(2.6, 0.14, [1.0, 0.85, 0.4], 1.0),
            EmitterSpec { burst: (10, 12), life: (0.3, 0.5), speed: (3.0, 5.0), drag: 4.0, size: (0.3, 0.1), color: (rgba(GOLD, 1.0), rgba(WHITE, 0.0)), blend: Blend::Add, ..Default::default() },
        ],
        Effect::Gore(c) => vec![
            droplets((6, 10), c, (2.5, 5.5), 0.28),
            puff((2, 3), mix(c, WHITE, 0.2), 0.45, (0.5, 1.1), (0.25, 0.4)),
        ],
        Effect::Hurt => vec![droplets((5, 8), [0.85, 0.1, 0.1], (2.0, 4.5), 0.26), flash(1.8, 0.12, [1.0, 0.2, 0.15], 0.6)],
        Effect::MobDeath(c) => vec![
            droplets((12, 16), c, (3.0, 7.0), 0.32),
            puff((6, 8), [0.72, 0.72, 0.72], 0.45, (0.8, 1.9), (0.6, 1.0)),
            EmitterSpec { burst: (8, 10), life: (0.5, 0.9), speed: (1.0, 2.5), angle: UP, spread: 1.0, radius: 0.6, drag: 1.5, size: (0.3, 0.05), color: (rgba([1.0, 0.95, 0.7], 1.0), rgba(GOLD, 0.0)), blend: Blend::Add, ..Default::default() },
        ],
        Effect::Dodge => vec![
            ground_ring((10, 14), DUST, 0.5, (2.5, 4.5), Blend::Alpha),
            EmitterSpec { burst: (5, 7), life: (0.15, 0.3), speed: (3.0, 6.0), spread: PI, lift: 1.4, radius: 0.8, drag: 6.0, size: (0.25, 0.05), color: (rgba([0.85, 0.95, 1.0], 0.9), rgba(WHITE, 0.0)), blend: Blend::Add, shape: Shape::Streak, ..Default::default() },
        ],
        Effect::RunDust => vec![EmitterSpec {
            burst: (2, 3),
            life: (0.3, 0.5),
            speed: (0.4, 1.2),
            angle: UP,
            spread: 1.4,
            radius: 0.25,
            squash: 0.5,
            drag: 3.0,
            size: (0.35, 0.85),
            color: (rgba(DUST, 0.4), rgba(DUST, 0.0)),
            layer: Layer::Ground,
            shape: Shape::Soft,
            ..Default::default()
        }],
        Effect::WoodChips => vec![
            droplets((6, 10), [0.62, 0.42, 0.22], (3.0, 6.0), 0.24),
            droplets((3, 5), [0.86, 0.72, 0.48], (2.5, 5.0), 0.18),
            leaf((2, 4), [0.36, 0.66, 0.26], 1.2, 2.6),
        ],
        Effect::LeafBurst => vec![leaf((14, 20), [0.36, 0.66, 0.26], 1.8, 3.2), leaf((6, 9), [0.62, 0.74, 0.28], 1.8, 3.2)],
        Effect::LeafFall => vec![leaf((1, 1), [0.40, 0.70, 0.30], 1.3, 0.0)],
        Effect::RockChips => vec![
            droplets((6, 10), [0.55, 0.55, 0.58], (3.0, 6.5), 0.24),
            puff((2, 3), [0.7, 0.68, 0.64], 0.4, (0.5, 1.2), (0.3, 0.5)),
            streaks((3, 5), (5.0, 9.0), [1.0, 0.95, 0.8], [1.0, 0.7, 0.3]),
        ],
        Effect::GrassBits => vec![droplets((4, 6), [0.45, 0.78, 0.35], (2.0, 4.0), 0.2)],
        Effect::Splash => vec![
            droplets((8, 12), [0.75, 0.9, 1.0], (2.5, 4.5), 0.2),
            ground_ring((1, 1), [0.9, 0.97, 1.0], 0.55, (0.0, 0.0), Blend::Alpha),
        ],
        Effect::BigSplash => vec![
            droplets((16, 22), [0.78, 0.92, 1.0], (3.5, 6.5), 0.24),
            ground_ring((3, 4), [0.9, 0.97, 1.0], 0.5, (0.5, 1.5), Blend::Alpha),
        ],
        Effect::ForgeSparks => vec![
            EmitterSpec { burst: (14, 20), life: (0.3, 0.7), speed: (5.0, 10.0), angle: UP, spread: 1.2, lift: 0.8, gravity: 14.0, drag: 1.5, size: (0.24, 0.06), color: (rgba([1.0, 0.92, 0.6], 1.0), rgba([1.0, 0.35, 0.05], 0.0)), blend: Blend::Add, shape: Shape::Streak, ..Default::default() },
            EmitterSpec { lift: 0.8, ..flash(2.0, 0.15, [1.0, 0.6, 0.2], 0.8) },
        ],
        Effect::CraftPuff => vec![
            puff((4, 6), [0.95, 0.92, 0.85], 0.4, (0.5, 1.2), (0.4, 0.6)),
            EmitterSpec { burst: (6, 8), life: (0.4, 0.7), speed: (1.0, 2.5), angle: UP, spread: 1.2, radius: 0.6, lift: 1.4, drag: 2.0, size: (0.26, 0.04), color: (rgba(GOLD, 1.0), rgba(WHITE, 0.0)), blend: Blend::Add, ..Default::default() },
        ],
        Effect::LevelUp => vec![
            EmitterSpec { burst: (36, 44), life: (0.8, 1.5), speed: (2.0, 5.5), angle: UP, spread: 0.22, radius: 1.5, squash: 0.5, drag: 0.7, size: (0.34, 0.08), color: (rgba(GOLD, 1.0), rgba(WHITE, 0.0)), fade_in: 0.05, blend: Blend::Add, ..Default::default() },
            solid(EmitterSpec { life: (0.7, 1.3), speed: (2.0, 5.0), angle: UP, spread: 0.22, radius: 1.4, squash: 0.5, drag: 0.7, size: (0.3, 0.12), ..Default::default() }, [1.0, 0.72, 0.12], (14, 18)),
            ground_ring((6, 8), GOLD, 0.7, (3.0, 5.0), Blend::Add),
            EmitterSpec { lift: 1.6, ..streaks((16, 20), (8.0, 13.0), [1.0, 1.0, 0.85], GOLD) },
            EmitterSpec { lift: 1.6, ..flash(4.5, 0.3, [1.0, 0.9, 0.5], 0.8) },
        ],
        Effect::Travel => vec![
            EmitterSpec { burst: (34, 42), life: (0.6, 1.2), speed: (3.0, 8.0), angle: UP, spread: 0.12, radius: 1.5, squash: 0.45, drag: 0.6, size: (0.34, 0.05), color: (rgba([0.75, 0.95, 1.0], 1.0), rgba([0.35, 0.7, 1.0], 0.0)), blend: Blend::Add, ..Default::default() },
            solid(EmitterSpec { life: (0.6, 1.1), speed: (2.5, 6.0), angle: UP, spread: 0.14, radius: 1.3, squash: 0.45, drag: 0.6, size: (0.28, 0.1), ..Default::default() }, [0.25, 0.62, 0.95], (12, 16)),
            ground_ring((8, 10), [0.5, 0.85, 1.0], 0.8, (2.5, 4.5), Blend::Add),
            EmitterSpec { lift: 1.6, ..flash(5.0, 0.4, [0.7, 0.92, 1.0], 0.9) },
        ],
        Effect::Skill(fx) => skill_recipe(fx),
        Effect::Embers => vec![
            EmitterSpec { rate: 7.0, life: (0.8, 1.6), speed: (0.8, 1.9), angle: UP, spread: 0.45, radius: 0.35, lift: 0.5, gravity: -0.6, drag: 0.4, size: (0.2, 0.06), color: (rgba([1.0, 0.8, 0.35], 1.0), rgba([1.0, 0.3, 0.08], 0.0)), fade_in: 0.1, blend: Blend::Add, ..Default::default() },
            EmitterSpec { rate: 1.6, life: (1.6, 2.6), speed: (0.5, 1.0), angle: UP, spread: 0.25, radius: 0.2, lift: 1.3, drag: 0.3, size: (0.6, 2.0), color: (rgba([0.55, 0.55, 0.58], 0.24), rgba([0.7, 0.7, 0.72], 0.0)), fade_in: 0.2, shape: Shape::Soft, ..Default::default() },
        ],
        Effect::FurnaceGlow => vec![EmitterSpec { rate: 2.5, life: (0.5, 1.0), speed: (1.0, 2.2), angle: UP, spread: 0.5, radius: 0.4, lift: 1.4, gravity: -0.4, drag: 0.5, size: (0.18, 0.05), color: (rgba([1.0, 0.75, 0.3], 1.0), rgba([1.0, 0.3, 0.05], 0.0)), blend: Blend::Add, ..Default::default() }],
        Effect::BossAura => vec![
            EmitterSpec { rate: 16.0, life: (0.8, 1.4), speed: (0.8, 1.8), angle: UP, spread: 0.3, radius: 3.0, squash: 0.45, drag: 0.4, size: (0.55, 0.1), color: (rgba([0.78, 0.4, 1.0], 0.8), rgba([1.0, 0.5, 0.8], 0.0)), fade_in: 0.15, blend: Blend::Add, shape: Shape::Soft, follow: true, ..Default::default() },
            EmitterSpec { rate: 6.0, life: (0.5, 0.9), speed: (0.5, 1.2), angle: UP, spread: 0.6, radius: 2.6, squash: 0.45, lift: 1.0, drag: 0.5, size: (0.24, 0.05), color: (rgba(WHITE, 1.0), rgba([0.8, 0.5, 1.0], 0.0)), blend: Blend::Add, follow: true, ..Default::default() },
        ],
        Effect::LootTwinkle => vec![
            EmitterSpec { burst: (8, 12), life: (0.4, 0.8), speed: (0.6, 1.8), spread: PI, radius: 0.8, lift: 1.4, drag: 2.0, size: (0.3, 0.02), color: (rgba(WHITE, 1.0), rgba(GOLD, 0.0)), blend: Blend::Add, ..Default::default() },
            solid(EmitterSpec { life: (0.3, 0.6), speed: (0.8, 2.0), spread: PI, radius: 0.6, lift: 1.4, drag: 2.0, size: (0.26, 0.1), ..Default::default() }, [1.0, 0.78, 0.2], (5, 7)),
            EmitterSpec { lift: 1.4, ..flash(1.6, 0.2, GOLD, 0.6) },
        ],
        Effect::UpgradeSuccess(tier) => {
            let c = if tier == GlowTier::None { [0.7, 0.55, 1.0] } else { tier.color() };
            vec![
                EmitterSpec { burst: (40, 50), life: (0.7, 1.3), speed: (2.0, 6.0), angle: UP, spread: 0.35, radius: 1.4, squash: 0.5, drag: 0.8, size: (0.36, 0.06), color: (rgba(mix(c, WHITE, 0.4), 1.0), rgba(c, 0.0)), blend: Blend::Add, ..Default::default() },
                ground_ring((8, 10), c, 0.8, (3.5, 6.0), Blend::Add),
                solid(EmitterSpec { life: (0.7, 1.2), speed: (2.0, 5.0), angle: UP, spread: 0.3, radius: 1.3, squash: 0.5, drag: 0.8, size: (0.3, 0.1), ..Default::default() }, if tier == GlowTier::None { [0.55, 0.3, 0.95] } else { tier.deep_color() }, (14, 18)),
                EmitterSpec { lift: 1.6, ..streaks((18, 24), (9.0, 15.0), mix(c, WHITE, 0.6), c) },
                EmitterSpec { lift: 1.6, ..flash(5.0, 0.35, mix(c, WHITE, 0.3), 0.9) },
            ]
        }
        Effect::UpgradeFail => vec![
            EmitterSpec { lift: 1.4, ..puff((6, 8), [0.45, 0.42, 0.5], 0.5, (0.6, 1.6), (0.6, 1.0)) },
            EmitterSpec { burst: (6, 8), life: (0.4, 0.7), speed: (1.0, 3.0), angle: DOWN, spread: 1.2, lift: 1.9, radius: 0.6, gravity: 6.0, size: (0.22, 0.08), color: (rgba([0.6, 0.45, 0.9], 0.9), rgba([0.3, 0.25, 0.4], 0.0)), blend: Blend::Add, ..Default::default() },
        ],
        Effect::GlowMote(tier, c) => vec![EmitterSpec {
            burst: (1, 1),
            life: (0.9, 1.6),
            speed: (0.5, 1.3),
            angle: UP,
            spread: 0.5,
            radius: 1.1,
            squash: 1.0,
            lift: 1.2,
            drag: 0.4,
            size: (0.22 + 0.06 * tier.rank() as f32, 0.08),
            color: (rgba(mix(c, WHITE, 0.45), 1.0), rgba(c, 0.0)),
            fade_in: 0.15,
            blend: Blend::Add,
            shape: Shape::Pixel,
            follow: true,
            ..Default::default()
        }],
        Effect::SwingShimmer(c) => vec![EmitterSpec {
            burst: (5, 7),
            life: (0.15, 0.32),
            speed: (3.0, 6.5),
            angle: 0.0,
            spread: 0.9,
            radius: 0.5,
            lift: 1.4,
            drag: 4.0,
            size: (0.32, 0.04),
            color: (rgba(mix(c, WHITE, 0.5), 1.0), rgba(c, 0.0)),
            blend: Blend::Add,
            shape: Shape::Streak,
            aim: true,
            ..Default::default()
        }],
        Effect::WindGlint => vec![EmitterSpec { lift: 1.6, ..flash(1.2, 0.12, WHITE, 0.7) }],
        Effect::Blast => vec![
            streaks((12, 16), (6.0, 12.0), [1.0, 0.85, 0.4], [1.0, 0.3, 0.05]),
            flash(3.0, 0.18, [1.0, 0.6, 0.2], 0.9),
            puff((5, 7), [0.4, 0.38, 0.36], 0.5, (0.8, 2.0), (0.6, 1.0)),
        ],
        Effect::Firework(c) => vec![
            EmitterSpec { burst: (40, 52), life: (0.7, 1.2), speed: (4.0, 7.5), spread: PI, lift: 5.0, gravity: 3.0, drag: 1.6, size: (0.26, 0.06), color: (rgba(mix(c, WHITE, 0.35), 1.0), rgba(c, 0.0)), blend: Blend::Add, shape: Shape::Streak, ..Default::default() },
            EmitterSpec { burst: (14, 20), life: (0.9, 1.5), speed: (1.0, 3.5), spread: PI, lift: 5.0, gravity: 2.0, drag: 1.2, size: (0.2, 0.05), color: (rgba(WHITE, 1.0), rgba(GOLD, 0.0)), blend: Blend::Add, ..Default::default() },
            EmitterSpec { burst: (6, 8), life: (0.35, 0.5), speed: (5.0, 7.0), angle: UP, spread: 0.08, lift: 1.0, drag: 3.0, size: (0.18, 0.04), color: (rgba(GOLD, 0.9), rgba(c, 0.0)), blend: Blend::Add, shape: Shape::Streak, ..Default::default() },
            EmitterSpec { lift: 5.0, ..flash(5.0, 0.25, c, 0.7) },
        ],
    }
}

fn skill_recipe(fx: SkillFx) -> Vec<EmitterSpec> {
    let aimed = |n: (u16, u16), speed: (f32, f32), spread: f32, c0: [f32; 3], c1: [f32; 3]| EmitterSpec {
        burst: n,
        life: (0.18, 0.36),
        speed,
        angle: 0.0,
        spread,
        lift: 1.4,
        radius: 0.4,
        drag: 4.0,
        size: (0.3, 0.05),
        color: (rgba(c0, 1.0), rgba(c1, 0.0)),
        blend: Blend::Add,
        shape: Shape::Streak,
        aim: true,
        ..Default::default()
    };
    match fx {
        SkillFx::Slash => vec![aimed((10, 14), (6.0, 11.0), 0.9, [1.0, 1.0, 0.9], [0.6, 0.8, 1.0])],
        SkillFx::Surge => vec![
            aimed((18, 24), (8.0, 15.0), 0.7, [1.0, 0.95, 0.7], [1.0, 0.45, 0.1]),
            EmitterSpec { lift: 1.4, ..flash(3.2, 0.18, [1.0, 0.8, 0.4], 0.8) },
            ground_ring((6, 8), [1.0, 0.75, 0.35], 0.5, (3.0, 5.0), Blend::Add),
        ],
        SkillFx::Nova => vec![
            ground_ring((16, 20), [0.85, 0.9, 1.0], 0.6, (6.0, 9.0), Blend::Add),
            ground_ring((8, 10), DUST, 0.5, (3.0, 6.0), Blend::Alpha),
            EmitterSpec { burst: (14, 18), life: (0.3, 0.5), speed: (5.0, 9.0), spread: PI, lift: 1.0, drag: 3.0, size: (0.28, 0.05), color: (rgba(WHITE, 1.0), rgba([0.6, 0.8, 1.0], 0.0)), blend: Blend::Add, shape: Shape::Streak, ..Default::default() },
        ],
        SkillFx::Dash => vec![
            ground_ring((10, 14), DUST, 0.5, (1.5, 3.5), Blend::Alpha),
            EmitterSpec { angle: PI, ..aimed((10, 14), (5.0, 9.0), 0.35, [0.85, 0.95, 1.0], [0.4, 0.6, 1.0]) },
        ],
        SkillFx::Heal => vec![
            EmitterSpec { burst: (22, 28), life: (0.8, 1.3), speed: (1.2, 3.0), angle: UP, spread: 0.3, radius: 1.3, squash: 0.5, drag: 0.6, size: (0.32, 0.06), color: (rgba([0.7, 1.0, 0.6], 1.0), rgba([0.3, 1.0, 0.5], 0.0)), blend: Blend::Add, ..Default::default() },
            ground_ring((6, 8), [0.4, 1.0, 0.5], 0.6, (2.5, 4.0), Blend::Add),
        ],
        SkillFx::Volley => vec![aimed((8, 12), (10.0, 16.0), 0.25, [1.0, 1.0, 0.85], [1.0, 0.8, 0.3])],
    }
}

#[cfg(test)]
pub fn every_effect() -> Vec<Effect> {
    let mut all = vec![
        Effect::HitSpark,
        Effect::CritBurst,
        Effect::Gore([0.5; 3]),
        Effect::Hurt,
        Effect::MobDeath([0.5; 3]),
        Effect::Dodge,
        Effect::RunDust,
        Effect::WoodChips,
        Effect::LeafBurst,
        Effect::LeafFall,
        Effect::RockChips,
        Effect::GrassBits,
        Effect::Splash,
        Effect::BigSplash,
        Effect::ForgeSparks,
        Effect::CraftPuff,
        Effect::LevelUp,
        Effect::Travel,
        Effect::Embers,
        Effect::FurnaceGlow,
        Effect::BossAura,
        Effect::LootTwinkle,
        Effect::UpgradeFail,
        Effect::SwingShimmer([1.0; 3]),
        Effect::WindGlint,
        Effect::Blast,
        Effect::Firework([1.0, 0.4, 0.6]),
    ];
    for fx in [SkillFx::Slash, SkillFx::Surge, SkillFx::Nova, SkillFx::Dash, SkillFx::Heal, SkillFx::Volley] {
        all.push(Effect::Skill(fx));
    }
    for t in idlecore_core::glow::TIERS {
        all.push(Effect::UpgradeSuccess(t));
        all.push(Effect::GlowMote(t, t.color()));
    }
    all
}

pub fn by_name(name: &str) -> Option<Effect> {
    let tier = idlecore_core::glow::tier_for_level;
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "hit" => Effect::HitSpark,
        "crit" => Effect::CritBurst,
        "gore" => Effect::Gore(ichor_for_mob("Slime")),
        "blood" => Effect::Gore(ichor_for_mob("Spear Goblin")),
        "hurt" => Effect::Hurt,
        "death" => Effect::MobDeath(ichor_for_mob("Blue Slime")),
        "dodge" => Effect::Dodge,
        "dust" => Effect::RunDust,
        "wood" => Effect::WoodChips,
        "leaves" => Effect::LeafBurst,
        "rock" => Effect::RockChips,
        "splash" => Effect::BigSplash,
        "forge" => Effect::ForgeSparks,
        "craft" => Effect::CraftPuff,
        "levelup" => Effect::LevelUp,
        "travel" => Effect::Travel,
        "slash" => Effect::Skill(SkillFx::Slash),
        "surge" => Effect::Skill(SkillFx::Surge),
        "nova" => Effect::Skill(SkillFx::Nova),
        "heal" => Effect::Skill(SkillFx::Heal),
        "volley" => Effect::Skill(SkillFx::Volley),
        "loot" => Effect::LootTwinkle,
        "upgrade" => Effect::UpgradeSuccess(tier(12)),
        "fail" => Effect::UpgradeFail,
        "blast" => Effect::Blast,
        "firework" => Effect::Firework(crate::stream::cheers::FIREWORK_COLORS[0]),
        _ => return None,
    })
}

#[cfg(test)]
pub fn spec_rate_total(effect: Effect) -> f32 {
    recipe(effect).iter().map(|s| s.rate).sum()
}

#[cfg(test)]
pub fn worst_burst(effect: Effect) -> u32 {
    recipe(effect).iter().map(|s| s.burst.0.max(s.burst.1) as u32).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combat_events_map_to_cues() {
        assert_eq!(cues_for_event("player_hit", "Iron Sword|12|@me"), vec![Cue::Spark, Cue::Gore]);
        assert_eq!(cues_for_event("player_hit", "Iron Sword!|30|@me"), vec![Cue::Crit, Cue::Gore]);
        assert_eq!(cues_for_event("player_hurt", "Slime|3|@me"), vec![Cue::Hurt]);
        assert_eq!(cues_for_event("player_dodge", "Slime"), vec![Cue::Dodge]);
        assert_eq!(cues_for_event("mob_fell", "Slime"), vec![Cue::Death]);
        assert_eq!(cues_for_event("pickup", "Wood|0|3|me"), vec![Cue::Pickup]);
        assert_eq!(cues_for_event("mob_wind", "Slime"), vec![Cue::Wind]);
        assert_eq!(cues_for_event("bomb", ""), vec![Cue::Blast]);
        assert!(cues_for_event("capital_hit", "").is_empty());
        assert!(cues_for_event("mystery", "").is_empty());
    }

    #[test]
    fn cues_resolve_to_effects_and_targets() {
        let ichor = ichor_for_mob("Blue Slime");
        assert_eq!(effect_for_cue(Cue::Gore, ichor), Effect::Gore(ichor));
        assert_eq!(effect_for_cue(Cue::Crit, ichor), Effect::CritBurst);
        assert_eq!(effect_for_cue(Cue::Death, ichor), Effect::MobDeath(ichor));
        assert_eq!(effect_for_cue(Cue::Pickup, ichor), Effect::LootTwinkle);
        assert_eq!(cue_target(Cue::Spark), Target::Mob);
        assert_eq!(cue_target(Cue::Hurt), Target::Player);
        assert_eq!(cue_target(Cue::Pickup), Target::Player);
        assert_eq!(cue_target(Cue::Blast), Target::Spot);
    }

    #[test]
    fn server_detail_formats_resolve_on_the_client() {
        use idlecore_core::combat_event::{pickup_detail, strike_detail};
        let hit = strike_detail("Iron Sword", true, 30, Some("me"));
        assert_eq!(cues_for_event(CombatEventKind::PlayerHit.as_str(), &hit), vec![Cue::Crit, Cue::Gore]);
        assert_eq!(event_player(CombatEventKind::PlayerHit.as_str(), &hit).as_deref(), Some("me"));
        let pick = pickup_detail("Wood", 0, 3, "me", false);
        assert_eq!(event_player(CombatEventKind::Pickup.as_str(), &pick).as_deref(), Some("me"));
        for kind in idlecore_core::world_object::ObjectKind::ALL {
            let effect = object_hit_effect(kind.as_str());
            let expected = matches!(
                kind,
                idlecore_core::world_object::ObjectKind::Tree
                    | idlecore_core::world_object::ObjectKind::Log
                    | idlecore_core::world_object::ObjectKind::Rock
                    | idlecore_core::world_object::ObjectKind::Grass
                    | idlecore_core::world_object::ObjectKind::Anvil
                    | idlecore_core::world_object::ObjectKind::Furnace
            );
            assert_eq!(effect.is_some(), expected, "{kind:?}");
        }
    }

    #[test]
    fn event_players_parse_from_detail() {
        assert_eq!(event_player("player_hurt", "Slime|3|@arthur").as_deref(), Some("arthur"));
        assert_eq!(event_player("pickup", "Wood|0|3|arthur|up").as_deref(), Some("arthur"));
        assert_eq!(event_player("player_dodge", "Slime"), None);
    }

    #[test]
    fn ichor_matches_the_creature() {
        assert_eq!(ichor_for_mob("Spear Goblin"), [0.72, 0.08, 0.10]);
        assert_ne!(ichor_for_mob("Blue Slime"), ichor_for_mob("Pink Slime"));
        assert_eq!(ichor_for_mob("Pupple Slime"), ichor_for_mob("Purple Sprout Slime"));
        assert_eq!(ichor_for_mob("Slime"), [0.45, 0.88, 0.38]);
    }

    #[test]
    fn world_objects_map_to_chips() {
        assert_eq!(object_hit_effect("Tree"), Some(Effect::WoodChips));
        assert_eq!(object_hit_effect("Rock"), Some(Effect::RockChips));
        assert_eq!(object_hit_effect("Grass"), Some(Effect::GrassBits));
        assert_eq!(object_hit_effect("CookingPot"), None);
        assert_eq!(station_effect("Anvil"), Effect::ForgeSparks);
        assert_eq!(station_effect("CraftBench"), Effect::CraftPuff);
    }

    #[test]
    fn skills_pick_a_fitting_style() {
        let base = *idlecore_core::skills::by_id("golpe_firme").unwrap();
        assert_eq!(skill_fx(&base, false), SkillFx::Slash);
        assert_eq!(skill_fx(&base, true), SkillFx::Volley);
        assert_eq!(skill_fx(&Skill { heal_pct: 20, ..base }, false), SkillFx::Heal);
        assert_eq!(skill_fx(&Skill { dash: true, ..base }, false), SkillFx::Dash);
        assert_eq!(skill_fx(&Skill { shape: AreaShape::Circle, ..base }, false), SkillFx::Nova);
        assert_eq!(skill_fx(&Skill { kind: Kind::Special, ..base }, false), SkillFx::Surge);
    }

    #[test]
    fn every_recipe_is_sane_and_bounded() {
        for e in every_effect() {
            let specs = recipe(e);
            assert!(!specs.is_empty(), "{e:?}");
            for s in &specs {
                assert!(s.life.0 > 0.0 && s.life.1 >= s.life.0, "{e:?} life");
                assert!(s.burst.0 <= s.burst.1, "{e:?} burst");
                assert!(s.burst.1 > 0 || s.rate > 0.0, "{e:?} emits nothing");
                assert!(s.size.0 > 0.0 && s.size.1 >= 0.0);
                assert!(s.color.0.iter().chain(s.color.1.iter()).all(|c| (0.0..=1.0).contains(c)), "{e:?} color");
                assert_eq!(s.color.1[3], 0.0, "{e:?} must fade out");
            }
            assert!(worst_burst(e) <= 120, "{e:?} too heavy");
        }
        assert!(spec_rate_total(Effect::BossAura) > spec_rate_total(Effect::FurnaceGlow));
    }

    #[test]
    fn scaling_grows_size_and_speed_but_not_lift() {
        let base = EmitterSpec { lift: 2.0, size: (1.0, 0.5), speed: (2.0, 4.0), radius: 1.0, ..Default::default() };
        let s = scaled(base, 2.0);
        assert_eq!((s.size, s.speed, s.radius, s.lift), ((2.0, 1.0), (4.0, 8.0), 2.0, 2.0));
        assert_eq!(recipe(Effect::GlowMote(GlowTier::Strong, [1.0; 3])), base_recipe(Effect::GlowMote(GlowTier::Strong, [1.0; 3])));
    }

    #[test]
    fn demo_names_resolve() {
        for n in ["hit", "crit", "gore", "death", "dodge", "wood", "rock", "splash", "forge", "levelup", "nova", "loot", "upgrade", "fail"] {
            assert!(by_name(n).is_some(), "{n}");
        }
        assert!(by_name("nope").is_none());
    }
}
