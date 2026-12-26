use super::*;

#[derive(Resource, Default)]
pub struct ItemIcons {
    pub by_item: std::collections::HashMap<String, Handle<Image>>,
}

pub fn load_item_icons(
    mut commands: Commands,
    props: Option<Res<crate::world_floor::PropTextures>>,
    td: Option<Res<crate::net::td::TdTextures>>,
    sliced: Res<crate::slice::SlicedAtlas>,
    requests: Res<crate::slice::SliceRequests>,
    assets: Res<AssetServer>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    let Some(props) = props.as_ref() else { return };
    if !props.ready {
        return;
    }
    let Some(td) = td.filter(|t| t.ready) else {
        return;
    };
    let mut by_item = std::collections::HashMap::new();
    by_item.insert(cr::SEED.to_string(), props.icon_seed.clone());
    by_item.insert(cr::WOOD.to_string(), props.icon_wood.clone());
    by_item.insert(cr::STONE.to_string(), props.icon_stone.clone());
    by_item.insert(cr::GRASS.to_string(), props.icon_grass.clone());
    by_item.insert(cr::LOG.to_string(), props.icon_log.clone());
    by_item.insert(cr::PICKAXE.to_string(), props.icon_pickaxe.clone());
    by_item.insert(cr::AXE.to_string(), props.icon_axe.clone());
    by_item.insert(cr::SHOVEL.to_string(), props.icon_shovel.clone());
    by_item.insert(cr::HOE.to_string(), props.icon_hoe.clone());
    by_item.insert(cr::WATERING_CAN.to_string(), props.icon_watering_can.clone());
    by_item.insert(cr::WORKBENCH.to_string(), props.bench.clone());
    by_item.insert(cr::METAL_PART.to_string(), td.icon_part.clone());
    by_item.insert("Bone".to_string(), td.icon_bone.clone());
    by_item.insert("SlimeGel".to_string(), td.icon_gel.clone());
    by_item.insert("Arrow".to_string(), props.icon_arrow_item.clone());
    for w in idlecore_core::player_combat::weapons() {
        if let Some(icon) = props.weapon_icons.get(&w.name) {
            by_item.insert(w.name.clone(), icon.clone());
        }
    }
    for a in idlecore_core::player_combat::armors() {
        if let Some(icon) = props.armor_icons.get(&a.name) {
            by_item.insert(a.name.clone(), icon.clone());
        }
    }
    by_item.insert("Charm".to_string(), td.icon_part.clone());
    by_item.insert("Horse".to_string(), props.icon_horse.clone());
    use crate::world_floor::atlas as a;
    use idlecore_core::crafting as cr;
    let extra = [
        (cr::STICK, a::ICON_STICK),
        (cr::FIBER, a::G_TUFT),
        (cr::PEBBLE, a::ICON_PEBBLE),
        (cr::ROPE, a::ICON_ROPE),
        (cr::LEATHER, a::ICON_LEATHER),
        (cr::FEATHER, a::ICON_FEATHER),
        (cr::SPORE, a::ICON_SPORE),
        (cr::MUSHROOM, a::G_MUSH_TAN),
        (cr::COAL, a::ICON_COAL),
        (cr::COPPER_ORE, a::ICON_COPPER_ORE),
        (cr::IRON_ORE, a::ICON_IRON_ORE),
        (cr::COPPER_INGOT, a::ICON_COPPER_INGOT),
        (cr::IRON_INGOT, a::ICON_IRON_INGOT),
        (cr::GOLD_ORE, a::ICON_GOLD_ORE),
        (cr::GOLD_INGOT, a::ICON_GOLD_INGOT),
        (cr::BANDAGE, a::ICON_BANDAGE),
        (cr::POTION, a::ICON_POTION),
        (cr::FURNACE, a::FURNACE),
        (cr::ANVIL, a::ANVIL),
        (idlecore_core::mounts::BOAT, a::ICON_BOAT),
    ];
    let mut wanted: Vec<(String, String)> = idlecore_core::shop::DECOR.iter().map(|g| (g.item.to_string(), g.item.to_string())).collect();
    wanted.extend(extra.iter().map(|(item, key)| (item.to_string(), key.to_string())));
    wanted.extend(idlecore_core::landmarks::REGIONS.iter().map(|r| (r.relic.to_string(), r.relic.to_string())));
    wanted.extend(crate::food_art::icon_items().into_iter().map(|item| {
        let key = crate::food_art::item_key(&item);
        (item, key)
    }));
    let Some((found, missing)) = pick_icons(wanted, &sliced.items, |k| requests.waiting_on(k, &assets)) else { return };
    if !missing.is_empty() {
        warn!("item icons missing from the atlas: {}", missing.join(", "));
    }
    by_item.extend(found);
    for (piece, wood_name) in [("Helmet", "Wood Helmet"), ("Chestplate", "Wood Chestplate"), ("Leggings", "Wood Leggings"), ("Boots", "Wood Boots")] {
        if let Some(icon) = by_item.get(wood_name).cloned() {
            by_item.insert(format!("Leather {piece}"), icon);
        }
    }
    commands.insert_resource(ItemIcons { by_item });
    *done = true;
}

fn pick_icons(
    wanted: Vec<(String, String)>,
    atlas: &std::collections::HashMap<String, Handle<Image>>,
    waiting: impl Fn(&str) -> bool,
) -> Option<(Vec<(String, Handle<Image>)>, Vec<String>)> {
    if wanted.iter().any(|(_, key)| !atlas.contains_key(key) && waiting(key)) {
        return None;
    }
    let mut found = Vec::new();
    let mut missing = Vec::new();
    for (item, key) in wanted {
        match atlas.get(&key) {
            Some(h) => found.push((item, h.clone())),
            None => missing.push(key),
        }
    }
    Some((found, missing))
}

pub(super) fn item_badge(item: &str) -> (Color, &'static str) {
    match item {
        cr::SEED => (Color::srgb(0.52, 0.78, 0.34), "Se"),
        cr::WOOD => (Color::srgb(0.72, 0.50, 0.28), "Wo"),
        cr::STONE => (Color::srgb(0.68, 0.68, 0.74), "St"),
        cr::GRASS => (Color::srgb(0.45, 0.72, 0.32), "Gr"),
        cr::LOG => (Color::srgb(0.55, 0.38, 0.22), "Lo"),
        cr::WORKBENCH => (Color::srgb(0.80, 0.62, 0.34), "Wb"),
        cr::PICKAXE => (Color::srgb(0.55, 0.62, 0.72), "Pi"),
        cr::AXE => (Color::srgb(0.62, 0.55, 0.45), "Ax"),
        cr::SHOVEL => (Color::srgb(0.50, 0.58, 0.62), "Sh"),
        cr::HOE => (Color::srgb(0.58, 0.50, 0.58), "Ho"),
        cr::WATERING_CAN => (Color::srgb(0.45, 0.62, 0.85), "Wc"),
        "Horse" => (Color::srgb(0.40, 0.44, 0.54), "Ho"),
        "Bicycle" => (Color::srgb(0.40, 0.44, 0.54), "Ca"),
        "Car" => (Color::srgb(0.40, 0.44, 0.54), "Ca"),
        "Scooter" => (Color::srgb(0.40, 0.44, 0.54), "Sc"),
        "Motorcycle" => (Color::srgb(0.40, 0.44, 0.54), "Mo"),
        "Boat" => (Color::srgb(0.40, 0.44, 0.54), "Bo"),
        "Airplane" => (Color::srgb(0.40, 0.44, 0.54), "Ai"),
        _ => (Color::srgb(0.6, 0.6, 0.65), "?"),
    }
}

pub fn item_tint(name: &str) -> Color {
    match idlecore_core::upgrade::grade_of_item(name) {
        Some(g) => {
            let [r, gr, b] = g.tint();
            Color::srgb(r, gr, b)
        }
        None if name == cr::GRASS => Color::srgb(0.42, 0.72, 0.38),
        None => Color::WHITE,
    }
}

pub fn plus_badge(g: &GearInfo) -> String {
    match (g.plus, g.equipped) {
        (0, true) => "E".to_string(),
        (0, false) => String::new(),
        (n, _) => format!("+{n}"),
    }
}

pub fn upgrade_line(g: &GearInfo) -> Option<String> {
    if g.plus == 0 {
        return None;
    }
    let (dmg, def) = idlecore_core::upgrade::apply(g.slot, base_damage(g), g.dmg, g.def, g.plus);
    let (gain, stat) = if idlecore_core::upgrade::boosts_damage(g.slot) { (dmg - g.dmg, "dano") } else { (def - g.def, "defesa") };
    Some(format!("Aprimoramento +{}: +{gain} {stat}", g.plus))
}

fn base_damage(g: &GearInfo) -> u32 {
    idlecore_core::player_combat::weapon(g.weapon_id).filter(|_| g.slot == ac::SLOT_WEAPON).map_or(0, |w| w.dmg)
}

pub(super) fn gear_facts(g: &GearInfo) -> Vec<String> {
    let mut lines = vec![
        idlecore_core::upgrade::plus_name(&crate::net::forge::gear_label(&g.name), g.plus),
        format!(
            "{} · {} · nível {}",
            crate::net::loot::rarity_label(g.rarity),
            ac::slot_name(g.slot),
            g.item_level
        ),
    ];
    if g.item_level > 2 {
        lines.push(format!("Requer nível {}", g.item_level - 2));
    }
    if g.slot == ac::SLOT_WEAPON {
        if let Some(w) = idlecore_core::player_combat::weapon(g.weapon_id) {
            lines.push(format!("Dano base {}", w.dmg));
        }
        if let Some(effect) = idlecore_core::materials::effect_of(g.weapon_id) {
            lines.push(effect.describe());
        }
    }
    let mut bonus = Vec::new();
    if g.dmg > 0 {
        bonus.push(format!("+{} dano", g.dmg));
    }
    if g.def > 0 {
        bonus.push(format!("+{} defesa", g.def));
    }
    if g.hp > 0 {
        bonus.push(format!("+{} vida", g.hp));
    }
    if g.crit_pct > 0 {
        bonus.push(format!("{}% crítico", g.crit_pct));
    }
    if !bonus.is_empty() {
        lines.push(bonus.join(" · "));
    }
    if let Some((power, n)) = idlecore_core::powers::item_power(&g.name, g.rarity) {
        lines.push(format!("Efeito único: {}", power.describe(n)));
    }
    if let Some(line) = upgrade_line(g) {
        lines.push(line);
    }
    if g.progress > 0 {
        lines.push(format!("Progresso arcano {}%", g.progress));
    }
    lines
}

pub(super) fn gear_tooltip(g: &GearInfo) -> String {
    let mut lines = gear_facts(g);
    lines.push(if g.equipped { "Equipado".to_string() } else { String::new() });
    if crate::touch::is_touch_device() {
        lines.retain(|l| !l.is_empty());
        return lines.join("\n");
    }
    lines.push(crate::settings::hint(&format!(
        "[Botão direito] {} · [Shift + direito] Desmontar",
        if g.equipped { "Tirar" } else { "Equipar" }
    )));
    lines.retain(|l| !l.is_empty());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn atlas(keys: &[&str]) -> std::collections::HashMap<String, Handle<Image>> {
        keys.iter().map(|k| (k.to_string(), Handle::default())).collect()
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(i, k)| (i.to_string(), k.to_string())).collect()
    }

    #[test]
    fn one_missing_key_keeps_the_other_icons() {
        let (found, missing) = pick_icons(pairs(&[("Stick", "a"), ("Rope", "gone"), ("Coal", "c")]), &atlas(&["a", "c"]), |_| false).unwrap();
        let names: Vec<&str> = found.iter().map(|(i, _)| i.as_str()).collect();
        assert_eq!(names, ["Stick", "Coal"]);
        assert_eq!(missing, ["gone"]);
    }

    #[test]
    fn a_key_still_slicing_makes_it_wait() {
        assert!(pick_icons(pairs(&[("Stick", "a"), ("Rope", "b")]), &atlas(&["a"]), |k| k == "b").is_none());
        assert!(pick_icons(pairs(&[("Stick", "a")]), &atlas(&["a"]), |_| true).is_some());
    }
}
