# Spec 022: Grass Regrowth, Logs, Craft Bench & Discovery Crafting

> **Objective:** let players collect materials from the world, discover recipes while doing it, and turn those materials into tools, gear, food and stations.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

The loop works from bare hands to Obsidian gear, but it is a different design from the original one: the 2×2 grid became a recipe list, and recipes are learned per player and saved.

This spec owns gathering, regrowth, recipes and stations. Farming is in [004](../004-interactions/spec.md), stamina in [037](../037-combat-rebuild/spec.md), weapon and armour stats in [033](../033-weapons-armor-matrix/spec.md), levels in [017](../017-level-progression/spec.md), gold in [010](../010-economy/spec.md).

## Current behaviour

### Gathering

The interaction key is **T** (remappable), the touch button, or **A** on a gamepad. The server decides every result.

| Source | How | Yield | Player XP | Stamina (base) | Comes back |
|---|---|---|---|---|---|
| Grass tuft | T on its slot | 2 Fiber, 55% chance of 1 Seed | 2 | 3 | 10 to 60 min |
| Fallen log | T on its slot | 2 Wood, 1 or 2 Stick | 3 | 3 | 10 to 60 min |
| Rock, no pickaxe owned | T, 3 hits | 2 Pebble per hit | 1, 1, then 3 | 5 per hit | 10 to 60 min |
| Rock, pickaxe owned | T, 1 hit | 2 Stone plus ore rolls (below) | 3 | 5, less with a better pickaxe | 10 to 60 min |
| Scenery tree | T nearby, or a melee swing facing it | 2 Wood, 1 Stick, 30% chance of 1 Seed | 2 | 4 per chop, less with a better axe | 10 min, leaves a stump |
| Planted tree, ripe, axe owned | T on its slot | 3 Wood, 2 Stick, 1 or 2 Seed | 5 | 4, less with a better axe | no, must be replanted |
| Planted tree, ripe, no axe | T, up to 3 shakes | 1 or 2 Stick per shake | 1 | 4 | tree stays |
| Ground decoration | T within reach | see below | 1 | 2 | 2 to 5 h |
| Dig spot, shovel owned | T within 4.5 m | see "Digging" | 5 + half the zone level | 8, less with a better shovel | next period, elsewhere |

- **Range:** world objects need the player's tile or a neighbouring one; scenery trees 3.4 m; decorations 2.6 m (the client asks slightly closer).
- **Cooldown:** 1 second for world objects. Decorations and scenery trees are limited only by stamina.
- **Scenery trees** fall after 3 points of damage. A chop does 1 point without an axe, 2 with a Wood or Copper axe and 3 with Iron or better: 3, 2 or 1 chops. The final chop gives all the yield and the XP.
- **Tools count when owned**, equipped or not, and the best one of each kind is used by itself. The hoe is the exception: it must be equipped or in hand to till (see 004).
- **Ore rolls** with a pickaxe: 35% for 1 or 2 Copper Ore; 20% for 1 Coal; 30% for 1 Iron Ore if the pickaxe is copper or better and the zone level is 15+; 15% for 1 Gold Ore if it is iron or better and the zone level is 30+.
- **Decorations:** tufts and flowers 1 Fiber; bushes and leaf sprays 2 Stick; pebbles 2 Pebble (stone pebbles also 1 Stone); mushrooms 1 Mushroom; driftwood 1 Wood and 1 Stick. Animals and sparkles give nothing.
- Enemies also drop materials (`mob_drops`), and salvaging gear returns Bone and MetalPart. Fishing needs a Fishing Rod and gives the fish used by cooking.

**Better tools.** The tier goes from 0 (Wood) to 9 (Obsidian).

| Tool | Effect of the best one owned |
|---|---|
| Pickaxe | 10% per tier to get +1 of each item a rock gives |
| Axe | 10% per tier to get +1 Wood from logs, scenery trees and planted trees; fewer chops |
| Sickle | 25% + 8% per tier to get +1 Fiber from grass and +1 unit of a harvested crop |
| Hoe | tills 1 slot (Wood, Copper), 2 (Iron, Gold), 3 (Platinum to Frost) or 4 (Shadow and up) in a row, inside the same tile |
| Shovel | opens dig spots; better loot per tier (see "Digging") |

Mining, chopping, tilling and digging cost 5% less stamina per tier. A rock always breaks in one hit with a pickaxe, whatever its tier.

### Digging

- Dig spots appear as disturbed soil with a golden gleam, on soft ground: not on water or city tiles, ancient places or trees. The world is divided in areas of 12 × 12 tiles and a little over half of them have one spot. All spots move every 8 hours.
- Stand within 4.5 m and press T. It needs any shovel; without one, the game says so. Each player digs each spot once per period, so one player does not take it from another.
- A dig always gives gold (10 to 19, plus 3 per zone level), Stone (2, up to 5 with a better shovel) and 1 to 3 Bone. It may also give:

| Extra | Chance |
|---|---|
| 1 to 3 ore, by zone level: Copper up to 11, Iron up to 29, Gold from 30 | 40% + 5% per tier |
| 1 relic of the region | 8% + 2% per tier |
| 1 Arcane stone of the zone's grade | 12% |

### Where things spawn and regrow

- Natural grass, rocks and logs are deterministic by tile and slot. Hosting tiles are more than 3 tiles apart, and a tile holds at most 6 objects.
- Logs appear only in Forest, Taiga and TropicalRainforest: 8% per roll, against 20% for grass, on 3 object slots of a hosting tile. Rocks are most common on Mountain (45% on their one slot). Nothing spawns on Water, City or Polluted tiles.
- A gathered object leaves a tombstone with a fixed delay of 10 to 60 minutes. The object is recreated when a player enters a tile nearby after that time, not by a timer.
- A collected decoration comes back in the same spot, 2 to 5 hours later, unless the spot is tilled, built on or taken by then. One removed by tilling, planting or placing something there does not come back.
- **Planting grass:** hold Fiber and press T on a free slot. Costs 1 Fiber, ripens in 75 s, 1 XP. Until then it shows as a small green sprout and cannot be gathered. Once gathered it does not regrow by itself: after the 10 to 60 minutes the place can only receive the natural object that belongs to that tile, if there is one.
- **Planting a tree:** hold a wild Seed and press T on a free slot that is not tilled. Costs 1 Seed, ripens in 600 s, 1 XP. Refused inside villages.

### Discovering recipes

A player starts with no recipes. Known recipes are saved per player and there are three ways to learn one:

1. **Inspiration.** Every time an item is received, each unknown recipe that uses it may be learned, if the player has already had all its ingredients and is at most 2 levels below its required level. At most one recipe is learned per item received.
   Chance = `base × 10 / (10 + required level)`, rounded down, minimum 2%. Base: Hand 30, Workbench 16, Kitchen and Campfire 14, Furnace 10, Anvil 6. So Rope is 27% each time Fiber is received, copper gear 3% and gear from Iron up 2%.
2. **Scrolls.** Hold a recipe scroll and press T to consume it and learn the recipe. An already known recipe is refused and the scroll is kept.
3. **Quest chapters** reward fixed scrolls, so a chapter goal never depends on luck.

Scroll sources: 3% from normal enemies, 25% from elites, plus bosses and the chests of ruins and lairs (cave chests give ore and coal instead). Iron gear scrolls drop in Desert, City and Mountain; copper gear, anvil and metal part scrolls in Forest, Taiga, Grass and Grassland; the rest anywhere, limited to the enemy's level + 4; for dishes, the Cooking level counts too. Scrolls of recipes that use Gold Ingot, which includes every material above Gold, come only from bosses, those chests and quests; a boss gives recipes up to 10 levels above its own.

A player who knows a recipe can write its scroll, anywhere. The cost rises with the recipe: `3 + level / 2` Fiber plus Stick for simple recipes, Copper Ingot or Iron Ingot for the middle ones, and Gold Ingot from level 30 and for boss-only recipes (numbers in [011](../011-marketplace/spec.md)). Scrolls and gear are sold on the market; resources are not.

### Crafting

- The **Receitas** tab opens with **G**, or with T on a station. It lists only known recipes, grouped by station, with owned and needed amounts, level and profession requirements, and "X of 156" progress. Ingredients the player has never had show as "???".
- Buttons: Criar (1), ×5 and Máx. The server accepts 1 to 99 per request.
- The server checks: recipe known, player level, station in range, profession level, materials.
- **Materials** come from the bag first, then from the player's own chests within 30 m, nearest first. Locking an item does not stop crafting from using it.
- **Station range:** 7 m. The village bench counts as a Workbench and the village fire as a Campfire, within 6.5 m. A Cooking Pot also serves Campfire recipes.
- Missing materials refuse the whole request and consume nothing. Crafting costs no gold and no stamina, and is instant.
- Each unit gives 3 XP. Crafted weapons and armour get level and bonuses from their material, and Smithing raises the chance of a better rarity (numbers in 033). They are equipped at once if that slot is empty.

**Player level required:** Obsidian 60; Fairy 56; Shadow 52; Frost 47; Crimson 42; Platinum 36; gold recipes 30; iron 18; copper recipes, anvil and metal parts 8; furnace and potion 5; leather 3; all others 1.

**Professions.** Actions give profession points equal to twice their base XP. Levels go to 50 and reaching level L takes `15 × (L − 1)²` points.

| Profession | Chance per level | Effect |
|---|---|---|
| Woodcutting | 1% | +1 Wood |
| Mining | 1% | +1 of the first item, which is Stone, or Pebble without a pickaxe |
| Cooking | 1% | +1 portion per unit |
| Smithing (trained at Workbench, Furnace and Anvil) | 0.8% at Furnace and Anvil | unit costs no material; the full cost must still be available |

Required at the Anvil, by material: Smithing 5 for Iron, 12 Gold, 18 Platinum, 24 Crimson, 30 Frost, 36 Shadow, 42 Fairy, 48 Obsidian. Also Smithing 2 for the anvil, 3 for metal parts and iron ingots, 10 for gold ingots.
Cooking: Rice Bowl 3, Salad 4, Pumpkin Soup 5, Vegetable Mix 6, Maki Sushi 8, Fish Stew 10, tarts 12, Cake 16; the meals below go from 7 to 50. Each craft gives extra profession points: 2 × the level it asks for (spec 017).

### Recipes (156)

**Hand:** Rope (3 Fiber) · Wood Sword, "Espada de madeira" (4 Stick, 1 Rope) · Workbench (6 Stick, 4 Pebble, 1 Rope) · Bandage (2 Fiber, 1 SlimeGel) · Campfire (4 Stick, 4 Pebble, 2 Wood) · Animal Feed ×3, "Ração" (1 Wheat, 2 Fiber)

**Workbench:**

| Result | Cost |
|---|---|
| Wood Pickaxe, Wood Axe | 3 Stick, 3 Pebble, 1 Rope each |
| Wood Hoe | 3 Stick, 1 Rope |
| Wood Shovel | 3 Stick, 2 Pebble |
| Wood Sickle | 3 Stick, 2 Pebble, 1 Rope |
| Wood Bow | 4 Stick, 2 Rope |
| 6 Arrows | 3 Stick, 1 Pebble, 1 Feather |
| 8 Arrows | 3 Stick, 1 Bone, 1 Feather |
| Watering can | 4 Wood, 2 SlimeGel |
| Leather helmet / chest / legs / boots | 3 / 6 / 4 / 3 Leather and 1 / 2 / 1 / 0 Rope |
| Healing Potion | 2 Mushroom, 1 Spore, 1 SlimeGel |
| Return Scroll | 4 Fiber, 2 Feather, 1 Spore |
| Cooking Pot | 8 Stone, 4 Wood, 4 Pebble |
| Fishing Rod | 4 Stick, 2 Rope, 2 Fiber |
| Furnace | 12 Stone, 2 Wood |
| Anvil | 5 Copper Ingot, 6 Stone |

**Furnace:** Coal (2 Wood) · Copper Ingot (2 Copper Ore, 1 Coal) · Iron Ingot (2 Iron Ore, 1 Coal) · Gold Ingot (2 Gold Ore, 2 Coal)

**Anvil:** 2 MetalPart (1 Copper Ingot), plus:

| Piece | Copper | Iron | Gold |
|---|---|---|---|
| Sword | 3 Ingot, 2 Stick | 3 Ingot, 1 Leather, 1 Stick | 3 Ingot, 1 Iron Ingot, 1 Leather |
| Pickaxe, Axe | 3 Ingot, 2 Stick | 3 Ingot, 2 Stick | 3 Ingot, 1 Iron Ingot, 2 Stick |
| Hoe, Shovel, Sickle | 2 Ingot, 2 Stick | 2 Ingot, 2 Stick | 2 Ingot, 1 Iron Ingot, 2 Stick |
| Bow | 2 Ingot, 3 Stick, 2 Rope | 2 Ingot, 3 Stick, 2 Rope, 2 Feather | 2 Ingot, 1 Iron Ingot, 2 Rope, 3 Feather |
| Helmet | 4 Ingot, 1 Leather | 4 Ingot, 1 Leather | 4 Ingot, 1 Iron Ingot, 1 Leather |
| Chestplate | 7 Ingot, 2 Leather | 7 Ingot, 2 Leather | 7 Ingot, 2 Iron Ingot, 2 Leather |
| Leggings | 5 Ingot, 1 Leather | 5 Ingot, 1 Leather | 5 Ingot, 1 Iron Ingot, 1 Leather |
| Boots | 3 Ingot, 1 Leather | 3 Ingot, 1 Leather | 3 Ingot, 1 Iron Ingot, 1 Leather |

**Above Gold (Anvil).** Every piece costs Gold Ingots, relics of a region and an extra that does not change with the piece.

| Material | Gold Ingots: sword, bow / tools / helmet / chest / legs / boots | Main relic | Extra, per piece |
|---|---|---|---|
| Platinum | 3 / 2 / 4 / 7 / 5 / 3 | Taiga Quartz | 4 MetalPart |
| Crimson | 3 / 2 / 4 / 7 / 5 / 3 | Mountain Amethyst | 10 Bone |
| Frost | 4 / 3 / 5 / 8 / 6 / 4 | Ancient Ice (Tundra) | 12 SlimeGel |
| Shadow | 4 / 3 / 5 / 8 / 6 / 4 | Jungle Ruby | 1 Mountain Amethyst, 12 Coal |
| Fairy | 5 / 4 / 6 / 9 / 7 / 5 | Jungle Ruby | 1 Forest Emerald, 12 Spore |
| Obsidian | 5 / 4 / 6 / 9 / 7 / 5 | Eternal Sapphire (Gelo Eterno) | 1 Desert Glass, 20 Coal |

Main relics per piece: sword and bow 2, tools (pickaxe, axe, hoe, shovel, sickle) 1, helmet 1, chestplate 3, leggings 2, boots 1.

Relics come from the chests of caves and ruins (1) and lairs (2), from lair and corruption bosses, from the boss floors of the Depths, and sometimes from digging.

There is no Wood armour recipe.

**Cooking** (life restored; every healing item, including Bandage and Potion, also restores the same amount of stamina):

| Campfire or Cooking Pot | Cost | Life |
|---|---|---|
| Baked Potato | 1 Potato, 1 Wood | 18 |
| Corn on the Cob | 1 Corn | 16 |
| Fried Mushrooms | 3 Mushroom | 24 |
| Baked Fish | 1 any fish, 1 Wood | 28 |
| Fried Egg | 2 Egg | 26 |

| Cooking Pot only | Cost | Life |
|---|---|---|
| Bread | 3 Wheat | 22 |
| Salad | 1 Cabbage, 1 Tomato, 1 Carrot | 35 |
| Vegetable Mix | 1 Carrot, 1 Beetroot, 1 Onion | 32 |
| Rice Bowl | 2 Rice, 1 Carrot | 30 |
| Pumpkin Soup | 1 Pumpkin, 1 Onion | 42 |
| Maki Sushi | 2 Rice, 1 any fish | 40 |
| Fish Stew | 2 any fish, 1 Potato, 1 Onion | 60 |
| Strawberry tart, Blueberry tart | 3 of the fruit, 2 Wheat | 48 |
| Cake | 2 Egg, 1 Milk, 3 Wheat | 85 |

**Meals** (Cooking Pot, except the skewer, which also works on a campfire). Besides life, they give an effect of spec 045 for some minutes:

| Meal | Culinária | Cost | Life | Effect |
|---|---|---|---|---|
| Meat Skewer (Espetinho de carne) | 7 | 2 Meat, 1 Onion, 1 Stick | 45 | Might 3, 8 min |
| Farm Omelette (Omelete da fazenda) | 14 | 3 Egg, 1 Cheese, 1 Tomato | 65 | LightWork 15, 10 min |
| Fish Pie (Torta de peixe) | 18 | 3 any fish, 2 Wheat, 1 Butter | 80 | QuickBite 15, DoubleCatch 6, 10 min |
| Hunter Stew (Cozido do caçador) | 22 | 3 Meat, 2 Potato, 2 Carrot, 1 Onion | 100 | Might 5, Vitality 4, 12 min |
| Honey Roast (Assado com mel) | 26 | 4 Meat, 2 Honey, 2 Beetroot | 120 | Vitality 8, 12 min |
| Harvest Cauldron (Caldeirão da colheita) | 30 | 2 Pumpkin, 2 Corn, 2 Cabbage, 1 Butter | 140 | GreenThumb 10, DoubleGather 8, 15 min |
| Creamy Salmon (Salmão ao creme) | 34 | 2 Salmon, 1 Milk, 1 Butter, 2 Potato | 165 | Guard 4, Vitality 6, 15 min |
| Herb Tuna (Atum com ervas raras) | 38 | 2 Tuna, 1 RareHerb, 2 Sunflower | 190 | Precision 4, Might 6, 15 min |
| Mushroom Risotto (Risoto de cogumelos) | 41 | 4 Rice, 8 Mushroom, 4 Spore, 2 Cheese | 215 | BreathOnKill 10, HasteOnKill 4, 20 min |
| Jungle Feast (Banquete da selva) | 44 | 3 Prime Meat, 4 Rice, 3 Tomato, 2 RareHerb | 250 | Might 9, Vitality 8, 20 min |
| Glacier Sashimi (Sashimi glacial) | 47 | 3 Glacier Fish, 3 Rice, 2 RareHerb | 280 | Guard 7, Precision 5, 25 min |
| Golden Banquet (Banquete dourado) | 50 | 1 Golden Fish, 3 Prime Meat, 1 Cake, 3 RareHerb | 340 | Might 10, Guard 7, GoldFind 15, 30 min |

- One meal at a time: another meal replaces it, and the same one starts its time again. The bar shows its name and time left. Meals can be eaten with full life. No effect passes half of its limit by food alone, and no meal lasts more than 60 minutes.
- Meat drops from boars (80%, 1 or 2) and vultures (45%, 1). Prime Meat is an extra 35% chance from the same animals from level 38 up.

Bandage restores 25, Healing Potion 60, raw Mushroom 6, raw fish 5, raw crops 3 to 8 (Wheat and Rice cannot be eaten raw). Hold the item and press T to use it.

### Stations in the world

- Workbench, Furnace, Anvil, Cooking Pot and Campfire are crafted as items. Place them with T while holding one, or by clicking it in the inventory. It needs a free slot on the player's tile or a neighbouring one. Water, buildings, ancient places and full tiles are refused. Placing gives 2 XP.
- Placed stations can be used by any player in range, whoever owns them.
- **Picking up:** a tap on T uses the station; holding T for half a second returns it to the bag. Only the player who placed it can pick it up, from at most 1 tile away. A click only attacks.
- **Campfire:** placing it or pressing T rests the player: 10 minutes rested, full life when out of combat, and it becomes the respawn point in place of the bed. Rested gives +10% XP (more with a home), 3× life recovery and 2× stamina recovery. Tapping T on it again renews the rest.

### Held-item rules

- T uses the held item first for food, scrolls, mounts, the Fishing Rod and the Watering Can.
- Then T acts on what is in reach, in this order: station, object on the selected slot, dig spot, soil (with a hoe equipped or in hand), decoration, scenery tree, planted crop, and last the held seed, Fiber or station.

## Where it lives

- Stations, yields, drops: `crates/idlecore-core/src/crafting.rs` (`Station`, `required_level`, `rock_yield`, `deco_yield`, `mob_drops`, `heal_of`); the recipe list in `crafting/recipes.rs` (`RECIPES`)
- Materials and tool tiers: `crates/idlecore-core/src/materials.rs` (`CRAFT_LEVELS`, `SMITH_NEEDS`, `craft_gear`, `tool_tier`, `chop_power`, `extra_pct`, `effort_mult`, `reap_pct`, `furrows`)
- Digging: `crates/idlecore-core/src/dig.rs`, `crates/idlecore-server/src/dig.rs`
- Discovery and scrolls: `crates/idlecore-core/src/blueprints.rs` (`inspiration`, `scroll_drop`, `boss_scroll`)
- Paying from bag and chests: `crates/idlecore-core/src/gather.rs` (`plan`, `max_times`)
- Professions: `crates/idlecore-core/src/professions.rs` (`NEEDS`)
- Meals: `crates/idlecore-core/src/meals.rs`, `crates/idlecore-server/src/meals.rs`; table `player_meal`
- Trees and decorations: `crates/idlecore-core/src/scenery.rs`, `world_deco.rs`; object names in `world_object.rs`
- Server: `crates/idlecore-server/src/crafting.rs`, `storage.rs` (`craft_many`, `pay`), `objects/` (`gather.rs`, `planting.rs`, `spawn.rs`), `fishing.rs`, `professions.rs`
- Reducers: `crates/idlecore-server/src/reducers/gathering.rs`, `reducers/storage.rs` (`craft_batch`). `craft_recipe` (1 to 20) still exists; the Bevy client does not call it
- Tables: `world_object`, `object_removed`, `scenery_stump`, `ground_deco`, `deco_hex`, `deco_regrow`, `dig_log`, `item_known`, `recipe_known`, `profession_xp` (see [019](../019-database-schema/spec.md))
- Client: `crates/idlecore-client/src/net/forge.rs` (Receitas tab), `net/plugin/interact.rs` (`interact_key_press`), `net/td/combat_hud.rs` (`fire_player_strike`), `inventory/interact.rs`, `world_floor/objects.rs`, `world_floor/dig_spots.rs`, `professions_ui.rs`

## Differences from the original spec

| Original | Today |
|---|---|
| Replant with 1 Grass, 75 s | Changed: costs 1 Fiber; still 75 s |
| Mature grass drops Grass and maybe a seed | Changed: 2 Fiber; seed chance still 55% |
| Logs drop 1 or 2 Log items | Changed: 2 Wood and 1 or 2 Stick. The `Log` and `Grass` items are no longer produced |
| Bench built straight from 4 Logs, no bench item | Changed: Workbench is an item crafted by hand |
| 2×2 grid, fill cells and guess | Dropped: list of known recipes with buttons |
| Unknown combination fails with "nothing happened" | Dropped with the grid |
| Recipes never listed in the UI | Changed: hidden until learned, then listed |
| Log counts as Wood | Dropped: no recipe uses Log |
| 4 recipes, one station | Changed: 156 recipes, 5 stations plus hands |
| Discovery not saved | Changed: saved per player in `recipe_known` |
| No tool tiers or durability | Changed: every tool improves with its material; still no durability |
| Tool in hand acts on the selected slot | Changed: the best tool owned is used by itself; only the hoe must be equipped or in hand |
| Shovel digs grass | Changed: it digs special spots; grass is gathered without any tool |
| Actions never reach another tile | Changed: scenery trees and decorations use the nearest one in reach |

## Acceptance criteria

- [x] Grass planted from Fiber grows at the slot centre and cannot be gathered before it is ripe (`growth_gate_blocks_only_before_maturity`)
- [x] Logs appear only in forested terrain (`logs_spawn_only_in_forested_terrains`)
- [x] Natural objects return after 10 to 60 minutes (`respawn_delay_is_between_10_and_60_minutes`)
- [x] Rocks give stone only with a pickaxe, and iron and gold need tier and zone (`rocks_need_a_pickaxe_for_stone`)
- [x] Every ingredient can be obtained, from bare hands to Obsidian gear (`every_input_is_obtainable`, `bare_hands_to_gold_gear`)
- [x] Recipes are learned by inspiration, scrolls or quests (`rope_is_inspired_by_fiber_only_when_fiber_is_known`, `gold_gear_scrolls_only_come_from_bosses`, `a_craft_goal_never_waits_for_a_lucky_recipe`)
- [x] Materials come from the bag, then the nearest own chest (`the_bag_pays_first_then_the_nearest_chest`, `only_my_own_storage_chests_count`)
- [x] A request without enough materials consumes nothing (`craft_many`; no direct test)
- [x] Professions gate advanced recipes (`advanced_recipes_need_craft_levels`)
- [x] Meals get better with the Cooking level and stay inside the limits (`harder_meals_last_longer_and_heal_more`, `every_meal_is_cooked_heals_and_stays_modest`, `a_meal_never_passes_the_limit_of_an_effect`)
- [x] Collected decorations come back within hours (`picked_plants_come_back_within_hours`)
- [x] Every station can be picked up again in the client (`every_station_comes_back_as_its_own_item`, `a_tap_uses_the_station_and_a_long_press_packs_it`)
- [x] Only the player who placed a station picks it up (`only_who_placed_a_station_picks_it_up`)
- [x] The shovel digs spots, and a better one finds more relics (`digging_always_pays_and_a_better_shovel_finds_more_relics`, `a_dug_spot_disappears_until_the_next_period`)
- [x] The best tool owned is used, and better tools gather faster and yield more (`tools_get_better_with_their_material`)

## Dúvidas

**D1. O que o jogador coleta do chão deve voltar a nascer?**
Hoje flores, arbustos, pedrinhas e cogumelos do chão somem para sempre depois de coletados. Capim, rochas, troncos e árvores voltam. Com meses de jogo, as áreas mais visitadas ficam peladas.
- a) Voltar depois de algumas horas (recomendado).
- b) Voltar uma vez por dia.
- c) Manter como está.

**Resposta:** a). Voltam depois de algumas horas. _(2026-12-23)_

**D2. Estações colocadas no mundo têm dono?**
Hoje qualquer pessoa por perto pode usar uma bancada ou fornalha para criar. Falta definir quem pode recolher.
- a) Todos usam, só o dono recolhe (recomendado: incentiva a cooperação).
- b) Só o dono usa e recolhe.
- c) Dono e grupo usam e recolhem.

**Resposta:** a). Todos usam, só o dono recolhe. _(2026-12-23)_

**D3. Como recolher uma estação?**
Hoje um clique esquerdo na bancada dá um golpe e também a recolhe, o que pode acontecer sem querer durante uma luta. Fornalha, bigorna e panela não têm como ser recolhidas. Na sua própria fogueira, T recolhe em vez de descansar de novo.
- a) Segurar T recolhe qualquer estação; T rápido usa ou descansa; o clique só ataca (recomendado).
- b) Um botão "Recolher" na aba Receitas quando a estação estiver perto.
- c) Manter como está.

**Resposta:** a). Segurar `T` recolhe; `T` rápido usa ou descansa; o clique só ataca. _(2026-12-23)_

**D4. A ferramenta precisa estar equipada para funcionar?**
Hoje basta ter a picareta ou o machado na mochila.
- a) Continua bastando ter; o jogo usa a melhor sozinho (recomendado: menos troca de itens).
- b) Precisa estar equipada.

**Resposta:** adotada a recomendação, a confirmar _(2026-12-23)_

**D5. Ferramentas melhores devem render mais?**
Hoje a picareta melhor só libera ferro (a partir da de cobre) e ouro (a partir da de ferro). Um machado de ouro corta igual a um de madeira.
- a) Cada material corta ou minera mais rápido e rende um pouco mais (recomendado: dá motivo para melhorar ao longo dos meses).
- b) Só acelerar, sem render mais.
- c) Manter como está.

**Resposta:** a). Cada material corta ou minera mais rápido e rende um pouco mais. _(2026-12-23)_

**D6. Para que serve a pá?**
Hoje ela só serve como arma, e o capim é colhido sem ferramenta.
- a) Cavar pontos especiais do mapa, com argila, relíquias e tesouros (recomendado: combina com exploração).
- b) Render mais fibra ao colher capim.
- c) Ficar só como arma.

**Resposta:** a). Cavar pontos especiais do mapa. _(2026-12-23)_

**D7. O que fazer com pergaminhos de receitas que o jogador já sabe?**
Hoje eles continuam caindo de monstros e baús, mas ler um pergaminho conhecido é recusado. Sobram vender no mercado, onde há muitas cópias baratas, ou jogar fora; com meses de jogo, a maioria dos pergaminhos que caem vira lixo na mochila.
- a) (recomendado) Ler um pergaminho já conhecido dá XP da profissão da receita (Forja, Culinária), mais para receitas de nível alto.
- b) Um morador da vila compra pergaminhos por pouco ouro.
- c) Deixar como está.

**Resposta:**
