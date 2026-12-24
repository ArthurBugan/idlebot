use bevy::prelude::*;
use idlecore_core::jobs::{self as jb, Job};

use crate::net::plugin::Net;
use crate::ui::theme;

#[derive(Component)]
pub(super) struct AdminOnly;

#[derive(Component)]
pub(super) struct JobText(pub &'static Job);

pub(super) fn state(job: &Job, last: u64, since: u64, now: u64) -> (String, bool) {
    let late = jb::late(job, last, since, now);
    if last == 0 {
        return (if late { "Atrasado: nunca rodou" } else { "Aguardando a primeira vez" }.to_string(), late);
    }
    let ago = jb::ago(now.saturating_sub(last));
    if late { (format!("Atrasado: rodou {ago}"), true) } else { (format!("Em dia: rodou {ago}"), false) }
}

pub(super) fn sync(
    time: Res<Time<Real>>,
    menu: Res<super::SettingsMenu>,
    net: Res<Net>,
    mut wait: Local<f32>,
    mut tab: Query<&mut Node, With<AdminOnly>>,
    mut rows: Query<(&JobText, &mut Text, &mut TextColor)>,
) {
    *wait -= time.delta_secs();
    if !menu.open || (*wait > 0.0 && !menu.is_changed()) {
        return;
    }
    *wait = 1.0;
    let runs = net.last_runs();
    let want = if runs.is_empty() { Display::None } else { Display::Flex };
    for mut n in &mut tab {
        if n.display != want {
            n.display = want;
        }
    }
    let now = crate::time_ext::now_unix_secs();
    for (job, mut text, mut color) in &mut rows {
        let (last, since) = runs.iter().find(|r| r.job == job.0.id).map_or((0, 0), |r| (r.last_run, r.since));
        let (line, late) = state(job.0, last, since, now);
        text.set_if_neq(Text(line));
        color.set_if_neq(TextColor(if late { theme::BAD } else { theme::GOOD }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stopped_job_stands_out() {
        let job = jb::find(jb::RAIN).unwrap();
        assert_eq!(state(job, 0, 500, 560), ("Aguardando a primeira vez".to_string(), false));
        assert_eq!(state(job, 0, 500, 5_000), ("Atrasado: nunca rodou".to_string(), true));
        assert_eq!(state(job, 1_000, 500, 1_030), ("Em dia: rodou há 30 s".to_string(), false));
        assert_eq!(state(job, 1_000, 500, 1_600), ("Atrasado: rodou há 10 min".to_string(), true));
    }
}
