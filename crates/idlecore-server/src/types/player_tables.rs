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
    #[default(0)]
    pub empowered_until_ms: u64,
    #[default(0.0)]
    pub strike_angle: f32,
    #[default(false)]
    pub hero_set: bool,
    #[default(0)]
    pub xp_curve: u8,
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
    #[default(0)]
    pub ready_at_ms: u64,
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
