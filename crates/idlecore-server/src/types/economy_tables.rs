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
    #[default(0)]
    pub away_secs: u64,
    #[default(0)]
    pub cut_pct: u32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = transaction)]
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
#[spacetimedb::table(accessor = scheduled_log)]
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
