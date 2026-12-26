use std::collections::HashMap;

use bevy::prelude::*;
use idlecore_core::corruption::{self as co, Area};
use idlecore_core::depths::{self as dp, Arena};
use idlecore_core::landmarks::{self as lm, SiteKind};
use idlecore_core::villages::{self as vl, Village};
use idlecore_core::works::Work;
use spacetimedb_sdk::Table;

use crate::net::gen::*;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab};

mod rifts;
pub use rifts::CorruptionPlate;
mod stars;
pub mod talents;
mod world_tab;

const REFRESH_SECS: f32 = 0.25;
const WORK_REACH: f64 = 7.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Rift {
    pub id: u64,
    pub at: (f64, f64),
    pub guards: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dive {
    pub arena: Arena,
    pub floor: u32,
    pub left: u32,
    pub cleared: bool,
    pub team: usize,
}

#[derive(Resource, Default, Clone, PartialEq)]
pub struct Themes {
    pub areas: HashMap<Area, u32>,
    pub level: u32,
    pub rifts: Vec<Rift>,
    pub purity: u32,
    pub blessed_until: u64,
    pub prayed_at: u64,
    pub chart: Vec<u8>,
    pub picks: Vec<u8>,
    pub powers: idlecore_core::powers::Powers,
    pub meal: Option<(&'static idlecore_core::meals::Meal, u64)>,
    pub total_xp: u64,
    pub gold: u64,
    pub works: HashMap<u32, (u8, Vec<u64>)>,
    pub donors: Vec<(String, u64)>,
    pub village: Option<&'static Village>,
    pub dive: Option<Dive>,
    pub cave: Option<(u32, bool)>,
    pub best: (u32, u32),
    pub records: Vec<(String, u32)>,
    pub player_level: u32,
    pub line: Option<String>,
    pub tint_version: u64,
}

impl Themes {
    pub fn area_level(&self, q: i32, r: i32) -> u32 {
        self.areas.get(&co::area_of(q, r)).copied().unwrap_or(0)
    }

    pub fn stage(&self, village: u8, work: Work) -> u8 {
        self.works.get(&idlecore_core::works::key(village, work)).map_or(0, |w| w.0)
    }

    pub fn market_fee_pct(&self) -> u64 {
        let best = vl::VILLAGES.iter().map(|v| self.stage(v.id, Work::Market)).max().unwrap_or(0);
        idlecore_core::works::market_fee_pct(best)
    }

    pub fn bonus(&self, node: usize) -> u32 {
        idlecore_core::constellation::bonus(&self.chart, node)
    }

    pub fn work_stage_at(&self, slot: (i32, i32), id: &str) -> u8 {
        let Some(work) = Work::of_spot(id) else { return 0 };
        vl::VILLAGES.iter().find(|v| v.slot_of(id) == slot).map_or(0, |v| self.stage(v.id, work))
    }
}

fn share_bonuses(t: Res<Themes>, mut stamina: ResMut<crate::stamina_hud::StaminaPrediction>, mut skills: ResMut<crate::skills_ui::SkillState>) {
    use idlecore_core::constellation as cs;
    let (breath, stride) = (t.bonus(cs::BREATH) as f32, t.bonus(cs::STRIDE));
    if stamina.state.extra != breath || stamina.stride_pct != stride {
        stamina.state.extra = breath;
        stamina.stride_pct = stride;
    }
    let want = (t.bonus(cs::RHYTHM), t.bonus(cs::SWEEP));
    if (skills.rhythm_pct, skills.sweep_pct) != want {
        (skills.rhythm_pct, skills.sweep_pct) = want;
    }
}

pub fn rift_line(guards: usize) -> String {
    match guards {
        0 => "Fenda corrompida · [T] fecha a fenda".to_string(),
        1 => "Fenda corrompida · falta 1 guardião".to_string(),
        n => format!("Fenda corrompida · faltam {n} guardiões"),
    }
}

pub fn dive_line(d: &Dive) -> String {
    let floor = if dp::is_boss(d.floor) { format!("Andar {} · chefe", d.floor) } else { format!("Andar {}", d.floor) };
    match (d.cleared, d.left) {
        (true, _) => format!("{floor} · limpo! [T] na escadaria desce · [X] sai"),
        (_, 1) => format!("{floor} · falta 1 monstro"),
        (_, n) => format!("{floor} · faltam {n} monstros"),
    }
}

fn near(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn read_themes(time: Res<Time>, net: Res<Net>, mut t: ResMut<Themes>, mut wait: Local<f32>) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = REFRESH_SECS;
    let Some(address) = net.address.clone() else { return };
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    let Some(me) = conn.db.player().address().find(&address) else { return };
    let before = t.clone();
    refresh_themes(t.bypass_change_detection(), conn, address, me);
    if *t != before {
        t.set_changed();
    }
}

fn refresh_themes(t: &mut Themes, conn: &crate::net::gen::DbConnection, address: String, me: crate::net::gen::Player) {
    let here = (me.position_x, me.position_y);
    let areas: HashMap<Area, u32> = conn.db.corruption().iter().filter(|c| c.level > 0).map(|c| ((c.area_q, c.area_r), c.level)).collect();
    let shades = |m: &HashMap<Area, u32>| m.iter().map(|(a, l)| co::key(*a).wrapping_mul(u64::from(l / 500 + 1))).fold(0u64, u64::wrapping_add);
    if shades(&areas) != shades(&t.areas) {
        t.tint_version += 1;
    }
    t.areas = areas;
    let diver = conn.db.depth_diver().player().find(&address);
    t.level = if diver.is_some() { 0 } else { t.area_level(me.hex_q, me.hex_r) };
    t.rifts = conn
        .db
        .corruption_spot()
        .iter()
        .map(|s| {
            let pack = co::spot_pack(s.spot_id);
            Rift { id: s.spot_id, at: (s.x, s.y), guards: conn.db.mob().iter().filter(|m| m.pack_id == pack && m.hp > 0).count() }
        })
        .collect();
    t.purity = me.eco_points;
    t.gold = me.gold;
    t.total_xp = me.total_xp;
    t.player_level = me.level;
    (t.blessed_until, t.prayed_at) = conn.db.blessing().player().find(&address).map_or((0, 0), |b| (b.until, b.prayed_at));
    t.chart = conn.db.star_chart().player().find(&address).map(|c| c.nodes).unwrap_or_default();
    t.picks = conn.db.talent_pick().player().find(&address).map(|c| c.picks.clone()).unwrap_or_default();
    let mut powers = idlecore_core::powers::Powers::default();
    idlecore_core::talents::grant(&t.picks, &mut powers);
    for (power, n) in conn.db.gear().iter().filter(|g| g.equipped && g.owner == address).filter_map(|g| idlecore_core::powers::item_power(&g.name, g.rarity)) {
        powers.add(power, n);
    }
    let clock = crate::time_ext::now_unix_secs();
    t.meal = conn.db.player_meal().player().find(&address).filter(|m| m.until > clock).and_then(|m| Some((idlecore_core::meals::meal(&m.food)?, m.until)));
    if let Some((meal, _)) = t.meal {
        meal.grant(&mut powers);
    }
    t.powers = powers;
    let works: HashMap<u32, (u8, Vec<u64>)> = conn.db.village_work().iter().map(|w| (w.key, (w.stage, w.given))).collect();
    if works.iter().any(|(k, w)| t.works.get(k).map_or(0, |o| o.0) != w.0) {
        crate::housing::mark_changed();
    }
    t.works = works;
    t.village = vl::here(here.0, here.1);
    t.donors = t.village.map_or(Vec::new(), |v| {
        let mut all: Vec<(String, u64)> = conn.db.work_donor().iter().filter(|d| d.village == v.id).map(|d| (crate::social::name_of(conn, &d.player), d.points)).collect();
        all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        all.truncate(idlecore_core::works::TOP_DONORS);
        all
    });
    t.dive = diver.and_then(|d| {
        let run = conn.db.depth_run().run_id().find(&d.run_id)?;
        let team = conn.db.depth_diver().iter().filter(|x| x.run_id == d.run_id).count();
        Some(Dive { arena: Arena::of_floor(run.place, run.floor), floor: run.floor, left: run.left, cleared: run.cleared, team })
    });
    let now = crate::time_ext::now_unix_secs();
    let slot = idlecore_core::housing::slot_at_global(here.0, here.1);
    t.cave = lm::site_at(slot.0, slot.1, 0).filter(|s| s.kind == SiteKind::Cave).map(|s| (s.level, conn.db.site_state().key().find(&s.key()).is_some_and(|x| x.cleared_until > now)));
    t.best = conn.db.depth_best().player().find(&address).map_or((0, 1), |b| (b.best, b.checkpoint));
    let week = dp::week_of(now);
    let mut top: Vec<_> = conn.db.depth_record().iter().filter(|r| r.week == week).collect();
    top.sort_by(|a, b| b.floor.cmp(&a.floor).then(a.reached_at.cmp(&b.reached_at)));
    t.records = top.into_iter().take(dp::TOP_ROWS).map(|r| (crate::social::name_of(conn, &r.player), r.floor)).collect();
    t.line = match &t.dive {
        Some(d) => Some(dive_line(d)),
        None => t
            .rifts
            .iter()
            .map(|r| (near(r.at, here), r))
            .filter(|(d, _)| *d < co::REACH * 3.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, r)| rift_line(r.guards))
            .or_else(|| matches!(t.cave, Some((_, true))).then(|| "Caverna limpa · [X] desce às profundezas".to_string())),
    };
}

pub fn interact(t: &Themes, me: Vec2, net: &mut Net, panel: &mut CommandPanel) -> bool {
    let here = crate::floating_origin::local_to_server(me);
    if let Some(d) = &t.dive {
        if d.cleared && near(d.arena.stairs(), here) <= dp::REACH {
            go(net, Go::Next);
            return true;
        }
    }
    if let Some(r) = t.rifts.iter().filter(|r| near(r.at, here) < co::REACH - 0.5).min_by(|a, b| near(a.at, here).total_cmp(&near(b.at, here))) {
        let (tx, id) = (net.sender(), r.id);
        send_reducer(net, |r| r.purify_then(id, reducer_report("purify", tx, 0)));
        return true;
    }
    let beside = t.village.is_some_and(|v| {
        idlecore_core::works::ALL.iter().any(|w| {
            let s = v.slot_of(w.spot());
            near(idlecore_core::housing::slot_center_global(s.0, s.1), here) < WORK_REACH
        })
    });
    if beside && !panel.is_open(Tab::World) {
        panel.open = true;
        panel.tab = Tab::World;
        return true;
    }
    false
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Go {
    Enter(bool),
    Next,
    Leave,
}

pub fn go(net: &mut Net, to: Go) {
    crate::places::travel::hold();
    let tx = net.sender();
    send_reducer(net, |r| match to {
        Go::Enter(saved) => r.depth_enter_then(saved, reducer_report("depths", tx, 0)),
        Go::Next => r.depth_next_then(reducer_report("depths", tx, 0)),
        Go::Leave => r.depth_leave_then(reducer_report("depths", tx, 0)),
    });
}

pub const TINT: [f32; 3] = [0.72, 0.46, 0.94];

pub fn corrupt_ambient(ambient: [f32; 3], level: u32) -> [f32; 3] {
    let k = 0.55 * level.min(co::FULL) as f32 / co::FULL as f32;
    std::array::from_fn(|i| ambient[i] * (1.0 - k + TINT[i] * k))
}

pub fn corrupt_ground(rgb: [f32; 3], level: u32) -> [f32; 3] {
    if level == 0 {
        return rgb;
    }
    let k = 0.15 + 0.5 * level.min(co::FULL) as f32 / co::FULL as f32;
    std::array::from_fn(|i| rgb[i] * (1.0 - k) + [0.44, 0.16, 0.56][i] * k)
}

fn keys(keys: Res<ButtonInput<KeyCode>>, mut p: ResMut<CommandPanel>, net: Res<Net>) {
    if net.address.is_none() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyU) {
        panel::on_key(&mut p, Tab::Stars);
    }
    if keys.just_pressed(KeyCode::KeyX) {
        panel::on_key(&mut p, Tab::World);
    }
}

pub struct ThemesPlugin;

impl Plugin for ThemesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Themes>()
            .init_resource::<talents::Choice>()
            .add_systems(Startup, (stars::spawn_tab, world_tab::spawn_tab, rifts::paint))
            .add_systems(Update, (read_themes, share_bonuses, keys, (talents::nudge, talents::show, talents::rebuild, talents::clicks), stars::rebuild, stars::clicks, world_tab::rebuild, world_tab::clicks, rifts::sync, rifts::pulse, rifts::plate).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hint_says_what_to_do_next() {
        assert!(rift_line(0).contains("[T]") && rift_line(1).contains("falta 1") && rift_line(3).contains("faltam 3"));
        let d = Dive { arena: Arena::of_floor(0, 5), floor: 5, left: 3, cleared: false, team: 1 };
        assert!(dive_line(&d).contains("chefe") && dive_line(&d).contains("faltam 3"));
        assert!(dive_line(&Dive { floor: 6, cleared: true, left: 0, ..d }).contains("escadaria"));
    }

    #[test]
    fn clean_land_keeps_its_colours_and_corrupted_land_turns_purple() {
        let day = [1.0, 0.98, 0.95];
        assert_eq!(corrupt_ambient(day, 0), day);
        let full = corrupt_ambient(day, co::FULL);
        assert!(full[1] < full[0] && full[1] < full[2]);
        assert_eq!(corrupt_ground([0.6, 0.7, 0.3], 0), [0.6, 0.7, 0.3]);
        assert!(corrupt_ground([0.6, 0.7, 0.3], 5_000)[1] < 0.5);
    }

    #[test]
    fn the_best_village_market_sets_the_fee() {
        let mut t = Themes::default();
        assert_eq!(t.market_fee_pct(), idlecore_core::scroll_market::FEE_PCT);
        t.works.insert(idlecore_core::works::key(vl::VILLAGES[1].id, Work::Market), (2, vec![]));
        assert_eq!(t.market_fee_pct(), idlecore_core::scroll_market::FEE_PCT - 2);
        let v = &vl::VILLAGES[1];
        assert_eq!(t.work_stage_at(v.slot_of(Work::Market.spot()), Work::Market.spot()), 2);
        assert_eq!(t.work_stage_at((0, 0), Work::Market.spot()), 0);
    }
}
