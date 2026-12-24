#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = gain_log,
    index(accessor = gains_by_player, btree(columns = [player])),
    index(accessor = gains_by_time, btree(columns = [at]))
)]
pub struct GainLog {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub at: u64,
    pub what: String,
    pub why: String,
    pub gained: u64,
    pub lost: u64,
    pub times: u32,
    pub left: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = job_run)]
pub struct JobRun {
    #[primary_key]
    pub job: String,
    pub last_run: u64,
    pub since: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = keeper)]
pub struct Keeper {
    #[primary_key]
    pub player: String,
    pub since: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = farewell)]
pub struct Farewell {
    #[primary_key]
    pub player: String,
    pub asked_at: u64,
    pub cursor: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = server_info, public)]
pub struct ServerInfo {
    #[primary_key]
    pub id: u8,
    pub version: u32,
    pub oldest_client: u32,
}

#[derive(Clone, Debug, spacetimedb::SpacetimeType)]
pub struct JobCard {
    pub job: String,
    pub last_run: u64,
    pub since: u64,
}
