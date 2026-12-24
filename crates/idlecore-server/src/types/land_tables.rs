#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = land_plot,
    public,
    index(accessor = land_by_owner, btree(columns = [owner])),
    index(accessor = land_by_hex, btree(columns = [hex_q, hex_r]))
)]
pub struct LandPlot {
    #[primary_key]
    pub hex_id: u64,
    pub hex_q: i32,
    pub hex_r: i32,
    pub owner: String,
    pub paid: u64,
    pub since: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = land_setup)]
pub struct LandSetup {
    #[primary_key]
    pub id: u8,
    pub done_at: u64,
    pub granted: u32,
}
