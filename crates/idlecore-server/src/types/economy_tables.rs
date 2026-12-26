#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = idle_gain, public)]
pub struct IdleGain {
    #[primary_key]
    pub player: String,
    pub pending_xp: u64,
    pub pending_gold: u64,
    pub last_calculated_at: u64,
    pub claimed_at: Option<u64>,
    #[default(0)]
    pub away_secs: u64,
    #[default(0)]
    pub cut_pct: u32,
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
#[spacetimedb::table(accessor = gear_listing, public, index(accessor = gear_listings_by_seller, btree(columns = [seller])))]
pub struct GearListing {
    #[primary_key]
    pub gear_id: u64,
    pub seller: String,
    pub price: u64,
    pub listed_at: u64,
    pub base: String,
    pub name: String,
    pub slot: u8,
    pub weapon_id: u8,
    pub rarity: u8,
    pub item_level: u32,
    pub dmg: u32,
    pub def: u32,
    pub hp: u32,
    pub crit_pct: u32,
    pub upgrade: u8,
}
