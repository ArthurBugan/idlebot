#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = bot)]
pub struct Bot {
    #[primary_key]
    pub address: String,
    pub home_x: f64,
    pub home_y: f64,
    pub goal_x: f64,
    pub goal_y: f64,
    pub task: u8,
    pub target_id: u64,
    pub next_think_ms: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = party_member,
    public,
    index(accessor = members_by_party, btree(columns = [party_id]))
)]
pub struct PartyMember {
    #[primary_key]
    pub player: String,
    pub party_id: u64,
    pub joined_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = party_invitation, public)]
pub struct PartyInvite {
    #[primary_key]
    pub key: String,
    pub from: String,
    pub to: String,
    pub sent_at: u64,
    #[default(None::<String>)]
    pub from_name: Option<String>,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = world_boss, public)]
pub struct WorldBoss {
    #[primary_key]
    pub mob_id: u64,
    pub name: String,
    pub level: u32,
    pub x: f64,
    pub y: f64,
    pub spawned_at: u64,
    pub expires_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = boss_hit,
    public,
    index(accessor = hits_by_boss, btree(columns = [mob_id]))
)]
pub struct BossHit {
    #[primary_key]
    pub key: String,
    pub mob_id: u64,
    pub player: String,
    pub dmg: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = boss_clock)]
pub struct BossClock {
    #[primary_key]
    pub id: u8,
    pub next_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = mob_blast, public)]
pub struct MobBlast {
    #[primary_key]
    #[auto_inc]
    pub blast_id: u64,
    pub x: f64,
    pub y: f64,
    pub radius: f32,
    pub dmg: u32,
    pub mob_level: u32,
    pub kind: String,
    pub detonate_at_ms: u64,
    #[default(1500)]
    pub delay_ms: u32,
    #[default(0)]
    pub owner_mob: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = respawn_point, public)]
pub struct RespawnPoint {
    #[primary_key]
    pub player: String,
    pub hex_q: i32,
    pub hex_r: i32,
    pub set_at: u64,
    #[default(0)]
    pub campfire_id: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = letter, public, index(accessor = letters_by_player, btree(columns = [player])))]
pub struct Letter {
    #[primary_key]
    #[auto_inc]
    pub letter_id: u64,
    pub player: String,
    pub text: String,
    pub sent_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = region_event, public)]
pub struct RegionEvent {
    #[primary_key]
    #[auto_inc]
    pub event_id: u64,
    pub kind: u8,
    pub mob: String,
    pub title: String,
    pub level: u32,
    pub x: f64,
    pub y: f64,
    pub need: u32,
    pub done: u32,
    pub ends_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = event_deed, public, index(accessor = deeds_by_event, btree(columns = [event_id])))]
pub struct EventDeed {
    #[primary_key]
    pub key: String,
    pub event_id: u64,
    pub player: String,
    pub deeds: u32,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = event_clock)]
pub struct EventClock {
    #[primary_key]
    pub id: u8,
    pub next_at: u64,
}
