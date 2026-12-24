use crate::action_combat::{MobAttack, Shape};
use crate::landmarks::{Region, REGIONS};

pub const ROAR_MS: u64 = 1750;
pub const LAIR_RADIUS: f64 = 46.0;
pub const WORLD_LAIR_RADIUS: f64 = 62.0;
pub const EMPTY_RESET_MS: u64 = 4000;
pub const WORLD_EMPTY_RESET_MS: u64 = 45_000;
pub const PATIENCE_MS: u64 = 3000;
pub const TARGET_MS: u64 = 6000;
pub const CHAIN_WINDUP_PCT: u64 = 70;
pub const MIN_CHAIN_WINDUP_MS: u64 = 850;
pub const RAIN_DELAY_MS: u64 = 1500;
pub const RAIN_GAP_MS: u64 = 250;
pub const HELPER_HP_PCT: u32 = 60;
pub const HELPER_CAP: u32 = 8;
pub const MAX_SUMMONS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extra {
    None,
    Rain { count: u8, radius: f32, spread: f32 },
    Pools { count: u8, radius: f32, secs: u8 },
    Summon { kind: &'static str, count: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    pub attack: MobAttack,
    pub chain: u8,
    pub turn_deg: f64,
    pub extra: Extra,
}

#[derive(Debug, PartialEq)]
pub struct Phase {
    pub name: &'static str,
    pub from_pct: u32,
    pub pace_pct: u64,
    pub moves: &'static [Move],
}

#[derive(Debug, PartialEq)]
pub struct Kit {
    pub boss: &'static str,
    pub phases: [Phase; 3],
}

const fn attack(shape: Shape, size: f32, width: f32, windup_ms: u64, dmg_mult: f32, range: f32) -> MobAttack {
    MobAttack { shape, size, width, windup_ms, recover_ms: 1300, dmg_mult, trigger_range: range, lunge: false, at_target: false }
}

const fn one(attack: MobAttack) -> Move {
    Move { attack, chain: 0, turn_deg: 0.0, extra: Extra::None }
}

const fn slam(size: f32, windup: u64) -> Move {
    let a = attack(Shape::Circle, size, 0.0, windup, 1.8, 6.5);
    one(MobAttack { at_target: true, ..a })
}

const fn leap(size: f32, windup: u64) -> Move {
    let a = attack(Shape::Circle, size, 0.0, windup, 1.8, 15.0);
    one(MobAttack { at_target: true, lunge: true, ..a })
}

const fn ring(size: f32, windup: u64) -> Move {
    one(attack(Shape::Ring, size, 0.0, windup, 1.7, size * 0.8))
}

const fn donut(size: f32, safe: f32, windup: u64) -> Move {
    one(attack(Shape::Donut, size, safe, windup, 1.7, size * 0.8))
}

const fn cross(size: f32, width: f32, windup: u64) -> Move {
    one(attack(Shape::Cross, size, width, windup, 1.7, size * 0.8))
}

const fn cone(size: f32, half_deg: f32, windup: u64) -> Move {
    one(attack(Shape::Cone, size, half_deg, windup, 1.7, size * 0.75))
}

const fn shot(size: f32, width: f32, windup: u64) -> Move {
    one(attack(Shape::Line, size, width, windup, 1.5, 14.0))
}

const fn charge(size: f32, width: f32, windup: u64) -> Move {
    let a = attack(Shape::Line, size, width, windup, 1.8, 13.0);
    one(MobAttack { lunge: true, ..a })
}

const fn call(kind: &'static str, count: u8) -> Move {
    Move { extra: Extra::Summon { kind, count }, ..one(attack(Shape::Ring, 5.0, 0.0, 1500, 1.0, 40.0)) }
}

const fn rain(count: u8, radius: f32, spread: f32) -> Move {
    Move { extra: Extra::Rain { count, radius, spread }, ..one(attack(Shape::Ring, 4.5, 0.0, 1300, 1.0, 40.0)) }
}

const fn chained(m: Move, chain: u8, turn_deg: f64) -> Move {
    Move { chain, turn_deg, ..m }
}

const fn with(m: Move, extra: Extra) -> Move {
    Move { extra, ..m }
}

const fn pools(count: u8, radius: f32, secs: u8) -> Extra {
    Extra::Pools { count, radius, secs }
}

const fn phase(name: &'static str, from_pct: u32, pace_pct: u64, moves: &'static [Move]) -> Phase {
    Phase { name, from_pct, pace_pct, moves }
}

pub const WORLD_KIT: Kit = Kit {
    boss: crate::world_boss::KIND,
    phases: [
        phase("Faminto", 100, 100, &[leap(5.5, 1700), ring(8.0, 1800), slam(5.5, 1600)]),
        phase("Dividido", 66, 90, &[call("Slime", 3), chained(leap(5.0, 1700), 1, 0.0), rain(6, 3.2, 13.0), ring(8.5, 1800)]),
        phase("Em fúria", 33, 80, &[cross(17.0, 3.6, 1700), chained(leap(5.0, 1700), 2, 0.0), donut(15.0, 5.5, 1900), rain(8, 3.2, 14.0)]),
    ],
};

pub const KITS: [Kit; 8] = [
    Kit {
        boss: "Rei Gosma dos Campos",
        phases: [
            phase("Reinado", 100, 100, &[leap(4.5, 1700), slam(4.5, 1500)]),
            phase("Corte real", 60, 95, &[call("Slime", 2), leap(4.5, 1600), ring(7.0, 1800)]),
            phase("Fúria", 30, 85, &[chained(leap(4.2, 1700), 2, 0.0), ring(7.5, 1700)]),
        ],
    },
    Kit {
        boss: "Ancião dos Cogumelos",
        phases: [
            phase("Desperto", 100, 100, &[cone(9.0, 40.0, 1600), with(slam(4.0, 1500), pools(1, 3.0, 5))]),
            phase("Esporos", 60, 95, &[rain(5, 3.0, 11.0), cone(10.0, 45.0, 1600), with(ring(6.5, 1700), pools(3, 2.8, 6))]),
            phase("Colônia", 30, 90, &[call("Myconid", 2), rain(7, 3.0, 12.0), donut(12.0, 5.0, 1900)]),
        ],
    },
    Kit {
        boss: "Bombardeiro das Dunas",
        phases: [
            phase("Mira", 100, 100, &[slam_far(4.5, 1600), rain(3, 3.2, 7.0)]),
            phase("Bombardeio", 60, 90, &[rain(6, 3.2, 12.0), ring(6.5, 1600), slam_far(4.5, 1500)]),
            phase("Tempestade", 30, 80, &[cross(18.0, 3.4, 1700), rain(9, 3.0, 15.0), slam_far(5.0, 1600)]),
        ],
    },
    Kit {
        boss: "Caçador da Taiga",
        phases: [
            phase("Caça", 100, 100, &[charge(15.0, 3.0, 1400), cone(8.0, 50.0, 1500)]),
            phase("Perseguição", 60, 95, &[chained(charge(14.0, 3.0, 1400), 2, 0.0), cone(8.5, 55.0, 1500)]),
            phase("Matilha", 30, 85, &[call("Spear Goblin", 2), chained(charge(14.0, 3.0, 1400), 2, 0.0), chained(cone(9.0, 45.0, 1500), 1, 180.0)]),
        ],
    },
    Kit {
        boss: "Broto Glacial",
        phases: [
            phase("Geada", 100, 100, &[ring(7.0, 1700), donut(12.0, 5.0, 1900)]),
            phase("Nevasca", 60, 95, &[rain(6, 3.0, 12.0), donut(13.0, 5.0, 1900), leap(4.5, 1600)]),
            phase("Zero absoluto", 30, 85, &[cross(16.0, 3.2, 1700), with(ring(8.0, 1700), pools(4, 2.8, 6)), donut(14.0, 5.0, 1800)]),
        ],
    },
    Kit {
        boss: "Colosso das Montanhas",
        phases: [
            phase("Pedra", 100, 100, &[cross(14.0, 3.6, 1800), slam(5.5, 1700)]),
            phase("Avalanche", 60, 95, &[rain(7, 3.4, 13.0), leap(5.5, 1800), cross(15.0, 3.6, 1700)]),
            phase("Terremoto", 30, 90, &[chained(cross(16.0, 3.4, 1800), 1, 45.0), ring(9.0, 1900), rain(8, 3.4, 14.0)]),
        ],
    },
    Kit {
        boss: "Matriarca Rubra",
        phases: [
            phase("Veneno", 100, 100, &[with(cone(9.0, 35.0, 1500), pools(2, 2.8, 6)), slam(4.5, 1500)]),
            phase("Brotos", 60, 95, &[call("Myconid Pink", 2), chained(cone(9.5, 35.0, 1500), 2, 70.0), rain(5, 3.0, 11.0)]),
            phase("Florada rubra", 30, 85, &[chained(cone(10.0, 35.0, 1500), 3, 90.0), with(donut(13.0, 5.0, 1900), pools(3, 2.8, 6)), rain(7, 3.0, 13.0)]),
        ],
    },
    Kit {
        boss: "Arqueiro do Gelo Eterno",
        phases: [
            phase("Flecha certeira", 100, 100, &[shot(24.0, 2.2, 1300), chained(shot(22.0, 2.0, 1300), 2, 0.0)]),
            phase("Chuva de flechas", 60, 90, &[rain(8, 2.6, 12.0), chained(shot(22.0, 2.0, 1300), 2, 25.0), ring(6.0, 1500)]),
            phase("Inverno", 30, 80, &[cross(22.0, 2.6, 1600), rain(10, 2.6, 14.0), chained(shot(24.0, 2.0, 1300), 3, 25.0)]),
        ],
    },
];

const fn slam_far(size: f32, windup: u64) -> Move {
    let a = attack(Shape::Circle, size, 0.0, windup, 1.7, 14.0);
    one(MobAttack { at_target: true, ..a })
}

pub fn kit_for(boss_name: &str) -> &'static Kit {
    KITS.iter().find(|k| k.boss == boss_name).unwrap_or(&WORLD_KIT)
}

pub fn kit_of_region(r: &Region) -> &'static Kit {
    kit_for(r.boss_name)
}

impl Kit {
    pub fn phase_at(&self, hp: u32, max_hp: u32) -> usize {
        let pct = u64::from(hp) * 100;
        self.phases.iter().rposition(|p| pct <= u64::from(p.from_pct) * u64::from(max_hp.max(1))).unwrap_or(0)
    }

    pub fn summons(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.phases.iter().flat_map(|p| p.moves.iter()).filter_map(|m| match m.extra {
            Extra::Summon { kind, .. } => Some(kind),
            _ => None,
        })
    }
}

pub fn phase_label(kit: &Kit, hp: u32, max_hp: u32) -> String {
    let i = kit.phase_at(hp, max_hp);
    format!("Fase {} de {}: {}", i + 1, kit.phases.len(), kit.phases[i].name)
}

pub fn hp_for_group(solo_hp: u32, fighters: u32) -> u32 {
    let extra = fighters.clamp(1, HELPER_CAP) - 1;
    (u64::from(solo_hp) * u64::from(100 + extra * HELPER_HP_PCT) / 100) as u32
}

pub fn grown_hp(hp: u32, max_hp: u32, want_max: u32) -> (u32, u32) {
    if want_max <= max_hp || max_hp == 0 {
        return (hp, max_hp);
    }
    let up = (u64::from(hp) * u64::from(want_max)).div_ceil(u64::from(max_hp));
    ((up as u32).min(want_max), want_max)
}

pub fn chain_windup(windup_ms: u64) -> u64 {
    (windup_ms * CHAIN_WINDUP_PCT / 100).max(MIN_CHAIN_WINDUP_MS)
}

pub fn turned(origin: (f64, f64), aim: (f64, f64), deg: f64) -> (f64, f64) {
    let (s, c) = deg.to_radians().sin_cos();
    let (x, y) = (aim.0 - origin.0, aim.1 - origin.1);
    (origin.0 + x * c - y * s, origin.1 + x * s + y * c)
}

pub fn rain_spot(i: u8, around: (f64, f64), spread: f64, roll: (f64, f64)) -> (f64, f64) {
    if i == 0 {
        return around;
    }
    let r = spread * (0.35 + 0.65 * roll.1.clamp(0.0, 1.0).sqrt());
    let a = (f64::from(i) * 2.399_963 + roll.0 * 0.8).rem_euclid(std::f64::consts::TAU);
    (around.0 + a.cos() * r, around.1 + a.sin() * r)
}

pub fn escape_units(a: &MobAttack) -> f64 {
    let body = f64::from(crate::action_combat::PLAYER_RADIUS);
    let near = f64::from(crate::action_combat::MOB_RADIUS);
    match a.shape {
        Shape::None => 0.0,
        Shape::Circle => f64::from(a.size) + body,
        Shape::Ring => f64::from(a.size) + body - near,
        Shape::Donut => f64::from(a.size - a.width) / 2.0 + body,
        Shape::Line | Shape::Cross => f64::from(a.width) / 2.0 + body,
        Shape::Cone => (f64::from(a.size) * 0.5 * f64::from(a.width).to_radians().sin().max(0.5)) + body,
    }
}

pub fn region_index(boss_name: &str) -> Option<usize> {
    REGIONS.iter().position(|r| r.boss_name == boss_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action_combat::AIM_TRACK_PCT;

    fn all() -> impl Iterator<Item = &'static Kit> {
        const W: &Kit = &WORLD_KIT;
        KITS.iter().chain(std::iter::once(W))
    }

    #[test]
    fn every_region_and_the_world_boss_have_their_own_kit() {
        for r in &REGIONS {
            assert_eq!(kit_of_region(r).boss, r.boss_name);
            assert!(region_index(r.boss_name).is_some());
        }
        assert_eq!(kit_for("Slime Colossal dos Campos").boss, crate::world_boss::KIND);
        let v: Vec<&Kit> = all().collect();
        for i in 0..v.len() {
            for j in 0..i {
                for p in 0..3 {
                    assert_ne!(v[i].phases[p].moves, v[j].phases[p].moves, "{} and {}", v[i].boss, v[j].boss);
                }
            }
        }
    }

    #[test]
    fn phases_have_two_to_four_attacks_and_end_harder() {
        for k in all() {
            let mut last = 101;
            for p in &k.phases {
                assert!((2..=4).contains(&p.moves.len()), "{} {}", k.boss, p.name);
                assert!(p.from_pct < last && p.pace_pct <= 100);
                last = p.from_pct;
            }
            assert!(k.phases[2].pace_pct < k.phases[0].pace_pct);
            for w in k.phases.windows(2) {
                assert!(w[1].moves.iter().any(|m| !w[0].moves.contains(m)), "{}", k.boss);
            }
            for s in k.summons() {
                assert!(crate::mob_config::mob_kind(s).is_some());
            }
        }
    }

    #[test]
    fn phase_follows_health() {
        let k = &KITS[0];
        assert_eq!(k.phase_at(1000, 1000), 0);
        assert_eq!(k.phase_at(601, 1000), 0);
        assert_eq!(k.phase_at(600, 1000), 1);
        assert_eq!(k.phase_at(300, 1000), 2);
        assert_eq!(k.phase_at(0, 1000), 2);
        assert_eq!(phase_label(k, 500, 1000), "Fase 2 de 3: Corte real");
    }

    #[test]
    fn every_boss_attack_can_be_walked_out_of() {
        for k in all() {
            for m in k.phases.iter().flat_map(|p| p.moves) {
                let a = &m.attack;
                let level = 40;
                let scale = f64::from(crate::zones::windup_scale(level));
                let tracked = !matches!(a.shape, Shape::Ring | Shape::Donut);
                let locked = if tracked { 1.0 - AIM_TRACK_PCT as f64 / 100.0 } else { 1.0 };
                let run = escape_units(a) / f64::from(crate::player::BASE_SPEED) * 1000.0;
                let warn = a.windup_ms as f64 * scale * locked;
                assert!(warn >= run + 100.0, "{} {:?}: {warn:.0} ms for {run:.0} ms", k.boss, a.shape);
                assert!(a.windup_ms >= 1000);
                if m.chain > 0 {
                    assert!(chain_windup(a.windup_ms) >= MIN_CHAIN_WINDUP_MS && m.chain <= 3);
                }
                if let Extra::Rain { radius, .. } = m.extra {
                    assert!(f64::from(radius + 0.5) / 10.0 * 1000.0 + 300.0 < RAIN_DELAY_MS as f64);
                }
            }
        }
    }

    #[test]
    fn health_grows_with_the_group_but_never_against_one_player() {
        assert_eq!(hp_for_group(1000, 0), 1000);
        assert_eq!(hp_for_group(1000, 1), 1000);
        assert_eq!(hp_for_group(1000, 2), 1600);
        assert!(hp_for_group(1000, 5) < 5000, "each helper still makes the fight shorter");
        assert_eq!(hp_for_group(1000, 99), hp_for_group(1000, HELPER_CAP));
        assert_eq!(grown_hp(500, 1000, 1600), (800, 1600));
        assert_eq!(grown_hp(500, 1600, 1000), (500, 1600));
        let k = &KITS[0];
        for hp in [1, 299, 300, 301, 600, 601, 1000] {
            let (h, m) = grown_hp(hp, 1000, 1600);
            assert!(k.phase_at(h, m) <= k.phase_at(hp, 1000));
        }
    }

    #[test]
    fn rain_starts_on_the_target_and_leaves_gaps() {
        assert_eq!(rain_spot(0, (3.0, 4.0), 12.0, (0.3, 0.3)), (3.0, 4.0));
        for i in 1..10u8 {
            let p = rain_spot(i, (0.0, 0.0), 12.0, (0.5, 0.5));
            let d = p.0.hypot(p.1);
            assert!((4.0..=12.0).contains(&d));
        }
        let t = turned((0.0, 0.0), (1.0, 0.0), 90.0);
        assert!(t.0.abs() < 1e-9 && (t.1 - 1.0).abs() < 1e-9);
    }
}
