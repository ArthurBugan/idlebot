#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: &'static str,
    pub label: &'static str,
    pub every_ms: u64,
}

const fn job(id: &'static str, label: &'static str, every_ms: u64) -> Job {
    Job { id, label, every_ms }
}

pub const COMBAT: &str = "combat_tick";
pub const WORLD: &str = "mob_tick";
pub const PLANTS: &str = "plant_growth_tick";
pub const EVENTS: &str = "combat_cleanup_tick";
pub const RAIN: &str = "rain_tick";
pub const IDLE: &str = "idle_gains_tick";
pub const UPKEEP: &str = "eco_maintenance_tick";

pub const JOBS: [Job; 7] = [
    job(COMBAT, "Combate", crate::combat_clock::COMBAT_TICK_MS),
    job(WORLD, "Mundo e inimigos", 1_000),
    job(PLANTS, "Árvores e plantas", 10_000),
    job(EVENTS, "Limpeza do combate e do chat", 30_000),
    job(RAIN, "Chuva nas plantações e limpeza dos ganhos", 60_000),
    job(IDLE, "Ganhos fora do jogo", 300_000),
    job(UPKEEP, "Terrenos e casas abandonadas", 3_600_000),
];

pub const STAMP_SECS: u64 = 10;
const GRACE_SECS: u64 = 60;

pub fn find(id: &str) -> Option<&'static Job> {
    JOBS.iter().find(|j| j.id == id)
}

pub fn stamps(last: Option<u64>, now: u64) -> bool {
    last.is_none_or(|l| now >= l + STAMP_SECS || l > now)
}

pub fn late(job: &Job, last: u64, since: u64, now: u64) -> bool {
    let last = last.max(since);
    let every = job.every_ms.div_ceil(1000);
    now.saturating_sub(last) > every + (every / 2).max(GRACE_SECS)
}

pub fn ago(secs: u64) -> String {
    match secs {
        0..=59 => format!("há {secs} s"),
        60..=3_599 => format!("há {} min", secs / 60),
        3_600..=86_399 => format!("há {} h", secs / 3_600),
        _ => format!("há {} dias", secs / 86_400),
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Repair {
    pub extra: Vec<u64>,
    pub arm: bool,
}

pub fn repair(rows: &[(u64, Option<u64>)], every_ms: u64) -> Repair {
    let good = rows.iter().find(|(_, every)| *every == Some(every_ms)).map(|(id, _)| *id);
    Repair { extra: rows.iter().map(|(id, _)| *id).filter(|id| Some(*id) != good).collect(), arm: good.is_none() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_job_is_armed_once() {
        assert_eq!(repair(&[], 1000), Repair { extra: vec![], arm: true });
        assert_eq!(repair(&[(7, Some(1000))], 1000), Repair::default());
    }

    #[test]
    fn doubled_and_changed_jobs_are_put_right() {
        assert_eq!(repair(&[(1, Some(1000)), (2, Some(1000))], 1000), Repair { extra: vec![2], arm: false });
        assert_eq!(repair(&[(1, Some(5000))], 1000), Repair { extra: vec![1], arm: true });
        assert_eq!(repair(&[(1, None), (2, Some(1000))], 1000), Repair { extra: vec![1], arm: false });
    }

    #[test]
    fn fast_jobs_note_their_run_only_now_and_then() {
        assert!(stamps(None, 100));
        assert!(!stamps(Some(100), 109));
        assert!(stamps(Some(100), 110));
        assert!(stamps(Some(500), 110), "a date in the future is corrected");
    }

    #[test]
    fn a_job_is_late_only_after_a_fair_wait() {
        let (fast, slow) = (find(COMBAT).unwrap(), find(UPKEEP).unwrap());
        assert!(!late(fast, 1000, 1, 1000 + STAMP_SECS + 5));
        assert!(late(fast, 1000, 1, 1062));
        assert!(!late(slow, 1000, 1, 1000 + 3_600 + 1_800));
        assert!(late(slow, 1000, 1, 1000 + 3_600 + 1_801));
        assert!(!late(slow, 5000, 1, 1000));
    }

    #[test]
    fn a_new_job_gets_its_first_turn_before_it_is_late() {
        let slow = find(UPKEEP).unwrap();
        assert!(!late(slow, 0, 1000, 1000 + 3_600));
        assert!(late(slow, 0, 1000, 1000 + 5_401));
    }

    #[test]
    fn renamed_and_retired_jobs_are_no_longer_known() {
        for old in ["voice_cleanup_tick", "market_cleanup_tick"] {
            assert!(find(old).is_none(), "{old}");
        }
        assert_eq!(find(RAIN).map(|j| j.every_ms), Some(60_000));
    }

    #[test]
    fn jobs_have_unique_names_and_labels() {
        for (i, a) in JOBS.iter().enumerate() {
            assert!(a.every_ms > 0 && !a.label.is_empty());
            assert!(JOBS[..i].iter().all(|b| a.id != b.id && a.label != b.label));
        }
    }

    #[test]
    fn times_are_told_in_the_largest_whole_unit() {
        assert_eq!([5, 60, 7_300, 200_000].map(ago), ["há 5 s", "há 1 min", "há 2 h", "há 2 dias"]);
    }
}
