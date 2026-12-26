use bevy::prelude::*;
use idlecore_core::blueprints::{self as bp, Blueprint};
use idlecore_core::crafting::{self as cr, Output, Station, RECIPES};

use crate::inventory::{Inventory, NearChests};
use crate::net::gen::craft_batch_reducer::craft_batch;
use crate::net::gen::write_scroll_reducer::write_scroll;
use crate::net::plugin::Net;
use crate::professions_ui::{self as pu, ProfLevels};
use crate::ui::theme;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};

const MAX_TIMES: u32 = u32::MAX;

mod recipes;

#[derive(Resource, Default)]
pub struct CraftView {
    pub known: std::collections::HashSet<String>,
    pub recipes: std::collections::HashSet<String>,
    loaded: bool,
    pub near: Vec<Station>,
    pub level: u32,
    next: f64,
}

pub struct ForgePlugin;

impl Plugin for ForgePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CraftView>()
            .init_resource::<ProfLevels>()
                        .add_systems(Update, refresh_view);
        recipes::register(app);
    }
}

pub fn item_label(item: &str) -> &str {
    match item {
        cr::STICK => "Graveto",
        cr::CAMPFIRE => "Fogueira",
        cr::FIBER => "Fibra",
        cr::PEBBLE => "Pedrinha",
        cr::ROPE => "Corda",
        cr::WOOD => "Madeira",
        cr::LOG => "Tora",
        cr::STONE => "Pedra",
        cr::LEATHER => "Couro",
        cr::FEATHER => "Pena",
        cr::BONE => "Osso",
        cr::SLIME_GEL => "Gosma",
        cr::SPORE => "Esporo",
        cr::MUSHROOM => "Cogumelo",
        cr::COAL => "Carvão",
        cr::COPPER_ORE => "Minério de cobre",
        cr::IRON_ORE => "Minério de ferro",
        cr::COPPER_INGOT => "Barra de cobre",
        cr::IRON_INGOT => "Barra de ferro",
        cr::GOLD_ORE => "Minério de ouro",
        cr::GOLD_INGOT => "Barra de ouro",
        cr::METAL_PART => "Peça de metal",
        cr::ARROW => "Flecha",
        cr::SEED => "Semente",
        cr::BANDAGE => "Bandagem",
        cr::POTION => "Poção de cura",
        cr::GREAT_POTION => "Grande poção de cura",
        cr::TONIC => "Tônico de fôlego",
        cr::BAIT => "Isca",
        cr::RETURN_SCROLL => "Pergaminho de retorno",
        cr::MEAT => "Carne",
        cr::PRIME_MEAT => "Carne nobre",
        idlecore_core::livestock::FEED => "Ração",
        idlecore_core::livestock::EGG => "Ovo",
        idlecore_core::livestock::MILK => "Leite",
        idlecore_core::livestock::WOOL => "Lã",
        idlecore_core::makers::HONEY => "Mel",
        idlecore_core::makers::CHEESE => "Queijo",
        idlecore_core::makers::BUTTER => "Manteiga",
        idlecore_core::makers::JELLY => "Geleia",
        idlecore_core::makers::CLOTH => "Tecido",
        "Chicken" => "Galinha",
        "Sheep" => "Ovelha",
        "Cow" => "Vaca",
        cr::WORKBENCH => "Bancada",
        cr::FURNACE => "Fornalha",
        cr::ANVIL => "Bigorna",
        cr::WATERING_CAN => "Regador",
        cr::COOKING_POT => "Panela",
        cr::FISHING_ROD => "Vara de pesca",
        cr::ANY_FISH => "Peixe",
        other => extra_label(other).unwrap_or(other),
    }
}

pub fn blueprints() -> &'static [Blueprint] {
    static ALL: std::sync::OnceLock<Vec<Blueprint>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| bp::all().collect())
}

pub fn display_label(item: &str) -> String {
    match bp::scroll_of(item) {
        Some(b) => format!("Pergaminho: {}", b.label),
        None => item_label(item).to_string(),
    }
}

pub fn gear_label(name: &str) -> String {
    let mark = idlecore_core::powers::mark_of(name);
    let base = mark.map_or(name, |m| name.strip_suffix(m.suffix).unwrap_or(name).trim_end());
    let base = match base {
        "Charm" => "Amuleto",
        "Wood Helmet" => "Elmo de madeira",
        "Wood Chestplate" => "Peitoral de madeira",
        "Wood Leggings" => "Calças de madeira",
        "Wood Boots" => "Botas de madeira",
        _ => RECIPES.iter().find(|r| r.name == base).map_or(base, |r| r.label),
    };
    mark.map_or_else(|| base.to_string(), |m| format!("{base} {}", m.label))
}

pub fn output_name(b: &Blueprint) -> &'static str {
    b.recipe.name
}

fn extra_label(item: &str) -> Option<&'static str> {
    static LABELS: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static str>> = std::sync::OnceLock::new();
    let map = LABELS.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        for c in idlecore_core::farming::CROPS {
            m.insert(c.name, c.label);
            m.insert(c.seed, &*Box::leak(format!("Sementes de {}", c.label.to_lowercase()).into_boxed_str()));
        }
        for f in idlecore_core::fishing::FISH {
            m.insert(f.name, f.label);
        }
        for r in RECIPES.iter().filter(|r| r.station.is_cooking()) {
            m.insert(r.name, r.label);
        }
        for r in &idlecore_core::landmarks::REGIONS {
            m.insert(r.relic, r.relic_label);
        }
        for d in idlecore_core::shop::DECOR {
            if let Some(p) = idlecore_core::shop::decor(d.item) {
                m.insert(d.item, p.label);
            }
        }
        for v in &idlecore_core::mounts::MOUNTS {
            m.insert(v.name, v.label);
        }
        for g in idlecore_core::upgrade::GRADES {
            m.insert(&*Box::leak(g.item().into_boxed_str()), &*Box::leak(g.label().into_boxed_str()));
        }
        m
    });
    map.get(item).copied()
}

fn times_label(times: u32, possible: u32) -> String {
    match times {
        1 => "Criar".to_string(),
        MAX_TIMES if possible > 0 => format!("Máx {possible}"),
        MAX_TIMES => "Máx".to_string(),
        n => format!("×{n}"),
    }
}

fn times_to_send(times: u32, possible: u32) -> Option<u32> {
    match times {
        MAX_TIMES => (possible > 0).then_some(possible),
        n => (possible >= n).then_some(n),
    }
}

pub fn food_line(item: &str) -> Option<String> {
    let heal = cr::heal_of(item)?;
    let gives = idlecore_core::meals::meal(item).map(|m| format!("\n{}", m.describe())).unwrap_or_default();
    Some(format!("Recupera {heal} de vida{gives}"))
}

fn output_line(b: &Blueprint) -> String {
    match b.recipe.output {
        Output::Item(food, _) if cr::heal_of(food).is_some() => food_line(food).unwrap_or_default(),
        Output::Item(_, q) if q > 1 => format!("Rende {q} unidades"),
        Output::Item(..) => String::new(),
        Output::Weapon(id) => idlecore_core::player_combat::weapon(id)
            .map(|w| {
                let effect = idlecore_core::materials::effect_of(id).map(|e| format!(" · {}", e.describe())).unwrap_or_default();
                format!("Arma · dano {} + bônus · nível {}{effect}", w.dmg, idlecore_core::materials::craft_level(&w.name))
            })
            .unwrap_or_default(),
        Output::Armor { def, .. } => format!("Armadura · defesa +{def} ou mais · nível {}", idlecore_core::materials::craft_level(b.recipe.name)),
    }
}

fn refresh_view(
    time: Res<Time>,
    net: ResMut<Net>,
    panel: Res<CommandPanel>,
    mut view: ResMut<CraftView>,
    mut since: Local<Option<f64>>,
) {
    let now = time.elapsed_secs_f64();
    if now < view.next {
        return;
    }
    view.next = now + if panel.is_open(Tab::Forge) { 0.3 } else { 0.6 };
    let Some(me) = net.address.clone() else { return };
    let mut fresh: Vec<String> = Vec::new();
    {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        use crate::net::gen::{ItemKnownTableAccess, PlayerTableAccess, RecipeKnownTableAccess, WorldObjectTableAccess};
        use spacetimedb_sdk::Table;
        let recipes: std::collections::HashSet<String> = conn.db.recipe_known().iter().filter(|k| k.player == me).map(|k| k.recipe).collect();
        if view.loaded {
            fresh = recipes.difference(&view.recipes).cloned().collect();
        } else if now - *since.get_or_insert(now) > 6.0 {
            view.loaded = true;
        }
        view.recipes = recipes;
        if panel.is_open(Tab::Forge) {
            view.known = conn.db.item_known().iter().filter(|k| k.player == me).map(|k| k.item).collect();
            if let Some(p) = conn.db.player().address().find(&me) {
                view.level = p.level.max(1);
                let mut near = vec![Station::Hand];
                for o in conn.db.world_object().iter() {
                    let Some(st) = Station::of_object(&o.kind) else { continue };
                    if near.contains(&st) {
                        continue;
                    }
                    let c = idlecore_core::grid::TileCoord::from_id(o.hex_id);
                    let (cx, cy) = idlecore_core::grid::tile_center_global(c.x, c.y);
                    let (x, y) = (cx + o.offset_x as f64, cy + o.offset_y as f64);
                    if (x - p.position_x).hypot(y - p.position_y) <= cr::STATION_REACH - 0.3 {
                        near.push(st);
                    }
                }
                near.extend(crate::places::stations_near(p.position_x, p.position_y));
                view.near = near;
            }
        }
    }
    for id in fresh {
        if let Some(b) = bp::get(&id) {
            net.push(crate::net::plugin::NetEvent::Notice(format!("Nova receita descoberta: {}", b.label)));
        }
    }
}

fn prof_ok(b: &Blueprint, levels: &ProfLevels) -> bool {
    pu::requirement_met(b.recipe, levels)
}

fn craftable_times(b: &Blueprint, inv: &Inventory, near: &NearChests) -> u32 {
    let have = |x: &str| inv.counts.get(x).copied().unwrap_or(0).saturating_add(near.count(x));
    idlecore_core::gather::max_times(b.recipe.inputs, have)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gear_speaks_portuguese() {
        assert_eq!(gear_label("Iron Sword"), "Espada de ferro");
        assert_eq!(gear_label("Iron Sword of the Fox"), "Espada de ferro da Raposa");
        assert_eq!(gear_label("Charm of Dawn"), "Amuleto da Aurora");
        assert_eq!(gear_label("Charm"), "Amuleto");
        for w in idlecore_core::player_combat::weapons().iter().skip(1) {
            assert_ne!(gear_label(&w.name), w.name);
        }
        for a in idlecore_core::player_combat::armors() {
            assert_ne!(gear_label(&a.name), a.name);
        }
    }

    #[test]
    fn arcane_items_have_portuguese_labels() {
        assert_eq!(item_label("Arcane:baixo"), "Aprimoramento Arcano (baixo)");
        assert_eq!(display_label("Arcane:altissimo"), "Aprimoramento Arcano (altíssimo)");
    }

    #[test]
    fn quantity_buttons_send_what_they_promise() {
        assert_eq!(times_label(1, 0), "Criar");
        assert_eq!(times_label(5, 0), "×5");
        assert_eq!(times_label(MAX_TIMES, 12), "Máx 12");
        assert_eq!(times_to_send(5, 4), None);
        assert_eq!(times_to_send(5, 9), Some(5));
        assert_eq!(times_to_send(MAX_TIMES, 9), Some(9));
        assert_eq!(times_to_send(MAX_TIMES, 0), None);
    }

    #[test]
    fn chests_feed_recipes() {
        let mut near = NearChests::default();
        near.totals.insert(cr::FIBER.into(), 7);
        near.totals.insert(cr::WOOD.into(), 500);
        near.totals.insert(cr::STONE.into(), 500);
        let mut inv = Inventory::default();
        inv.counts.insert(cr::FIBER.into(), 2);
        assert_eq!(craftable_times(&bp::get("rope").unwrap(), &inv, &near), 3);
        inv.counts.insert(cr::FIBER.into(), u64::MAX);
        assert_eq!(craftable_times(&bp::get("rope").unwrap(), &inv, &near), idlecore_core::gather::MAX_CRAFT_BATCH);
    }

    #[test]
    fn every_ingredient_has_a_translated_label() {
        let missing: Vec<&str> = RECIPES.iter().flat_map(|r| r.inputs.iter().map(|(i, _)| *i)).filter(|i| item_label(i) == *i).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
}
