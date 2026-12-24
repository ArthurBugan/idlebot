use idlecore_core::boss_kit::{self as bk, Extra, Kit, Move};
use idlecore_core::landmarks as lm;
use idlecore_core::world_boss as wb;

use super::*;
use crate::types::{site_boss, world_boss, MobBlast};

const WAKE_RANGE: f64 = 28.0;
const SCALE_EVERY_MS: u64 = 2000;

pub struct Lair {
    kit: &'static Kit,
    pub home: (f64, f64),
    radius: f64,
    hp_mult: u32,
    reset_ms: u64,
}

pub fn lairs(ctx: &ReducerContext) -> HashMap<u64, Lair> {
    let (sites, world) = (ctx.db.site_boss(), ctx.db.world_boss());
    let sites = sites.iter().map(|b| (b.mob_id, Lair { kit: bk::kit_for(&b.name), home: (b.x, b.y), radius: bk::LAIR_RADIUS, hp_mult: lm::BOSS_HP_MULT, reset_ms: bk::EMPTY_RESET_MS }));
    let world = world.iter().map(|b| (b.mob_id, Lair { kit: &bk::WORLD_KIT, home: (b.x, b.y), radius: bk::WORLD_LAIR_RADIUS, hp_mult: wb::HP_MULT, reset_ms: bk::WORLD_EMPTY_RESET_MS }));
    sites.chain(world).collect()
}

fn inside(home: (f64, f64), radius: f64, p: (f64, f64)) -> (f64, f64) {
    let d = dist(home, p);
    if d <= radius {
        return p;
    }
    (home.0 + (p.0 - home.0) / d * radius, home.1 + (p.1 - home.1) / d * radius)
}

fn solo_hp(row: &Mob, kind: &cfg::MobKind, lair: &Lair) -> u32 {
    ac::mob_hp_for_level(kind.hp, row.mob_level, true).saturating_mul(lair.hp_mult)
}

impl World<'_> {
    pub(super) fn run_boss(&mut self, row: &mut Mob, b: &mut MobBrain, kind: &'static cfg::MobKind, lair: &Lair) {
        let now = self.now_ms;
        let foes: Vec<usize> = self.crowd.within(lair.home, lair.radius).collect();
        if foes.is_empty() {
            self.boss_alone(row, b, kind, lair);
            return;
        }
        b.empty_ms = 0;
        let phase = lair.kit.phase_at(row.hp, row.max_hp);
        if phase > b.phase as usize {
            b.phase = phase as u8;
            b.step = 0;
            b.chain_left = 0;
            row.ai_state = ai::AI_ROAR;
            row.attack_shape = 0;
            row.state_until_ms = now + bk::ROAR_MS;
            emit_player_event(self.ctx, crate::types::CE_SPLASH, row.hex_id, 0, row.mob_id, "roar", now / 1000);
            return;
        }
        if now % SCALE_EVERY_MS < ai::TICK_MS && row.hp < row.max_hp {
            let fighters = crate::world_boss::contributors(self.ctx, row.mob_id).len() as u32;
            let want = bk::hp_for_group(solo_hp(row, kind, lair), fighters);
            (row.hp, row.max_hp) = bk::grown_hp(row.hp, row.max_hp, want);
        }
        let foe = self.boss_target(row, b, &foes);
        match row.ai_state {
            ac::AI_CHASE => self.boss_chase(row, b, kind, lair, foe),
            ac::AI_WINDUP => {
                let mv = self.current_move(b, lair);
                if mv.turn_deg == 0.0 || b.chain_left == mv.chain {
                    self.track(row, &mv.attack, Some(foe));
                }
                if now >= row.state_until_ms {
                    self.boss_strike(row, b, kind, lair, mv, foe, &foes);
                }
            }
            ac::AI_NOTICE | ac::AI_RECOVER | ac::AI_STAGGER | ai::AI_ROAR => {
                if now >= row.state_until_ms {
                    row.ai_state = ac::AI_CHASE;
                    b.state_ms = now;
                }
            }
            _ => {
                let q = self.crowd.all[foe].at;
                if row.hp < row.max_hp || dist(here(row), q) <= WAKE_RANGE && self.grid.sees(here(row), q) {
                    self.lock_on(row, foe);
                    row.ai_state = ac::AI_NOTICE;
                    row.state_until_ms = now + 2 * ac::NOTICE_MS;
                }
            }
        }
    }

    fn boss_target(&self, row: &mut Mob, b: &mut MobBrain, foes: &[usize]) -> usize {
        let at = here(row);
        let current = self.quarry(row).filter(|i| foes.contains(i));
        let free = matches!(row.ai_state, ac::AI_CHASE);
        if let Some(i) = current.filter(|_| !free || self.now_ms < b.retarget_ms) {
            return i;
        }
        let rivals: Vec<Rival> = foes
            .iter()
            .map(|i| {
                let q = &self.crowd.all[*i];
                Rival { dist: dist(at, q.at), hits: hits_by(b, &q.address), current: false }
            })
            .collect();
        let turn = b.retarget_ms != 0 && foes.len() > 1 && b.step % 3 == 2;
        let pick = if turn { b.step as usize % foes.len() } else { ai::pick_rival(&rivals, bk::LAIR_RADIUS).unwrap_or(0) };
        if row.ai_state != ac::AI_IDLE {
            b.retarget_ms = self.now_ms + bk::TARGET_MS;
            self.lock_on(row, foes[pick]);
        }
        foes[pick]
    }

    fn boss_alone(&mut self, row: &mut Mob, b: &mut MobBrain, kind: &cfg::MobKind, lair: &Lair) {
        let now = self.now_ms;
        let at = here(row);
        let fought = row.hp < row.max_hp || b.phase > 0 || row.ai_state != ac::AI_IDLE;
        if fought {
            if b.empty_ms == 0 {
                b.empty_ms = now;
            }
            row.ai_state = ai::AI_RETURN;
            row.attack_shape = 0;
            if now >= b.empty_ms + lair.reset_ms {
                row.max_hp = solo_hp(row, kind, lair);
                row.hp = row.max_hp;
                row.ai_state = ac::AI_IDLE;
                row.aggro_target.clear();
                row.aggro_until_secs = 0;
                *b = fresh(row.mob_id, lair.home);
                dismiss(self.ctx, row.mob_id);
                hazard::clear(self.ctx, row.mob_id);
                crate::world_boss::clear_hits(self.ctx, row.mob_id);
                spacetimedb::log::info!("BOSS-RESET {} {}", row.mob_id, lair.kit.boss);
            }
        }
        if dist(at, lair.home) > ai::HOME_REACH {
            let speed = ac::mob_profile(kind.name).speed as f64 * ai::RETURN_SPEED;
            self.travel(row, b, lair.home, Some(lair.home), speed * DT);
        }
    }

    fn current_move(&self, b: &MobBrain, lair: &Lair) -> &'static Move {
        let moves = lair.kit.phases[(b.phase as usize).min(2)].moves;
        &moves[b.step as usize % moves.len()]
    }

    fn boss_chase(&mut self, row: &mut Mob, b: &mut MobBrain, kind: &cfg::MobKind, lair: &Lair, foe: usize) {
        let now = self.now_ms;
        let at = here(row);
        let q = self.crowd.all[foe].at;
        let mv = self.current_move(b, lair);
        let d = dist(at, q);
        let sees = self.grid.sees(at, q);
        if d <= f64::from(mv.attack.trigger_range) && sees && ai::on_screen(at, q) {
            b.chain_left = mv.chain;
            self.begin(row, mv.attack, foe);
            return;
        }
        if now >= b.state_ms + bk::PATIENCE_MS {
            b.state_ms = now;
            b.step = b.step.wrapping_add(1);
        }
        let family = ai::family(kind.name);
        let hop = ai::hop_pace(family, row.mob_id, now);
        if hop == 0.0 {
            return;
        }
        let swift = if fx::has(row.affixes, fx::SWIFT) { fx::SWIFT_SPEED_MULT } else { 1.0 };
        let speed = (ac::mob_profile(kind.name).speed as f64).max(6.0) * 1.2 * swift * hop * idlecore_core::materials::chilled_speed(row.slow_until_ms, now, true);
        let to = inside(lair.home, lair.radius - 6.0, q);
        self.travel(row, b, to, Some(to), speed * DT);
    }

    #[allow(clippy::too_many_arguments)]
    fn boss_strike(&mut self, row: &mut Mob, b: &mut MobBrain, kind: &'static cfg::MobKind, lair: &Lair, mv: &'static Move, foe: usize, foes: &[usize]) {
        let now = self.now_ms;
        let first = b.chain_left == mv.chain;
        let dmg = self.damage(row, kind, mv.attack.dmg_mult * if first { 1.0 } else { 0.8 });
        self.hit_area(row, dmg);
        let origin = here(row);
        let aim = (row.aim_x, row.aim_y);
        self.lunge(row, &mv.attack);
        let kept = inside(lair.home, lair.radius - 4.0, here(row));
        roam::set_pos(row, kept.0, kept.1);
        row.beat_count = row.beat_count.wrapping_add(1);
        if first {
            self.boss_extra(row, kind, lair, mv.extra, foe, foes);
        }
        let phase = &lair.kit.phases[(b.phase as usize).min(2)];
        if b.chain_left > 0 {
            b.chain_left -= 1;
            self.begin(row, mv.attack, foe);
            let windup = (bk::chain_windup(mv.attack.windup_ms) as f32 * idlecore_core::zones::windup_scale(row.mob_level)).round() as u64;
            row.windup_ms = windup as u32;
            row.state_until_ms = now + windup;
            if mv.turn_deg != 0.0 {
                (row.aim_x, row.aim_y) = bk::turned(origin, aim, mv.turn_deg);
            }
            return;
        }
        b.step = b.step.wrapping_add(1);
        b.state_ms = now;
        self.recover(row, mv.attack.recover_ms * phase.pace_pct / 100);
    }

    fn boss_extra(&mut self, row: &Mob, kind: &'static cfg::MobKind, lair: &Lair, extra: Extra, foe: usize, foes: &[usize]) {
        let ctx = self.ctx;
        let now = self.now_ms;
        let mut rng = ctx.rng();
        let target = self.crowd.all[foe].at;
        match extra {
            Extra::None => {}
            Extra::Rain { count, radius, spread } => {
                let roll: (f64, f64) = (rng.gen_range(0.0..1.0), 0.0);
                let others: Vec<(f64, f64)> = foes.iter().filter(|i| **i != foe).take(count as usize / 2).map(|i| self.crowd.all[*i].at).collect();
                for i in 0..count {
                    let at = match i.checked_sub(1).and_then(|k| others.get(k as usize)) {
                        Some(p) => *p,
                        None => bk::rain_spot(i, target, f64::from(spread), (roll.0, rng.gen_range(0.0..1.0))),
                    };
                    let delay = bk::RAIN_DELAY_MS + u64::from(i) * bk::RAIN_GAP_MS;
                    ctx.db.mob_blast().insert(MobBlast {
                        blast_id: 0,
                        x: at.0,
                        y: at.1,
                        radius,
                        dmg: self.damage(row, kind, 1.5),
                        mob_level: row.mob_level,
                        kind: row.kind.clone(),
                        detonate_at_ms: now + delay,
                        delay_ms: delay as u32,
                        owner_mob: row.mob_id,
                    });
                }
            }
            Extra::Pools { count, radius, secs } => {
                for i in 0..count {
                    let at = bk::rain_spot(i, (row.aim_x, row.aim_y), 8.0, (rng.gen_range(0.0..1.0), rng.gen_range(0.0..1.0)));
                    hazard::spill(ctx, row, at, radius, self.damage(row, kind, 0.4), u64::from(secs) * 1000, now);
                }
            }
            Extra::Summon { kind: what, count } => {
                let have = self.helpers.get(&row.mob_id).copied().unwrap_or(0);
                let n = usize::from(count).min(bk::MAX_SUMMONS.saturating_sub(have));
                for k in 0..n {
                    let a = k as f64 / n as f64 * std::f64::consts::TAU + rng.gen_range(0.0..1.0);
                    let from = here(row);
                    let at = self.grid.throw(from, inside(lair.home, lair.radius - 6.0, (from.0 + a.cos() * 6.0, from.1 + a.sin() * 6.0)));
                    summon(ctx, row, what, at, row.mob_level.saturating_sub(3), now);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bosses_stay_inside_their_lair() {
        let home = (100.0, 50.0);
        assert_eq!(inside(home, 10.0, (104.0, 50.0)), (104.0, 50.0));
        let p = inside(home, 10.0, (300.0, 50.0));
        assert!((dist(home, p) - 10.0).abs() < 1e-9);
        assert_eq!(inside(home, 10.0, home), home);
    }
}
