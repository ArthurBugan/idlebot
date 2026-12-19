use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    Connect,
    Login {
        name: String,
    },
    UpdateProfile {
        display_name: Option<String>,
        avatar: Option<String>,
        bio: Option<String>,
    },
    Move {
        dir_x: f32,
        dir_y: f32,
        intended_speed: f32,
        dt: f32,
        to_x: f64,
        to_y: f64,
    },
    Heartbeat,
    Plant {
        hex_id: u64,
        plant_type: String,
    },
    Harvest {
        hex_id: u64,
    },
    Clean {
        hex_id: u64,
    },
    ClaimIdle,
    Teleport {
        q: i32,
        r: i32,
    },
    Gather {
        object_id: u64,
    },
    Attack {
        direction: i32,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct PlayerSnapshot {
    pub address: String,
    pub identity: String,
    pub status: String,
    pub display_name: Option<String>,
    pub avatar: String,
    pub level: u32,
    pub total_xp: u64,
    pub gold: u64,
    pub position_x: f64,
    pub position_y: f64,
    pub hex_q: i32,
    pub hex_r: i32,
    pub hex_id: u64,
    pub vehicle: String,
    pub last_seen: u64,
    pub weapon: u8,
    pub attack_cd_until_ms: u64,
}

impl PlayerSnapshot {
    #[allow(dead_code)]
    pub fn from_player(p: &crate::gen::player_type::Player) -> Self {
        Self {
            address: p.address.clone(),
            identity: p.identity.clone(),
            status: p.status.clone(),
            display_name: p.display_name.clone(),
            avatar: p.avatar.clone(),
            level: p.level,
            total_xp: p.total_xp,
            gold: p.gold,
            position_x: p.position_x,
            position_y: p.position_y,
            hex_q: p.hex_q,
            hex_r: p.hex_r,
            hex_id: p.hex_id,
            vehicle: p.vehicle.clone(),
            last_seen: p.last_seen,
            weapon: p.weapon,
            attack_cd_until_ms: p.attack_cd_until_ms,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct RawRow(pub serde_json::Value);

impl RawRow {
    pub fn from_sats<T>(row: &T) -> Self
    where
        T: spacetimedb_sdk::__codegen::__lib::ser::Serialize,
    {
        use spacetimedb_sdk::__codegen::__sats::serde::SerdeWrapper;
        let wrapped = SerdeWrapper::from_ref(row);
        let mut v = serde_json::to_value(wrapped).unwrap_or(serde_json::Value::Null);
        bigint_strings(&mut v);
        RawRow(v)
    }
}

fn bigint_strings(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(map) => {
            for (_k, val) in map.iter_mut() {
                bigint_strings(val);
            }
        }
        serde_json::Value::Array(items) => {
            for val in items.iter_mut() {
                bigint_strings(val);
            }
        }
        serde_json::Value::Number(n) => {
            if let Some(u) = n.as_u64() {
                if u > (1u64 << 53) {
                    *v = serde_json::Value::String(u.to_string());
                }
            }
        }
        _ => {}
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    Connected {
        identity: String,
    },
    Error {
        message: String,
    },
    Row {
        table: String,
        op: String,
        data: Option<PlayerSnapshot>,
    },
    RawRow {
        table: String,
        op: String,
        data: Option<RawRow>,
    },
    Reducer {
        name: String,
        ok: bool,
        message: String,
    },
    Teleport {
        q: i32,
        r: i32,
    },
}
