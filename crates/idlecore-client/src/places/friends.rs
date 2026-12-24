use idlecore_core::combat_event::STATUS_ONLINE;
use idlecore_core::depths;
use spacetimedb_sdk::Table;

use super::icons::Icon;
use super::marks::{plain, Mark};
use crate::net::gen::{DbConnection, PartyMemberTableAccess, PlayerTableAccess};

#[derive(Clone, Debug, PartialEq)]
pub struct Friend {
    pub name: String,
    pub level: u32,
    pub at: (f64, f64),
}

impl Friend {
    pub fn mark(&self) -> Mark {
        plain(Icon::Friend, self.at, &self.name, format!("Do seu grupo · nível {}", self.level))
    }
}

pub fn mates(conn: &DbConnection, me: Option<&str>) -> Vec<String> {
    let Some(me) = me else { return Vec::new() };
    let Some(party) = conn.db.party_member().player().find(&me.to_string()).map(|m| m.party_id) else { return Vec::new() };
    conn.db.party_member().iter().filter(|m| m.party_id == party && m.player != me).map(|m| m.player).collect()
}

pub fn on_map(status: &str, mine: (f64, f64), theirs: (f64, f64)) -> bool {
    status == STATUS_ONLINE && depths::place_of(mine.0, mine.1) == depths::place_of(theirs.0, theirs.1)
}

pub fn read(conn: &DbConnection, me: Option<&str>, mine: (f64, f64)) -> Vec<Friend> {
    let mut all: Vec<Friend> = mates(conn, me)
        .into_iter()
        .filter_map(|a| conn.db.player().address().find(&a))
        .filter(|p| on_map(&p.status, mine, (p.position_x, p.position_y)))
        .map(|p| Friend { name: crate::social::name_of(conn, &p.address), level: p.level, at: (p.position_x, p.position_y) })
        .collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_friends_who_are_playing_in_the_same_world_show_up() {
        let a = depths::Arena { place: 4, layout: 0 }.entry(0);
        let b = depths::Arena { place: 5, layout: 0 }.entry(0);
        assert!(on_map(STATUS_ONLINE, (0.0, 0.0), (9.0e6, 5.0)));
        assert!(!on_map("offline", (0.0, 0.0), (5.0, 5.0)));
        assert!(!on_map(STATUS_ONLINE, (0.0, 0.0), a) && !on_map(STATUS_ONLINE, a, b));
        assert!(on_map(STATUS_ONLINE, a, a));
    }

    #[test]
    fn a_friend_is_a_named_mark_that_offers_no_trip() {
        let m = Friend { name: "Ana".into(), level: 7, at: (1.0, 2.0) }.mark();
        assert_eq!((m.icon, m.title.as_str(), m.at, m.shrine), (Icon::Friend, "Ana", (1.0, 2.0), None));
        assert!(m.detail.contains("nível 7"));
    }
}
