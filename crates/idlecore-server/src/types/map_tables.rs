#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = explored, index(accessor = explored_by_player, btree(columns = [player])))]
pub struct Explored {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub block_x: i32,
    pub block_y: i32,
    pub mask: u64,
}

#[derive(Clone, Debug, spacetimedb::SpacetimeType)]
pub struct ExploredBlock {
    pub block_x: i32,
    pub block_y: i32,
    pub mask: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = tidy_mark)]
pub struct TidyMark {
    #[primary_key]
    pub id: u8,
    pub next_hex: u64,
    pub laps: u32,
    pub tiles_checked: u64,
    pub tiles_cleared: u64,
    pub rows_removed: u64,
    pub tiles_different: u64,
}
