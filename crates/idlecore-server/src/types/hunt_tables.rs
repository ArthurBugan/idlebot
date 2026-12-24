#[derive(Clone, Debug, PartialEq, spacetimedb::SpacetimeType)]
pub struct MobThreat {
    pub who: String,
    pub hits: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
#[spacetimedb::table(accessor = mob_brain, index(accessor = brain_by_owner, btree(columns = [owner_mob])))]
pub struct MobBrain {
    #[primary_key]
    pub mob_id: u64,
    pub owner_mob: u64,
    pub home_x: f64,
    pub home_y: f64,
    pub seen_x: f64,
    pub seen_y: f64,
    pub lost_ms: u64,
    pub state_ms: u64,
    pub rest_until_ms: u64,
    pub calm_until_ms: u64,
    pub walled_ms: u64,
    pub fled: bool,
    pub threats: Vec<MobThreat>,
    pub route: Vec<i32>,
    pub route_x: i32,
    pub route_y: i32,
    pub route_ms: u64,
    pub route_ok: bool,
    pub phase: u8,
    pub step: u32,
    pub chain_left: u8,
    pub retarget_ms: u64,
    pub empty_ms: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = mob_hazard, public)]
pub struct MobHazard {
    #[primary_key]
    #[auto_inc]
    pub hazard_id: u64,
    pub x: f64,
    pub y: f64,
    pub radius: f32,
    pub dmg: u32,
    pub mob_level: u32,
    pub kind: String,
    pub owner_mob: u64,
    pub born_ms: u64,
    pub until_ms: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = resting_ground)]
pub struct RestingGround {
    #[primary_key]
    #[auto_inc]
    pub rest_id: u64,
    pub x: f64,
    pub y: f64,
    pub until: u64,
}
