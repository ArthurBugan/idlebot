use bevy::math::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Blend {
    Alpha,
    Add,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    Ground,
    Front,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Pixel,
    Soft,
    Streak,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmitterSpec {
    pub burst: (u16, u16),
    pub rate: f32,
    pub life: (f32, f32),
    pub speed: (f32, f32),
    pub angle: f32,
    pub spread: f32,
    pub radius: f32,
    pub squash: f32,
    pub lift: f32,
    pub gravity: f32,
    pub drag: f32,
    pub size: (f32, f32),
    pub color: ([f32; 4], [f32; 4]),
    pub fade_in: f32,
    pub blend: Blend,
    pub layer: Layer,
    pub shape: Shape,
    pub follow: bool,
    pub aim: bool,
}

impl Default for EmitterSpec {
    fn default() -> Self {
        Self {
            burst: (0, 0),
            rate: 0.0,
            life: (0.5, 0.5),
            speed: (1.0, 1.0),
            angle: std::f32::consts::FRAC_PI_2,
            spread: std::f32::consts::PI,
            radius: 0.0,
            squash: 1.0,
            lift: 0.0,
            gravity: 0.0,
            drag: 0.0,
            size: (0.2, 0.2),
            color: ([1.0; 4], [1.0, 1.0, 1.0, 0.0]),
            fade_in: 0.0,
            blend: Blend::Alpha,
            layer: Layer::Front,
            shape: Shape::Pixel,
            follow: false,
            aim: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub age: f32,
    pub life: f32,
    pub size: (f32, f32),
    pub color: ([f32; 4], [f32; 4]),
    pub fade_in: f32,
    pub gravity: f32,
    pub drag: f32,
    pub blend: Blend,
    pub layer: Layer,
    pub shape: Shape,
    pub anchor: Option<u64>,
}

impl Particle {
    pub fn t(&self) -> f32 {
        (self.age / self.life.max(1e-4)).clamp(0.0, 1.0)
    }

    pub fn size_now(&self) -> f32 {
        size_at(self.size, self.t())
    }

    pub fn color_now(&self) -> [f32; 4] {
        color_at(self.color, self.fade_in, self.t())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    pub pos: Vec2,
    pub size: f32,
    pub squash: f32,
    pub color: [f32; 4],
    pub blend: Blend,
    pub layer: Layer,
    pub shape: Shape,
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn size_at(size: (f32, f32), t: f32) -> f32 {
    lerp(size.0, size.1, t.clamp(0.0, 1.0))
}

pub fn alpha_at(a0: f32, a1: f32, fade_in: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let ramp = if fade_in > 0.0 { (t / fade_in).min(1.0) } else { 1.0 };
    lerp(a0, a1, t) * ramp
}

pub fn color_at(color: ([f32; 4], [f32; 4]), fade_in: f32, t: f32) -> [f32; 4] {
    let (a, b) = color;
    let t = t.clamp(0.0, 1.0);
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t), alpha_at(a[3], b[3], fade_in, t)]
}

pub fn rate_spawns(acc: &mut f32, rate: f32, dt: f32) -> u32 {
    if rate <= 0.0 {
        *acc = 0.0;
        return 0;
    }
    *acc += rate * dt.max(0.0);
    let n = acc.floor();
    *acc -= n;
    n.min(64.0) as u32
}

pub fn damp(vel: Vec2, drag: f32, dt: f32) -> Vec2 {
    if drag <= 0.0 {
        vel
    } else {
        vel * (-drag * dt).exp()
    }
}

#[derive(Clone, Debug)]
pub struct Rng(pub u32);

impl Rng {
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = if x == 0 { 0x9E37_79B9 } else { x };
        self.0
    }

    pub fn unit(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn range(&mut self, r: (f32, f32)) -> f32 {
        lerp(r.0, r.1, self.unit())
    }

    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    pub fn count(&mut self, r: (u16, u16)) -> u32 {
        let (lo, hi) = (r.0.min(r.1) as u32, r.0.max(r.1) as u32);
        lo + self.next_u32() % (hi - lo + 1)
    }
}

pub struct ParticlePool {
    pub particles: Vec<Particle>,
    pub quads: Vec<Quad>,
    pub cap: usize,
    pub quad_cap: usize,
    pub dropped: u64,
    pub rng: Rng,
}

impl ParticlePool {
    pub fn new(cap: usize) -> Self {
        Self { particles: Vec::with_capacity(cap), quads: Vec::new(), cap, quad_cap: 256, dropped: 0, rng: Rng(0x2545_F491) }
    }

    pub fn room(&self) -> usize {
        self.cap.saturating_sub(self.particles.len())
    }

    pub fn burst(&mut self, spec: &EmitterSpec, at: Vec2, dir: Option<f32>, anchor: Option<u64>) -> usize {
        let n = self.rng.count(spec.burst);
        self.emit(spec, at, n, dir, anchor)
    }

    pub fn emit(&mut self, spec: &EmitterSpec, at: Vec2, n: u32, dir: Option<f32>, anchor: Option<u64>) -> usize {
        let n = crate::settings::thin(n, crate::settings::live().calm_fx, || self.rng.unit());
        let take = (n as usize).min(self.room());
        self.dropped += (n as usize - take) as u64;
        let base = if spec.aim { dir.unwrap_or(spec.angle) + spec.angle } else { spec.angle };
        for _ in 0..take {
            let rng = &mut self.rng;
            let a = base + rng.signed() * spec.spread;
            let speed = rng.range(spec.speed);
            let r = spec.radius * rng.unit().sqrt();
            let ra = rng.unit() * std::f32::consts::TAU;
            let offset = Vec2::new(ra.cos() * r, ra.sin() * r * spec.squash) + Vec2::Y * spec.lift;
            let origin = if anchor.is_some() && spec.follow { offset } else { at + offset };
            self.particles.push(Particle {
                pos: origin,
                vel: Vec2::from_angle(a) * speed * Vec2::new(1.0, spec.squash),
                age: 0.0,
                life: rng.range(spec.life).max(0.02),
                size: spec.size,
                color: spec.color,
                fade_in: spec.fade_in,
                gravity: spec.gravity,
                drag: spec.drag,
                blend: spec.blend,
                layer: spec.layer,
                shape: spec.shape,
                anchor: anchor.filter(|_| spec.follow),
            });
        }
        take
    }

    pub fn draw(&mut self, q: Quad) -> bool {
        if self.quads.len() >= self.quad_cap {
            return false;
        }
        self.quads.push(q);
        true
    }

    pub fn step(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.particles.len() {
            let p = &mut self.particles[i];
            p.age += dt;
            if p.age >= p.life {
                self.particles.swap_remove(i);
                continue;
            }
            p.vel.y -= p.gravity * dt;
            p.vel = damp(p.vel, p.drag, dt);
            p.pos += p.vel * dt;
            i += 1;
        }
    }

    pub fn shift(&mut self, delta: Vec2) {
        for p in self.particles.iter_mut().filter(|p| p.anchor.is_none()) {
            p.pos += delta;
        }
    }

    pub fn drop_anchor(&mut self, alive: impl Fn(u64) -> bool) {
        self.particles.retain(|p| p.anchor.is_none_or(&alive));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> EmitterSpec {
        EmitterSpec { burst: (5, 5), life: (1.0, 1.0), speed: (2.0, 2.0), ..Default::default() }
    }

    #[test]
    fn burst_spawns_requested_count_inside_range() {
        let mut pool = ParticlePool::new(1000);
        assert_eq!(pool.burst(&spec(), Vec2::ZERO, None, None), 5);
        let ranged = EmitterSpec { burst: (3, 7), ..spec() };
        for _ in 0..50 {
            let n = pool.rng.count(ranged.burst);
            assert!((3..=7).contains(&n));
        }
        assert_eq!(pool.rng.count((4, 4)), 4);
        assert!((2..=9).contains(&pool.rng.count((9, 2))));
        assert_eq!(pool.burst(&EmitterSpec { burst: (0, 0), ..spec() }, Vec2::ZERO, None, None), 0);
    }

    #[test]
    fn cap_is_never_exceeded_and_drops_are_counted() {
        let mut pool = ParticlePool::new(12);
        let big = EmitterSpec { burst: (10, 10), ..spec() };
        assert_eq!(pool.burst(&big, Vec2::ZERO, None, None), 10);
        assert_eq!(pool.burst(&big, Vec2::ZERO, None, None), 2);
        assert_eq!(pool.particles.len(), 12);
        assert_eq!(pool.dropped, 8);
        assert_eq!(pool.burst(&big, Vec2::ZERO, None, None), 0);
        assert_eq!(pool.particles.len(), 12);
        pool.step(2.0);
        assert!(pool.particles.is_empty());
        assert_eq!(pool.room(), 12);
    }

    #[test]
    fn particles_expire_at_their_lifetime() {
        let mut pool = ParticlePool::new(100);
        pool.burst(&EmitterSpec { life: (0.5, 0.5), ..spec() }, Vec2::ZERO, None, None);
        pool.step(0.3);
        assert_eq!(pool.particles.len(), 5);
        assert!((pool.particles[0].t() - 0.6).abs() < 1e-4);
        pool.step(0.25);
        assert!(pool.particles.is_empty());
    }

    #[test]
    fn velocity_cone_respects_angle_and_spread() {
        let mut pool = ParticlePool::new(500);
        let cone = EmitterSpec { burst: (200, 200), angle: 0.0, spread: 0.3, ..spec() };
        pool.burst(&cone, Vec2::ZERO, None, None);
        for p in &pool.particles {
            let a = p.vel.to_angle();
            assert!(a.abs() <= 0.3 + 1e-4, "angle {a}");
            assert!((p.vel.length() - 2.0).abs() < 1e-3);
        }
        let mut aimed = ParticlePool::new(500);
        aimed.burst(&EmitterSpec { aim: true, ..cone }, Vec2::ZERO, Some(std::f32::consts::PI), None);
        assert!(aimed.particles.iter().all(|p| p.vel.x < 0.0));
    }

    #[test]
    fn gravity_pulls_down_and_drag_slows() {
        let mut pool = ParticlePool::new(10);
        let s = EmitterSpec { burst: (1, 1), angle: 0.0, spread: 0.0, gravity: 10.0, drag: 3.0, life: (5.0, 5.0), ..spec() };
        pool.burst(&s, Vec2::ZERO, None, None);
        for _ in 0..10 {
            pool.step(0.05);
        }
        let p = pool.particles[0];
        assert!(p.vel.y < 0.0);
        assert!(p.vel.x < 2.0 && p.vel.x > 0.0);
        assert!(p.pos.x > 0.0);
        assert_eq!(damp(Vec2::ONE, 0.0, 1.0), Vec2::ONE);
    }

    #[test]
    fn alpha_curve_fades_in_then_out() {
        assert_eq!(alpha_at(1.0, 0.0, 0.0, 0.0), 1.0);
        assert!((alpha_at(1.0, 0.0, 0.0, 0.5) - 0.5).abs() < 1e-6);
        assert_eq!(alpha_at(1.0, 0.0, 0.0, 1.0), 0.0);
        assert_eq!(alpha_at(1.0, 0.0, 0.2, 0.0), 0.0);
        assert!((alpha_at(1.0, 0.0, 0.2, 0.1) - 0.45).abs() < 1e-6);
        assert!((alpha_at(1.0, 1.0, 0.2, 0.6) - 1.0).abs() < 1e-6);
        assert_eq!(alpha_at(1.0, 0.0, 0.0, 7.0), 0.0);
        let c = color_at(([1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.0]), 0.0, 0.25);
        assert!((c[0] - 0.75).abs() < 1e-6 && (c[2] - 0.25).abs() < 1e-6 && (c[3] - 0.75).abs() < 1e-6);
        assert!((size_at((1.0, 3.0), 0.5) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn rate_accumulates_fractional_spawns() {
        let mut acc = 0.0;
        let total: u32 = (0..60).map(|_| rate_spawns(&mut acc, 10.0, 1.0 / 60.0)).sum();
        assert!((9..=10).contains(&total), "{total}");
        assert_eq!(rate_spawns(&mut acc, 0.0, 1.0), 0);
        assert_eq!(acc, 0.0);
        assert_eq!(rate_spawns(&mut acc, 1e6, 1.0), 64);
    }

    #[test]
    fn follow_particles_live_in_anchor_space_and_die_with_it() {
        let mut pool = ParticlePool::new(50);
        let s = EmitterSpec { follow: true, radius: 0.0, lift: 1.5, ..spec() };
        pool.burst(&s, Vec2::new(100.0, 100.0), None, Some(7));
        assert!(pool.particles.iter().all(|p| p.pos == Vec2::new(0.0, 1.5) && p.anchor == Some(7)));
        pool.burst(&spec(), Vec2::new(10.0, 0.0), None, None);
        pool.shift(Vec2::new(1.0, 0.0));
        assert!(pool.particles.iter().filter(|p| p.anchor.is_none()).all(|p| p.pos.x == 11.0));
        pool.drop_anchor(|a| a != 7);
        assert_eq!(pool.particles.len(), 5);
    }

    #[test]
    fn immediate_quads_have_their_own_cap() {
        let mut pool = ParticlePool::new(1);
        pool.quad_cap = 2;
        let q = Quad { pos: Vec2::ZERO, size: 1.0, squash: 1.0, color: [1.0; 4], blend: Blend::Add, layer: Layer::Ground, shape: Shape::Soft };
        assert!(pool.draw(q) && pool.draw(q));
        assert!(!pool.draw(q));
    }
}
