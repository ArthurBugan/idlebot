use spacetimedb::{rand::Rng, ReducerContext, Table};

use idlecore_core::action_combat as ac;
use idlecore_core::combat_event::STATUS_ONLINE;
use idlecore_core::depths::{self as dp, Arena};
use idlecore_core::landmarks::SiteKind;

use crate::economy::{add_gold, find_player};
use crate::objects::add_item;
use crate::types::{depth_best, depth_diver, depth_record, depth_run, mob, now_secs, player, site_state, DepthBest, DepthDiver, DepthRecord, DepthRun, Player};

pub fn diving(ctx: &ReducerContext, who: &str) -> Option<DepthDiver> {
    ctx.db.depth_diver().player().find(who.to_string())
}

fn divers(ctx: &ReducerContext, run: u64) -> Vec<DepthDiver> {
    ctx.db.depth_diver().divers_by_run().filter(run).collect()
}

fn best_of(ctx: &ReducerContext, who: &str) -> DepthBest {
    ctx.db.depth_best().player().find(who.to_string()).unwrap_or(DepthBest { player: who.to_string(), best: 0, checkpoint: 1 })
}

pub fn free_place(used: &[i32]) -> Option<i32> {
    (0..dp::MAX_RUNS).find(|p| !used.contains(p))
}

fn arrive(ctx: &ReducerContext, who: &str, at: (f64, f64), now: u64) {
    let Some(mut p) = find_player(ctx, who) else { return };
    crate::villages::put(&mut p, at);
    p.grace_until = p.grace_until.max(now + 3);
    crate::player::seen(&mut p, now);
    ctx.db.player().address().update(p);
}

fn mate_run(ctx: &ReducerContext, who: &str) -> Option<DepthRun> {
    let pid = crate::party::party_of(ctx, who)?;
    crate::party::members(ctx, pid)
        .iter()
        .filter_map(|m| diving(ctx, m))
        .filter_map(|d| ctx.db.depth_run().run_id().find(d.run_id))
        .find(|r| !r.fallen.iter().any(|f| f == who))
}

pub fn enter(ctx: &ReducerContext, who: &str, from_checkpoint: bool) -> Result<(), String> {
    let now = now_secs(ctx);
    let p = find_player(ctx, who).ok_or("Player not found")?;
    let here = (p.position_x, p.position_y);
    let site = crate::sites::inside(here).filter(|s| s.kind == SiteKind::Cave);
    let cleared = site.is_some_and(|s| ctx.db.site_state().key().find(s.key()).is_some_and(|t| t.cleared_until > now));
    let no = dp::enter_refusal(!crate::combat::is_alive(&p, now), crate::shrines::hunted(ctx, &p, now), site.is_some(), cleared, diving(ctx, who).is_some());
    if let Some(why) = no {
        return Err(why.to_string());
    }
    let Some(site) = site else { return Err("Entre em uma caverna para descer".to_string()) };
    let joined = mate_run(ctx, who);
    let run = match joined {
        Some(r) => r,
        None => {
            let start = dp::start_floor(site.level, p.level);
            let floor = if from_checkpoint { best_of(ctx, who).checkpoint.max(start) } else { start };
            let used: Vec<i32> = ctx.db.depth_run().iter().map(|r| r.place).collect();
            let place = free_place(&used).ok_or("As profundezas estão cheias. Tente de novo em instantes")?;
            let run = ctx.db.depth_run().insert(DepthRun { run_id: 0, place, floor, left: 0, cleared: false, floor_at: now, fallen: Vec::new() });
            open_floor(ctx, run, 1, now)
        }
    };
    let nth = divers(ctx, run.run_id).len();
    ctx.db.depth_diver().insert(DepthDiver { player: who.to_string(), run_id: run.run_id, return_x: here.0, return_y: here.1 });
    arrive(ctx, who, Arena::of_floor(run.place, run.floor).entry(nth), now);
    tracing::info!("DEPTHS-ENTER {who} run {} floor {}", run.run_id, run.floor);
    Ok(())
}

fn clear_mobs(ctx: &ReducerContext, run: u64) {
    let pack = dp::pack(run);
    let ids: Vec<u64> = ctx.db.mob().iter().filter(|m| m.pack_id == pack).map(|m| m.mob_id).collect();
    for id in ids {
        crate::sites::forget_boss(ctx, id);
        ctx.db.mob().mob_id().delete(id);
    }
}

fn open_floor(ctx: &ReducerContext, mut run: DepthRun, people: usize, now: u64) -> DepthRun {
    let arena = Arena::of_floor(run.place, run.floor);
    let crew = dp::crew(run.floor, people);
    let level = dp::level_of(run.floor);
    let pack = dp::pack(run.run_id);
    let roster = ac::biome_roster(dp::land(run.floor));
    let mut rng = ctx.rng();
    let mut left = 0;
    for (i, at) in arena.spots(crew.mobs, rng.gen()).into_iter().enumerate() {
        let elite = i < crew.elites;
        let affixes = if elite { idlecore_core::affixes::roll(level, |n| rng.gen_range(0..n)) } else { 0 };
        if crate::roam::spawn_one(ctx, roster[rng.gen_range(0..roster.len())], at, level, elite, affixes, pack, now).is_some() {
            left += 1;
        }
    }
    if crew.boss && crate::corruption::spawn_boss(ctx, dp::region(run.floor), arena.middle(), level + 1, pack, now).is_some() {
        left += 1;
    }
    run.left = left;
    run.cleared = false;
    run.floor_at = now;
    ctx.db.depth_run().run_id().update(run.clone());
    run
}

pub fn next(ctx: &ReducerContext, who: &str) -> Result<(), String> {
    let now = now_secs(ctx);
    let p = find_player(ctx, who).ok_or("Player not found")?;
    let d = diving(ctx, who).ok_or("Você não está nas profundezas")?;
    let mut run = ctx.db.depth_run().run_id().find(d.run_id).ok_or("A descida terminou")?;
    if !crate::combat::is_alive(&p, now) {
        return Err("Morto".to_string());
    }
    if !run.cleared {
        return Err("Derrote todos os monstros deste andar primeiro".to_string());
    }
    let stairs = Arena::of_floor(run.place, run.floor).stairs();
    if (p.position_x - stairs.0).hypot(p.position_y - stairs.1) > dp::REACH {
        return Err("Chegue perto da escadaria".to_string());
    }
    clear_mobs(ctx, run.run_id);
    run.floor += 1;
    let team = divers(ctx, run.run_id);
    let run = open_floor(ctx, run, team.len(), now);
    let arena = Arena::of_floor(run.place, run.floor);
    for (i, d) in team.iter().enumerate() {
        arrive(ctx, &d.player, arena.entry(i), now);
    }
    Ok(())
}

pub fn leave(ctx: &ReducerContext, who: &str) -> Result<(), String> {
    let now = now_secs(ctx);
    let p = find_player(ctx, who).ok_or("Player not found")?;
    let d = diving(ctx, who).ok_or("Você não está nas profundezas")?;
    if !crate::combat::is_alive(&p, now) {
        return Err("Morto".to_string());
    }
    if crate::shrines::hunted(ctx, &p, now) {
        return Err("Não dá para sair em combate".to_string());
    }
    surface(ctx, &d, now);
    Ok(())
}

fn surface(ctx: &ReducerContext, d: &DepthDiver, now: u64) {
    ctx.db.depth_diver().player().delete(d.player.clone());
    arrive(ctx, &d.player, (d.return_x, d.return_y), now);
    if let Some(p) = find_player(ctx, &d.player) {
        crate::world::ensure_tiles_around(ctx, p.hex_q, p.hex_r);
        crate::world::ensure_deco_around(ctx, p.hex_q, p.hex_r);
    }
}

pub fn wake_outside(ctx: &ReducerContext, p: &Player, now: u64) -> bool {
    let Some(d) = diving(ctx, &p.address) else { return false };
    if let Some(mut run) = ctx.db.depth_run().run_id().find(d.run_id) {
        run.fallen.push(p.address.clone());
        ctx.db.depth_run().run_id().update(run);
    }
    let mut s = p.clone();
    s.player_hp = crate::combat::max_hp_of(p);
    s.death_until = 0;
    s.dash_until = 0;
    s.hostile_until = 0;
    s.grace_until = now + idlecore_core::player_combat::RESPAWN_GRACE_SECS;
    ctx.db.player().address().update(s);
    surface(ctx, &d, now);
    true
}

pub fn tick(ctx: &ReducerContext, now: u64) {
    settle_week(ctx, dp::week_of(now));
    for d in ctx.db.depth_diver().iter().collect::<Vec<_>>() {
        let Some(p) = find_player(ctx, &d.player) else {
            ctx.db.depth_diver().player().delete(d.player);
            continue;
        };
        if !dp::inside(p.position_x, p.position_y) {
            ctx.db.depth_diver().player().delete(d.player);
        } else if p.status != STATUS_ONLINE || ctx.db.depth_run().run_id().find(d.run_id).is_none() {
            surface(ctx, &d, now);
        }
    }
    let runs: Vec<DepthRun> = ctx.db.depth_run().iter().collect();
    if runs.is_empty() {
        return;
    }
    let packs = crate::corruption::pack_sizes(ctx);
    for mut run in runs {
        let team = divers(ctx, run.run_id);
        if team.is_empty() {
            if now >= run.floor_at + dp::EMPTY_SECS {
                clear_mobs(ctx, run.run_id);
                ctx.db.depth_run().run_id().delete(run.run_id);
            }
            continue;
        }
        if run.cleared {
            continue;
        }
        let left = packs.get(&dp::pack(run.run_id)).copied().unwrap_or(0);
        if left == run.left && left > 0 {
            continue;
        }
        run.left = left;
        run.cleared = left == 0;
        ctx.db.depth_run().run_id().update(run.clone());
        if run.cleared {
            for d in team {
                pay(ctx, &d.player, run.floor, now);
            }
        }
    }
}

fn pay(ctx: &ReducerContext, who: &str, floor: u32, now: u64) {
    let Some(mut p) = find_player(ctx, who).filter(|p| crate::combat::is_alive(p, now)) else { return };
    let r = dp::reward(floor);
    add_item(ctx, who, &r.grade.item(), u64::from(r.stones));
    if r.relics > 0 {
        add_item(ctx, who, dp::region(floor).relic, r.relics);
    }
    add_gold(ctx, &mut p, r.gold, "depths");
    let old = best_of(ctx, who);
    let next = DepthBest { player: who.to_string(), best: old.best.max(floor), checkpoint: dp::checkpoint_after(floor, old.checkpoint) };
    if ctx.db.depth_best().player().find(who.to_string()).is_some() {
        ctx.db.depth_best().player().update(next);
    } else {
        ctx.db.depth_best().insert(next);
    }
    record(ctx, who, floor, now);
}

pub fn overflow(mut rows: Vec<(String, u32, u64)>, keep: usize) -> Vec<String> {
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    rows.into_iter().skip(keep).map(|r| r.0).collect()
}

pub fn ranking(mut rows: Vec<(String, u32, u64)>) -> Vec<(String, u32)> {
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    rows.into_iter().map(|r| (r.0, r.1)).collect()
}

fn settle_week(ctx: &ReducerContext, week: u64) {
    let old: Vec<DepthRecord> = ctx.db.depth_record().iter().filter(|r| r.week != week).collect();
    if old.is_empty() {
        return;
    }
    let board = ranking(old.iter().map(|r| (r.player.clone(), r.floor, r.reached_at)).collect());
    for r in old {
        ctx.db.depth_record().player().delete(r.player);
    }
    for (i, (who, floor)) in board.into_iter().enumerate() {
        let (Some(r), Some(mut p)) = (dp::prize(i + 1, floor), find_player(ctx, &who)) else { continue };
        add_gold(ctx, &mut p, r.gold, "depths_week");
        add_item(ctx, &who, &r.grade.item(), u64::from(r.stones));
        if r.relics > 0 {
            add_item(ctx, &who, dp::region(floor).relic, r.relics);
        }
        crate::letters::send(ctx, &who, format!("Ranking das Profundezas: {}º lugar da semana, andar {floor}. Você ganhou {} de ouro e {} × Aprimoramento Arcano", i + 1, r.gold, r.stones));
    }
}

fn record(ctx: &ReducerContext, who: &str, floor: u32, now: u64) {
    let week = dp::week_of(now);
    settle_week(ctx, week);
    let row = DepthRecord { player: who.to_string(), week, floor, reached_at: now };
    match ctx.db.depth_record().player().find(who.to_string()) {
        Some(r) if r.floor >= floor => {}
        Some(_) => {
            ctx.db.depth_record().player().update(row);
        }
        None => {
            ctx.db.depth_record().insert(row);
        }
    }
    let rows = ctx.db.depth_record().iter().map(|r| (r.player, r.floor, r.reached_at)).collect();
    for gone in overflow(rows, dp::RECORD_ROWS) {
        ctx.db.depth_record().player().delete(gone);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_reused_and_can_run_out() {
        assert_eq!(free_place(&[]), Some(0));
        assert_eq!(free_place(&[0, 1, 3]), Some(2));
        assert_eq!(free_place(&(0..dp::MAX_RUNS).collect::<Vec<_>>()), None);
    }

    #[test]
    fn the_week_ranks_the_deepest_and_then_the_fastest() {
        let rows = vec![("a".to_string(), 5, 10), ("b".to_string(), 9, 20), ("c".to_string(), 5, 5)];
        assert_eq!(ranking(rows), vec![("b".to_string(), 9), ("c".to_string(), 5), ("a".to_string(), 5)]);
    }

    #[test]
    fn the_board_keeps_the_deepest_and_the_first_to_get_there() {
        let rows = vec![("a".to_string(), 5, 10), ("b".to_string(), 9, 20), ("c".to_string(), 5, 5)];
        assert_eq!(overflow(rows.clone(), 2), vec!["a".to_string()]);
        assert!(overflow(rows, 9).is_empty());
    }
}
