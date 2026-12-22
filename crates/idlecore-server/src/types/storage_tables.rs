#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = item_lock,
    public,
    index(accessor = locks_by_player, btree(columns = [player]))
)]
pub struct ItemLock {
    #[primary_key]
    pub key: String,
    pub player: String,
    pub item: String,
}
