use super::*;
use crate::net::gen::item_lock_table::ItemLockTableAccess;

pub(super) const OLD_TOTAL: usize = 36;

pub(super) fn layout_key(address: &str) -> String {
    let safe: String = address.chars().filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect();
    format!("idlebot_inventory_{safe}")
}

pub fn encode_layout(slots: &[Option<String>]) -> String {
    serde_json::to_string(slots).unwrap_or_default()
}

pub fn decode_layout(text: &str) -> Option<[Option<String>; TOTAL_SLOTS]> {
    let saved: Vec<Option<String>> = serde_json::from_str(text).ok()?;
    let moved = if saved.len() == OLD_TOTAL { HOTBAR_BASE + ROW - OLD_TOTAL } else { 0 };
    let mut out: [Option<String>; TOTAL_SLOTS] = std::array::from_fn(|_| None);
    let mut seen = std::collections::HashSet::new();
    for (i, slot) in saved.into_iter().take(TOTAL_SLOTS).enumerate() {
        let i = if i >= OLD_TOTAL - ROW { i + moved } else { i };
        if let Some(name) = slot {
            if seen.insert(name.clone()) {
                out[i] = Some(name);
            }
        }
    }
    Some(out)
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn load_layout(address: &str) -> Option<String> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    std::fs::read_to_string(std::path::Path::new(&home).join(format!(".{}.json", layout_key(address)))).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn store_layout(address: &str, text: &str) {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let _ = std::fs::write(std::path::Path::new(&home).join(format!(".{}.json", layout_key(address))), text);
}

#[cfg(target_arch = "wasm32")]
pub(super) fn load_layout(address: &str) -> Option<String> {
    web_sys::window()?.local_storage().ok()??.get_item(&layout_key(address)).ok()?
}

#[cfg(target_arch = "wasm32")]
pub(super) fn store_layout(address: &str, text: &str) {
    if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
        let _ = storage.set_item(&layout_key(address), text);
    }
}

pub fn settle_slots(
    slots: &mut [Option<String>; TOTAL_SLOTS],
    counts: &std::collections::HashMap<String, u64>,
    gear: &std::collections::HashMap<String, GearInfo>,
) {
    let mut placed: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut vacated: Vec<usize> = Vec::new();
    for (i, slot) in slots.iter_mut().enumerate() {
        match slot {
            Some(name) if counts.contains_key(name) => {
                placed.insert(name.clone());
            }
            Some(_) => {
                vacated.push(i);
                *slot = None;
            }
            None => {}
        }
    }

    let mut names: Vec<&String> = counts.keys().collect();
    names.sort();
    for name in names {
        if placed.contains(name) {
            continue;
        }
        let piece = gear.get(name).cloned();
        if piece.is_some() {
            if let Some(pos) = vacated.iter().position(|i| slots[*i].is_none()) {
                let i = vacated.remove(pos);
                slots[i] = Some(name.clone());
                continue;
            }
        }
        let bag_first = piece.is_some();
        let target = if bag_first {
            (0..HOTBAR_BASE).chain(HOTBAR_BASE..TOTAL_SLOTS).find(|i| slots[*i].is_none())
        } else {
            (HOTBAR_BASE..TOTAL_SLOTS).chain(0..HOTBAR_BASE).find(|i| slots[*i].is_none())
        };
        if let Some(i) = target {
            slots[i] = Some(name.clone());
        }
    }
}

#[derive(Default)]
pub(super) struct LayoutMemory {
    pub(super) restored_for: Option<String>,
    pub(super) last_saved: String,
}

pub(super) fn sync_inventory(
    time: Res<Time>,
    net: Res<crate::net::plugin::Net>,
    mut inv: ResMut<Inventory>,
    mut next_run: Local<f64>,
    mut layout: Local<LayoutMemory>,
) {
    if time.elapsed_secs_f64() < *next_run {
        return;
    }
    *next_run = time.elapsed_secs_f64() + 0.25;
    let conn_guard = net.conn.lock().unwrap();
    let Some(conn) = conn_guard.as_ref() else { return };
    let Some(mine) = net.address.clone() else { return };
    let before = inv.clone();
    refresh_bag(inv.bypass_change_detection(), conn, mine, &mut layout);
    if *inv != before {
        inv.set_changed();
    }
}

fn refresh_bag(inv: &mut Inventory, conn: &crate::net::gen::DbConnection, mine: String, layout: &mut LayoutMemory) {
    inv.counts.clear();
    for row in conn.db.player_item().iter() {
        if row.player == mine && row.count > 0 {
            inv.counts.insert(row.item.clone(), row.count);
        }
    }
    for row in conn.db.player_vehicle().iter() {
        if row.player == mine {
            inv.counts.entry(row.vehicle_type.clone()).or_insert(1);
        }
    }
    ARROWS.store(inv.counts.get("Arrow").copied().unwrap_or(0), std::sync::atomic::Ordering::Relaxed);
    let mut gear = std::collections::HashMap::new();
    let ups: std::collections::HashMap<u64, (u8, u32)> =
        conn.db.gear_upgrade().iter().filter(|u| u.owner == mine).map(|u| (u.gear_id, (u.level, u.progress))).collect();
    for g in conn.db.gear().iter() {
        if g.owner == mine {
            let key = gear_key(g.gear_id);
            inv.counts.insert(key.clone(), 1);
            gear.insert(
                key,
                GearInfo {
                    id: g.gear_id,
                    slot: g.slot,
                    weapon_id: g.weapon_id,
                    base: g.base.clone(),
                    name: g.name.clone(),
                    rarity: g.rarity,
                    item_level: g.item_level,
                    dmg: g.dmg,
                    def: g.def,
                    hp: g.hp,
                    crit_pct: g.crit_pct,
                    equipped: g.equipped,
                    plus: ups.get(&g.gear_id).map(|u| u.0).unwrap_or(0),
                    progress: ups.get(&g.gear_id).map(|u| u.1).unwrap_or(0),
                },
            );
        }
    }
    if inv.gear != gear {
        inv.gear = gear;
    }
    let locked: std::collections::HashSet<String> = conn.db.item_lock().iter().filter(|l| l.player == mine).map(|l| l.item).collect();
    if inv.locked != locked {
        inv.locked = locked;
    }

    let mut counts = inv.counts.clone();
    counts.retain(|name, _| !inv.gear.get(name).is_some_and(|g| g.equipped));
    if counts.is_empty() {
        inv.slots = std::array::from_fn(|_| None);
        layout.restored_for = None;
        return;
    }
    let restored = layout.restored_for.as_deref() == Some(mine.as_str());
    if !restored {
        if let Some(saved) = load_layout(&mine).as_deref().and_then(decode_layout) {
            inv.slots = saved;
        }
        layout.last_saved = encode_layout(&inv.slots);
        layout.restored_for = Some(mine.clone());
    }
    inv.land();
    let mut slots = std::mem::replace(&mut inv.slots, std::array::from_fn(|_| None));
    settle_slots(&mut slots, &counts, &inv.gear);
    inv.slots = slots;
    if layout.restored_for.as_deref() == Some(mine.as_str()) && inv.picked.is_none() {
        let text = encode_layout(&inv.slots);
        if text != layout.last_saved {
            store_layout(&mine, &text);
            layout.last_saved = text;
        }
    }
}
