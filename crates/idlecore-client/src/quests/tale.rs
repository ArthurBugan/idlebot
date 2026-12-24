use bevy::prelude::*;
use idlecore_core::collection::mob_label;
use idlecore_core::folk::Folk;
use idlecore_core::landmarks::SiteKind;
use idlecore_core::tales::{self as tl, Bag, Errand, Tale};

use super::{QuestLog, Tracked};
use crate::housing::Villager;
use crate::ui::theme;

const BOB: f32 = 0.18;
const MARK_LIFT: f32 = 5.3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaleState {
    pub step: u32,
    pub accepted: bool,
    pub bag: Bag,
    pub plot: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    TooEarly,
    Offer,
    Busy,
    Ready,
}

impl TaleState {
    pub fn tale(&self) -> Option<&'static Tale> {
        tl::tale(self.step)
    }

    pub fn bridge(&self) -> Option<&'static str> {
        tl::needs_bridge(self.plot, self.step, self.accepted).then_some(tl::BRIDGE)
    }

    pub fn known(&self) -> Option<&'static str> {
        self.bridge().or_else(|| tl::learned(self.step))
    }

    pub fn stage(&self, level: u32) -> Option<Stage> {
        let t = self.tale()?;
        Some(match self.accepted {
            false if level < t.min_level() => Stage::TooEarly,
            false => Stage::Offer,
            true if t.ready(&self.bag) => Stage::Ready,
            true => Stage::Busy,
        })
    }

    pub fn waiting(&self, level: u32) -> Option<Folk> {
        let t = self.tale()?;
        match self.stage(level)? {
            Stage::Offer => Some(t.giver),
            Stage::Ready => Some(t.ends_at()),
            _ => None,
        }
    }

    pub fn part_of(&self, who: Folk) -> bool {
        self.tale().is_some_and(|t| if self.accepted { t.ends_at() == who || t.giver == who } else { t.giver == who })
    }
}

pub fn errand_line(t: &Tale) -> String {
    let site = |k: SiteKind| match k {
        SiteKind::Cave => "caverna",
        SiteKind::Ruin => "ruína",
        SiteKind::Lair => "covil",
    };
    match t.errand {
        Errand::Bring(item, n) => format!("Leve {n} × {}", crate::net::forge::item_label(item)),
        Errand::Slay(kind, n) => format!("Derrote {n} × {}", mob_label(kind)),
        Errand::Elite(n) => format!("Derrote {n} inimigos de elite ({})", t.place),
        Errand::Carry(to) => format!("Fale com {} da vila", to.the()),
        Errand::Clear(k, 1) => format!("Limpe 1 {} e abra o baú ({})", site(k), t.place),
        Errand::Clear(k, n) => format!("Limpe {n} {} e abra os baús ({})", if k == SiteKind::Lair { "covis".to_string() } else { format!("{}s", site(k)) }, t.place),
        Errand::Dive(n) => format!("Vença o andar {n} das Profundezas"),
        Errand::Boss => idlecore_core::landmarks::REGIONS.iter().find(|r| r.place == t.place).map_or_else(|| "Vença o chefe".into(), |r| format!("Vença o chefe {}", r.boss_name)),
    }
}

pub fn next_line(s: &TaleState, level: u32) -> Option<String> {
    let t = s.tale()?;
    Some(match s.stage(level)? {
        Stage::TooEarly => format!("A história continua no nível {}", t.min_level()),
        Stage::Offer => format!("Fale com {} em qualquer vila", t.giver.the()),
        Stage::Busy => errand_line(t),
        Stage::Ready => format!("Volte a falar com {}", t.ends_at().the()),
    })
}

pub fn tracked(log: &QuestLog) -> Option<Tracked> {
    let s = log.tale?;
    let t = s.tale()?;
    let label = next_line(&s, log.level)?;
    match s.stage(log.level)? {
        Stage::TooEarly => None,
        Stage::Busy => Some(Tracked { label, have: t.have(&s.bag), need: t.need(), daily: false }),
        _ => Some(Tracked { label, have: 0, need: 1, daily: false }),
    }
}

#[derive(Component)]
pub(super) struct Mark(Entity);

pub(super) fn villager_marks(
    mut commands: Commands,
    time: Res<Time>,
    log: Res<QuestLog>,
    folk: Query<(Entity, &Villager, &Transform), Without<Mark>>,
    mut marks: Query<(Entity, &Mark, &mut Transform, &mut Text2d)>,
) {
    let want = log.tale.and_then(|s| Some((s.waiting(log.level)?, if s.accepted { "?" } else { "!" })));
    let mut held = Vec::new();
    for (e, m, mut xf, mut text) in &mut marks {
        let Some((sign, at)) = folk.get(m.0).ok().and_then(|(_, f, at)| want.filter(|w| f.0 == w.0).map(|w| (w.1, at.translation))) else {
            commands.entity(e).despawn();
            continue;
        };
        held.push(m.0);
        xf.translation = Vec3::new(at.x, at.y + MARK_LIFT + (time.elapsed_secs() * 3.0).sin() * BOB, at.z + 5.0);
        if text.0 != sign {
            text.0 = sign.to_string();
        }
    }
    let Some((who, sign)) = want else { return };
    for (e, _, at) in folk.iter().filter(|(e, f, _)| f.0 == who && !held.contains(e)) {
        commands.spawn((
            Name::new("tale-mark"),
            Mark(e),
            Text2d::new(sign),
            theme::font(64.0),
            TextColor(theme::GOLD_BRIGHT),
            Transform::from_translation(at.translation + Vec3::new(0.0, MARK_LIFT, 5.0)).with_scale(Vec3::splat(0.045)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(step: u32, accepted: bool, count: u32) -> TaleState {
        TaleState { step, accepted, bag: Bag { count, ..Bag::default() }, plot: tl::PLOT }
    }

    #[test]
    fn the_mark_moves_from_who_asks_to_who_waits() {
        assert_eq!(state(0, false, 0).waiting(1), Some(Folk::Mayor));
        assert_eq!(state(0, true, 1).waiting(1), None);
        assert_eq!(state(0, true, 5).waiting(1), Some(Folk::Mayor));
        assert_eq!(state(2, true, 0).waiting(1), Some(Folk::Witch));
        assert_eq!(state(4, false, 0).stage(1), Some(Stage::TooEarly));
        assert_eq!(state(4, false, 0).stage(8), Some(Stage::Offer));
        assert_eq!(state(999, false, 0).stage(60), None);
    }

    #[test]
    fn the_journal_recalls_what_is_known_and_bridges_the_old_story() {
        assert_eq!(state(2, false, 0).known(), None);
        assert_eq!(state(9, false, 0).known(), tl::learned(9));
        assert_eq!(TaleState { plot: 0, ..state(9, false, 0) }.known(), Some(tl::BRIDGE));
        assert_eq!(TaleState { plot: 0, ..state(0, false, 0) }.bridge(), None);
    }

    #[test]
    fn every_errand_reads_well_in_portuguese() {
        for t in &tl::TALES {
            let line = errand_line(t);
            assert!(!line.is_empty() && line.chars().count() <= 60, "{line}");
            if let Errand::Bring(item, _) = t.errand {
                assert_ne!(crate::net::forge::item_label(item), item, "{item}");
            }
            if let Errand::Slay(kind, _) = t.errand {
                assert_ne!(mob_label(kind), kind);
            }
        }
    }

    #[test]
    fn the_tracker_follows_the_story() {
        let log = |tale| QuestLog { tale: Some(tale), level: 3, ..QuestLog::default() };
        assert_eq!(tracked(&log(state(0, true, 2))).unwrap().have, 2);
        assert!(tracked(&log(state(0, false, 0))).unwrap().label.contains("Prefeito"));
        assert!(tracked(&log(state(4, false, 0))).is_none());
        assert!(tracked(&QuestLog::default()).is_none());
    }
}
