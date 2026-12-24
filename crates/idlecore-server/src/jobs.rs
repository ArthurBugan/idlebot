use std::time::Duration;

use idlecore_core::jobs as jb;
use idlecore_core::{notices as nt, protocol as pr};
use spacetimedb::{ReducerContext, ScheduleAt, Table, TimeDuration, ViewContext};

use crate::types::*;

const INFO: u8 = 1;

fn every_ms(at: &ScheduleAt) -> Option<u64> {
    match at {
        ScheduleAt::Interval(d) => Some(d.to_micros().max(0) as u64 / 1000),
        _ => None,
    }
}

macro_rules! arm {
    ($ctx:ident; $($job:expr => $table:ident, $row:ident;)*) => {
        $({
            let every = jb::find($job).map_or(1_000, |j| j.every_ms);
            let rows: Vec<(u64, Option<u64>)> = $ctx.db.$table().iter().map(|r| (r.scheduled_id, every_ms(&r.scheduled_at))).collect();
            let fix = jb::repair(&rows, every);
            for id in &fix.extra {
                $ctx.db.$table().scheduled_id().delete(id);
            }
            if fix.arm {
                $ctx.db.$table().insert($row { scheduled_id: 0, scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_millis(every))), payload: 0 });
            }
            if fix != jb::Repair::default() {
                tracing::warn!("JOB-REPAIR {}: armed {}, removed {}", $job, fix.arm, fix.extra.len());
            }
        })*
    };
}

pub fn ensure(ctx: &ReducerContext) {
    arm! { ctx;
        jb::COMBAT => scheduled_combat_tick, ScheduledCombatTick;
        jb::WORLD => scheduled_mob_tick, ScheduledMobTick;
        jb::PLANTS => scheduled_plant_growth, ScheduledPlantGrowth;
        jb::EVENTS => scheduled_combat_cleanup, ScheduledCombatCleanup;
        jb::RAIN => scheduled_voice_cleanup, ScheduledVoiceCleanup;
        jb::IDLE => scheduled_idle_gains, ScheduledIdleGains;
        jb::HISTORY => scheduled_market_cleanup, ScheduledMarketCleanup;
        jb::UPKEEP => scheduled_eco_maintenance, ScheduledEcoMaintenance;
    }
    let now = now_secs(ctx);
    for j in jb::JOBS {
        if ctx.db.job_run().job().find(j.id.to_string()).is_none() {
            ctx.db.job_run().insert(JobRun { job: j.id.to_string(), last_run: 0, since: now });
        }
    }
    introduce(ctx);
}

fn introduce(ctx: &ReducerContext) {
    let row = ServerInfo { id: INFO, version: pr::OFFER.version, oldest_client: pr::OFFER.oldest_client };
    match ctx.db.server_info().id().find(INFO) {
        Some(old) if (old.version, old.oldest_client) == (row.version, row.oldest_client) => {}
        Some(_) => {
            ctx.db.server_info().id().update(row);
        }
        None => {
            ctx.db.server_info().insert(row);
        }
    }
}

pub fn ran(ctx: &ReducerContext, job: &str) {
    let now = now_secs(ctx);
    let old = ctx.db.job_run().job().find(job.to_string());
    if !jb::stamps(old.as_ref().map(|r| r.last_run), now) {
        return;
    }
    let row = JobRun { job: job.to_string(), last_run: now, since: old.as_ref().map_or(now, |r| r.since) };
    if old.is_some() {
        ctx.db.job_run().job().update(row);
    } else {
        ctx.db.job_run().insert(row);
    }
    ensure(ctx);
}

pub fn trusted(proven_login: bool, listed: bool) -> bool {
    listed && (proven_login || cfg!(feature = "dev_tools"))
}

#[allow(dead_code)]
pub fn admin(ctx: &ReducerContext) -> Result<String, String> {
    let me = crate::address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    let listed = ctx.db.keeper().player().find(&me).is_some();
    if trusted(crate::steam::required(ctx), listed) { Ok(me) } else { Err(nt::ADMINS_ONLY.into()) }
}

fn viewer_is_admin(ctx: &ViewContext) -> bool {
    let Some(me) = ctx.db.viewer().identity().find(ctx.sender()).map(|v| v.player) else { return false };
    let listed = ctx.db.keeper().player().find(me).is_some();
    trusted(ctx.db.auth_key().count() > 0, listed)
}

#[spacetimedb::view(accessor = my_jobs, public)]
pub fn my_jobs(ctx: &ViewContext) -> Vec<JobCard> {
    if !viewer_is_admin(ctx) {
        return Vec::new();
    }
    jb::JOBS.iter().filter_map(|j| ctx.db.job_run().job().find(j.id.to_string())).map(|r| JobCard { job: r.job, last_run: r.last_run, since: r.since }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_listed_players_with_a_proven_login_are_admins() {
        assert!(trusted(true, true));
        assert!(!trusted(true, false) && !trusted(false, false));
        assert_eq!(trusted(false, true), cfg!(feature = "dev_tools"));
    }

    #[test]
    fn intervals_are_read_back_in_milliseconds() {
        let at = |ms| ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_millis(ms)));
        assert_eq!(every_ms(&at(250)), Some(250));
        assert_eq!(every_ms(&ScheduleAt::Time(spacetimedb::Timestamp::UNIX_EPOCH)), None);
        for j in jb::JOBS {
            assert_eq!(jb::repair(&[(1, every_ms(&at(j.every_ms)))], j.every_ms), jb::Repair::default(), "{}", j.id);
        }
    }

    #[test]
    fn every_job_of_the_list_is_armed_and_noted() {
        let types = include_str!("types/mod.rs");
        let clock = include_str!("scheduler.rs");
        assert_eq!(types.matches("scheduled(").count(), jb::JOBS.len());
        assert_eq!(clock.matches("jobs::ran(ctx, jb::").count(), jb::JOBS.len());
        for j in jb::JOBS {
            assert!(types.contains(&format!("scheduled({})", j.id)), "{}", j.id);
        }
    }
}
