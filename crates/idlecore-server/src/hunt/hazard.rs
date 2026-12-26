use super::*;

const PULSE_MS: u64 = 1000;

pub fn pulses(born_ms: u64, now_ms: u64) -> bool {
    let age = now_ms.saturating_sub(born_ms);
    age >= PULSE_MS && age / PULSE_MS > age.saturating_sub(ai::TICK_MS) / PULSE_MS
}

pub fn spill(ctx: &ReducerContext, m: &Mob, at: (f64, f64), radius: f32, dmg: u32, last_ms: u64, now_ms: u64) {
    ctx.db.mob_hazard().insert(MobHazard {
        hazard_id: 0,
        x: at.0,
        y: at.1,
        radius,
        dmg,
        mob_level: m.mob_level,
        kind: m.kind.clone(),
        owner_mob: m.mob_id,
        born_ms: now_ms,
        until_ms: now_ms + last_ms,
    });
}

pub fn clear(ctx: &ReducerContext, owner: u64) {
    let pools: Vec<u64> = ctx.db.mob_hazard().iter().filter(|h| h.owner_mob == owner).map(|h| h.hazard_id).collect();
    for id in pools {
        ctx.db.mob_hazard().hazard_id().delete(id);
    }
    let falling: Vec<u64> = ctx.db.mob_blast().iter().filter(|b| b.owner_mob == owner).map(|b| b.blast_id).collect();
    for id in falling {
        ctx.db.mob_blast().blast_id().delete(id);
    }
}

pub fn tick(ctx: &ReducerContext, now_ms: u64, crowd: &Crowd) {
    let mut burnt: HashSet<usize> = HashSet::new();
    for h in ctx.db.mob_hazard().iter().collect::<Vec<MobHazard>>() {
        if now_ms >= h.until_ms {
            ctx.db.mob_hazard().hazard_id().delete(h.hazard_id);
            continue;
        }
        if !pulses(h.born_ms, now_ms) {
            continue;
        }
        for i in crowd.within((h.x, h.y), f64::from(h.radius)) {
            if !burnt.insert(i) || !crate::housing::clear_shot(ctx, (h.x, h.y), crowd.all[i].at) {
                continue;
            }
            if let Some(p) = ctx.db.player().address().find(&crowd.all[i].address) {
                roam::hurt_player(ctx, &p, roam::Blow { dmg: h.dmg, source: &h.kind, mob_id: 0, level: h.mob_level, affixes: 0, shove_from: None, rival: None }, now_ms);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cloud_hurts_once_a_second_and_never_on_arrival() {
        let hits: Vec<u64> = (0..=16).map(|i| i * ai::TICK_MS).filter(|t| pulses(5000, 5000 + t)).collect();
        assert_eq!(hits, vec![1000, 2000, 3000, 4000]);
    }
}
