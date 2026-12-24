use bevy::prelude::*;
use idlecore_core::collection as col;
use idlecore_core::social as so;
use spacetimedb_sdk::{SubscriptionHandle as _, Table};

use crate::net::gen::{CollectionTallyTableAccess, DbConnection, PlayerTableAccess, ProfessionXpTableAccess, SiteVisitTableAccess, SubscriptionHandle};
use crate::net::plugin::Net;
use crate::net::region::safe_address;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Profile {
    pub name: String,
    pub hero: &'static str,
    pub level: u32,
    pub online: bool,
    pub played: u64,
    pub profs: [u64; 6],
    pub kills: u64,
    pub elites: u64,
    pub bosses: u64,
    pub fished: u64,
    pub harvested: u64,
    pub places: usize,
}

#[derive(Resource, Default)]
pub struct Viewing {
    pub who: Option<String>,
    pub card: Option<Profile>,
    asked: Option<String>,
    handle: Option<SubscriptionHandle>,
}

pub fn register(app: &mut App) {
    app.init_resource::<Viewing>().add_systems(Update, watch);
}

pub fn queries(address: &str) -> Vec<String> {
    let a = safe_address(address);
    let mut all = vec![format!("SELECT * FROM player WHERE address = '{a}'")];
    all.extend(["profession_xp", "collection_tally", "site_visit"].map(|t| format!("SELECT * FROM {t} WHERE player = '{a}'")));
    all
}

pub fn count(rows: impl Iterator<Item = (String, u64, u64)>) -> Profile {
    let mut p = Profile::default();
    for (entry, n, elites) in rows {
        if entry.starts_with(col::KILL) {
            p.kills += n;
            p.elites += elites;
        } else if entry.starts_with(col::BOSS) {
            p.bosses += n;
        } else if entry.starts_with(col::FISHED) {
            p.fished += n;
        } else if entry.starts_with(col::CROP) {
            p.harvested += n;
        }
    }
    p
}

fn read(conn: &DbConnection, who: &str) -> Option<Profile> {
    let p = conn.db.player().address().find(&who.to_string())?;
    let tally: Vec<_> = conn.db.collection_tally().iter().filter(|t| t.player == who).map(|t| (t.entry, t.count, t.elites)).collect();
    Some(Profile {
        name: super::name_of(conn, who),
        hero: so::hero_of(who, &p.avatar),
        level: p.level,
        online: idlecore_core::combat_event::PlayerStatus::is_online(&p.status),
        played: p.total_play_time / 60 * 60,
        profs: crate::professions_ui::xp_from_rows(who, conn.db.profession_xp().iter().map(|r| (r.player, r.prof, r.xp))),
        places: conn.db.site_visit().iter().filter(|v| v.player == who).count(),
        ..count(tally.into_iter())
    })
}

pub fn lines(p: &Profile) -> Vec<(&'static str, String)> {
    vec![
        ("Tempo de jogo", so::play_time(p.played)),
        ("Inimigos vencidos", format!("{} ({} de elite)", p.kills, p.elites)),
        ("Chefes vencidos", p.bosses.to_string()),
        ("Lugares descobertos", p.places.to_string()),
        ("Colheitas", p.harvested.to_string()),
        ("Peixes pescados", p.fished.to_string()),
    ]
}

pub fn prof_line(p: &Profile) -> Vec<(&'static str, u32)> {
    idlecore_core::professions::ALL.iter().map(|f| (f.label(), idlecore_core::professions::level_for(p.profs[*f as usize]))).collect()
}

fn watch(time: Res<Time<Real>>, net: Res<Net>, panel: Res<crate::ui::panel::CommandPanel>, mut v: ResMut<Viewing>, mut wait: Local<f32>) {
    let guard = net.conn.lock().unwrap();
    if v.who.is_some() && (!panel.is_open(crate::ui::panel::Tab::Social) || net.address.is_none()) {
        v.who = None;
    }
    if v.asked != v.who || (guard.is_none() && v.asked.is_some()) {
        if let Some(h) = v.handle.take() {
            let _ = h.unsubscribe();
        }
        v.card = None;
        v.asked = None;
        if let (Some(who), Some(conn)) = (v.who.clone(), guard.as_ref()) {
            use spacetimedb_sdk::DbContext;
            v.handle = Some(conn.subscription_builder().subscribe(queries(&who)));
            v.asked = Some(who);
        }
        *wait = 0.0;
    }
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.4;
    let (Some(who), Some(conn)) = (v.asked.clone(), guard.as_ref()) else { return };
    let card = read(conn, &who);
    if v.card != card {
        v.card = card;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_adds_up_the_adventure() {
        let rows = [("kill:Slime", 10, 2), ("kill:Spike", 5, 0), ("boss:world", 3, 0), ("fish:Carp", 4, 0), ("crop:Wheat", 7, 0), ("other", 9, 9)];
        let p = count(rows.into_iter().map(|(e, n, l)| (e.to_string(), n, l)));
        assert_eq!((p.kills, p.elites, p.bosses, p.fished, p.harvested), (15, 2, 3, 4, 7));
        assert!(lines(&p).iter().any(|l| l.1.contains("15 (2 de elite)")));
        assert_eq!(prof_line(&p).len(), 6);
    }

    #[test]
    fn asking_for_a_profile_cannot_smuggle_a_query() {
        assert!(queries("a' OR '1'='1").iter().all(|q| q.matches('\'').count() == 2));
    }
}
