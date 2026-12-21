pub const CYCLE_SECS: u64 = 2 * 60 * 60;

pub const SUNRISE: f32 = 0.22;
pub const SUNSET: f32 = 0.80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayPhase {
    Night,
    Dawn,
    Day,
    Dusk,
}

struct Key {
    at: f32,
    rgb: [f32; 3],
    haze: [f32; 4],
}

const fn k(at: f32, rgb: [f32; 3], haze: [f32; 4]) -> Key {
    Key { at, rgb, haze }
}

const NIGHT: [f32; 3] = [0.34, 0.46, 1.0];
const MOON: [f32; 4] = [0.10, 0.16, 0.48, 0.26];
const CLEAR: [f32; 4] = [0.5, 0.5, 0.5, 0.0];

const KEYS: [Key; 12] = [
    k(0.00, NIGHT, MOON),
    k(0.17, NIGHT, MOON),
    k(0.22, [0.70, 0.60, 0.80], [0.62, 0.46, 0.66, 0.18]),
    k(0.27, [1.08, 0.86, 0.74], [0.95, 0.66, 0.58, 0.08]),
    k(0.33, [1.02, 0.98, 0.94], CLEAR),
    k(0.50, [1.00, 1.00, 1.00], CLEAR),
    k(0.66, [1.02, 0.98, 0.92], CLEAR),
    k(0.73, [1.08, 0.84, 0.64], [0.95, 0.55, 0.35, 0.06]),
    k(0.78, [0.94, 0.62, 0.66], [0.70, 0.32, 0.46, 0.14]),
    k(0.82, [0.70, 0.54, 0.82], [0.46, 0.30, 0.62, 0.22]),
    k(0.87, NIGHT, MOON),
    k(1.00, NIGHT, MOON),
];

pub fn day_phase(unix_ms: u64) -> f32 {
    let cycle_ms = CYCLE_SECS * 1000;
    (unix_ms % cycle_ms) as f32 / cycle_ms as f32
}

pub fn wrap(t: f32) -> f32 {
    t.rem_euclid(1.0)
}

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn sample<const N: usize>(t: f32, pick: impl Fn(&Key) -> [f32; N]) -> [f32; N] {
    let t = wrap(t);
    for pair in KEYS.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if t >= a.at && t <= b.at {
            let s = smooth((t - a.at) / (b.at - a.at).max(1e-6));
            let (x, y) = (pick(a), pick(b));
            return std::array::from_fn(|i| x[i] + (y[i] - x[i]) * s);
        }
    }
    pick(&KEYS[0])
}

pub fn ambient(t: f32) -> [f32; 3] {
    sample(t, |k| k.rgb)
}

pub fn haze(t: f32) -> [f32; 4] {
    sample(t, |k| k.haze)
}

pub fn luminance(rgb: [f32; 3]) -> f32 {
    rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722
}

pub fn darkness(t: f32) -> f32 {
    let night = luminance(NIGHT);
    ((1.0 - luminance(ambient(t))) / (1.0 - night)).clamp(0.0, 1.0)
}

pub fn phase_name(t: f32) -> DayPhase {
    let t = wrap(t);
    if t < SUNRISE - 0.04 || t >= SUNSET + 0.05 {
        DayPhase::Night
    } else if t < SUNRISE + 0.08 {
        DayPhase::Dawn
    } else if t < SUNSET - 0.07 {
        DayPhase::Day
    } else {
        DayPhase::Dusk
    }
}

pub fn sun_progress(t: f32) -> Option<f32> {
    let t = wrap(t);
    (SUNRISE..=SUNSET).contains(&t).then(|| (t - SUNRISE) / (SUNSET - SUNRISE))
}

pub fn sun_elevation(t: f32) -> f32 {
    sun_progress(t).map_or(0.0, |p| (p * std::f32::consts::PI).sin())
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowCast {
    pub length: f32,
    pub lean: f32,
    pub alpha: f32,
}

pub const MIN_SHADOW: f32 = 0.35;
pub const MAX_SHADOW: f32 = 1.6;
pub const MAX_LEAN: f32 = 0.8;
pub const SHADOW_ALPHA: f32 = 0.26;

pub fn shadow_cast(t: f32) -> ShadowCast {
    let Some(p) = sun_progress(t) else {
        return ShadowCast { length: MIN_SHADOW, lean: 0.0, alpha: 0.0 };
    };
    let elev = sun_elevation(t).max(0.0);
    let length = (MIN_SHADOW + (1.0 - elev).powf(1.5) * (MAX_SHADOW - MIN_SHADOW)).clamp(MIN_SHADOW, MAX_SHADOW);
    let lean = (p * 2.0 - 1.0) * MAX_LEAN;
    let edge = (p.min(1.0 - p) / 0.06).clamp(0.0, 1.0);
    let strength = 0.45 + 0.55 * (1.0 - elev);
    ShadowCast { length, lean, alpha: SHADOW_ALPHA * smooth(edge) * strength }
}

pub const FLICKER_DEPTH: f32 = 0.12;

pub fn flicker(time: f32, seed: u32) -> f32 {
    let s = (seed % 997) as f32 * 0.731;
    let wave = (time * 7.3 + s).sin() * 0.5 + (time * 13.1 + s * 1.7).sin() * 0.3 + (time * 23.7 + s * 2.3).sin() * 0.2;
    1.0 + wave * FLICKER_DEPTH
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightProbe {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
}

pub fn light_visible(l: &LightProbe, center: (f32, f32), half: (f32, f32)) -> bool {
    (l.x - center.0).abs() <= half.0 + l.radius && (l.y - center.1).abs() <= half.1 + l.radius
}

pub fn cull_lights(lights: &[LightProbe], center: (f32, f32), half: (f32, f32), cap: usize) -> Vec<usize> {
    let mut keep: Vec<(f32, usize)> = lights
        .iter()
        .enumerate()
        .filter(|(_, l)| l.radius > 0.0 && light_visible(l, center, half))
        .map(|(i, l)| ((l.x - center.0).powi(2) + (l.y - center.1).powi(2), i))
        .collect();
    if keep.len() > cap {
        keep.select_nth_unstable_by(cap, |a, b| a.0.total_cmp(&b.0));
        keep.truncate(cap);
    }
    keep.sort_by(|a, b| a.0.total_cmp(&b.0));
    keep.into_iter().map(|(_, i)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() < 1e-4)
    }

    #[test]
    fn phase_wraps_over_the_shared_cycle() {
        assert_eq!(day_phase(0), 0.0);
        let half = CYCLE_SECS * 500;
        assert!((day_phase(half) - 0.5).abs() < 1e-6);
        assert!((day_phase(CYCLE_SECS * 1000 + half) - 0.5).abs() < 1e-6);
        assert!(day_phase(CYCLE_SECS * 1000 - 1) < 1.0);
        assert_eq!(wrap(-0.25), 0.75);
        assert_eq!(wrap(1.25), 0.25);
    }

    #[test]
    fn palette_hits_its_keyframes_and_is_continuous() {
        assert!(close(ambient(0.5), [1.0, 1.0, 1.0]));
        assert!(close(ambient(0.0), NIGHT));
        assert!(close(ambient(1.0), ambient(0.0)));
        assert!(close(ambient(0.999_99), ambient(0.0)));
        let mut prev = ambient(0.0);
        for i in 1..=2000 {
            let c = ambient(i as f32 / 2000.0);
            for ch in 0..3 {
                assert!((c[ch] - prev[ch]).abs() < 0.02, "jump at {i}");
                assert!(c[ch] > 0.3 && c[ch] <= 1.2);
            }
            prev = c;
        }
    }

    #[test]
    fn palette_reads_as_warm_dawn_orange_dusk_and_blue_night() {
        let dawn = ambient(0.27);
        assert!(dawn[0] > dawn[2]);
        let dusk = ambient(0.76);
        assert!(dusk[0] > dusk[1] && dusk[0] > dusk[2]);
        let purple = ambient(0.82);
        assert!(purple[2] > purple[1] && purple[0] > purple[1]);
        let night = ambient(0.0);
        assert!(night[2] > night[0] && night[2] > night[1]);
        assert!(luminance(night) > 0.4, "night must stay readable");
        assert!(haze(0.5)[3] == 0.0);
        let moon = haze(0.0);
        assert!(moon[3] > 0.2 && moon[3] < 0.5 && moon[2] > moon[0]);
        assert_eq!(phase_name(0.0), DayPhase::Night);
        assert_eq!(phase_name(0.25), DayPhase::Dawn);
        assert_eq!(phase_name(0.5), DayPhase::Day);
        assert_eq!(phase_name(0.77), DayPhase::Dusk);
        assert_eq!(phase_name(0.9), DayPhase::Night);
    }

    #[test]
    fn darkness_is_zero_at_noon_and_full_at_midnight() {
        assert!(darkness(0.5) < 0.01);
        assert!((darkness(0.0) - 1.0).abs() < 1e-4);
        let d = darkness(0.83);
        assert!(d > 0.2 && d < 1.0);
    }

    #[test]
    fn flicker_stays_inside_its_bounds() {
        for seed in [0u32, 7, 123, 9999] {
            for i in 0..5000 {
                let f = flicker(i as f32 * 0.013, seed);
                assert!(f >= 1.0 - FLICKER_DEPTH - 1e-5 && f <= 1.0 + FLICKER_DEPTH + 1e-5);
            }
        }
        assert_ne!(flicker(1.0, 1), flicker(1.0, 2));
    }

    #[test]
    fn culling_drops_offscreen_lights_and_keeps_the_nearest_under_the_cap() {
        let lights = [
            LightProbe { x: 0.0, y: 0.0, radius: 5.0 },
            LightProbe { x: 200.0, y: 0.0, radius: 5.0 },
            LightProbe { x: 54.0, y: 0.0, radius: 5.0 },
            LightProbe { x: 10.0, y: 10.0, radius: 5.0 },
            LightProbe { x: 20.0, y: -5.0, radius: 0.0 },
            LightProbe { x: 30.0, y: 0.0, radius: 5.0 },
        ];
        assert_eq!(cull_lights(&lights, (0.0, 0.0), (50.0, 30.0), 8), vec![0, 3, 5, 2]);
        assert_eq!(cull_lights(&lights, (0.0, 0.0), (50.0, 30.0), 2), vec![0, 3]);
        assert!(cull_lights(&lights, (1000.0, 0.0), (50.0, 30.0), 8).is_empty());
    }

    #[test]
    fn shadows_lengthen_at_dawn_and_dusk_and_vanish_at_night() {
        let noon = shadow_cast(0.51);
        let morning = shadow_cast(0.27);
        let evening = shadow_cast(0.75);
        assert!(noon.length < morning.length && noon.length < evening.length);
        assert!(noon.length >= MIN_SHADOW && morning.length <= MAX_SHADOW);
        assert!(morning.lean < 0.0 && evening.lean > 0.0);
        assert!(noon.lean.abs() < 0.05);
        assert!(noon.alpha > 0.08 && noon.alpha < morning.alpha);
        assert_eq!(shadow_cast(0.0).alpha, 0.0);
        assert!(shadow_cast(SUNRISE + 0.001).alpha < 0.05);
        let mut prev = shadow_cast(SUNRISE).length;
        for i in 1..=100 {
            let t = SUNRISE + (0.5 - SUNRISE) * i as f32 / 100.0;
            let l = shadow_cast(t).length;
            assert!(l <= prev + 1e-5);
            prev = l;
        }
    }
}
