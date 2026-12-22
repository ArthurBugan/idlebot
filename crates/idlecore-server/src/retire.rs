use std::collections::BTreeMap;

use spacetimedb::{ReducerContext, Table};

use idlecore_core::housing as hs;
use idlecore_core::retired as old;

use crate::objects::add_item;
use crate::types::{
    capital, chest_item, defense_structure, ground_item, mob, player, player_item, raid_wave, scheduled_raid_tick,
    scroll_listing, territory, DefenseStructure,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Package {
    pub gold: u64,
    pub xp: u64,
    pub items: BTreeMap<String, u64>,
}

impl Package {
    fn add(&mut self, cost: &[(&'static str, u64)]) {
        for (item, n) in cost {
            *self.items.entry(item.to_string()).or_default() += n;
        }
    }

    fn capital(&mut self, level: u32) {
        self.gold += old::capital_gold(level);
    }

    fn land(&mut self, claimed_at: u64, capital_placed_at: Option<u64>) {
        if capital_placed_at.is_some_and(|at| at != claimed_at) {
            self.add(&old::CLAIM_COST);
        }
    }

    fn building(&mut self, kind: &str, level: u8, bucket: u64) {
        self.add(old::building_cost(kind));
        self.xp += old::invested_xp(level, bucket);
    }

    fn useless_item(&mut self, item: &str, count: u64) -> bool {
        let Some(gold) = old::item_gold(item) else { return false };
        self.gold += gold * count;
        true
    }
}

type Owed = BTreeMap<String, Package>;

fn collect_land(ctx: &ReducerContext, owed: &mut Owed) {
    let mut placed = BTreeMap::new();
    for c in ctx.db.capital().iter().collect::<Vec<_>>() {
        placed.insert(c.capital_id, c.placed_at);
        if !c.destroyed {
            owed.entry(c.owner).or_default().capital(c.level);
        }
        ctx.db.capital().capital_id().delete(c.capital_id);
    }
    for t in ctx.db.territory().iter().collect::<Vec<_>>() {
        owed.entry(t.owner).or_default().land(t.claimed_at, placed.get(&t.capital_id).copied());
        ctx.db.territory().hex_id().delete(t.hex_id);
    }
    for w in ctx.db.raid_wave().iter().collect::<Vec<_>>() {
        ctx.db.raid_wave().wave_id().delete(w.wave_id);
    }
    for m in ctx.db.mob().mob_by_capital().filter(1u64..).collect::<Vec<_>>() {
        ctx.db.mob().mob_id().delete(m.mob_id);
    }
}

fn collect_buildings(ctx: &ReducerContext, owed: &mut Owed) -> Vec<DefenseStructure> {
    let mut chests = Vec::new();
    for s in ctx.db.defense_structure().iter().collect::<Vec<_>>() {
        if s.kind == hs::CHEST {
            chests.push(s);
        } else {
            owed.entry(s.owner).or_default().building(&s.kind, s.level, s.total_xp);
            ctx.db.defense_structure().structure_id().delete(s.structure_id);
        }
    }
    chests
}

fn collect_items(ctx: &ReducerContext, owed: &mut Owed) {
    for i in ctx.db.player_item().iter().filter(|i| old::item_gold(&i.item).is_some()).collect::<Vec<_>>() {
        owed.entry(i.player).or_default().useless_item(&i.item, i.count);
        ctx.db.player_item().key().delete(i.key);
    }
    for i in ctx.db.chest_item().iter().filter(|i| old::item_gold(&i.item).is_some()).collect::<Vec<_>>() {
        if let Some(chest) = ctx.db.defense_structure().structure_id().find(i.structure_id) {
            owed.entry(chest.owner).or_default().useless_item(&i.item, i.count);
        }
        ctx.db.chest_item().key().delete(i.key);
    }
    for l in ctx.db.scroll_listing().iter().filter(|l| old::item_gold(&l.item).is_some()).collect::<Vec<_>>() {
        owed.entry(l.seller).or_default().useless_item(&l.item, 1);
        ctx.db.scroll_listing().listing_id().delete(l.listing_id);
    }
    for g in ctx.db.ground_item().iter().filter(|g| old::item_gold(&g.kind).is_some()).collect::<Vec<_>>() {
        ctx.db.ground_item().drop_id().delete(g.drop_id);
    }
}

fn pay(ctx: &ReducerContext, address: &str, p: &Package) {
    for (item, n) in &p.items {
        add_item(ctx, address, item, *n);
    }
    let Some(mut row) = crate::economy::find_player(ctx, address) else { return };
    row.total_xp = row.total_xp.saturating_add(p.xp);
    row.level = row.level.max(idlecore_core::progression::calculate_level(row.total_xp).min(idlecore_core::zones::LEVEL_CAP));
    ctx.db.player().address().update(row.clone());
    if p.gold > 0 {
        crate::economy::add_gold(ctx, &mut row, p.gold, "capital_refund");
    }
}

pub fn run(ctx: &ReducerContext) {
    let mut owed = Owed::new();
    collect_items(ctx, &mut owed);
    collect_land(ctx, &mut owed);
    let chests = collect_buildings(ctx, &mut owed);
    for (address, package) in &owed {
        tracing::info!("CAPITAL-REFUND {address} gold={} xp={} items={:?}", package.gold, package.xp, package.items);
        pay(ctx, address, package);
    }
    for chest in chests {
        crate::housing::adopt_chest(ctx, chest);
    }
    for row in ctx.db.scheduled_raid_tick().iter().collect::<Vec<_>>() {
        ctx.db.scheduled_raid_tick().scheduled_id().delete(row.scheduled_id);
    }
    tracing::info!("CAPITAL-RETIRED {} players compensated", owed.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_land_was_free_and_claimed_land_is_paid_back() {
        let mut p = Package::default();
        p.land(100, Some(100));
        assert_eq!(p, Package::default());
        p.land(150, Some(100));
        p.land(150, None);
        assert_eq!(p.items, BTreeMap::from([("Wood".to_string(), 5), ("Stone".to_string(), 3)]));
    }

    #[test]
    fn buildings_give_back_price_and_xp() {
        let mut p = Package::default();
        p.building("ArrowTower", 2, 30);
        p.building("WoodWall", 1, 0);
        assert_eq!(p.items, BTreeMap::from([("Wood".to_string(), 13), ("Stone".to_string(), 4), ("MetalPart".to_string(), 1)]));
        assert_eq!((p.xp, p.gold), (130, 0));
    }

    #[test]
    fn capital_and_leftover_items_become_gold() {
        let mut p = Package::default();
        p.capital(3);
        assert!(p.useless_item("Scroll:build:Ballista", 2));
        assert!(!p.useless_item("Wood", 50));
        assert_eq!(p.gold, old::capital_gold(3) + 2 * old::SCROLL_GOLD);
        assert!(p.items.is_empty());
    }
}
