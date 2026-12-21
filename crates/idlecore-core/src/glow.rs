use crate::upgrade::MAX_LEVEL;

pub const FAINT_FROM: u8 = 6;
pub const STRONG_FROM: u8 = 9;
pub const INTENSE_FROM: u8 = 12;
pub const RADIANT_FROM: u8 = MAX_LEVEL;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum GlowTier {
    #[default]
    None,
    Faint,
    Strong,
    Intense,
    Radiant,
}

pub const TIERS: [GlowTier; 5] = [GlowTier::None, GlowTier::Faint, GlowTier::Strong, GlowTier::Intense, GlowTier::Radiant];

pub fn tier_for_level(level: u8) -> GlowTier {
    match level {
        l if l >= RADIANT_FROM => GlowTier::Radiant,
        l if l >= INTENSE_FROM => GlowTier::Intense,
        l if l >= STRONG_FROM => GlowTier::Strong,
        l if l >= FAINT_FROM => GlowTier::Faint,
        _ => GlowTier::None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GearGlow {
    pub weapon: GlowTier,
    pub armor: GlowTier,
}

impl GearGlow {
    pub fn from_levels(weapon: u8, armor: impl IntoIterator<Item = u8>) -> Self {
        let best = armor.into_iter().max().unwrap_or(0);
        GearGlow { weapon: tier_for_level(weapon), armor: tier_for_level(best) }
    }

    pub fn aura(self) -> GlowTier {
        self.weapon.max(self.armor)
    }

    pub fn is_none(self) -> bool {
        self.aura() == GlowTier::None
    }
}

impl GlowTier {
    pub fn rank(self) -> u8 {
        self as u8
    }

    pub fn label(self) -> &'static str {
        match self {
            GlowTier::None => "",
            GlowTier::Faint => "Brilho tênue",
            GlowTier::Strong => "Brilho forte",
            GlowTier::Intense => "Brilho intenso",
            GlowTier::Radiant => "Brilho radiante",
        }
    }

    pub fn color(self) -> [f32; 3] {
        match self {
            GlowTier::None => [1.0, 1.0, 1.0],
            GlowTier::Faint => [0.45, 0.78, 1.0],
            GlowTier::Strong => [0.72, 0.42, 1.0],
            GlowTier::Intense => [1.0, 0.36, 0.20],
            GlowTier::Radiant => [1.0, 0.84, 0.32],
        }
    }

    pub fn deep_color(self) -> [f32; 3] {
        match self {
            GlowTier::None => [1.0, 1.0, 1.0],
            GlowTier::Faint => [0.16, 0.48, 1.0],
            GlowTier::Strong => [0.55, 0.16, 0.95],
            GlowTier::Intense => [0.95, 0.18, 0.06],
            GlowTier::Radiant => [1.0, 0.68, 0.0],
        }
    }

    pub fn core_color(self) -> [f32; 3] {
        let [r, g, b] = self.color();
        [(r + 1.0) * 0.5, (g + 1.0) * 0.5, (b + 1.0) * 0.5]
    }

    pub fn intensity(self) -> f32 {
        match self {
            GlowTier::None => 0.0,
            GlowTier::Faint => 0.32,
            GlowTier::Strong => 0.5,
            GlowTier::Intense => 0.72,
            GlowTier::Radiant => 0.9,
        }
    }

    pub fn pulse_hz(self) -> f32 {
        match self {
            GlowTier::None => 0.0,
            GlowTier::Faint => 0.6,
            GlowTier::Strong => 0.85,
            GlowTier::Intense => 1.2,
            GlowTier::Radiant => 1.6,
        }
    }

    pub fn pulse_depth(self) -> f32 {
        match self {
            GlowTier::None => 0.0,
            GlowTier::Faint => 0.35,
            GlowTier::Strong => 0.3,
            GlowTier::Intense => 0.28,
            GlowTier::Radiant => 0.35,
        }
    }

    pub fn mote_rate(self) -> f32 {
        match self {
            GlowTier::None | GlowTier::Faint => 0.0,
            GlowTier::Strong => 3.0,
            GlowTier::Intense => 8.0,
            GlowTier::Radiant => 14.0,
        }
    }

    pub fn orbiters(self) -> usize {
        match self {
            GlowTier::Radiant => 4,
            _ => 0,
        }
    }

    pub fn swing_trail(self) -> bool {
        self >= GlowTier::Intense
    }

    pub fn prismatic(self) -> bool {
        self == GlowTier::Radiant
    }

    pub fn radius(self) -> f32 {
        match self {
            GlowTier::None => 0.0,
            GlowTier::Faint => 1.7,
            GlowTier::Strong => 2.0,
            GlowTier::Intense => 2.35,
            GlowTier::Radiant => 2.7,
        }
    }

    pub fn border_px(self) -> f32 {
        match self {
            GlowTier::None => 0.0,
            GlowTier::Faint => 1.0,
            GlowTier::Strong | GlowTier::Intense => 2.0,
            GlowTier::Radiant => 3.0,
        }
    }
}

pub fn pulse(tier: GlowTier, t: f32) -> f32 {
    let depth = tier.pulse_depth();
    let wave = (t * tier.pulse_hz() * std::f32::consts::TAU).sin() * 0.5 + 0.5;
    1.0 - depth + depth * wave
}

pub fn hue(h: f32) -> [f32; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let x = 1.0 - ((h % 2.0) - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    [0.55 + 0.45 * r, 0.55 + 0.45 * g, 0.55 + 0.45 * b]
}

pub fn tier_color_at(tier: GlowTier, t: f32, phase: f32) -> [f32; 3] {
    if tier.prismatic() {
        let h = hue(t * 0.25 + phase);
        let g = tier.color();
        [g[0] * 0.65 + h[0] * 0.35, g[1] * 0.65 + h[1] * 0.35, g[2] * 0.65 + h[2] * 0.35]
    } else {
        tier.color()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_land_on_6_9_12_15() {
        for l in 0..6 {
            assert_eq!(tier_for_level(l), GlowTier::None, "+{l}");
        }
        assert_eq!(tier_for_level(6), GlowTier::Faint);
        assert_eq!(tier_for_level(8), GlowTier::Faint);
        assert_eq!(tier_for_level(9), GlowTier::Strong);
        assert_eq!(tier_for_level(11), GlowTier::Strong);
        assert_eq!(tier_for_level(12), GlowTier::Intense);
        assert_eq!(tier_for_level(14), GlowTier::Intense);
        assert_eq!(tier_for_level(15), GlowTier::Radiant);
        assert_eq!(tier_for_level(200), GlowTier::Radiant);
    }

    #[test]
    fn every_step_up_is_brighter_and_busier() {
        for w in TIERS.windows(2) {
            let (a, b) = (w[0], w[1]);
            assert!(b.intensity() > a.intensity());
            assert!(b.radius() > a.radius());
            assert!(b.mote_rate() >= a.mote_rate());
            assert!(b.border_px() >= a.border_px());
            assert!(b.pulse_hz() > a.pulse_hz());
        }
        assert_eq!(GlowTier::Faint.mote_rate(), 0.0);
        assert!(GlowTier::Strong.mote_rate() > 0.0);
        assert!(GlowTier::Intense.swing_trail() && !GlowTier::Strong.swing_trail());
        assert!(GlowTier::Radiant.prismatic() && GlowTier::Radiant.orbiters() > 0);
        assert_eq!(GlowTier::Intense.orbiters(), 0);
    }

    #[test]
    fn tiers_have_distinct_colors() {
        let lit = [GlowTier::Faint, GlowTier::Strong, GlowTier::Intense, GlowTier::Radiant];
        for (i, a) in lit.iter().enumerate() {
            for b in &lit[i + 1..] {
                assert_ne!(a.color(), b.color());
            }
            assert!(!a.label().is_empty());
            assert_ne!(a.deep_color(), a.color());
        }
        assert!(GlowTier::None.label().is_empty());
    }

    #[test]
    fn pulse_stays_inside_its_depth() {
        for tier in TIERS {
            for k in 0..100 {
                let p = pulse(tier, k as f32 * 0.037);
                assert!(p <= 1.0 + 1e-5 && p >= 1.0 - tier.pulse_depth() - 1e-5);
            }
        }
        assert_eq!(pulse(GlowTier::None, 3.3), 1.0);
    }

    #[test]
    fn gear_glow_takes_best_armor_and_weapon() {
        let g = GearGlow::from_levels(3, [2, 10, 7]);
        assert_eq!(g.weapon, GlowTier::None);
        assert_eq!(g.armor, GlowTier::Strong);
        assert_eq!(g.aura(), GlowTier::Strong);
        assert!(GearGlow::from_levels(0, []).is_none());
        assert_eq!(GearGlow::from_levels(15, [6]).aura(), GlowTier::Radiant);
    }

    #[test]
    fn prismatic_hue_cycles_and_stays_bright() {
        let a = tier_color_at(GlowTier::Radiant, 0.0, 0.0);
        let b = tier_color_at(GlowTier::Radiant, 1.0, 0.0);
        assert_ne!(a, b);
        for k in 0..60 {
            let c = hue(k as f32 / 60.0);
            assert!(c.iter().all(|v| (0.55..=1.0).contains(v)));
        }
        assert_eq!(tier_color_at(GlowTier::Strong, 9.0, 0.3), GlowTier::Strong.color());
    }
}
