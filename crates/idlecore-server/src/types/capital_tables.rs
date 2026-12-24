#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = capital,
    public,
    index(accessor = capital_by_owner, btree(columns = [owner]))
)]
pub struct Capital {
    #[primary_key]
    #[auto_inc]
    pub capital_id: u64,
    pub owner: String,
    pub hex_id: u64,
    pub hp: u32,
    pub level: u32,
    pub total_xp: u64,
    pub grace_until: u64,
    pub placed_at: u64,
    pub last_raid_at: u64,
    pub destroyed: bool,
    pub spawn_q: i32,
    pub spawn_r: i32,
    pub path_hexes: Vec<u64>,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = territory,
    public,
    index(accessor = territory_by_owner, btree(columns = [owner]))
)]
pub struct Territory {
    #[primary_key]
    pub hex_id: u64,
    pub owner: String,
    pub capital_id: u64,
    pub claimed_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = defense_structure,
    public,
    index(accessor = structure_by_capital, btree(columns = [capital_id])),
    index(accessor = structure_by_hex, btree(columns = [hex_id]))
)]
pub struct DefenseStructure {
    #[primary_key]
    #[auto_inc]
    pub structure_id: u64,
    pub capital_id: u64,
    pub owner: String,
    pub hex_id: u64,
    pub slot: u8,
    pub slot_x: i32,
    pub slot_y: i32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub kind: String,
    pub hp: u32,
    pub built_at: u64,
    #[default(1)]
    pub level: u8,
    #[default(0)]
    pub total_xp: u64,
    #[default(0)]
    pub hex_q: i32,
    #[default(0)]
    pub hex_r: i32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = chest_item,
    public,
    index(accessor = chest_by_structure, btree(columns = [structure_id]))
)]
pub struct ChestItem {
    #[primary_key]
    pub key: String,
    pub structure_id: u64,
    pub item: String,
    pub count: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = mob,
    public,
    index(accessor = mob_by_capital, btree(columns = [capital_id]))
)]
pub struct Mob {
    #[primary_key]
    #[auto_inc]
    pub mob_id: u64,
    pub capital_id: u64,
    pub wave_id: u64,
    pub kind: String,
    pub hex_id: u64,
    pub hex_q: i32,
    pub hex_r: i32,
    pub position_x: f64,
    pub position_y: f64,
    pub hp: u32,
    pub step_accum_secs: u32,
    #[default(0)]
    pub pinned_until_secs: u64,
    #[default("")]
    pub aggro_target: String,
    #[default(0)]
    pub aggro_until_secs: u64,
    #[default(0)]
    pub pack_id: u64,
    #[default(0)]
    pub born_at_secs: u64,
    #[default(0)]
    pub spawn_at_secs: u64,
    #[default(0)]
    pub path_idx: u32,
    #[default(0)]
    pub next_strike_at: u64,
    #[default(0)]
    pub beat_count: u32,
    #[default(0)]
    pub next_strike_ms: u64,
    #[default(0)]
    pub ai_state: u8,
    #[default(0)]
    pub state_until_ms: u64,
    #[default(0)]
    pub attack_shape: u8,
    #[default(0.0)]
    pub aim_x: f64,
    #[default(0.0)]
    pub aim_y: f64,
    #[default(0.0)]
    pub attack_size: f32,
    #[default(0.0)]
    pub attack_width: f32,
    #[default(0)]
    pub windup_ms: u32,
    #[default(0.0)]
    pub goal_x: f64,
    #[default(0.0)]
    pub goal_y: f64,
    #[default(false)]
    pub elite: bool,
    #[default(0)]
    pub max_hp: u32,
    #[default(1)]
    pub mob_level: u32,
    #[default(0)]
    pub affixes: u8,
    #[default(0)]
    pub slow_until_ms: u64,
    #[default(0)]
    pub poise: u32,
    #[default(0)]
    pub poise_ms: u64,
}

#[inline]
pub fn mob_is_active(m: &Mob, now: u64) -> bool {
    m.spawn_at_secs <= now
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = raid_wave,
    public,
    index(accessor = wave_by_capital, btree(columns = [capital_id]))
)]
pub struct RaidWave {
    #[primary_key]
    #[auto_inc]
    pub wave_id: u64,
    pub capital_id: u64,
    pub owner: String,
    pub opened_at: u64,
    pub ended_at: Option<u64>,
    pub outcome: Option<String>,
}

pub use idlecore_core::combat_event::{
    CE_BOMB, CE_MELEE, CE_MOB_FELL, CE_MOB_WIND, CE_PICKUP, CE_SHOVE, CE_PLAYER_DODGE, CE_PLAYER_HIT,
    CE_PLAYER_HURT, CE_SHOT, CE_SPLASH, 
};

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = combat_event,
    public,
    index(accessor = event_by_capital, btree(columns = [capital_id])),
    index(accessor = event_by_tick, btree(columns = [tick_at]))
)]
pub struct CombatEvent {
    #[primary_key]
    #[auto_inc]
    pub event_id: u64,
    pub capital_id: u64,
    pub wave_id: u64,
    pub tick_at: u64,
    pub kind: String,
    pub attacker_mob: u64,
    pub target_hex_id: u64,
    pub target_slot_x: i32,
    pub target_slot_y: i32,
    pub detail: String,
}
