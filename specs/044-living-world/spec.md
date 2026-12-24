# Spec 044: Living world

> **Objective:** Make the world feel inhabited: people with a trade in the villages, animals to keep, weather that helps, and rivers worth walking to.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour

### Village people
Every village has seven people. They breathe, turn to face whoever comes near, and `T` opens their window: portrait, a line of speech, what they buy and what they sell.

| Who | Sells | Buys | Also |
|---|---|---|---|
| Mercador | bandage, arrows, rope and decorations | nothing | |
| Ferreiro | coal, copper and iron ingots | nothing | shortcut to the gear window; next to them every upgrade costs 10% less gold |
| Pescador | rod, bait | fish | |
| Cozinheiro | bread, vegetable mix, fish stew | cooked dishes | |
| Bruxa | potions, stamina tonic | nothing | |
| Fazendeira | seeds, feed, chicken, sheep, cow | egg, milk, wool | pet adoption |
| Prefeito | nothing | nothing | shortcuts to the quest journal and the village works |

- Each good has one kind of seller. Buying or selling away from the right person is refused, with their name in the message.
- Each buyer has one **order of the day**, the same for everyone, that pays double.
- The smith's discount adds to the one from a finished village forge ([041](../041-village-works/spec.md)).

### Livestock

| Animal | Price | Level | Gives | Every |
|---|---|---|---|---|
| Chicken | 400 | 1 | Egg | 2 h |
| Sheep | 900 | 5 | Wool | 6 h |
| Cow | 1,200 | 8 | Milk | 4 h |

- Hold the animal and press `T` to place it within 12 slots of one of your own blocks. Limit: 8 per player.
- One feed makes one product, and an animal holds up to 3. `T` next to it collects what is ready and fills the feed. Time counts while the player is away.
- A bubble over the animal shows the product when ready, or a feed bag when it is hungry. Without feed it only stops producing: it never dies, and nobody else can feed or take it.
- Holding `T` takes the animal back to the bag, with what it had ready.

### Pet
- The Fazendeira gives one pet for 800 gold: three cats and three dogs. Adopting another replaces the current one. The name can be up to 16 letters.
- It follows its owner, sits and then sleeps when they stop, and hides while they swim or sail. It does not fight and cannot be hurt.
- While it is out, items are picked up from 16 units away and the pet runs to them.
- `T` with nothing else to do cuddles it. The first cuddle in 24 h gives `20 + 10 x level` XP.

### Wild animals
- Drawn by each client from a formula, with no server rows: about one tile in six has a rabbit, crow, duck, deer, fox, frog, turtle, capybara, penguin or goat, by terrain. Seagulls live on the coast, ducks on lakes, and dolphins jump in the sea.
- They walk, eat, rest and sleep at night. The shy ones run from the player and come back slowly. They cannot be hunted.
- Two players see the same animals in the same places, except while they flee.

### Weather
- The world is split into fronts of 160 tiles, and each one picks clear, rain or snow every 20 minutes, by a formula both sides share. The chance goes from 4% in desert to 45% in rainforest. Snow falls only in cold regions. There is no weather in the Depths.
- **Rain** waters planted crops (checked once a minute) and makes fish bite in 70% of the time. **Snow** is only visual. Nothing slows or hurts the player.
- Rain and snow fade in and out in 5 s, disappear under a closed roof and at far zoom. An icon in the minimap header shows the current weather, and a message tells when it changes.

### Bridges, waterfalls and shores
- Areas of 48 tiles hold at most one bridge, over a river 2 to 5 tiles wide where the way around is long. A bridge counts as land for walking, riding and fighting, and still allows fishing. Nothing can be built on it or on its 3 slots of landing, and no tree grows there.
- The same areas hold at most one waterfall, on a river 1 or 2 tiles wide. Each has a name and can be heard from 60 units. Coming within 22 units discovers it: XP by the region's level, once per player, and an icon on the map.
- Every water edge has a border of sand, ice or stone, by the land beside it, with moving foam and paler water near it.

## Where it lives

| What | Where |
|---|---|
| Rules | `crates/idlecore-core/src/`: `folk.rs`, `shop.rs`, `livestock.rs`, `pets.rs`, `weather.rs`, `bridges.rs`, `falls.rs`, `world_deco.rs` (`wildlife`) |
| Tables `farm_animal`, `pet`, `thirsty_hex` (private) | `crates/idlecore-server/src/types/folk_tables.rs` |
| Reducers `folk_sell`, `place_animal`, `tend_animal`, `take_animal`, `adopt_pet`, `call_pet`, `cuddle_pet` | `crates/idlecore-server/src/reducers/folk.rs`, with `shop.rs`, `farm.rs`, `pets.rs` |
| Rain on crops | `crates/idlecore-server/src/interactions.rs` (`water_by_rain`) |
| Waterfall discovery | `crates/idlecore-server/src/sites.rs` (`admire`); a `site_visit` row of kind `waterfall` |
| People | `crates/idlecore-client/src/folk_art.rs`, `shop_ui.rs`, `housing/view.rs` |
| Every animal | `crates/idlecore-client/src/beasts.rs` |
| Weather | `crates/idlecore-client/src/sky.rs`, `audio/ambience.rs`; `IDLEBOT_SKY=rain\|snow\|clear` forces it in a native build |
| Bridges, waterfalls, shores | `crates/idlecore-client/src/world_floor/rivers.rs`, `shore.rs` |
| Rain and waterfall loops | `tools/audio/ambience.py` generates them |

## Acceptance criteria

- [x] Bridges cross water and keep their landings free (`a_bridge_keeps_its_landings_free`)
- [x] Waterfalls run between two banks and never under a bridge (`falls_run_between_two_banks_and_never_under_a_bridge`)
- [x] Villages see rain and sun but never snow (`every_village_sees_rain_and_sun_but_never_snow`)
- [x] Every animal pose exists on its sheet (`every_pose_exists_on_its_sheet`)
- [x] Animals say what they need (`animals_tell_what_they_need`)
- [x] A pet catches up and does not hide behind its owner (`a_pet_catches_up_and_stops_beside_you`, `a_pet_never_hides_behind_its_owner`)
- [x] Neighbouring shore slots meet without a step (`neighbour_slots_meet_without_a_step`)
- [x] The weather crossfades and is announced only when it changes (`rain_leaves_before_snow_arrives`, `a_change_is_told_once_and_only_when_it_happens`)

## Dúvidas

Nenhuma no momento.
