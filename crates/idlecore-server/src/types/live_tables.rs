#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_bridge)]
pub struct LiveBridge {
    #[primary_key]
    pub identity: String,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_speech, public)]
pub struct LiveSpeech {
    #[primary_key]
    #[auto_inc]
    pub say_id: u64,
    pub address: String,
    pub text: String,
    pub at_ms: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_duel, public)]
pub struct LiveDuel {
    #[primary_key]
    pub a: String,
    pub b: String,
    pub started_ms: u64,
    pub until_ms: u64,
    pub hits_a: u8,
    pub hits_b: u8,
    pub winner: String,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_rally, public)]
pub struct LiveRally {
    #[primary_key]
    pub id: u8,
    pub x: f64,
    pub y: f64,
    pub mob_id: u64,
    pub started_ms: u64,
    pub until_ms: u64,
    pub next_ms: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_goal, public)]
pub struct LiveGoal {
    #[primary_key]
    pub id: u8,
    pub kind: u8,
    pub progress: u32,
    pub target: u32,
    pub round: u32,
    pub reward_until_ms: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_score, public)]
pub struct LiveScore {
    #[primary_key]
    pub address: String,
    pub gifts: u64,
    pub online_secs: u64,
    pub since: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_stage, public)]
pub struct LiveStage {
    #[primary_key]
    pub platform: u8,
    pub host: String,
    pub on: bool,
    pub started_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_show, public)]
pub struct LiveShow {
    #[primary_key]
    pub id: u8,
    pub host: String,
    pub on: bool,
    pub started_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_viewer, public)]
pub struct LiveViewer {
    #[primary_key]
    pub address: String,
    pub nickname: String,
    pub order: u8,
    pub order_arg: String,
    pub order_until: u64,
    pub joined_at: u64,
    pub last_seen: u64,
    pub last_said_ms: u64,
    pub active: bool,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_feed, public)]
pub struct LiveFeed {
    #[primary_key]
    #[auto_inc]
    pub feed_id: u64,
    pub at: u64,
    pub nickname: String,
    pub text: String,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_aura, public)]
pub struct LiveAura {
    #[primary_key]
    pub address: String,
    pub kind: u8,
    pub until: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_event, public)]
pub struct LiveEvent {
    #[primary_key]
    #[auto_inc]
    pub event_id: u64,
    pub at: u64,
    pub kind: u8,
    pub nickname: String,
    pub address: String,
    pub amount: u32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = live_camera, public)]
pub struct LiveCamera {
    #[primary_key]
    #[auto_inc]
    pub seq: u64,
    pub address: String,
    pub at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = bot_mind, public)]
pub struct BotMind {
    #[primary_key]
    pub address: String,
    pub purpose: u8,
    pub target: u32,
    pub progress: u32,
    pub state: u8,
    pub since_ms: u64,
    pub social_ms: u64,
    pub done: u32,
    pub base_level: u32,
    pub heading: f64,
    pub mark_x: f64,
    pub mark_y: f64,
}
