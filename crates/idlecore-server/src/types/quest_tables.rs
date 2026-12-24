#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = quest_line, public)]
pub struct QuestLine {
    #[primary_key]
    pub player: String,
    pub chapter: u8,
    pub counts: Vec<u32>,
    pub started_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = quest_daily, public)]
pub struct QuestDaily {
    #[primary_key]
    pub player: String,
    pub day: u32,
    pub level: u32,
    pub tasks: Vec<u8>,
    pub counts: Vec<u32>,
    pub claimed: Vec<bool>,
    pub rerolled: bool,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = collection_tally, public, index(accessor = tally_by_player, btree(columns = [player])))]
pub struct CollectionTally {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub entry: String,
    pub count: u64,
    pub elites: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = collection_perk, public, index(accessor = perks_by_player, btree(columns = [player])))]
pub struct CollectionPerk {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub set_id: String,
    pub claimed_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = tale_line, public)]
pub struct TaleLine {
    #[primary_key]
    pub player: String,
    pub step: u32,
    pub count: u32,
    pub accepted: bool,
    pub since: u64,
    #[default(0)]
    pub plot: u8,
}
