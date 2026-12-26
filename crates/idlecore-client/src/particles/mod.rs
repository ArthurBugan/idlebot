pub mod effects;
pub mod sim;
pub mod triggers;

use std::sync::Mutex;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor,
    SpecializedMeshPipelineError,
};
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin};

use effects::Effect;
use sim::{Blend, EmitterSpec, Layer, Particle, ParticlePool, Quad, Shape};

pub const GROUND_Z: f32 = 100_000.0;
pub const FRONT_Z: f32 = 200_000.0;
pub const LOD_MIN_PX_PER_UNIT: f32 = 6.0;
pub const VIEW_MARGIN: f32 = 6.0;
pub const SOFT_SEGMENTS: usize = 8;

#[cfg(target_arch = "wasm32")]
pub const PARTICLE_CAP: usize = 900;
#[cfg(not(target_arch = "wasm32"))]
pub const PARTICLE_CAP: usize = 2000;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum FxSet {
    Emit,
    Build,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FxRequest {
    pub effect: Effect,
    pub at: Vec2,
    pub dir: Option<f32>,
    pub anchor: Option<Entity>,
}

static QUEUE: Mutex<Vec<FxRequest>> = Mutex::new(Vec::new());
const QUEUE_LIMIT: usize = 256;

pub fn request(effect: Effect, at: Vec2, dir: Option<f32>) {
    push(FxRequest { effect, at, dir, anchor: None });
}

fn push(r: FxRequest) {
    if let Ok(mut q) = QUEUE.lock() {
        if q.len() < QUEUE_LIMIT {
            q.push(r);
        }
    }
}

fn take_requests() -> Vec<FxRequest> {
    QUEUE.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
}

#[derive(Resource)]
pub struct Particles {
    pub pool: ParticlePool,
    pub view: Rect,
    pub px_per_unit: f32,
}

impl Default for Particles {
    fn default() -> Self {
        Self { pool: ParticlePool::new(PARTICLE_CAP), view: Rect::new(-1e9, -1e9, 1e9, 1e9), px_per_unit: 22.0 }
    }
}

impl Particles {
    pub fn active(&self) -> bool {
        self.px_per_unit >= LOD_MIN_PX_PER_UNIT
    }

    pub fn visible(&self, at: Vec2) -> bool {
        in_view(self.view, at, VIEW_MARGIN)
    }

    pub fn spawn(&mut self, effect: Effect, at: Vec2, dir: Option<f32>, anchor: Option<Entity>) -> usize {
        if !self.active() || !self.visible(at) {
            return 0;
        }
        let key = anchor.map(|e| e.to_bits());
        effects::recipe(effect).iter().filter(|s| s.burst.1 > 0).map(|s| self.pool.burst(s, at, dir, key)).sum()
    }

    pub fn draw(&mut self, q: Quad) {
        if self.active() && in_view(self.view, q.pos, VIEW_MARGIN) {
            self.pool.draw(q);
        }
    }
}

pub fn in_view(view: Rect, at: Vec2, margin: f32) -> bool {
    at.x >= view.min.x - margin && at.x <= view.max.x + margin && at.y >= view.min.y - margin && at.y <= view.max.y + margin
}

#[derive(Component)]
pub struct ParticleEmitter {
    pub specs: Vec<EmitterSpec>,
    pub acc: Vec<f32>,
    pub offset: Vec2,
}

impl ParticleEmitter {
    pub fn new(effect: Effect, offset: Vec2) -> Self {
        let specs: Vec<EmitterSpec> = effects::recipe(effect).into_iter().filter(|s| s.rate > 0.0).collect();
        let acc = vec![0.0; specs.len()];
        Self { specs, acc, offset }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub struct AdditiveMaterial {}

impl Material2d for AdditiveMaterial {
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    fn specialize(
        _pipeline: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            for target in fragment.targets.iter_mut().flatten() {
                target.blend = Some(BlendState {
                    color: BlendComponent { src_factor: BlendFactor::SrcAlpha, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
                    alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
                });
            }
        }
        Ok(())
    }
}

pub const BATCHES: [(Layer, Blend); 4] = [
    (Layer::Ground, Blend::Alpha),
    (Layer::Ground, Blend::Add),
    (Layer::Front, Blend::Alpha),
    (Layer::Front, Blend::Add),
];

pub fn batch_index(layer: Layer, blend: Blend) -> usize {
    match (layer, blend) {
        (Layer::Ground, Blend::Alpha) => 0,
        (Layer::Ground, Blend::Add) => 1,
        (Layer::Front, Blend::Alpha) => 2,
        (Layer::Front, Blend::Add) => 3,
    }
}

fn batch_z(layer: Layer, blend: Blend) -> f32 {
    let base = if layer == Layer::Ground { GROUND_Z } else { FRONT_Z };
    base + if blend == Blend::Add { 1.0 } else { 0.0 }
}

#[derive(Component)]
pub struct FxBatch(pub usize);

#[derive(Resource)]
struct FxMeshes([Handle<Mesh>; 4]);

#[derive(Default, Clone, Debug, PartialEq)]
pub struct MeshBuf {
    pub pos: Vec<[f32; 3]>,
    pub col: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
}

impl MeshBuf {
    pub fn clear(&mut self) {
        self.pos.clear();
        self.col.clear();
        self.idx.clear();
    }

    fn vert(&mut self, p: Vec2, c: [f32; 4]) -> u32 {
        self.pos.push([p.x, p.y, 0.0]);
        self.col.push(c);
        (self.pos.len() - 1) as u32
    }

    pub fn quad(&mut self, corners: [Vec2; 4], c: [f32; 4]) {
        let i = self.vert(corners[0], c);
        self.vert(corners[1], c);
        self.vert(corners[2], c);
        self.vert(corners[3], c);
        self.idx.extend_from_slice(&[i, i + 1, i + 2, i, i + 2, i + 3]);
    }

    pub fn soft(&mut self, center: Vec2, radius: f32, squash: f32, c: [f32; 4]) {
        let mid = self.vert(center, c);
        let edge = [c[0], c[1], c[2], 0.0];
        let inner = [c[0], c[1], c[2], c[3] * 0.45];
        for k in 0..SOFT_SEGMENTS {
            let a = k as f32 / SOFT_SEGMENTS as f32 * std::f32::consts::TAU;
            let d = Vec2::new(a.cos(), a.sin() * squash);
            self.vert(center + d * radius * 0.45, inner);
            self.vert(center + d * radius, edge);
        }
        let n = SOFT_SEGMENTS as u32;
        for k in 0..n {
            let a_in = mid + 1 + k * 2;
            let a_out = a_in + 1;
            let b_in = mid + 1 + ((k + 1) % n) * 2;
            let b_out = b_in + 1;
            self.idx.extend_from_slice(&[mid, a_in, b_in, a_in, a_out, b_out, a_in, b_out, b_in]);
        }
    }

    pub fn shape(&mut self, shape: Shape, center: Vec2, size: f32, squash: f32, vel: Vec2, c: [f32; 4]) {
        if size <= 0.0 || c[3] <= 0.002 {
            return;
        }
        match shape {
            Shape::Pixel => {
                let h = size * 0.5;
                self.quad(
                    [center + Vec2::new(-h, -h), center + Vec2::new(h, -h), center + Vec2::new(h, h), center + Vec2::new(-h, h)],
                    c,
                );
            }
            Shape::Soft => self.soft(center, size * 0.5, squash, c),
            Shape::Streak => {
                let speed = vel.length();
                let dir = if speed > 1e-3 { vel / speed } else { Vec2::X };
                let len = size * 1.5 + speed * 0.035;
                let side = dir.perp() * size * 0.3;
                let tail = center - dir * len;
                let head = center + dir * size * 0.3;
                self.quad([tail - side * 0.3, head - side, head + side, tail + side * 0.3], c);
            }
        }
    }
}

pub fn to_linear(c: [f32; 4]) -> [f32; 4] {
    let l = Color::srgba(c[0], c[1], c[2], c[3]).to_linear();
    [l.red, l.green, l.blue, l.alpha]
}

pub fn fill_batches(
    bufs: &mut [MeshBuf; 4],
    particles: &[Particle],
    quads: &[Quad],
    origin: Vec2,
    view: Rect,
    anchor_pos: impl Fn(u64) -> Option<Vec2>,
) {
    for b in bufs.iter_mut() {
        b.clear();
    }
    for q in quads {
        let buf = &mut bufs[batch_index(q.layer, q.blend)];
        buf.shape(q.shape, q.pos - origin, q.size, q.squash, Vec2::ZERO, to_linear(q.color));
    }
    for p in particles {
        let world = match p.anchor {
            Some(a) => match anchor_pos(a) {
                Some(base) => base + p.pos,
                None => continue,
            },
            None => p.pos,
        };
        if !in_view(view, world, 1.0) {
            continue;
        }
        let buf = &mut bufs[batch_index(p.layer, p.blend)];
        buf.shape(p.shape, world - origin, p.size_now(), 1.0, p.vel, to_linear(p.color_now()));
    }
}

fn empty_mesh() -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    write_mesh(&mut m, &MeshBuf::default());
    m
}

fn write_mesh(mesh: &mut Mesh, buf: &MeshBuf) {
    let (pos, col, idx): (&[[f32; 3]], &[[f32; 4]], &[u32]) =
        if buf.idx.is_empty() { (&[[0.0; 3]; 3], &[[0.0; 4]; 3], &[0, 1, 2]) } else { (&buf.pos, &buf.col, &buf.idx) };
    match mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(v)) => {
            v.clear();
            v.extend_from_slice(pos);
        }
        _ => mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos.to_vec()),
    }
    match mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(v)) => {
            v.clear();
            v.extend_from_slice(col);
        }
        _ => mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col.to_vec()),
    }
    match mesh.indices_mut() {
        Some(Indices::U32(v)) => {
            v.clear();
            v.extend_from_slice(idx);
        }
        _ => mesh.insert_indices(Indices::U32(idx.to_vec())),
    }
}

pub struct ParticlesPlugin;

impl Plugin for ParticlesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<AdditiveMaterial>::default())
            .init_resource::<Particles>()
            .init_resource::<FxBufs>()
            .configure_sets(Update, (FxSet::Emit, FxSet::Build).chain())
            .add_systems(Startup, spawn_batches)
            .add_systems(PreUpdate, shift_particles.after(crate::floating_origin::OriginShiftSet))
            .add_systems(Update, (update_view, drain_requests, run_emitters).chain().in_set(FxSet::Emit).before(triggers::TriggerSet))
            .add_systems(Update, (step_particles, build_meshes).chain().in_set(FxSet::Build));
        triggers::register(app);
    }
}

#[derive(Resource, Default)]
struct FxBufs([MeshBuf; 4]);

fn spawn_batches(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut add: ResMut<Assets<AdditiveMaterial>>, mut alpha: ResMut<Assets<ColorMaterial>>) {
    let add_mat = add.add(AdditiveMaterial {});
    let alpha_mat = alpha.add(ColorMaterial { color: Color::WHITE, alpha_mode: AlphaMode2d::Blend, ..default() });
    let handles: [Handle<Mesh>; 4] = std::array::from_fn(|_| meshes.add(empty_mesh()));
    for (i, (layer, blend)) in BATCHES.iter().enumerate() {
        let mut e = commands.spawn((
            Name::new(format!("fx-batch-{i}")),
            FxBatch(i),
            Mesh2d(handles[i].clone()),
            Transform::from_xyz(0.0, 0.0, batch_z(*layer, *blend)),
            NoFrustumCulling,
        ));
        match blend {
            Blend::Add => e.insert(MeshMaterial2d(add_mat.clone())),
            Blend::Alpha => e.insert(MeshMaterial2d(alpha_mat.clone())),
        };
    }
    commands.insert_resource(FxMeshes(handles));
}

fn update_view(
    zoom: Res<crate::plugins::camera::CameraZoom>,
    windows: Query<&Window>,
    camera: Query<&Transform, With<crate::plugins::camera::MainCam>>,
    mut fx: ResMut<Particles>,
) {
    let Ok(cam) = camera.single() else { return };
    let size = windows.single().map(|w| Vec2::new(w.width(), w.height())).unwrap_or(Vec2::new(1280.0, 720.0));
    let ppu = zoom.scale.max(1e-4);
    let half = size * 0.5 / ppu;
    let c = cam.translation.truncate();
    fx.view = Rect::from_center_half_size(c, half);
    fx.px_per_unit = ppu;
}

fn drain_requests(mut fx: ResMut<Particles>) {
    for r in take_requests() {
        fx.spawn(r.effect, r.at, r.dir, r.anchor);
    }
}

fn run_emitters(time: Res<Time>, mut fx: ResMut<Particles>, mut q: Query<(Entity, &GlobalTransform, &InheritedVisibility, &mut ParticleEmitter)>) {
    let dt = time.delta_secs().min(0.1);
    let fx = &mut *fx;
    let active = fx.active();
    for (e, gt, vis, mut em) in &mut q {
        let at = gt.translation().truncate() + em.offset;
        if !active || !vis.get() || !fx.visible(at) {
            em.acc.iter_mut().for_each(|a| *a = 0.0);
            continue;
        }
        let em = &mut *em;
        for (spec, acc) in em.specs.iter().zip(em.acc.iter_mut()) {
            let n = sim::rate_spawns(acc, spec.rate, dt);
            if n > 0 {
                fx.pool.emit(spec, at, n, None, Some(e.to_bits()));
            }
        }
    }
}

fn shift_particles(mut shifted: MessageReader<crate::floating_origin::OriginShifted>, mut fx: ResMut<Particles>) {
    for s in shifted.read() {
        fx.pool.shift(s.delta);
    }
}

fn step_particles(time: Res<Time>, mut fx: ResMut<Particles>) {
    fx.pool.step(time.delta_secs().min(0.1));
}

fn build_meshes(
    mut fx: ResMut<Particles>,
    mut bufs: ResMut<FxBufs>,
    handles: Option<Res<FxMeshes>>,
    mut meshes: ResMut<Assets<Mesh>>,
    anchors: Query<&GlobalTransform>,
    mut batches: Query<(&FxBatch, &mut Transform)>,
    mut was_empty: Local<[bool; 4]>,
) {
    let Some(handles) = handles else { return };
    let origin = fx.view.center();
    let view = fx.view;
    let anchor_pos = |bits: u64| Entity::try_from_bits(bits).and_then(|e| anchors.get(e).ok()).map(|g| g.translation().truncate());
    {
        let fx = &*fx;
        fill_batches(&mut bufs.0, &fx.pool.particles, &fx.pool.quads, origin, view, anchor_pos);
    }
    fx.pool.quads.clear();
    fx.pool.drop_anchor(|bits| Entity::try_from_bits(bits).is_some_and(|e| anchors.contains(e)));
    for (i, buf) in bufs.0.iter().enumerate() {
        let empty = buf.idx.is_empty();
        if empty && was_empty[i] {
            continue;
        }
        was_empty[i] = empty;
        if let Some(mut mesh) = meshes.get_mut(&handles.0[i]) {
            write_mesh(&mut mesh, buf);
        }
    }
    for (b, mut t) in &mut batches {
        let (layer, blend) = BATCHES[b.0];
        t.translation = origin.extend(batch_z(layer, blend));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn particle(pos: Vec2, shape: Shape, layer: Layer, blend: Blend, anchor: Option<u64>) -> Particle {
        Particle {
            pos,
            vel: Vec2::X,
            age: 0.0,
            life: 1.0,
            size: (0.5, 0.5),
            color: ([1.0; 4], [1.0, 1.0, 1.0, 0.0]),
            fade_in: 0.0,
            gravity: 0.0,
            drag: 0.0,
            blend,
            layer,
            shape,
            anchor,
        }
    }

    #[test]
    fn a_mesh_rewritten_in_place_holds_only_the_new_batch() {
        let mut m = empty_mesh();
        let mut b = MeshBuf::default();
        b.shape(Shape::Pixel, Vec2::ZERO, 1.0, 1.0, Vec2::ZERO, [1.0; 4]);
        b.shape(Shape::Pixel, Vec2::X * 5.0, 1.0, 1.0, Vec2::ZERO, [0.5; 4]);
        write_mesh(&mut m, &b);
        assert_eq!(m.count_vertices(), 8);
        let Some(Indices::U32(idx)) = m.indices() else { panic!("u32 indices") };
        assert_eq!(idx, &b.idx);
        write_mesh(&mut m, &MeshBuf::default());
        assert_eq!(m.count_vertices(), 3);
        assert_eq!(m.indices().map(Indices::len), Some(3));
        let Some(VertexAttributeValues::Float32x4(col)) = m.attribute(Mesh::ATTRIBUTE_COLOR) else { panic!("colours") };
        assert_eq!(col.len(), 3);
    }

    #[test]
    fn shapes_emit_expected_geometry() {
        let mut b = MeshBuf::default();
        b.shape(Shape::Pixel, Vec2::ZERO, 1.0, 1.0, Vec2::ZERO, [1.0; 4]);
        assert_eq!((b.pos.len(), b.idx.len()), (4, 6));
        b.clear();
        b.shape(Shape::Streak, Vec2::ZERO, 1.0, 1.0, Vec2::new(10.0, 0.0), [1.0; 4]);
        assert_eq!((b.pos.len(), b.idx.len()), (4, 6));
        assert!(b.pos.iter().any(|p| p[0] < -1.0));
        b.clear();
        b.shape(Shape::Soft, Vec2::ZERO, 2.0, 0.5, Vec2::ZERO, [1.0; 4]);
        assert_eq!(b.pos.len(), 1 + SOFT_SEGMENTS * 2);
        assert_eq!(b.idx.len(), SOFT_SEGMENTS * 9);
        assert!(b.idx.iter().all(|i| (*i as usize) < b.pos.len()));
        assert!(b.pos.iter().all(|p| p[1].abs() <= 0.5 + 1e-5));
        b.clear();
        b.shape(Shape::Pixel, Vec2::ZERO, 1.0, 1.0, Vec2::ZERO, [1.0, 1.0, 1.0, 0.0]);
        assert!(b.pos.is_empty());
    }

    #[test]
    fn batches_split_by_layer_and_blend_and_cull_offscreen() {
        let view = Rect::new(-10.0, -10.0, 10.0, 10.0);
        let ps = vec![
            particle(Vec2::ZERO, Shape::Pixel, Layer::Ground, Blend::Alpha, None),
            particle(Vec2::ZERO, Shape::Pixel, Layer::Front, Blend::Add, None),
            particle(Vec2::new(500.0, 0.0), Shape::Pixel, Layer::Front, Blend::Add, None),
            particle(Vec2::new(1.0, 0.0), Shape::Pixel, Layer::Front, Blend::Alpha, Some(3)),
            particle(Vec2::ZERO, Shape::Pixel, Layer::Front, Blend::Alpha, Some(4)),
        ];
        let mut bufs: [MeshBuf; 4] = Default::default();
        let anchor = |a: u64| (a == 3).then_some(Vec2::new(2.0, 2.0));
        fill_batches(&mut bufs, &ps, &[], Vec2::new(1.0, 1.0), view, anchor);
        let counts: Vec<usize> = bufs.iter().map(|b| b.pos.len() / 4).collect();
        assert_eq!(counts, vec![1, 0, 1, 1]);
        let center: Vec2 = bufs[2].pos.iter().map(|p| Vec2::new(p[0], p[1])).sum::<Vec2>() / 4.0;
        assert!((center - Vec2::new(2.0, 1.0)).length() < 1e-4);
    }

    #[test]
    fn view_culling_uses_margin() {
        let view = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(in_view(view, Vec2::new(5.0, 5.0), 0.0));
        assert!(!in_view(view, Vec2::new(12.0, 5.0), 1.0));
        assert!(in_view(view, Vec2::new(12.0, 5.0), 3.0));
    }

    #[test]
    fn lod_and_view_gate_spawning() {
        let mut fx = Particles { view: Rect::new(-10.0, -10.0, 10.0, 10.0), ..Default::default() };
        assert!(fx.spawn(Effect::HitSpark, Vec2::ZERO, None, None) > 0);
        assert_eq!(fx.spawn(Effect::HitSpark, Vec2::new(400.0, 0.0), None, None), 0);
        fx.px_per_unit = LOD_MIN_PX_PER_UNIT - 1.0;
        assert_eq!(fx.spawn(Effect::HitSpark, Vec2::ZERO, None, None), 0);
        let before = fx.pool.quads.len();
        fx.draw(Quad { pos: Vec2::ZERO, size: 1.0, squash: 1.0, color: [1.0; 4], blend: Blend::Add, layer: Layer::Ground, shape: Shape::Soft });
        assert_eq!(fx.pool.quads.len(), before);
    }

    #[test]
    fn global_cap_holds_under_a_storm_of_requests() {
        let mut fx = Particles { view: Rect::new(-10.0, -10.0, 10.0, 10.0), ..Default::default() };
        for _ in 0..400 {
            fx.spawn(Effect::LevelUp, Vec2::ZERO, None, None);
        }
        assert_eq!(fx.pool.particles.len(), PARTICLE_CAP);
        assert!(fx.pool.dropped > 0);
    }

    #[test]
    fn request_queue_is_bounded() {
        let _ = take_requests();
        for _ in 0..QUEUE_LIMIT + 50 {
            request(Effect::HitSpark, Vec2::ZERO, None);
        }
        assert_eq!(take_requests().len(), QUEUE_LIMIT);
        assert!(take_requests().is_empty());
    }

    #[test]
    fn emitters_only_keep_continuous_specs() {
        let em = ParticleEmitter::new(Effect::Embers, Vec2::ZERO);
        assert_eq!(em.specs.len(), 2);
        assert!(em.specs.iter().all(|s| s.rate > 0.0));
        assert_eq!(em.acc.len(), 2);
    }

    #[test]
    fn linear_conversion_keeps_alpha() {
        let l = to_linear([0.5, 0.5, 0.5, 0.3]);
        assert!((l[3] - 0.3).abs() < 1e-6);
        assert!(l[0] < 0.5);
    }
}
