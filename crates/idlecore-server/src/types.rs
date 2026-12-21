use spacetimedb::ReducerContext;
use spacetimedb::ScheduleAt;

pub fn now_secs(ctx: &ReducerContext) -> u64 {
    ctx.timestamp.to_micros_since_unix_epoch() as u64 / 1_000_000
}

pub fn now_ms(ctx: &ReducerContext) -> u64 {
    ctx.timestamp.to_micros_since_unix_epoch() as u64 / 1_000
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = player, public)]
pub struct Player {
    #[primary_key]
    pub address: String,
    #[index(btree)]
    pub identity: String,
    #[index(btree)]
    pub status: String,
    pub display_name: Option<String>,
    pub avatar: String,
    pub bio: Option<String>,

    pub level: u32,
    pub total_xp: u64,
    pub gold: u64,
    pub usdt: u64,
    pub eco_points: u32,
    pub lifetime_gold_earned: u64,
    pub lifetime_gold_spent: u64,

    pub position_x: f64,
    pub position_y: f64,
    pub hex_q: i32,
    pub hex_r: i32,
    pub hex_id: u64,
    pub vehicle: String,
    pub cosmetics: String,
    pub templates: String,

    pub last_login: u64,
    pub last_seen: u64,
    pub last_action_at: u64,
    pub last_spend: u64,
    pub created_at: u64,

    pub rapid_login_count: u32,
    pub idle_gains_blocked_until: u64,

    pub total_play_time: u64,
    pub plants_planted: u64,
    pub plants_harvested: u64,
    pub pollution_cleaned: u64,
    pub templates_published: u64,
    pub templates_purchased: u64,

    #[default(0)]
    pub player_hp: u32,
    #[default(0)]
    pub weapon: u8,
    #[default(0)]
    pub weapons_owned: u16,
    #[default(0)]
    pub attack_cd_until: u64,
    #[default(0)]
    pub dash_cd_until: u64,
    #[default(0)]
    pub dash_until: u64,
    #[default(0)]
    pub hostile_until: u64,
    #[default(0)]
    pub death_until: u64,
    #[default(0)]
    pub grace_until: u64,
    #[default(0)]
    pub move_lock_until_ms: u64,
    #[default(0)]
    pub dodge_until_ms: u64,
    #[default(0)]
    pub attack_cd_until_ms: u64,
    #[default(0)]
    pub combo_step: u8,
    #[default(0)]
    pub combo_until_ms: u64,
    #[default(0)]
    pub special_cd_until_ms: u64,
    #[default(0)]
    pub dodge_cd_until_ms: u64,
    #[default(0)]
    pub gear_dmg: u32,
    #[default(0)]
    pub gear_def: u32,
    #[default(0)]
    pub gear_hp: u32,
    #[default(0)]
    pub gear_crit: u32,
    #[default(0)]
    pub armor_look: u32,
    #[default(0)]
    pub rested_until: u64,
    #[default(0)]
    pub poisoned_until: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = hex_tile, public)]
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

#[derive(Debug, Clone, PartialEq)]
pub struct Plant {
    pub plant_type: String,
    pub planted_at: u64,
    pub growth_time: u64,
}

impl Plant {
    pub fn growth_seconds(pt: &str) -> u64 {
        match pt {
            "Wheat" => 3_600,
            "Corn" => 5_400,
            "Sunflower" => 7_200,
            "Tree" => 21_600,
            "RareHerb" => 43_200,
            other => idlecore_core::farming::crop(other).map_or(3_600, |c| c.growth_secs),
        }
    }

    pub fn planting_cost(pt: &str) -> u64 {
        match pt {
            "Wheat" => 10,
            "Corn" => 15,
            "Sunflower" => 20,
            "Tree" => 50,
            "RareHerb" => 100,
            _ => 10,
        }
    }

    pub fn valid_type(pt: &str) -> bool {
        matches!(
            pt,
            "Wheat" | "Corn" | "Sunflower" | "Tree" | "RareHerb"
        ) || idlecore_core::farming::crop(pt).is_some()
    }

    pub fn is_mature(&self, now: u64) -> bool {
        now >= self.planted_at + self.growth_time
    }

    pub fn time_remaining(&self, now: u64) -> u64 {
        self.planted_at.saturating_add(self.growth_time).saturating_sub(now)
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"plant_type\":\"{}\",\"planted_at\":{},\"growth_time\":{}}}",
            self.plant_type, self.planted_at, self.growth_time
        )
    }

    pub fn from_json(s: &str) -> Option<Self> {
        let v: serde_json::Value = serde_json::from_str(s).ok()?;
        let plant_type = v.get("plant_type")?.as_str()?.to_string();
        let planted_at = v.get("planted_at")?.as_u64()?;
        let growth_time = v
            .get("growth_time")
            .and_then(|g| g.as_u64())
            .unwrap_or_else(|| Self::growth_seconds(&plant_type));
        Some(Self {
            plant_type,
            planted_at,
            growth_time,
        })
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
    accessor = player_vehicle,
    public,
    index(accessor = vehicle_by_player, btree(columns = [player]))
)]
pub struct VehicleOwned {
    #[primary_key]
    #[auto_inc]
    pub vehicle_id: u32,
    pub player: String,
    pub vehicle_type: String,
    pub purchased_at: u64,
    pub equipped: bool,
    pub durability: u32,
    pub last_maintenance_day: u32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = player_cosmetic,
    public,
    index(accessor = cosmetic_by_player, btree(columns = [player]))
)]
pub struct CosmeticOwned {
    #[primary_key]
    #[auto_inc]
    pub cosmetic_id: u32,
    pub player: String,
    pub category: String,
    pub tier: String,
    pub purchased_at: u64,
    pub equipped: bool,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = voice_channel, public)]
pub struct VoiceChannel {
    #[primary_key]
    pub hex_id: u64,
    pub players: String,
    pub created_at: u64,
    pub last_activity: u64,
    pub is_active: bool,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = market_listing,
    public,
    index(accessor = listing_by_seller, btree(columns = [seller]))
)]
pub struct MarketListing {
    #[primary_key]
    #[auto_inc]
    pub listing_id: u64,
    pub seller: String,
    pub title: String,
    pub description: String,
    pub github_url: String,
    pub price_usdt: u64,
    pub category: String,
    pub published_at: u64,
    pub expires_at: u64,
    pub is_sold: bool,
    pub buyer: Option<String>,
    pub escrow_until: u64,
    pub disputed: bool,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = idle_gain, public)]
pub struct IdleGain {
    #[primary_key]
    pub player: String,
    pub pending_xp: u64,
    pub pending_gold: u64,
    pub last_calculated_at: u64,
    pub claimed_at: Option<u64>,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = transaction, public)]
pub struct Transaction {
    #[primary_key]
    #[auto_inc]
    pub tx_id: u64,
    pub player: String,
    pub timestamp: u64,
    pub action: String,
    pub gold_change: i64,
    pub xp_change: i64,
    pub eco_points_change: i64,
    pub balance_after: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = scheduled_log, public)]
pub struct ScheduledLog {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub function_name: String,
    pub timestamp: u64,
    pub detail: String,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = eco_transaction,
    public,
    index(accessor = eco_tx_by_player, btree(columns = [player]))
)]
pub struct EcoTransaction {
    #[primary_key]
    #[auto_inc]
    pub tx_id: u64,
    pub player: String,
    pub hex_id: u64,
    pub action: String,
    pub points_earned: i64,
    pub rating_before: i32,
    pub rating_after: i32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(idle_gains_tick), public, accessor = scheduled_idle_gains)]
pub struct ScheduledIdleGains {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(plant_growth_tick), public, accessor = scheduled_plant_growth)]
pub struct ScheduledPlantGrowth {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(voice_cleanup_tick), public, accessor = scheduled_voice_cleanup)]
pub struct ScheduledVoiceCleanup {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(combat_cleanup_tick), public, accessor = scheduled_combat_cleanup)]
pub struct ScheduledCombatCleanup {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(market_cleanup_tick), public, accessor = scheduled_market_cleanup)]
pub struct ScheduledMarketCleanup {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(eco_maintenance_tick), public, accessor = scheduled_eco_maintenance)]
pub struct ScheduledEcoMaintenance {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(mob_tick), public, accessor = scheduled_mob_tick)]
pub struct ScheduledMobTick {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(combat_tick), public, accessor = scheduled_combat_tick)]
pub struct ScheduledCombatTick {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(raid_tick), public, accessor = scheduled_raid_tick)]
pub struct ScheduledRaidTick {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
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

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = player_item,
    public,
    index(accessor = items_by_player, btree(columns = [player]))
)]
pub struct PlayerItem {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub item: String,
    pub count: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = bot, public)]
pub struct Bot {
    #[primary_key]
    pub address: String,
    pub home_x: f64,
    pub home_y: f64,
    pub goal_x: f64,
    pub goal_y: f64,
    pub task: u8,
    pub target_id: u64,
    pub next_think_ms: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = item_known,
    public,
    index(accessor = known_by_player, btree(columns = [player]))
)]
pub struct ItemKnown {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub item: String,
}

pub fn hex_qr(hex_id: u64) -> (i32, i32) {
    let c = idlecore_core::grid::TileCoord::from_id(hex_id);
    (c.x, c.y)
}

pub fn gear_weapon_ids(ctx: &spacetimedb::ReducerContext, owner: &str) -> Vec<u8> {
    ctx.db
        .gear()
        .gear_by_owner()
        .filter(owner)
        .filter(|g| g.slot == idlecore_core::action_combat::SLOT_WEAPON)
        .map(|g| g.weapon_id)
        .collect()
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = party_member,
    public,
    index(accessor = members_by_party, btree(columns = [party_id]))
)]
pub struct PartyMember {
    #[primary_key]
    pub player: String,
    pub party_id: u64,
    pub joined_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = party_invitation, public)]
pub struct PartyInvite {
    #[primary_key]
    pub key: String,
    pub from: String,
    pub to: String,
    pub sent_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = profession_xp,
    public,
    index(accessor = professions_by_player, btree(columns = [player]))
)]
pub struct ProfessionXp {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub prof: u8,
    pub xp: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = world_boss, public)]
pub struct WorldBoss {
    #[primary_key]
    pub mob_id: u64,
    pub name: String,
    pub level: u32,
    pub x: f64,
    pub y: f64,
    pub spawned_at: u64,
    pub expires_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = boss_hit,
    public,
    index(accessor = hits_by_boss, btree(columns = [mob_id]))
)]
pub struct BossHit {
    #[primary_key]
    pub key: String,
    pub mob_id: u64,
    pub player: String,
    pub dmg: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = boss_clock)]
pub struct BossClock {
    #[primary_key]
    pub id: u8,
    pub next_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = scroll_listing,
    public,
    index(accessor = listings_by_seller, btree(columns = [seller]))
)]
pub struct ScrollListing {
    #[primary_key]
    #[auto_inc]
    pub listing_id: u64,
    pub seller: String,
    pub item: String,
    pub price: u64,
    pub listed_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = mob_blast, public)]
pub struct MobBlast {
    #[primary_key]
    #[auto_inc]
    pub blast_id: u64,
    pub x: f64,
    pub y: f64,
    pub radius: f32,
    pub dmg: u32,
    pub mob_level: u32,
    pub kind: String,
    pub detonate_at_ms: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = respawn_point, public)]
pub struct RespawnPoint {
    #[primary_key]
    pub player: String,
    pub hex_q: i32,
    pub hex_r: i32,
    pub set_at: u64,
    #[default(0)]
    pub campfire_id: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = recipe_known,
    public,
    index(accessor = recipes_by_player, btree(columns = [player]))
)]
pub struct RecipeKnown {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub recipe: String,
    pub learned_at: u64,
}

#[spacetimedb::table(accessor = fishing_cast, public)]
pub struct FishingCast {
    #[primary_key]
    pub address: String,
    pub x: f64,
    pub y: f64,
    pub cast_at_ms: u64,
    pub bite_at_ms: u64,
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
#[spacetimedb::table(accessor = deco_hex)]
pub struct DecoHex {
    #[primary_key]
    pub hex_id: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = object_removed,
    public,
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
}

#[inline]
pub fn mob_is_active(m: &Mob, now: u64) -> bool {
    m.spawn_at_secs <= now
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = gear,
    public,
    index(accessor = gear_by_owner, btree(columns = [owner]))
)]
pub struct Gear {
    #[primary_key]
    #[auto_inc]
    pub gear_id: u64,
    pub owner: String,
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
    pub equipped: bool,
    pub found_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = gear_upgrade,
    public,
    index(accessor = upgrade_by_owner, btree(columns = [owner]))
)]
pub struct GearUpgrade {
    #[primary_key]
    pub gear_id: u64,
    pub owner: String,
    pub level: u8,
    pub progress: u32,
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

pub const CE_SHOT: &str = "shot";
pub const CE_MELEE: &str = "melee";
pub const CE_BOMB: &str = "bomb";
pub const CE_SPLASH: &str = "splash";
pub const CE_STRUCT_FELL: &str = "struct_fell";
pub const CE_CAPITAL_HIT: &str = "capital_hit";
pub const CE_TRAP: &str = "trap";
pub const CE_PLAYER_HIT: &str = "player_hit";
pub const CE_PLAYER_HURT: &str = "player_hurt";
pub const CE_MOB_FELL: &str = "mob_fell";
pub const CE_MOB_WIND: &str = "mob_wind";
pub const CE_PLAYER_DODGE: &str = "player_dodge";
pub const CE_PICKUP: &str = "pickup";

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

pub const MAX_PLAYERS_PER_HEX: usize = 8;
pub const RESPAWN_MIN_SECS: u64 = 10 * 60;
pub const RESPAWN_MAX_SECS: u64 = 60 * 60;
pub const HEX_LOCK_TIMEOUT_SECS: u64 = 2;
pub const HARVEST_CONFLICT_COOLDOWN: u64 = 3;
pub const ACTION_COOLDOWN_SECS: u64 = 1;
pub const VEHICLE_MAINTENANCE_PER_HOUR: u64 = 5;
pub const HARVEST_GOLD_REWARD: u64 = 15;
pub const HARVEST_XP_REWARD: u64 = 10;
pub const CLEAN_COST: u64 = 20;
pub const CLEAN_GOLD_REWARD: u64 = 20;
pub const CLEAN_XP_REWARD: u64 = 15;
pub const ECO_FOR_CLEAN: i64 = 10;
pub const ECO_FOR_PLANT_TREE: i64 = 5;
pub const ECO_FOR_HARVEST_TREE: i64 = 2;
pub const RATING_FOR_CLEAN: i32 = 10;
pub const RATING_FOR_PLANT: i32 = 5;
pub const RATING_FOR_HARVEST: i32 = 2;
pub const POLLUTION_RESPAWN_SECS: u64 = 48 * 3600;
pub const LISTING_PUBLISH_COST: u64 = 50;
pub const LISTING_RENEWAL_COST: u64 = 10;
pub const LISTING_DURATION_SECS: u64 = 30 * 24 * 3600;
pub const LISTING_RENEWAL_PERIOD: u64 = 7 * 24 * 3600;
pub const LISTING_GRACE_SECS: u64 = 24 * 3600;
pub const PLATFORM_FEE_PERMILLE: u64 = 50;
pub const ESCROW_SECS: u64 = 48 * 3600;
pub const DISPUTE_REFUND_PENALTY_PERMILLE: u64 = 20;
pub const RAPID_LOGIN_BAN_SECS: u64 = 90 * 24 * 3600;
pub const RAPID_LOGIN_WINDOW_SECS: u64 = 300;
pub const IDLE_DECAY_GRACE_SECS: u64 = 7 * 24 * 3600;
pub const STARTING_GOLD: u64 = 100;

pub const TELEPORT_BASE_COST: u64 = 100;
pub const TELEPORT_COOLDOWN_SECS: u64 = 60;

pub const MAX_OBJECTS_PER_HEX: u8 = 6;
pub const OBJ_GRASS: &str = "Grass";
pub const OBJ_ROCK: &str = "Rock";
pub const OBJ_TREE: &str = "Tree";
pub const OBJ_LOG: &str = "Log";
pub const OBJ_CRAFT_BENCH: &str = "CraftBench";
pub const ITEM_SEED: &str = "Seed";
pub const ITEM_WOOD: &str = "Wood";
pub const ITEM_STONE: &str = "Stone";
pub const ITEM_GRASS: &str = "Grass";
pub const ITEM_LOG: &str = "Log";
pub const ITEM_PICKAXE: &str = "Pickaxe";
pub const ITEM_AXE: &str = "Axe";
pub const ITEM_SHOVEL: &str = "Shovel";
pub const ITEM_HOE: &str = "Hoe";
pub const ITEM_WATERING_CAN: &str = "WateringCan";
pub const ITEM_WORKBENCH: &str = "Workbench";
pub const GRASS_PER_TUFT: u64 = 2;
pub const STONE_PER_ROCK: u64 = 2;
pub const SEEDS_PER_GRASS: u64 = 2;
pub const WOOD_PER_TREE: u64 = 3;
pub const SEEDS_PER_TREE: u64 = 2;
pub const TREE_GROWTH_SECS: u64 = 600;
pub const GRASS_GROWTH_SECS: u64 = 75;
pub const BENCH_LOG_COST: u64 = 4;
pub const CRAFT_XP: u64 = 3;
pub const GATHER_XP: u64 = 2;
pub const HARVEST_TREE_XP: u64 = 5;

pub use idlecore_core::defense_config::{
    ITEM_ARROW_TOWER, ITEM_BALLISTA, ITEM_BONE, ITEM_BONE_BARRICADE, ITEM_CAPITAL_CORE,
    ITEM_METAL_PART,
};

pub fn tile_id_of(q: i32, r: i32) -> u64 {
    ((q as u64) << 32) | (r as u32 as u64)
}

pub fn hex_coords_of(hex_id: u64) -> (i32, i32) {
    let c = idlecore_core::grid::TileCoord::from_id(hex_id);
    (c.x, c.y)
}

pub fn tile_distance(q1: i32, r1: i32, q2: i32, r2: i32) -> i32 {
    let dq = (q1 - q2).abs();
    let dr = (r1 - r2).abs();
    dq.max(dr)
}

pub fn tile_center(q: i32, r: i32) -> (f64, f64) {
    idlecore_core::grid::tile_center_global(q, r)
}

use spacetimedb::reducer;

#[reducer]
pub fn idle_gains_tick(ctx: &ReducerContext, _row: ScheduledIdleGains) {
    crate::scheduler::idle_gains_tick_body(ctx);
}

#[reducer]
pub fn plant_growth_tick(ctx: &ReducerContext, _row: ScheduledPlantGrowth) {
    crate::scheduler::plant_growth_tick_body(ctx);
}

#[reducer]
pub fn combat_cleanup_tick(ctx: &ReducerContext, _row: ScheduledCombatCleanup) {
    crate::scheduler::combat_cleanup_tick_body(ctx);
}

#[reducer]
pub fn voice_cleanup_tick(ctx: &ReducerContext, _row: ScheduledVoiceCleanup) {
    crate::scheduler::voice_cleanup_tick_body(ctx);
}

#[reducer]
pub fn market_cleanup_tick(ctx: &ReducerContext, _row: ScheduledMarketCleanup) {
    crate::scheduler::market_cleanup_tick_body(ctx);
}

#[reducer]
pub fn eco_maintenance_tick(ctx: &ReducerContext, _row: ScheduledEcoMaintenance) {
    crate::scheduler::eco_maintenance_tick_body(ctx);
}

#[reducer]
pub fn mob_tick(ctx: &ReducerContext, _row: ScheduledMobTick) {
    crate::scheduler::mob_tick_body(ctx);
}

#[reducer]
pub fn raid_tick(ctx: &ReducerContext, _row: ScheduledRaidTick) {
    crate::scheduler::raid_tick_body(ctx);
}

#[reducer]
pub fn combat_tick(ctx: &ReducerContext, _row: ScheduledCombatTick) {
    crate::scheduler::combat_tick_body(ctx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plant_json_round_trip() {
        let p = Plant {
            plant_type: "Wheat".into(),
            planted_at: 1234,
            growth_time: 3600,
        };
        let s = p.to_json();
        let back = Plant::from_json(&s).expect("parse own output");
        assert_eq!(back.plant_type, "Wheat");
        assert_eq!(back.planted_at, 1234);
        assert_eq!(back.growth_time, 3600);
    }

    #[test]
    fn plant_json_tolerates_legacy_missing_growth_time() {
        let s = r#"{"plant_type":"Tree","planted_at":42}"#;
        let p = Plant::from_json(s).expect("tolerant parse");
        assert_eq!(p.plant_type, "Tree");
        assert_eq!(p.growth_time, Plant::growth_seconds("Tree"));
    }

    #[test]
    fn plant_json_rejects_garbage() {
        assert!(Plant::from_json("not json").is_none());
        assert!(Plant::from_json(r#"{"planted_at":1}"#).is_none());
    }

    #[test]
    fn plant_maturity_window() {
        let p = Plant {
            plant_type: "Wheat".into(),
            planted_at: 1000,
            growth_time: 3600,
        };
        assert!(!p.is_mature(3000), "not yet grown");
        assert!(p.is_mature(1000 + 3600), "fully grown");
        assert!(p.is_mature(9000), "overgrown stays mature");
        assert_eq!(p.time_remaining(1000), 3600);
    }
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = weapon_mastery,
    public,
    index(accessor = mastery_by_player, btree(columns = [player]))
)]
pub struct WeaponMastery {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub weapon_type: u8,
    pub xp: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = player_stamina, public)]
pub struct PlayerStamina {
    #[primary_key]
    pub player: String,
    pub stamina: f32,
    pub updated_ms: u64,
    pub exhausted: bool,
    pub vigor_xp: u64,
    pub moved_ms: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = skill_loadout, public)]
pub struct SkillLoadout {
    #[primary_key]
    pub player: String,
    pub q: String,
    pub e: String,
    pub r: String,
    pub q_ready_ms: u64,
    pub e_ready_ms: u64,
    pub r_ready_ms: u64,
}
