#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = hex_tile, public, index(accessor = tile_by_id, btree(columns = [hex_id, hex_q])))]
pub struct HexTile {
    #[primary_key]
    pub hex_id: u64,
    pub hex_q: i32,
    pub hex_r: i32,
    pub terrain: String,
    pub elevation: f32,
    pub eco_rating: i32,
    pub is_polluted: bool,
    pub plant: Option<String>,
    pub planted_by: Option<String>,
    pub plots: Option<String>,
    pub cleaned_at: Option<u64>,
    pub last_interaction: u64,
}

pub fn old_planting_cost(json: &str) -> u64 {
    let kind = serde_json::from_str::<serde_json::Value>(json).ok().and_then(|v| v.get("plant_type")?.as_str().map(str::to_string));
    match kind.as_deref() {
        Some("Corn") => 15,
        Some("Sunflower") => 20,
        Some("Tree") => 50,
        Some("RareHerb") => 100,
        _ => 10,
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlotState {
    pub tilled: bool,
    pub kind: Option<String>,
    pub planted_at: u64,
    pub watered_at: Option<u64>,
    pub growth_time: u64,
    pub planted_by: Option<String>,
}

impl PlotState {
    pub fn key(slot_x: i32, slot_y: i32) -> String {
        format!("{slot_x}:{slot_y}")
    }
    pub fn mature_at(&self, watered_at: u64) -> u64 {
        watered_at.saturating_add(self.growth_time.max(1))
    }
    pub fn fallow(now: u64) -> Self {
        PlotState { tilled: true, kind: None, planted_at: now, watered_at: None, growth_time: 0, planted_by: None }
    }
    pub fn reclaimed(&self, last_interaction: u64, now: u64) -> bool {
        let since = match (&self.kind, self.watered_at) {
            (Some(_), Some(w)) => self.mature_at(w),
            _ if self.planted_at > 1 => self.planted_at,
            _ => last_interaction,
        };
        idlecore_core::farming::reclaimed(self.kind.is_some(), since, now)
    }
}

pub fn plot_map_to_json(plots: &std::collections::HashMap<String, PlotState>) -> Option<String> {
    if plots.is_empty() {
        return None;
    }
    serde_json::to_string(plots).ok()
}

pub fn plot_map_from_json(s: &str) -> std::collections::HashMap<String, PlotState> {
    if s.trim().is_empty() {
        return std::collections::HashMap::new();
    }
    serde_json::from_str(s).unwrap_or_default()
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = world_object,
    public,
    index(accessor = object_by_hex, btree(columns = [hex_id]))
)]
pub struct WorldObject {
    #[primary_key]
    #[auto_inc]
    pub object_id: u64,
    pub hex_id: u64,
    pub slot: u8,
    pub kind: String,
    pub offset_x: f32,
    pub offset_y: f32,
    pub mature_at: u64,
    pub planted_by: Option<String>,
    #[default(0)]
    pub hits: u8,
    #[default(0)]
    pub hex_q: i32,
    #[default(0)]
    pub hex_r: i32,
}

#[spacetimedb::table(accessor = fishing_cast, public)]
pub struct FishingCast {
    #[primary_key]
    pub address: String,
    pub x: f64,
    pub y: f64,
    pub cast_at_ms: u64,
    pub bite_at_ms: u64,
    #[default(false)]
    pub baited: bool,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = house_block,
    public,
    index(accessor = house_block_by_owner, btree(columns = [owner])),
    index(accessor = house_block_by_hex, btree(columns = [hex_q, hex_r]))
)]
pub struct HouseBlock {
    #[primary_key]
    pub key: u64,
    pub slot_x: i32,
    pub slot_y: i32,
    pub layer: u8,
    pub kind: String,
    pub owner: String,
    pub hex_q: i32,
    pub hex_r: i32,
    pub placed_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = site_state, public)]
pub struct SiteState {
    #[primary_key]
    pub key: u64,
    pub cleared_until: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = site_boss, public)]
pub struct SiteBoss {
    #[primary_key]
    pub mob_id: u64,
    pub name: String,
    pub level: u32,
    pub x: f64,
    pub y: f64,
    pub hex_q: i32,
    pub hex_r: i32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = site_visit, public, index(accessor = visits_by_player, btree(columns = [player])))]
pub struct SiteVisit {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub cell_x: i32,
    pub cell_y: i32,
    pub kind: String,
    pub found_at: u64,
    pub opened_at: u64,
    #[default(0)]
    pub cleared_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = player_home, public)]
pub struct PlayerHome {
    #[primary_key]
    pub player: String,
    pub slot_x: i32,
    pub slot_y: i32,
    pub tier: u8,
    pub rested_until: u64,
    pub bound: bool,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = scenery_stump, public)]
pub struct SceneryStump {
    #[primary_key]
    pub key: u64,
    pub slot_x: i32,
    pub slot_y: i32,
    pub hits: u8,
    pub regrow_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = ground_deco,
    public,
    index(accessor = deco_by_hex, btree(columns = [hex_id]))
)]
pub struct GroundDeco {
    #[primary_key]
    #[auto_inc]
    pub deco_id: u64,
    pub hex_id: u64,
    pub kind: String,
    pub slot_x: i32,
    pub slot_y: i32,
    pub offset_x: f32,
    pub offset_y: f32,
    #[default(0)]
    pub hex_q: i32,
    #[default(0)]
    pub hex_r: i32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = deco_hex, index(accessor = rolled_by_id, btree(columns = [hex_id, regrown])))]
pub struct DecoHex {
    #[primary_key]
    pub hex_id: u64,
    #[default(false)]
    pub regrown: bool,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = object_removed,
    index(accessor = removed_by_hex, btree(columns = [hex_id]))
)]
pub struct ObjectRemoved {
    #[primary_key]
    pub key: String,
    pub hex_id: u64,
    pub slot: u8,
    pub respawn_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = ground_item, public)]
pub struct GroundItem {
    #[primary_key]
    #[auto_inc]
    pub drop_id: u64,
    pub position_x: f64,
    pub position_y: f64,
    pub kind: String,
    pub qty: u32,
    pub slot: u8,
    pub weapon_id: u8,
    pub base: String,
    pub name: String,
    pub rarity: u8,
    pub item_level: u32,
    pub dmg: u32,
    pub def: u32,
    pub hp: u32,
    pub crit_pct: u32,
    pub owner_lock: String,
    pub lock_until: u64,
    pub dropped_at: u64,
    pub expires_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = deco_regrow, index(accessor = regrow_by_time, btree(columns = [back_at])))]
pub struct DecoRegrow {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub back_at: u64,
    pub hex_id: u64,
    pub kind: String,
    pub slot_x: i32,
    pub slot_y: i32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub hex_q: i32,
    pub hex_r: i32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = dig_log, public, index(accessor = digs_by_player, btree(columns = [player])))]
pub struct DigLog {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub cell_x: i32,
    pub cell_y: i32,
    pub epoch: u64,
}
