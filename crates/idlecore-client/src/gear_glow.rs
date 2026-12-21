use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::prelude::*;
use idlecore_core::action_combat as ac;
use idlecore_core::glow::{self, GearGlow, GlowTier};
use spacetimedb_sdk::Table;

use crate::inventory::{EquipSlot, HotbarSlot, InvSlot, Inventory, HOTBAR_BASE};
use crate::net::plugin::{Net, RemotePlayerMarker};
use crate::particles::effects::Effect;
use crate::particles::sim::{Blend, Layer, Quad, Shape};
use crate::particles::triggers::{TriggerSet, BODY_LIFT};
use crate::particles::Particles;
use crate::player::{Player, PlayerOrientation};
use crate::skins::{PlayerSkins, RemoteSkin};

pub const REMOTE_POLL_SECS: f32 = 0.5;
pub const SWING_RATE: f32 = 36.0;

pub struct GearGlowPlugin;

impl Plugin for GearGlowPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LocalGlow>()
            .init_resource::<RemoteGlows>()
            .insert_resource(GlowOverride::from_env())
            .add_systems(Update, (local_glow, remote_glows, draw_glows).chain().in_set(TriggerSet))
            .add_systems(Update, paint_slot_glow);
    }
}

#[derive(Resource, Default, Clone, Copy, Debug, PartialEq)]
pub struct LocalGlow(pub GearGlow);

#[derive(Resource, Default)]
pub struct RemoteGlows {
    pub by_address: HashMap<String, GearGlow>,
    next: f32,
}

#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlowOverride(pub Option<u8>);

impl GlowOverride {
    pub fn parse(raw: &str) -> Self {
        GlowOverride(raw.trim().trim_start_matches('+').parse::<u8>().ok().map(|l| l.min(idlecore_core::upgrade::MAX_LEVEL)))
    }

    pub fn from_env() -> Self {
        std::env::var("IDLEBOT_GLOW").map(|v| Self::parse(&v)).unwrap_or_default()
    }

    pub fn level(self, real: u8) -> u8 {
        self.0.unwrap_or(real)
    }
}

pub fn glow_for(pieces: &[(u8, u8)]) -> GearGlow {
    let weapon = pieces.iter().filter(|(s, _)| *s == ac::SLOT_WEAPON).map(|p| p.1).max().unwrap_or(0);
    GearGlow::from_levels(weapon, pieces.iter().filter(|(s, _)| ac::is_armor_slot(*s)).map(|p| p.1))
}

fn local_glow(inv: Res<Inventory>, over: Res<GlowOverride>, mut local: ResMut<LocalGlow>) {
    if !inv.is_changed() && !over.is_changed() {
        return;
    }
    let pieces: Vec<(u8, u8)> = match over.0 {
        Some(l) => vec![(ac::SLOT_WEAPON, l), (ac::SLOT_ARMOR, l)],
        None => inv.gear.values().filter(|g| g.equipped).map(|g| (g.slot, g.plus)).collect(),
    };
    local.set_if_neq(LocalGlow(glow_for(&pieces)));
}

fn remote_glows(time: Res<Time>, net: Res<Net>, mut glows: ResMut<RemoteGlows>) {
    glows.next -= time.delta_secs();
    if glows.next > 0.0 {
        return;
    }
    glows.next = REMOTE_POLL_SECS;
    use crate::net::gen::gear_table::GearTableAccess;
    use crate::net::gen::gear_upgrade_table::GearUpgradeTableAccess;
    let me = net.address.clone().unwrap_or_default();
    let by_address = {
        let Ok(guard) = net.conn.lock() else { return };
        let Some(conn) = guard.as_ref() else { return };
        let levels: HashMap<u64, u8> = conn.db.gear_upgrade().iter().filter(|u| u.owner != me && u.level > 0).map(|u| (u.gear_id, u.level)).collect();
        let mut pieces: HashMap<String, Vec<(u8, u8)>> = HashMap::new();
        if !levels.is_empty() {
            for g in conn.db.gear().iter().filter(|g| g.equipped && g.owner != me) {
                if let Some(l) = levels.get(&g.gear_id) {
                    pieces.entry(g.owner.to_lowercase()).or_default().push((g.slot, *l));
                }
            }
        }
        pieces.into_iter().map(|(a, p)| (a, glow_for(&p))).filter(|(_, g)| !g.is_none()).collect()
    };
    glows.by_address = by_address;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wearer {
    pub feet: Vec2,
    pub glow: GearGlow,
    pub facing: f32,
    pub swinging: bool,
    pub phase: f32,
}

pub fn phase_of(seed: u64) -> f32 {
    (seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as f32 / (1u64 << 24) as f32
}

pub fn aura_quads(w: &Wearer, t: f32) -> Vec<Quad> {
    let tier = w.glow.aura();
    if tier == GlowTier::None {
        return Vec::new();
    }
    let p = glow::pulse(tier, t + w.phase * 3.0);
    let c = glow::tier_color_at(tier, t, w.phase);
    let k = tier.intensity();
    let r = tier.radius();
    let body = w.feet + Vec2::Y * BODY_LIFT;
    let rgba = |c: [f32; 3], a: f32| [c[0], c[1], c[2], a.clamp(0.0, 1.0)];
    let soft = |pos: Vec2, size: f32, squash: f32, color: [f32; 4], layer: Layer| Quad { pos, size, squash, color, blend: Blend::Add, layer, shape: Shape::Soft };
    let deep = tier.deep_color();
    let tint = |pos: Vec2, size: f32, squash: f32, a: f32| Quad { pos, size, squash, color: rgba(deep, a), blend: Blend::Alpha, layer: Layer::Ground, shape: Shape::Soft };
    let mut out = vec![
        tint(body, r * 1.9 * (0.94 + 0.06 * p), 1.3, 0.2 + k * 0.35 * p),
        tint(w.feet, r * 1.7, 0.36, 0.25 + k * 0.4 * p),
        soft(body, r * 2.0 * (0.92 + 0.08 * p), 1.3, rgba(c, k * 0.7 * p), Layer::Ground),
        soft(w.feet, r * 1.9 * (0.9 + 0.1 * p), 0.36, rgba(c, (k * 1.1 * p).min(0.95)), Layer::Ground),
    ];
    if tier >= GlowTier::Strong {
        out.push(soft(body, r * 1.05, 1.3, rgba(tier.core_color(), k * 0.4 * p), Layer::Ground));
    }
    if tier >= GlowTier::Intense {
        out.push(soft(body, r * 2.1, 1.25, rgba(c, 0.07 + 0.05 * p), Layer::Front));
    }
    let wt = w.glow.weapon;
    if wt != GlowTier::None {
        let wc = glow::tier_color_at(wt, t, w.phase + 0.3);
        let hand = body + Vec2::from_angle(w.facing) * 1.1 - Vec2::Y * 0.35;
        let wp = glow::pulse(wt, t * 1.3 + w.phase);
        out.push(soft(hand, 1.1 + 0.35 * wt.rank() as f32, 1.0, rgba(wc, wt.intensity() * 0.9 * wp), Layer::Front));
    }
    let n = tier.orbiters();
    for i in 0..n {
        let a = t * 2.4 + i as f32 * TAU / n as f32 + w.phase * TAU;
        let pos = body + Vec2::new(a.cos() * r * 0.7, a.sin() * r * 0.25 + (t * 3.0 + i as f32).sin() * 0.3);
        let layer = if a.sin() < 0.0 { Layer::Front } else { Layer::Ground };
        let oc = glow::hue(t * 0.4 + i as f32 / n as f32);
        out.push(soft(pos, 0.8, 1.0, rgba(oc, 0.35), layer));
        out.push(Quad { pos, size: 0.34, squash: 1.0, color: rgba(glow::hue(t * 0.4 + i as f32 / n as f32 + 0.5), 1.0), blend: Blend::Add, layer, shape: Shape::Pixel });
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn draw_glows(
    time: Res<Time>,
    local: Res<LocalGlow>,
    remote: Res<RemoteGlows>,
    skins: Option<Res<PlayerSkins>>,
    orientation: Option<Res<PlayerOrientation>>,
    mut fx: ResMut<Particles>,
    mut acc: Local<HashMap<Entity, (f32, f32)>>,
    me: Query<(Entity, &Transform), With<Player>>,
    others: Query<(Entity, &RemotePlayerMarker, &Transform, Option<&RemoteSkin>)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.1);
    let mut wearers: Vec<(Entity, Wearer)> = Vec::new();
    if let Ok((e, tf)) = me.single() {
        if !local.0.is_none() {
            wearers.push((e, Wearer {
                feet: tf.translation.truncate(),
                glow: local.0,
                facing: orientation.map(|o| o.facing_angle).unwrap_or(-std::f32::consts::FRAC_PI_2),
                swinging: skins.as_ref().is_some_and(|s| s.attack.is_some()),
                phase: 0.0,
            }));
        }
    }
    if !remote.by_address.is_empty() {
        for (e, marker, tf, skin) in &others {
            let Some(g) = remote.by_address.get(&marker.0.to_lowercase()) else { continue };
            wearers.push((e, Wearer {
                feet: tf.translation.truncate(),
                glow: *g,
                facing: skin.map(|s| s.facing).unwrap_or(0.0),
                swinging: skin.is_some_and(|s| s.attack.is_some()),
                phase: phase_of(e.to_bits()),
            }));
        }
    }
    acc.retain(|e, _| wearers.iter().any(|(w, _)| w == e));
    if !fx.active() {
        return;
    }
    for (e, w) in wearers {
        if !fx.visible(w.feet) {
            continue;
        }
        for q in aura_quads(&w, t) {
            fx.draw(q);
        }
        let tier = w.glow.aura();
        let slot = acc.entry(e).or_default();
        let motes = crate::particles::sim::rate_spawns(&mut slot.0, tier.mote_rate(), dt);
        for _ in 0..motes {
            let c = glow::tier_color_at(tier, t, w.phase + fx.pool.rng.unit() * 0.5);
            fx.spawn(Effect::GlowMote(tier, c), w.feet, None, Some(e));
        }
        let wt = w.glow.weapon;
        let rate = if w.swinging && wt.swing_trail() { SWING_RATE } else { 0.0 };
        let sparks = crate::particles::sim::rate_spawns(&mut slot.1, rate / 6.0, dt);
        for _ in 0..sparks {
            let c = glow::tier_color_at(wt, t, w.phase);
            fx.spawn(Effect::SwingShimmer(c), w.feet, Some(w.facing), None);
        }
    }
}

pub fn slot_outline(tier: GlowTier, t: f32) -> Option<(f32, Color)> {
    if tier == GlowTier::None {
        return None;
    }
    let [r, g, b] = glow::tier_color_at(tier, t, 0.0);
    let p = glow::pulse(tier, t);
    Some((tier.border_px(), Color::srgba(r, g, b, 0.45 + 0.55 * p)))
}

#[allow(clippy::type_complexity)]
fn paint_slot_glow(
    time: Res<Time>,
    inv: Res<Inventory>,
    over: Res<GlowOverride>,
    mut base: Local<HashMap<Entity, Outline>>,
    mut q: Query<(Entity, &mut Outline, Option<&HotbarSlot>, Option<&InvSlot>, Option<&EquipSlot>), Or<(With<HotbarSlot>, With<InvSlot>, With<EquipSlot>)>>,
) {
    let t = time.elapsed_secs();
    for (e, mut outline, hot, bag, equip) in &mut q {
        let level = if let Some(s) = equip {
            inv.equipped_in(s.0).map(|g| over.level(g.plus))
        } else {
            let idx = hot.map(|h| HOTBAR_BASE + h.0).or(bag.map(|b| b.0));
            idx.and_then(|i| inv.slots.get(i).cloned().flatten()).and_then(|n| inv.gear.get(&n)).map(|g| over.level(g.plus))
        };
        let orig = *base.entry(e).or_insert(*outline);
        let want = match slot_outline(glow::tier_for_level(level.unwrap_or(0)), t) {
            Some((px, color)) => Outline::new(Val::Px(px), Val::Px(1.0), color),
            None => orig,
        };
        if *outline != want {
            *outline = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wearer(level: u8) -> Wearer {
        Wearer { feet: Vec2::ZERO, glow: GearGlow::from_levels(level, [level]), facing: 0.0, swinging: false, phase: 0.0 }
    }

    #[test]
    fn override_parses_and_clamps() {
        assert_eq!(GlowOverride::parse("12"), GlowOverride(Some(12)));
        assert_eq!(GlowOverride::parse("+9"), GlowOverride(Some(9)));
        assert_eq!(GlowOverride::parse("99"), GlowOverride(Some(15)));
        assert_eq!(GlowOverride::parse("x"), GlowOverride(None));
        assert_eq!(GlowOverride(None).level(4), 4);
        assert_eq!(GlowOverride(Some(15)).level(4), 15);
    }

    #[test]
    fn glow_reads_weapon_and_armor_slots_only() {
        let g = glow_for(&[(ac::SLOT_WEAPON, 12), (ac::SLOT_HELMET, 6), (ac::SLOT_CHARM, 15)]);
        assert_eq!(g.weapon, GlowTier::Intense);
        assert_eq!(g.armor, GlowTier::Faint);
        assert!(glow_for(&[(ac::SLOT_CHARM, 15)]).is_none());
        assert!(glow_for(&[]).is_none());
    }

    #[test]
    fn aura_grows_with_each_tier() {
        assert!(aura_quads(&wearer(5), 0.0).is_empty());
        let counts: Vec<usize> = [6, 9, 12, 15].iter().map(|l| aura_quads(&wearer(*l), 0.3).len()).collect();
        assert!(counts.windows(2).all(|w| w[1] >= w[0]), "{counts:?}");
        assert!(counts[3] > counts[2]);
        let faint = aura_quads(&wearer(6), 0.3);
        let radiant = aura_quads(&wearer(15), 0.3);
        assert!(radiant[0].size > faint[0].size);
        assert!(radiant[0].color[3] > faint[0].color[3]);
    }

    #[test]
    fn orbiters_switch_between_front_and_back() {
        let layers: std::collections::HashSet<_> = (0..40)
            .flat_map(|k| aura_quads(&wearer(15), k as f32 * 0.1).into_iter().filter(|q| q.shape == Shape::Pixel).map(|q| q.layer == Layer::Front).collect::<Vec<_>>())
            .collect();
        assert_eq!(layers.len(), 2);
    }

    #[test]
    fn slot_outline_tracks_tier() {
        assert!(slot_outline(GlowTier::None, 0.0).is_none());
        let (faint, _) = slot_outline(GlowTier::Faint, 0.0).unwrap();
        let (radiant, _) = slot_outline(GlowTier::Radiant, 0.0).unwrap();
        assert!(radiant > faint);
    }

    #[test]
    fn phases_spread_out() {
        assert_ne!(phase_of(1), phase_of(2));
        assert!((0.0..1.0).contains(&phase_of(12345)));
    }
}
