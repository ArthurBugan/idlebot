use bevy::ui::FocusPolicy;
use idlecore_core::protocol::{self as pr, Offer};

use super::*;
use crate::net::gen::my_jobs_table::MyJobsTableAccess;
use crate::net::gen::server_info_table::ServerInfoTableAccess;

pub const UPDATE: &str = "Atualize o jogo para continuar";

pub fn advice(web: bool) -> &'static str {
    if web { "Uma versão nova está no ar. Recarregue a página para jogar" } else { "Uma versão nova está no ar. Baixe a atualização e abra o jogo de novo" }
}

pub(super) fn why_down(reason: &str) -> &'static str {
    if reason.contains("outdated bindings") { "O jogo e o servidor estão em versões diferentes. Atualize o jogo" } else { "A conexão caiu" }
}

impl Net {
    pub(super) fn ask_version(&self) {
        let guard = self.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let (tx, tx_err) = (self.tx.clone(), self.tx.clone());
        conn.subscription_builder()
            .on_applied(move |ctx| {
                let offer = ctx.db.server_info().iter().next().map(|i| Offer { version: i.version, oldest_client: i.oldest_client });
                let _ = tx.send(NetEvent::Version(offer));
            })
            .on_error(move |_ctx, _err| {
                let _ = tx_err.send(NetEvent::Version(None));
            })
            .subscribe(vec!["SELECT * FROM server_info".to_string()]);
        conn.subscription_builder().on_error(|_ctx, _err| {}).subscribe(vec!["SELECT * FROM my_jobs".to_string()]);
    }

    pub(super) fn version(&mut self, offer: Option<Offer>) {
        if pr::outdated(pr::VERSION, offer) {
            self.outdated = true;
            self.hang_up();
            self.status = NetStatus::Disconnected;
            return;
        }
        self.greeted = true;
        if let Some(mode) = self.held_mode.take() {
            self.auth_mode(mode);
        }
    }

    pub(super) fn mode_arrived(&mut self, url: Option<String>) {
        if self.greeted {
            self.auth_mode(url);
        } else if !self.outdated {
            self.held_mode = Some(url);
        }
    }

    pub fn last_runs(&self) -> Vec<crate::net::gen::JobCard> {
        let guard = self.conn.lock().unwrap();
        guard.as_ref().map_or_else(Vec::new, |c| c.db.my_jobs().iter().collect())
    }

    pub fn shown_name(&self) -> Option<String> {
        use crate::net::gen::my_name_table::MyNameTableAccess;
        let guard = self.conn.lock().unwrap();
        let card = guard.as_ref().and_then(|c| c.db.my_name().iter().next()).map(|n| n.shown);
        card.or_else(|| self.address.clone())
    }

    pub(super) fn account_gone(&mut self) {
        clear_saved_token();
        self.signed_out();
        self.notice = Some("Sua conta foi apagada".to_string());
    }
}

pub fn told(line: &str) -> String {
    idlecore_core::notices::text_with(line, &|item| crate::net::forge::item_label(item).to_string())
}

#[derive(Component)]
pub(super) struct OutdatedPage;

#[derive(Component)]
pub(super) struct ReloadButton;

pub(super) fn show_outdated(mut commands: Commands, net: Res<Net>, page: Query<(), With<OutdatedPage>>) {
    use crate::ui::theme;
    if !net.outdated || !page.is_empty() {
        return;
    }
    let web = cfg!(target_arch = "wasm32");
    commands
        .spawn((
            Name::new("outdated-page"),
            OutdatedPage,
            Interaction::default(),
            FocusPolicy::Block,
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.72)),
            GlobalZIndex(9_600),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    max_width: Val::Percent(92.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(theme::SPACE_4),
                    padding: UiRect::all(Val::Px(theme::SPACE_5)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                    ..default()
                },
                theme::surface(),
            ))
            .with_children(|card| {
                card.spawn(theme::text(UPDATE, theme::FONT_TITLE, theme::TEXT_TITLE));
                card.spawn((theme::text(advice(web), theme::FONT_BODY, theme::TEXT_BODY), TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary)));
                if web {
                    card.spawn((Interaction::default(), ReloadButton, theme::button("Recarregar", theme::ButtonKind::Primary, true)));
                }
            });
        });
}

pub(super) fn press_reload(q: Query<&Interaction, (With<ReloadButton>, Changed<Interaction>)>) {
    if q.iter().any(|i| *i == Interaction::Pressed) {
        reload_page();
    }
}

fn reload_page() {
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = w.location().reload();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(oldest_client: u32) -> Option<Offer> {
        Some(Offer { version: oldest_client, oldest_client })
    }

    #[test]
    fn an_outdated_game_stops_before_the_login() {
        let mut n = Net { status: NetStatus::Connected, ..Net::default() };
        n.mode_arrived(None);
        assert_eq!(n.login_mode(), LoginMode::Wait);
        n.version(offer(pr::VERSION + 1));
        assert!(n.outdated && n.auth.is_none());
        assert_eq!(n.status, NetStatus::Disconnected);
        n.connect();
        assert_eq!(n.status, NetStatus::Disconnected, "an outdated game does not dial again");
    }

    #[test]
    fn the_login_waits_for_the_version_in_any_order() {
        for version_first in [true, false] {
            let mut n = Net { status: NetStatus::Connected, ..Net::default() };
            if version_first {
                n.version(offer(pr::OLDEST_CLIENT));
                n.mode_arrived(None);
            } else {
                n.mode_arrived(None);
                n.version(offer(pr::OLDEST_CLIENT));
            }
            assert_eq!(n.login_mode(), LoginMode::Name);
        }
    }

    #[test]
    fn a_server_without_the_version_lets_everyone_in() {
        let mut n = Net { status: NetStatus::Connected, ..Net::default() };
        n.version(None);
        n.mode_arrived(None);
        assert!(!n.outdated);
        assert_eq!(n.login_mode(), LoginMode::Name);
    }

    #[test]
    fn a_lost_connection_is_explained_without_technical_text() {
        assert!(why_down("Failed to parse DbUpdate. This is often caused by outdated bindings;").contains("Atualize o jogo"));
        let mut n = Net::default();
        n.push(NetEvent::Disconnected("Some(Internal(InternalError))".into()));
        n.drain();
        assert!(n.log.back().unwrap().ends_with("A conexão caiu"));
    }

    #[test]
    fn server_codes_are_read_in_portuguese_with_item_names() {
        assert_eq!(told("#enter_first"), "Entre no jogo primeiro");
        assert_eq!(told("#item_short|Wood|3"), format!("Falta {}: precisa de 3", crate::net::forge::item_label("Wood")));
        assert_eq!(told("Baú trancado"), "Baú trancado");
    }

    #[test]
    fn a_refused_reducer_reaches_the_player_already_translated() {
        let mut n = Net::default();
        n.push(NetEvent::ReducerResult { name: "say", ok: false, msg: "#wait".into() });
        n.drain();
        assert_eq!(n.notes, ["Espere um instante"]);
        assert!(n.log.back().unwrap().ends_with("Espere um instante"));
    }
}
