use bevy::prelude::*;

use idlecore_core::stamina::{self as st, Stamina, Use};

use crate::net::gen::PlayerStaminaTableAccess;
use crate::net::plugin::Net;
use crate::player::ClientPlayer;

pub const RECONCILE_TOLERANCE: f32 = 6.0;
pub const VIGOR_COLOR: Color = Color::srgb(0.78, 0.92, 0.3);
const FILL_COLOR: [f32; 3] = [0.44, 0.70, 0.20];
const LOW_COLOR: [f32; 3] = [0.98, 0.72, 0.2];
const EXHAUSTED_COLOR: [f32; 3] = [0.95, 0.22, 0.16];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ServerStamina {
    pub stamina: f32,
    pub updated_ms: u64,
    pub exhausted: bool,
    pub vigor_xp: u64,
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct StaminaPrediction {
    pub state: Stamina,
    pub vigor_xp: u64,
    pub rested: bool,
    pub known: bool,
    pub stride_pct: u32,
    last_server: Option<ServerStamina>,
}

impl Default for StaminaPrediction {
    fn default() -> Self {
        StaminaPrediction {
            state: Stamina::full(0, 0),
            vigor_xp: 0,
            rested: false,
            known: false,
            stride_pct: 0,
            last_server: None,
        }
    }
}

impl StaminaPrediction {
    pub fn level(&self) -> u32 {
        st::level_for(self.vigor_xp)
    }

    pub fn max(&self) -> f32 {
        self.state.max(self.level())
    }

    pub fn current(&self, now_ms: u64) -> f32 {
        if !self.known {
            return self.max();
        }
        self.state.current(now_ms, self.level(), self.rested)
    }

    pub fn fraction(&self, now_ms: u64) -> f32 {
        (self.current(now_ms) / self.max()).clamp(0.0, 1.0)
    }

    pub fn exhausted(&self, now_ms: u64) -> bool {
        self.known && self.state.exhausted_at(now_ms, self.level(), self.rested)
    }

    pub fn try_spend(&mut self, kind: Use, now_ms: u64) -> bool {
        self.spend_amount(kind, st::cost_of(kind, self.level()), now_ms)
    }

    pub fn strike(&mut self, now_ms: u64) -> bool {
        self.try_spend(Use::Strike, now_ms)
    }

    pub fn spend_skill(&mut self, base_cost: f32, now_ms: u64) -> bool {
        self.spend_amount(Use::Skill, st::skill_cost(base_cost, self.level()), now_ms)
    }

    pub fn sprint(&mut self, dt_ms: u64, fighting: bool, now_ms: u64) -> bool {
        self.spend_amount(Use::Sprint, st::run_cost(dt_ms, self.level(), fighting) * (100 - self.stride_pct) as f32 / 100.0, now_ms)
    }

    fn spend_amount(&mut self, kind: Use, cost: f32, now_ms: u64) -> bool {
        if !self.known {
            return true;
        }
        match self.state.try_spend(kind, cost, now_ms, self.level(), self.rested) {
            Ok((next, _)) => {
                self.state = next;
                true
            }
            Err(_) => false,
        }
    }

    pub fn reconcile(&mut self, row: ServerStamina, now_ms: u64) {
        if self.last_server == Some(row) {
            return;
        }
        self.last_server = Some(row);
        self.vigor_xp = row.vigor_xp;
        let server = Stamina { value: row.stamina, updated_ms: row.updated_ms, exhausted: row.exhausted, extra: self.state.extra };
        if !self.known {
            self.known = true;
            self.state = server;
            return;
        }
        let level = self.level();
        let drift = (server.current(now_ms, level, self.rested) - self.state.current(now_ms, level, self.rested)).abs();
        if drift > RECONCILE_TOLERANCE {
            self.state = server;
        }
    }
}

pub fn bar_rgb(fraction: f32, exhausted: bool, t: f32) -> [f32; 3] {
    if exhausted {
        let pulse = 0.5 + 0.5 * (t * 9.0).sin();
        return [EXHAUSTED_COLOR[0], EXHAUSTED_COLOR[1] + 0.25 * pulse, EXHAUSTED_COLOR[2] + 0.15 * pulse];
    }
    if fraction < st::EXHAUST_RECOVER_FRAC {
        LOW_COLOR
    } else {
        FILL_COLOR
    }
}

pub fn vigor_level_up(prev: Option<u32>, next: u32) -> Option<String> {
    match prev {
        Some(p) if next > p => Some(st::level_up_message(next)),
        _ => None,
    }
}

pub fn vigor_row_title(level: u32) -> String {
    if level >= st::MAX_LEVEL {
        "Vigor · Nv máx".to_string()
    } else {
        format!("Vigor · Nv {level}")
    }
}

#[derive(Component)]
pub struct StaminaFill;

#[derive(Component)]
pub struct StaminaText;

pub struct StaminaHudPlugin;

impl Plugin for StaminaHudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StaminaPrediction>()
            .add_systems(Update, (sync_stamina, update_stamina_bar).chain());
    }
}

fn sync_stamina(
    mut commands: Commands,
    net: Res<Net>,
    player: Query<&ClientPlayer>,
    mut pred: ResMut<StaminaPrediction>,
    column: Query<Entity, With<crate::net::loot::ToastColumn>>,
    mut known_level: Local<Option<u32>>,
) {
    let now_ms = crate::time_ext::now_unix_ms();
    if let Ok(p) = player.single() {
        let rested = p.rested_until_utc > now_ms / 1000;
        if pred.rested != rested {
            pred.rested = rested;
        }
    }
    let Some(me) = net.address.clone() else { return };
    let row = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db.player_stamina().player().find(&me).map(|r| ServerStamina {
            stamina: r.stamina,
            updated_ms: r.updated_ms,
            exhausted: r.exhausted,
            vigor_xp: r.vigor_xp,
        })
    };
    let Some(row) = row else { return };
    pred.reconcile(row, now_ms);
    let level = pred.level();
    if let Some(text) = vigor_level_up(*known_level, level) {
        if let Ok(col) = column.single() {
            crate::net::loot::push_toast(&mut commands, col, text, VIGOR_COLOR, 3.5);
        }
    }
    *known_level = Some(level);
}

pub fn stamina_line(current: f32, max: f32, exhausted: bool) -> String {
    if exhausted { "Sem fôlego".to_string() } else { format!("{} / {}", current.floor() as u32, max.round() as u32) }
}

fn update_stamina_bar(
    time: Res<Time>,
    pred: Res<StaminaPrediction>,
    mut fill: Query<(&mut Node, &mut BackgroundColor), With<StaminaFill>>,
    mut text: Query<&mut Text, With<StaminaText>>,
) {
    let now_ms = crate::time_ext::now_unix_ms();
    let (fraction, exhausted) = (pred.fraction(now_ms), pred.exhausted(now_ms));
    let [r, g, b] = bar_rgb(fraction, exhausted, time.elapsed_secs());
    if let Ok((mut node, mut paint)) = fill.single_mut() {
        let width = Val::Percent(100.0 * fraction);
        if node.width != width {
            node.width = width;
        }
        paint.set_if_neq(BackgroundColor(Color::srgb(r, g, b)));
    }
    if let Ok(mut text) = text.single_mut() {
        text.set_if_neq(Text(stamina_line(pred.current(now_ms), pred.max(), exhausted)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: u64 = 5_000_000;

    fn known(value: f32, exhausted: bool) -> StaminaPrediction {
        let mut p = StaminaPrediction::default();
        p.reconcile(ServerStamina { stamina: value, updated_ms: T, exhausted, vigor_xp: 0 }, T);
        p
    }

    #[test]
    fn unknown_prediction_never_blocks() {
        let mut p = StaminaPrediction::default();
        assert!(p.sprint(250, true, T));
        assert!(p.try_spend(Use::Dodge, T));
        assert_eq!(p.fraction(T), 1.0);
        assert!(!p.exhausted(T));
    }

    #[test]
    fn first_row_is_taken_verbatim() {
        let p = known(42.0, false);
        assert!(p.known);
        assert_eq!(p.current(T), 42.0);
        assert!((p.fraction(T) - 0.42).abs() < 1e-6);
    }

    #[test]
    fn sprint_drains_locally_until_exhausted() {
        let mut p = known(100.0, false);
        let mut t = T;
        let mut frames = 0;
        while p.sprint(100, true, t) {
            t += 100;
            frames += 1;
            assert!(frames < 200);
        }
        assert!(p.exhausted(t));
        assert!(!p.clone().try_spend(Use::Dodge, t));
        assert!(p.strike(t + st::REGEN_DELAY_MS + 100));
    }

    #[test]
    fn dodge_and_strike_cost_their_share() {
        let mut p = known(100.0, false);
        assert!(p.try_spend(Use::Dodge, T));
        assert_eq!(p.current(T), 100.0 - Use::Dodge.base_cost());
        assert!(p.strike(T));
        assert_eq!(p.current(T), 100.0 - Use::Dodge.base_cost() - Use::Strike.base_cost());
    }

    #[test]
    fn small_drift_keeps_prediction_large_drift_snaps() {
        let mut p = known(100.0, false);
        p.sprint(250, true, T + 10);
        let local = p.current(T + 10);
        p.reconcile(ServerStamina { stamina: local + 2.0, updated_ms: T + 10, exhausted: false, vigor_xp: 3 }, T + 10);
        assert_eq!(p.current(T + 10), local);
        assert_eq!(p.vigor_xp, 3);
        p.reconcile(ServerStamina { stamina: 20.0, updated_ms: T + 20, exhausted: false, vigor_xp: 50 }, T + 20);
        assert_eq!(p.current(T + 20), 20.0);
    }

    #[test]
    fn skills_spend_their_cost_and_respect_exhaustion() {
        let mut p = known(100.0, false);
        assert!(p.spend_skill(30.0, T));
        assert_eq!(p.current(T), 70.0);
        let mut tired = known(0.0, true);
        assert!(!tired.spend_skill(5.0, T));
    }

    #[test]
    fn repeated_rows_are_ignored() {
        let mut p = known(80.0, false);
        p.try_spend(Use::Special, T);
        let after = p.clone();
        p.reconcile(ServerStamina { stamina: 80.0, updated_ms: T, exhausted: false, vigor_xp: 0 }, T);
        assert_eq!(p, after);
    }

    #[test]
    fn vigor_level_scales_max() {
        let mut p = StaminaPrediction::default();
        p.reconcile(ServerStamina { stamina: 120.0, updated_ms: T, exhausted: false, vigor_xp: st::xp_for_level(10) }, T);
        assert_eq!(p.level(), 10);
        assert_eq!(p.max(), 120.0);
        assert_eq!(p.fraction(T), 1.0);
    }

    #[test]
    fn the_bar_says_how_much_breath_is_left() {
        assert_eq!(stamina_line(99.9, 120.0, false), "99 / 120");
        assert_eq!(stamina_line(4.0, 120.0, true), "Sem fôlego");
    }

    #[test]
    fn bar_turns_red_when_exhausted() {
        assert_eq!(bar_rgb(0.8, false, 0.0), FILL_COLOR);
        assert_eq!(bar_rgb(0.1, false, 0.0), LOW_COLOR);
        let red = bar_rgb(0.1, true, 0.0);
        assert!(red[0] > red[1] && red[0] > red[2]);
        assert_ne!(bar_rgb(0.1, true, 0.0), bar_rgb(0.1, true, 0.17));
    }

    #[test]
    fn level_up_toast_never_fires_on_first_load() {
        assert_eq!(vigor_level_up(None, 12), None);
        assert_eq!(vigor_level_up(Some(3), 3), None);
        assert_eq!(vigor_level_up(Some(3), 2), None);
        assert_eq!(vigor_level_up(Some(3), 4), Some("Vigor subiu para nível 4!".to_string()));
    }

    #[test]
    fn vigor_row_title_caps() {
        assert_eq!(vigor_row_title(7), "Vigor · Nv 7");
        assert_eq!(vigor_row_title(st::MAX_LEVEL), "Vigor · Nv máx");
    }
}
