use crate::grid::TileCoord;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use std::collections::HashMap;

pub const PLANT_COST: u64 = 10;

pub const HARVEST_GOLD_REWARD: u64 = 15;

pub const HARVEST_XP_REWARD: u64 = 10;

pub const CLEAN_COST: u64 = 20;

pub const CLEAN_GOLD_REWARD: u64 = 20;

pub const CLEAN_XP_REWARD: u64 = 15;

pub const CLEAR_COST: u64 = 15;

pub const CLEAR_XP_REWARD: u64 = 5;

pub const VEHICLE_MAINTENANCE_RATE_PER_HOUR: u64 = 5;

pub const TELEPORT_BASE_COST: u64 = 100;

pub const MAX_HEX_PLAYERS: u32 = 8;

pub const MAX_IDLE_XP: u64 = 150;
pub const MAX_IDLE_GOLD: u64 = 75;

pub struct VehicleDef {
    pub cost: u64,
    pub speed_multiplier: f32,
}

pub const VEHICLE_DEFINITIONS: &[VehicleDef] = &[
    VehicleDef { cost: 0, speed_multiplier: 1.0 },
    VehicleDef { cost: 500, speed_multiplier: 2.0 },
    VehicleDef { cost: 1000, speed_multiplier: 3.0 },
    VehicleDef { cost: 2500, speed_multiplier: 5.0 },
    VehicleDef { cost: 2000, speed_multiplier: 4.0 },
    VehicleDef { cost: 10000, speed_multiplier: 10.0 },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerEconomy {
    pub address: String,
    pub gold: u64,
    pub xp: u64,
    pub level: u32,
    pub eco_points: u64,
    pub last_login_time: u64,
    pub last_logout_time: u64,
    pub vehicle: String,
    pub last_daily_gold_check: u64,
    pub daily_gold_applied: u64,
    pub last_level_check_time: u64,
    pub next_level_xp_needed: u64,
}

impl Default for PlayerEconomy {
    fn default() -> Self {
        Self {
            address: String::new(),
            gold: 100,
            xp: 0,
            level: 1,
            eco_points: 0,
            last_login_time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            last_logout_time: 0,
            vehicle: String::new(),
            last_daily_gold_check: 0,
            daily_gold_applied: 0,
            last_level_check_time: 0,
            next_level_xp_needed: 100,
        }
    }
}

pub fn xp_for_next_level(level: u32) -> u64 {
    100 * (level as u64).pow(2)
}

pub fn calculate_level(total_xp: u64) -> u32 {
    let mut level = 1u32;
    let mut xp_needed = xp_for_next_level(1);
    let mut remaining = total_xp;
    while remaining >= xp_needed {
        remaining -= xp_needed;
        level += 1;
        xp_needed = xp_for_next_level(level);
    }
    level
}

pub fn recalculate_level(econ: &mut PlayerEconomy) {
    econ.level = calculate_level(econ.xp);
    econ.next_level_xp_needed = xp_for_next_level(econ.level);
}

pub fn teleport_cost(level: u32) -> u64 {
    (((TELEPORT_BASE_COST as f64) * (level as f64).sqrt()) as u64)
        .min((level as u64).pow(2))
}

pub fn calculate_idle_gains(seconds_idle: u64) -> (u64, u64) {
    let hours = seconds_idle / 3600;

    if hours == 0 || seconds_idle < 3600 {
        return (10, 5);
    } else if hours < 6 {
        return (60, 30);
    } else if hours < 12 {
        return (100, 50);
    } else if hours < 24 {
        let hours_excess = hours - 12;
        let gain = 150u64.saturating_sub(hours_excess * 75);
        return (gain, 75);
    } else {
        return (MAX_IDLE_XP, MAX_IDLE_GOLD);
    }
}

macro_rules! econ_log {
    ($($arg:tt)*) => {
        println!("[ECONOMY] {}", format!($($arg)*));
    };
}

pub fn apply_idle_gains(
    econ: &mut PlayerEconomy,
    last_login_time: u64,
) -> (u64, u64) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let seconds_offline = now.saturating_sub(last_login_time);
    econ.last_login_time = now;

    let (xp, gold) = calculate_idle_gains(seconds_offline);

    econ.xp += xp;
    econ.gold += gold;
    econ.last_logout_time = last_login_time;

    recalculate_level(econ);

    econ_log!(
        "  Idle gains applied: {} XP, {} Gold (was offline ~{}s)",
        xp,
        gold,
        seconds_offline,
    );

    (xp, gold)
}

pub fn apply_vehicle_maintenance(
    econ: &mut PlayerEconomy,
) -> Option<(u64, u64, String)> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let elapsed = now.saturating_sub(econ.last_daily_gold_check);
    let hours_since_check = if elapsed > 0 {
        elapsed / 86400u64
    } else {
        0
    };

    let hours_online = now.saturating_sub(econ.last_logout_time) / 3600;

    if econ.vehicle.is_empty() || hours_online < 1 {
        return None;
    }

    let maintenance_hours = hours_since_check + hours_online;
    let maintenance_cost = (maintenance_hours as u64)
        .saturating_mul(VEHICLE_MAINTENANCE_RATE_PER_HOUR);

    if maintenance_cost > 0 {
        econ.gold = econ.gold.saturating_sub(maintenance_cost);
        econ.last_daily_gold_check = now;

        let vehicle_type = if econ.vehicle == "none" {
            "None".to_string()
        } else {
            econ.vehicle.clone()
        };

        econ_log!(
            "  Vehicle maintenance applied: {}G for {} hour(s) ({} on {}) - {}G deducted",
            maintenance_cost,
            maintenance_hours,
            vehicle_type,
            econ.vehicle,
            maintenance_cost,
        );

        Some((maintenance_cost, econ.gold, vehicle_type))
    } else {
        None
    }
}

pub fn spend_gold(econ: &mut PlayerEconomy, amount: u64) -> bool {
    if econ.gold >= amount {
        econ.gold -= amount;
        econ_log!("  Spent {}G ({}G remaining)", amount, econ.gold);
        true
    } else {
        econ_log!(
            "  Not enough gold! Need {}G, have {}G",
            amount,
            econ.gold
        );
        false
    }
}

pub fn add_gold(econ: &mut PlayerEconomy, amount: u64) {
    econ.gold += amount;
    econ_log!("  Gained {}G - Total: {}G", amount, econ.gold);
}

pub fn add_xp(econ: &mut PlayerEconomy, amount: u64) {
    econ.xp += amount;
    econ_log!("  Gained {} XP - Total: {} XP", amount, econ.xp);

    if econ.xp >= econ.next_level_xp_needed {
        econ_log!(
            "  Level up! Reached level {} ({} XP, needed {})",
            econ.level + 1,
            econ.xp,
            econ.next_level_xp_needed
        );
        econ.level += 1;
        econ.next_level_xp_needed = xp_for_next_level(econ.level);
    }
}

pub fn add_eco_points(econ: &mut PlayerEconomy, amount: u64) {
    econ.eco_points = econ.eco_points.saturating_add(amount);
    econ_log!("  Gained {} Eco Points - Total: {}", amount, econ.eco_points);
}

pub fn spend_eco_points(econ: &mut PlayerEconomy, amount: u64) -> bool {
    if econ.eco_points >= amount {
        econ.eco_points = econ.eco_points.saturating_sub(amount);
        econ_log!("  Spent {} Eco Points ({} remaining)", amount, econ.eco_points);
        true
    } else {
        econ_log!("  Not enough Eco Points! Need {}, have {}", amount, econ.eco_points);
        false
    }
}

pub fn purchase_vehicle(
    econ: &mut PlayerEconomy,
    vehicle_name: &str,
) -> Option<(u64, f32)> {
    let vehicle_def = VEHICLE_DEFINITIONS.iter()
        .find(|v| v.cost > 0 && v.cost == 0)
        .or_else(|| VEHICLE_DEFINITIONS.iter()
            .find(|v| &v.cost.to_string() == vehicle_name))
        .or_else(|| VEHICLE_DEFINITIONS.iter()
            .find(|v| v.speed_multiplier > 1.0));

    if let Some(v) = vehicle_def {
        let cost = v.cost;
        if econ.eco_points >= cost {
            econ.eco_points -= cost;
            econ.gold = econ.gold.saturating_add(cost);
            econ.vehicle = vehicle_name.to_string();
            econ_log!(
                "  Purchased vehicle: {} for {} Eco Points (speed: {}x)",
                vehicle_name,
                cost,
                v.speed_multiplier,
            );
            Some((cost, v.speed_multiplier))
        } else {
            econ_log!(
                "  Cannot purchase {}: need {} eco points",
                vehicle_name,
                cost,
            );
            None
        }
    } else {
        econ_log!("  Unknown vehicle: {}", vehicle_name);
        None
    }
}

#[derive(Debug, Default)]
pub struct LocalGameState {
    pub player_address: String,
    pub economy: PlayerEconomy,
    pub cooldowns: HashMap<String, u64>,
    pub current_hex_id: u64,
    pub nearby_hexes: Vec<(u64, String)>,
    pub gold: u64,
    pub xp: u64,
    pub level: u32,
    pub eco_points: u64,
    pub last_action_time: u64,
    pub actions_history: Vec<String>,
    pub current_terrain: String,
    pub is_polluted: bool,
    pub teleport_state: crate::teleport::TeleportState,
}

impl LocalGameState {
    pub fn new(address: &str) -> Self {
        Self {
            player_address: address.to_string(),
            economy: PlayerEconomy::default(),
            cooldowns: HashMap::new(),
            current_hex_id: TileCoord::new(0, 0).to_id(),
            nearby_hexes: Vec::new(),
            gold: 0,
            xp: 0,
            level: 0,
            eco_points: 0,
            last_action_time: 0,
            actions_history: Vec::new(),
            current_terrain: "Grass".to_string(),
            is_polluted: false,
            teleport_state: crate::teleport::TeleportState::new(),
        }
    }

    pub fn can_act(&self) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let elapsed = now.saturating_sub(self.last_action_time);
        elapsed >= 5
    }

    pub fn record_action(&mut self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.last_action_time = now;
        self.actions_history.push(format!(
            "[{}] {}",
            self.player_address,
            self.last_action_time
        ));
    }

    pub fn record_action_named(&mut self, name: &str) {
        self.record_action();
        econ_log!("  ACTION: {} at {}", self.player_address, name);
    }

    pub fn refresh_display(&mut self) {
        self.gold = self.economy.gold;
        self.xp = self.economy.xp;
        self.level = self.economy.level;
        self.eco_points = self.economy.eco_points;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: u64,
    pub player_address: String,
    pub timestamp: u64,
    pub action: String,
    pub gold_change: i64,
    pub xp_change: i64,
    pub eco_points_change: i64,
}

#[derive(Debug, Clone, Default)]
pub struct EconomyLedger {
    pub transactions: Vec<Transaction>,
    next_id: u64,
}

impl EconomyLedger {
    pub fn new() -> Self {
        Self {
            transactions: Vec::new(),
            next_id: 1,
        }
    }

    pub fn record(&mut self, player_address: String, action: String, gold_change: i64, xp_change: i64, eco_points_change: i64) -> Transaction {
        let txn = Transaction {
            id: self.next_id,
            player_address,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            action,
            gold_change,
            xp_change,
            eco_points_change,
        };
        self.next_id += 1;
        self.transactions.push(txn.clone());
        txn
    }

    pub fn player_transactions(&self, player_address: &str) -> Vec<&Transaction> {
        self.transactions
            .iter()
            .filter(|t| t.player_address == player_address)
            .collect()
    }

    pub fn recent(&self, n: usize) -> Vec<&Transaction> {
        self.transactions
            .iter()
            .rev()
            .take(n)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_teleport_cost_scaling() {
        assert_eq!(teleport_cost(1), 1);
        assert_eq!(teleport_cost(4), 16);
        assert_eq!(teleport_cost(9), 81);
        assert_eq!(teleport_cost(100), 1000);
        assert_eq!(teleport_cost(256), 1600);
    }

    #[test]
    fn test_level_calculation() {
        assert_eq!(calculate_level(0), 1);
        assert_eq!(calculate_level(100), 2);
        assert_eq!(calculate_level(499), 2);
        assert_eq!(calculate_level(500), 3);
        assert_eq!(calculate_level(1399), 3);
        assert_eq!(calculate_level(1400), 4);
    }

    #[test]
    fn test_idle_gains() {
        assert_eq!(calculate_idle_gains(0), (10, 5));
        assert_eq!(calculate_idle_gains(3600), (60, 30));
        assert_eq!(calculate_idle_gains(7200), (60, 30));
        assert_eq!(calculate_idle_gains(10800), (60, 30));
        assert_eq!(calculate_idle_gains(21600), (100, 50));
        assert_eq!(calculate_idle_gains(36000), (100, 50));
        assert_eq!(calculate_idle_gains(43200), (150, 75));
        assert_eq!(calculate_idle_gains(86400), (150, 75));
    }

    #[test]
    fn test_economy_ledger_record() {
        let mut ledger = EconomyLedger::new();
        let txn = ledger.record("0x1234".into(), "harvest".into(), 15, 10, 0);
        assert_eq!(txn.id, 1);
        assert_eq!(txn.gold_change, 15);
        assert_eq!(ledger.transactions.len(), 1);
    }

    #[test]
    fn test_economy_ledger_player_transactions() {
        let mut ledger = EconomyLedger::new();
        ledger.record("0x1234".into(), "harvest".into(), 15, 10, 0);
        ledger.record("0x5678".into(), "plant".into(), -10, 5, 0);
        ledger.record("0x1234".into(), "clean".into(), 0, 15, 0);

        let p1_txns = ledger.player_transactions("0x1234");
        assert_eq!(p1_txns.len(), 2);

        let p2_txns = ledger.player_transactions("0x5678");
        assert_eq!(p2_txns.len(), 1);
    }

    #[test]
    fn test_economy_ledger_recent() {
        let mut ledger = EconomyLedger::new();
        ledger.record("0x1".into(), "a".into(), 1, 0, 0);
        ledger.record("0x2".into(), "b".into(), 2, 0, 0);
        ledger.record("0x3".into(), "c".into(), 3, 0, 0);

        let recent = ledger.recent(2);
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].id, 3);
        assert_eq!(recent[1].id, 2);
    }

    #[test]
    fn test_spend_gold_no_negative() {
        let mut econ = PlayerEconomy::default();
        assert_eq!(econ.gold, 100);

        let success = spend_gold(&mut econ, 200);
        assert!(!success);
        assert_eq!(econ.gold, 100);

        let success = spend_gold(&mut econ, 100);
        assert!(success);
        assert_eq!(econ.gold, 0);
    }
}
