#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = hero_name)]
pub struct HeroName {
    #[primary_key]
    pub player: String,
    #[unique]
    pub key: String,
    pub shown: String,
    pub changed_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = viewer)]
pub struct Viewer {
    #[primary_key]
    pub identity: spacetimedb::Identity,
    pub player: String,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = chat_line, index(accessor = lines_to, btree(columns = [to])))]
pub struct ChatLine {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub to: String,
    pub from: String,
    pub name: String,
    pub channel: u8,
    pub text: String,
    pub at_ms: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = chat_pace)]
pub struct ChatPace {
    #[primary_key]
    pub player: String,
    pub window: u64,
    pub count: u32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = news_pace)]
pub struct NewsPace {
    #[primary_key]
    pub key: String,
    pub at: u64,
    pub count: u32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = friend_tie, index(accessor = ties_of, btree(columns = [owner])))]
pub struct FriendTie {
    #[primary_key]
    pub key: String,
    pub owner: String,
    pub other: String,
    pub state: u8,
    pub since: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = muted, index(accessor = muted_by, btree(columns = [owner])))]
pub struct Muted {
    #[primary_key]
    pub key: String,
    pub owner: String,
    pub other: String,
}

#[derive(Clone, Debug, spacetimedb::SpacetimeType)]
pub struct FriendCard {
    pub player: String,
    pub name: String,
    pub state: u8,
    pub online: bool,
}

#[derive(Clone, Debug, spacetimedb::SpacetimeType)]
pub struct MutedCard {
    pub player: String,
    pub name: String,
}

#[derive(Clone, Debug, spacetimedb::SpacetimeType)]
pub struct NameCard {
    pub shown: String,
    pub changed_at: u64,
}
