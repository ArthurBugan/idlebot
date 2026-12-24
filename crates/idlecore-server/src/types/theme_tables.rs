#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = corruption, public)]
pub struct Corruption {
    #[primary_key]
    pub key: u64,
    pub area_q: i32,
    pub area_r: i32,
    pub level: u32,
    pub updated_at: u64,
    pub boss_mob: u64,
    pub boss_at: u64,
    pub cleansed_until: u64,
    pub cleansed_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = corruption_spot,
    public,
    index(accessor = spots_by_area, btree(columns = [area])),
    index(accessor = spot_by_hex, btree(columns = [hex_q, hex_r]))
)]
pub struct CorruptionSpot {
    #[primary_key]
    #[auto_inc]
    pub spot_id: u64,
    pub area: u64,
    pub x: f64,
    pub y: f64,
    pub hex_q: i32,
    pub hex_r: i32,
    pub guards: u32,
    pub born_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = purifier, index(accessor = purifiers_by_area, btree(columns = [area])))]
pub struct Purifier {
    #[primary_key]
    pub key: String,
    pub area: u64,
    pub player: String,
    pub points: u32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = blessing, public)]
pub struct Blessing {
    #[primary_key]
    pub player: String,
    pub until: u64,
    pub prayed_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = star_chart, public)]
pub struct StarChart {
    #[primary_key]
    pub player: String,
    pub nodes: Vec<u8>,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = village_work, public)]
pub struct VillageWork {
    #[primary_key]
    pub key: u32,
    pub village: u8,
    pub work: u8,
    pub stage: u8,
    pub given: Vec<u64>,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = work_donor, public, index(accessor = donors_by_village, btree(columns = [village])))]
pub struct WorkDonor {
    #[primary_key]
    pub key: String,
    pub village: u8,
    pub player: String,
    pub points: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = depth_run, public)]
pub struct DepthRun {
    #[primary_key]
    #[auto_inc]
    pub run_id: u64,
    pub place: i32,
    pub floor: u32,
    pub left: u32,
    pub cleared: bool,
    pub floor_at: u64,
    pub fallen: Vec<String>,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = depth_diver, public, index(accessor = divers_by_run, btree(columns = [run_id])))]
pub struct DepthDiver {
    #[primary_key]
    pub player: String,
    pub run_id: u64,
    pub return_x: f64,
    pub return_y: f64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = depth_best, public)]
pub struct DepthBest {
    #[primary_key]
    pub player: String,
    pub best: u32,
    pub checkpoint: u32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = depth_record, public)]
pub struct DepthRecord {
    #[primary_key]
    pub player: String,
    pub week: u64,
    pub floor: u32,
    pub reached_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = auth_key, public)]
pub struct AuthKey {
    #[primary_key]
    pub id: u8,
    pub public_key: String,
    pub url: String,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = steam_account)]
pub struct SteamAccount {
    #[primary_key]
    pub steam_id: u64,
    #[unique]
    pub address: String,
    pub linked_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = steam_session)]
pub struct SteamSession {
    #[primary_key]
    pub identity: String,
    pub steam_id: u64,
    pub until: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = presence)]
pub struct Presence {
    #[primary_key]
    pub player: String,
    pub connection: String,
    pub leave_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = talent_pick, public)]
pub struct TalentPick {
    #[primary_key]
    pub player: String,
    pub picks: Vec<u8>,
    pub saved_ms: u64,
    pub charged: bool,
    #[default(0)]
    pub board: u8,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = player_meal, public)]
pub struct PlayerMeal {
    #[primary_key]
    pub player: String,
    pub food: String,
    #[index(btree)]
    pub until: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = hero_fire, public)]
pub struct HeroFire {
    #[primary_key]
    #[auto_inc]
    pub fire_id: u64,
    pub owner: String,
    pub x: f64,
    pub y: f64,
    pub radius: f32,
    pub dmg: u32,
    pub mob_id: u64,
    pub born_ms: u64,
    pub until_ms: u64,
}
