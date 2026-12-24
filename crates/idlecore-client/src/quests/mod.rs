use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use bevy::prelude::*;
use idlecore_core::collection::{self as col, Page, Seen, Set};
use idlecore_core::landmarks::{self as lm, SiteKind};
use idlecore_core::quests::{self as q, Reward, Task};
use spacetimedb_sdk::Table;

use crate::net::gen::{
    CollectionPerkTableAccess, DepthBestTableAccess, TaleLineTableAccess, CollectionTallyTableAccess, ItemKnownTableAccess, PlayerTableAccess, QuestDailyTableAccess, QuestLineTableAccess,
    RecipeKnownTableAccess, SiteVisitTableAccess,
};
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::{Net, NetEvent};
use crate::ui::panel::{self, CommandPanel, Tab};

mod book;
mod journal;
pub mod tale;
mod tracker;

pub const JOURNAL_KEY: KeyCode = KeyCode::KeyN;
pub const COLLECTION_KEY: KeyCode = KeyCode::KeyL;
pub const TIPS_MAX_LEVEL: u32 = 6;
const SYNC_SECS: f32 = 0.4;
const SEEN_SECS: f32 = 3.0;
const REFRESH_RETRY_SECS: f64 = 5.0;
const TIPS_SETTLE_SECS: f64 = 5.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub chapter: u8,
    pub counts: Vec<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Daily {
    pub day: u32,
    pub level: u32,
    pub tasks: Vec<u8>,
    pub counts: Vec<u32>,
    pub claimed: Vec<bool>,
    pub rerolled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    Goal(usize),
    Daily(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tracked {
    pub label: String,
    pub have: u32,
    pub need: u32,
    pub daily: bool,
}

#[derive(Resource, Default)]
pub struct QuestLog {
    pub line: Option<Line>,
    pub daily: Option<Daily>,
    pub tale: Option<tale::TaleState>,
    pub sea: Option<(u8, idlecore_core::crossing::Stage)>,
    pub pins: Vec<Track>,
    pub hidden: bool,
    pub level: u32,
    pub seen: Seen,
    pub perks: HashSet<String>,
}

impl Line {
    pub fn have(&self, i: usize) -> u32 {
        self.counts.get(i).copied().unwrap_or(0)
    }

    pub fn ready(&self) -> bool {
        q::chapter_done(self.chapter, &self.counts)
    }
}

impl Daily {
    pub fn task(&self, i: usize) -> Option<(Task, u32, u32)> {
        let t = Task::from_u8(*self.tasks.get(i)?)?;
        Some((t, self.counts.get(i).copied().unwrap_or(0), t.need(self.level)))
    }

    pub fn paid(&self, i: usize) -> bool {
        self.claimed.get(i).copied().unwrap_or(false)
    }

    pub fn ready(&self, i: usize) -> bool {
        !self.paid(i) && q::daily_done(&self.tasks, &self.counts, self.level, i)
    }
}

impl QuestLog {
    pub fn past_tips(&self) -> bool {
        self.level >= TIPS_MAX_LEVEL || self.line.as_ref().is_some_and(|l| l.chapter > 0)
    }

    pub fn rewards_ready(&self) -> usize {
        let days = self.daily.as_ref().map_or(0, |d| (0..d.tasks.len()).filter(|i| d.ready(*i)).count());
        days + usize::from(self.line.as_ref().is_some_and(Line::ready))
    }

    pub fn toggle_pin(&mut self, t: Track) {
        if let Some(i) = self.pins.iter().position(|p| *p == t) {
            self.pins.remove(i);
            return;
        }
        if self.pins.len() >= q::TRACKED_MAX {
            self.pins.remove(0);
        }
        self.pins.push(t);
    }

    pub fn show(&self, t: Track) -> Option<Tracked> {
        match t {
            Track::Goal(i) => {
                let line = self.line.as_ref()?;
                let c = q::chapter(line.chapter)?;
                let g = c.goals.get(i)?;
                Some(Tracked { label: g.label(c), have: line.have(i), need: g.need, daily: false })
            }
            Track::Daily(i) => {
                let d = self.daily.as_ref()?;
                let (t, have, need) = d.task(i)?;
                Some(Tracked { label: t.label(d.level), have, need, daily: true })
            }
        }
    }

    pub fn tracked(&self) -> Vec<Tracked> {
        let goals = self.line.as_ref().and_then(|l| q::chapter(l.chapter)).map_or(0, |c| c.goals.len());
        let days = self.daily.as_ref().map_or(0, |d| d.tasks.len());
        let open = |t: &Track| self.show(*t).is_some_and(|x| x.have < x.need);
        let mut main = (0..goals).map(Track::Goal).filter(open);
        let mut day = (0..days).map(Track::Daily).filter(open);
        let auto = [main.next(), main.next(), day.next()].into_iter().flatten().chain(main).chain(day);
        let mut picked: Vec<Track> = self.pins.iter().copied().filter(open).collect();
        let story = tale::tracked(self);
        let sea = sea_tracked(self.sea);
        let room = q::TRACKED_MAX - usize::from(story.is_some()) - usize::from(sea.is_some());
        for t in auto {
            if picked.len() >= room {
                break;
            }
            if !picked.contains(&t) {
                picked.push(t);
            }
        }
        story.into_iter().chain(sea).chain(picked.into_iter().filter_map(|t| self.show(t))).collect()
    }
}

fn sea_tracked(sea: Option<(u8, idlecore_core::crossing::Stage)>) -> Option<Tracked> {
    use idlecore_core::crossing::{step, Stage};
    let (village, stage) = sea.filter(|s| s.1 != Stage::Fare)?;
    let v = idlecore_core::villages::get(village)?;
    Some(Tracked { label: step(v, stage), have: 0, need: 1, daily: false })
}

pub fn news(old: &QuestLog, line: &Line, daily: Option<&Daily>) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(before) = &old.line {
        if before.chapter < line.chapter {
            out.push(match (q::chapter(before.chapter), q::chapter(line.chapter)) {
                (Some(c), Some(n)) => format!("Capítulo concluído: {}. A seguir: {}", c.title, n.title),
                _ => "Você terminou a história. Parabéns!".to_string(),
            });
        } else if let Some(c) = q::chapter(line.chapter) {
            for (i, g) in c.goals.iter().enumerate() {
                if before.have(i) < g.need && line.have(i) >= g.need {
                    out.push(format!("Objetivo concluído: {}", g.label(c)));
                }
            }
            if line.ready() && !before.ready() {
                out.push("Capítulo pronto! Receba a recompensa no Diário [N]".to_string());
            }
        }
    }
    if let (Some(a), Some(b)) = (&old.daily, daily) {
        if a.day == b.day && a.tasks == b.tasks {
            for i in 0..b.tasks.len() {
                if b.ready(i) && !a.ready(i) && !a.paid(i) {
                    out.push("Tarefa do dia pronta! Receba no Diário [N]".to_string());
                }
            }
        }
    }
    out
}

pub fn keep_pins(pins: &[Track], new_chapter: bool, new_tasks: bool) -> Vec<Track> {
    pins.iter()
        .copied()
        .filter(|p| match p {
            Track::Goal(_) => !new_chapter,
            Track::Daily(_) => !new_tasks,
        })
        .collect()
}

pub fn reward_line(r: &Reward) -> String {
    let mut parts = Vec::new();
    if r.xp > 0 {
        parts.push(format!("{} XP", r.xp));
    }
    parts.push(format!("{} ouro", r.gold));
    for (item, n) in &r.items {
        let name = crate::net::forge::display_label(item);
        parts.push(if *n > 1 { format!("{n} × {name}") } else { name });
    }
    parts.join(" · ")
}

pub fn wait_line(secs: u64) -> String {
    let (h, m) = (secs / 3600, secs % 3600 / 60);
    if h > 0 { format!("{h} h {m:02} min") } else { format!("{} min", m.max(1)) }
}

pub fn sets() -> &'static [Set] {
    static ALL: OnceLock<Vec<Set>> = OnceLock::new();
    ALL.get_or_init(|| Page::ALL.into_iter().map(col::page_set).chain(lm::REGIONS.iter().map(col::region_set)).collect())
}

pub fn open_journal(panel: &mut CommandPanel) {
    if !panel.is_open(Tab::Journal) {
        panel::on_key(panel, Tab::Journal);
    }
}

pub struct QuestsPlugin;

impl Plugin for QuestsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<QuestLog>()
            .add_systems(Startup, (journal::spawn_tab, book::spawn_tab, tracker::spawn))
            .add_systems(Update, (quest_keys, sync_log, sync_tale, tale::villager_marks, sync_seen, welcome_after_tips).chain())
            .add_systems(Update, (journal::clicks, journal::rebuild, book::clicks, book::rebuild, tracker::clicks, tracker::update).chain().after(sync_seen));
        book::register(app);
    }
}

fn quest_keys(
    keys: Res<ButtonInput<KeyCode>>,
    net: Res<Net>,
    editing: Option<Res<crate::social::TextEntry>>,
    mut panel: ResMut<CommandPanel>,
) {
    if net.address.is_none() || editing.is_some_and(|e| e.editing()) {
        return;
    }
    if keys.just_pressed(JOURNAL_KEY) {
        panel::on_key(&mut panel, Tab::Journal);
    }
    if keys.just_pressed(COLLECTION_KEY) {
        panel::on_key(&mut panel, Tab::Collection);
    }
}

pub fn tale_news(old: Option<tale::TaleState>, new: tale::TaleState, level: u32) -> Option<String> {
    let old = old?;
    if old.step < new.step {
        return idlecore_core::tales::tale(old.step).map(|t| format!("“{}”", t.thanks));
    }
    let done = new.stage(level) == Some(tale::Stage::Ready) && old.stage(level) == Some(tale::Stage::Busy);
    done.then(|| tale::next_line(&new, level)).flatten()
}

fn sync_tale(time: Res<Time>, net: Res<Net>, inventory: Res<crate::inventory::Inventory>, mut log: ResMut<QuestLog>, mut wait: Local<f32>) {
    *wait -= time.delta_secs();
    if *wait > 0.0 || log.line.is_none() {
        return;
    }
    *wait = SYNC_SECS;
    let Some(me) = net.address.clone() else { return };
    let mut now = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let row = conn.db.tale_line().player().find(&me);
        let deepest = conn.db.depth_best().player().find(&me).map_or(0, |d| d.best);
        let (step, accepted, count, plot) = row.map_or((0, false, 0, idlecore_core::tales::PLOT), |r| (r.step, r.accepted, r.count, r.plot));
        tale::TaleState { step, accepted, bag: idlecore_core::tales::Bag { count, deepest, item: 0 }, plot }
    };
    if let Some(idlecore_core::tales::Errand::Bring(item, _)) = now.tale().map(|t| t.errand) {
        now.bag.item = inventory.counts.get(item).copied().unwrap_or(0);
    }
    if log.tale == Some(now) {
        return;
    }
    if let Some(m) = tale_news(log.tale, now, log.level) {
        net.push(NetEvent::Notice(m));
    }
    log.tale = Some(now);
}

fn sync_log(time: Res<Time>, mut net: ResMut<Net>, mut log: ResMut<QuestLog>, mut wait: Local<f32>, mut asked: Local<f64>, mut owner: Local<Option<String>>) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = SYNC_SECS;
    let Some(me) = net.address.clone() else { return };
    let (line, daily, level) = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let line = conn.db.quest_line().player().find(&me).map(|r| Line { chapter: r.chapter, counts: r.counts });
        let daily = conn.db.quest_daily().player().find(&me).map(|r| Daily {
            day: r.day,
            level: r.level,
            tasks: r.tasks,
            counts: r.counts,
            claimed: r.claimed,
            rerolled: r.rerolled,
        });
        (line, daily, conn.db.player().address().find(&me).map_or(1, |p| p.level.max(1)))
    };
    if owner.as_ref() != Some(&me) {
        *owner = Some(me);
        *log = QuestLog { hidden: log.hidden, ..default() };
    }
    if log.level != level {
        log.level = level;
    }
    let Some(line) = line else { return };
    let today = q::day_of(crate::time_ext::now_unix_secs());
    let now = time.elapsed_secs_f64();
    if daily.as_ref().is_none_or(|d| d.day < today) && now >= *asked {
        *asked = now + REFRESH_RETRY_SECS;
        let tx = net.sender();
        use crate::net::gen::refresh_quests_reducer::refresh_quests;
        send_reducer(&mut net, |r| r.refresh_quests_then(reducer_report("refresh_quests", tx, 0)));
    }
    if log.line.as_ref() == Some(&line) && log.daily == daily {
        return;
    }
    for m in news(&log, &line, daily.as_ref()) {
        net.push(NetEvent::Notice(m));
    }
    let new_chapter = log.line.as_ref().is_some_and(|l| l.chapter != line.chapter);
    let new_tasks = log.daily.as_ref().map(|d| (d.day, &d.tasks)) != daily.as_ref().map(|d| (d.day, &d.tasks));
    log.pins = keep_pins(&log.pins, new_chapter, new_tasks);
    log.line = Some(line);
    log.daily = daily;
}

#[derive(Default)]
struct SeenMemory {
    wait: f32,
    places: HashMap<(i32, i32), Option<(SiteKind, &'static str)>>,
    primed: bool,
}

fn sync_seen(time: Res<Time>, net: Res<Net>, panel: Res<CommandPanel>, mut log: ResMut<QuestLog>, mut mem: Local<SeenMemory>) {
    mem.wait -= time.delta_secs() * if panel.is_open(Tab::Collection) { 6.0 } else { 1.0 };
    if mem.wait > 0.0 || log.line.is_none() {
        return;
    }
    mem.wait = SEEN_SECS;
    let Some(me) = net.address.clone() else { return };
    let (seen, perks) = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let mut seen = Seen {
            items: conn.db.item_known().iter().filter(|k| k.player == me).map(|k| k.item).collect(),
            recipes: conn.db.recipe_known().iter().filter(|k| k.player == me).map(|k| k.recipe).collect(),
            tallies: conn.db.collection_tally().iter().filter(|t| t.player == me).map(|t| (t.entry, (t.count, t.elites))).collect(),
            sites: HashSet::new(),
        };
        for v in conn.db.site_visit().iter().filter(|v| v.player == me && v.kind != idlecore_core::falls::KIND) {
            let cell = (v.cell_x, v.cell_y);
            let place = *mem.places.entry(cell).or_insert_with(|| lm::site_in(cell).map(|s| (s.kind, s.region.place)));
            seen.sites.extend(place);
        }
        let perks: HashSet<String> = conn.db.collection_perk().iter().filter(|p| p.player == me).map(|p| p.set_id).collect();
        (seen, perks)
    };
    if log.seen != seen {
        if mem.primed {
            for s in sets().iter().filter(|s| seen.complete(&s.entries) && !log.seen.complete(&s.entries)) {
                net.push(NetEvent::Notice(format!("Coleção completa: {}. Receba o bônus na Coleção [L]", s.label)));
            }
        }
        log.seen = seen;
    }
    mem.primed = true;
    if log.perks != perks {
        log.perks = perks;
    }
}

fn welcome_after_tips(time: Res<Time>, tips: Res<crate::onboarding::Onboarding>, log: Res<QuestLog>, net: Res<Net>, mut waiting: Local<Option<f64>>) {
    if log.line.is_none() {
        *waiting = None;
        return;
    }
    let now = time.elapsed_secs_f64();
    if !tips.done() {
        waiting.get_or_insert(now);
    } else if waiting.take().is_some_and(|t| now - t > TIPS_SETTLE_SECS) {
        net.push(NetEvent::Notice("Dicas concluídas! Sua história continua no Diário [N]".into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log() -> QuestLog {
        QuestLog {
            line: Some(Line { chapter: 0, counts: vec![0; 6] }),
            daily: Some(Daily { day: 1, level: 10, tasks: vec![0, 2, 3], counts: vec![0; 3], claimed: vec![false; 3], rerolled: false }),
            ..default()
        }
    }

    #[test]
    fn the_crossing_is_tracked_only_after_the_fare_is_paid() {
        use idlecore_core::crossing::Stage;
        assert_eq!(sea_tracked(None), None);
        assert_eq!(sea_tracked(Some((1, Stage::Fare))), None);
        assert!(sea_tracked(Some((1, Stage::Walk))).unwrap().label.contains("a pé"));
        assert!(sea_tracked(Some((1, Stage::Paid))).unwrap().label.contains("Pescador"));
    }

    #[test]
    fn tracker_mixes_story_and_dailies_and_never_passes_three() {
        let l = log();
        let t = l.tracked();
        assert_eq!(t.len(), 3);
        assert_eq!(t.iter().filter(|x| x.daily).count(), 1);
        assert_eq!(t[0].label, q::CHAPTERS[0].goals[0].label(&q::CHAPTERS[0]));
    }

    #[test]
    fn finished_objectives_leave_the_tracker() {
        let mut l = log();
        l.line = Some(Line { chapter: 0, counts: q::CHAPTERS[0].goals.iter().map(|g| g.need).collect() });
        assert!(l.tracked().iter().all(|t| t.daily));
        assert_eq!(l.rewards_ready(), 1);
        l.line = Some(Line { chapter: q::CHAPTERS.len() as u8, counts: vec![] });
        assert_eq!(l.tracked().len(), 3);
        assert_eq!(l.rewards_ready(), 0);
        assert!(QuestLog::default().tracked().is_empty());
    }

    #[test]
    fn pins_come_first_and_the_oldest_makes_room() {
        let mut l = log();
        l.toggle_pin(Track::Goal(5));
        assert_eq!(l.tracked()[0].need, 1);
        for t in [Track::Goal(1), Track::Goal(2), Track::Daily(2)] {
            l.toggle_pin(t);
        }
        assert_eq!(l.pins, vec![Track::Goal(1), Track::Goal(2), Track::Daily(2)]);
        l.toggle_pin(Track::Goal(2));
        assert_eq!(l.pins, vec![Track::Goal(1), Track::Daily(2)]);
        assert_eq!(keep_pins(&l.pins, true, false), vec![Track::Daily(2)]);
        assert_eq!(keep_pins(&l.pins, false, true), vec![Track::Goal(1)]);
    }

    #[test]
    fn news_tells_each_finished_thing_once() {
        let l = log();
        let mut next = l.line.clone().unwrap();
        next.counts[0] = 30;
        assert_eq!(news(&l, &next, l.daily.as_ref()).len(), 1);
        assert!(news(&QuestLog::default(), &next, l.daily.as_ref()).is_empty());
        let after = QuestLog { line: Some(next.clone()), ..log() };
        assert!(news(&after, &next, l.daily.as_ref()).is_empty());
        let mut d = l.daily.clone().unwrap();
        d.counts[1] = 999;
        assert_eq!(news(&after, &next, Some(&d)).len(), 1);
        let up = Line { chapter: 1, counts: vec![0; 6] };
        assert!(news(&l, &up, None)[0].contains(q::CHAPTERS[1].title));
    }

    #[test]
    fn veterans_skip_the_first_tips() {
        assert!(!log().past_tips());
        assert!(QuestLog { level: 9, ..default() }.past_tips());
        assert!(QuestLog { line: Some(Line { chapter: 2, counts: vec![] }), ..default() }.past_tips());
    }

    #[test]
    fn opening_the_journal_never_closes_it() {
        let mut p = CommandPanel::default();
        open_journal(&mut p);
        open_journal(&mut p);
        assert!(p.is_open(Tab::Journal));
    }

    #[test]
    fn lines_read_well() {
        assert_eq!(wait_line(3600 * 5 + 60 * 3), "5 h 03 min");
        assert_eq!(wait_line(20), "1 min");
        let r = reward_line(&q::CHAPTERS[0].reward());
        assert!(r.contains("XP") && r.contains("Pergaminho: Fornalha") && r.contains("3 × Aprimoramento"), "{r}");
        assert!(!reward_line(&Task::Hunt.reward(60)).contains("XP"));
    }
}
