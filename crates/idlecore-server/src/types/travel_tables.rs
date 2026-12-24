#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = village_log, public)]
pub struct VillageLog {
    #[primary_key]
    pub player: String,
    pub open: Vec<u8>,
    pub last: u8,
    pub sailing_to: u8,
    pub updated_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = travel_glow, public)]
pub struct TravelGlow {
    #[primary_key]
    #[auto_inc]
    pub glow_id: u64,
    pub x: f64,
    pub y: f64,
    pub until: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = test_mode)]
pub struct TestMode {
    #[primary_key]
    pub id: u8,
}
