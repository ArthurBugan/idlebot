#[derive(Clone, Debug)]
#[spacetimedb::table(
    accessor = farm_animal,
    public,
    index(accessor = farm_animal_by_owner, btree(columns = [owner])),
    index(accessor = farm_animal_by_hex, btree(columns = [hex_q, hex_r]))
)]
pub struct FarmAnimal {
    #[primary_key]
    #[auto_inc]
    pub animal_id: u64,
    pub owner: String,
    pub kind: String,
    pub slot_x: i32,
    pub slot_y: i32,
    pub hex_q: i32,
    pub hex_r: i32,
    pub feed: u8,
    pub since: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = pet, public)]
pub struct Pet {
    #[primary_key]
    pub owner: String,
    pub look: u8,
    pub name: String,
    pub out: bool,
    pub cuddled_at: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = thirsty_hex)]
pub struct ThirstyHex {
    #[primary_key]
    pub hex_id: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(accessor = maker, public, index(accessor = maker_by_hex, btree(columns = [hex_q, hex_r])))]
pub struct Maker {
    #[primary_key]
    pub key: u64,
    pub owner: String,
    pub kind: String,
    pub slot_x: i32,
    pub slot_y: i32,
    pub hex_q: i32,
    pub hex_r: i32,
    pub load: u8,
    pub since: u64,
}
