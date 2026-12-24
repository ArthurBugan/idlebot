use bevy::prelude::*;
use idlecore_core::account::confirms;

use crate::net::gen::delete_account_reducer::delete_account;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::social::{Field, TextEntry};
use crate::ui::theme::{ButtonKind, ThemedButton};

pub(super) const WARNING: [&str; 2] = [
    "Isto apaga para sempre o personagem, os itens, o ouro, a casa e os terrenos. Não dá para desfazer.",
    "O nome fica livre para outro jogador usar.",
];

#[derive(Resource, Default)]
pub struct Farewell {
    pub typed: String,
}

impl Farewell {
    pub(super) fn send(&mut self, net: &mut Net) {
        let typed = std::mem::take(&mut self.typed);
        if !net.shown_name().is_some_and(|n| confirms(&typed, &n)) {
            return;
        }
        let tx = net.sender();
        send_reducer(net, |r| r.delete_account_then(typed, reducer_report("delete_account", tx, 0)));
    }
}

#[derive(Component)]
pub(super) struct MyName;

#[derive(Component)]
pub(super) struct TypedName;

#[derive(Component)]
pub(super) struct EraseButton;

pub(super) fn field_text(typed: &str, writing: bool) -> String {
    match (typed.is_empty(), writing) {
        (_, true) => format!("{typed}|"),
        (true, false) => "Escrever nome".to_string(),
        _ => typed.to_string(),
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn sync(
    menu: Res<super::SettingsMenu>,
    net: Res<Net>,
    entry: Res<TextEntry>,
    mut farewell: ResMut<Farewell>,
    mut texts: ParamSet<(Query<&mut Text, With<MyName>>, Query<&mut Text, With<TypedName>>)>,
    mut button: Query<&mut ThemedButton, With<EraseButton>>,
) {
    if !menu.open {
        if !farewell.typed.is_empty() {
            farewell.typed.clear();
        }
        return;
    }
    let name = net.shown_name().unwrap_or_default();
    let writing = entry.is(Field::Erase);
    if writing && farewell.typed != entry.buffer {
        farewell.typed.clone_from(&entry.buffer);
    }
    texts.p1().iter_mut().for_each(|mut t| { t.set_if_neq(Text(field_text(&farewell.typed, writing))); });
    let enabled = confirms(&farewell.typed, &name);
    texts.p0().iter_mut().for_each(|mut t| { t.set_if_neq(Text(name.clone())); });
    for mut b in &mut button {
        b.set_if_neq(ThemedButton { kind: ButtonKind::Danger, enabled });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_field_shows_what_is_typed() {
        assert_eq!(field_text("", false), "Escrever nome");
        assert_eq!(field_text("", true), "|");
        assert_eq!(field_text("An", true), "An|");
        assert_eq!(field_text("Ana", false), "Ana");
    }

    #[test]
    fn a_wrong_name_never_reaches_the_server() {
        let mut net = Net::default();
        net.address = Some("ana".into());
        let mut f = Farewell { typed: "bia".into() };
        f.send(&mut net);
        net.drain();
        assert!(f.typed.is_empty() && net.log.is_empty());
        f.typed = "ANA".into();
        f.send(&mut net);
        net.drain();
        assert_eq!(net.log.len(), 1, "the right name is sent, here to a missing connection");
    }
}
