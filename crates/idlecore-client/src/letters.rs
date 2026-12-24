use std::collections::HashSet;

use bevy::prelude::*;
use spacetimedb_sdk::Table;

use crate::net::gen::read_letter_reducer::read_letter;
use crate::net::gen::LetterTableAccess;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::{Net, NetEvent};

const CHECK_SECS: f32 = 1.5;

pub struct LettersPlugin;

impl Plugin for LettersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, open_letters);
    }
}

pub fn unread(mut rows: Vec<(u64, String)>, told: &HashSet<u64>) -> Vec<(u64, String)> {
    rows.retain(|r| !told.contains(&r.0));
    rows.sort_by_key(|r| r.0);
    rows
}

pub fn in_portuguese(text: &str) -> String {
    match text.split_once('[').and_then(|(a, rest)| rest.split_once(']').map(|(name, b)| (a, name, b))) {
        Some((a, name, b)) => format!("{a}{}{b}", crate::net::forge::gear_label(name)),
        None => text.to_string(),
    }
}

fn open_letters(time: Res<Time>, mut net: ResMut<Net>, mut wait: Local<f32>, mut told: Local<HashSet<u64>>) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = CHECK_SECS;
    let Some(me) = net.address.clone() else { return };
    let rows = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db.letter().iter().filter(|l| l.player == me).map(|l| (l.letter_id, l.text)).collect()
    };
    for (id, text) in unread(rows, &told) {
        told.insert(id);
        net.push(NetEvent::Notice(in_portuguese(&text)));
        let tx = net.sender();
        send_reducer(&mut net, |r| r.read_letter_then(id, reducer_report("read_letter", tx, 0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gear_names_are_read_in_portuguese() {
        assert_eq!(in_portuguese("Vendido: [Iron Sword]. Ok"), "Vendido: Espada de ferro. Ok");
        assert_eq!(in_portuguese("sem nome"), "sem nome");
    }

    #[test]
    fn each_letter_is_told_once_oldest_first() {
        let rows = vec![(3, "c".to_string()), (1, "a".to_string()), (2, "b".to_string())];
        assert_eq!(unread(rows.clone(), &HashSet::from([2])).iter().map(|r| r.0).collect::<Vec<_>>(), vec![1, 3]);
        assert!(unread(rows, &HashSet::from([1, 2, 3])).is_empty());
    }
}
