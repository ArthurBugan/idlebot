use idlecore_core::notices as nt;
use spacetimedb::ReducerContext;
use crate::types::{now_secs, player, Player};
use idlecore_core::ledger as lg;

pub fn spend_gold(
    ctx: &ReducerContext,
    p: &mut Player,
    amount: u64,
    action: &str,
) -> Result<(), String> {
    if p.gold < amount {
        return Err(nt::GOLD_SHORT.with(&[&amount]));
    }
    p.gold -= amount;
    p.lifetime_gold_spent = p.lifetime_gold_spent.saturating_add(amount);
    p.last_spend = now_secs(ctx);
    record(ctx, p, action, -(amount as i64), 0, 0);
    ctx.db.player().address().update(p.clone());
    Ok(())
}

pub fn add_gold(ctx: &ReducerContext, p: &mut Player, amount: u64, action: &str) {
    p.gold = p.gold.saturating_add(amount);
    p.lifetime_gold_earned = p.lifetime_gold_earned.saturating_add(amount);
    record(ctx, p, action, amount as i64, 0, 0);
    ctx.db.player().address().update(p.clone());
}

impl Player {
    pub fn on_curve(mut self) -> Self {
        self.total_xp = idlecore_core::progression::on_curve(self.total_xp, self.xp_curve);
        self.xp_curve = self.xp_curve.max(idlecore_core::progression::CURVE);
        self
    }
}

pub fn add_xp(ctx: &ReducerContext, p: &mut Player, amount: u64, action: &str) -> bool {
    *p = p.clone().on_curve();
    if let Some(prof) = idlecore_core::professions::Prof::of_action(action) {
        crate::professions::gain(ctx, &p.address, prof, amount * idlecore_core::professions::XP_PER_ACTION_XP);
    }
    let amount = if p.rested_until > crate::types::now_secs(ctx) {
        amount + (amount * crate::housing::rested_xp_pct(ctx, p)).div_ceil(100)
    } else {
        amount
    };
    p.total_xp = p.total_xp.saturating_add(amount);
    let new_level = idlecore_core::progression::calculate_level(p.total_xp).min(idlecore_core::zones::LEVEL_CAP);
    let old_level = p.level;
    let leveled = new_level > old_level;
    if leveled {
        p.level = new_level;
        tracing::info!(
            "LEVEL_UP player={} new_level={} total_xp={}",
            p.address,
            new_level,
            p.total_xp
        );
    }
    record(ctx, p, action, 0, amount as i64, 0);
    ctx.db.player().address().update(p.clone());
    if leveled {
        crate::powers::celebrate(ctx, &p.address, old_level, new_level);
        crate::announce::leveled(ctx, &p.address, new_level);
        if idlecore_core::live::is_live(&p.address) {
            crate::live::leveled(ctx, &p.address, new_level);
        }
        crate::loot::refresh_stats(ctx, &p.address);
        if let Some(fresh) = find_player(ctx, &p.address) {
            *p = fresh;
        }
        if crate::combat::is_alive(p, now_secs(ctx)) {
            p.player_hp = crate::combat::max_hp_of(p);
        }
        let gold = (old_level + 1..=new_level).map(idlecore_core::talents::level_gold).sum();
        add_gold(ctx, p, gold, "level_gift");
    }
    leveled
}

pub fn add_purity(ctx: &ReducerContext, p: &mut Player, amount: u32) {
    p.eco_points = p.eco_points.saturating_add(amount);
    record(ctx, p, "purify", 0, 0, i64::from(amount));
    ctx.db.player().address().update(p.clone());
}

fn record(ctx: &ReducerContext, p: &Player, action: &str, gold: i64, xp: i64, eco: i64) {
    for (what, change, left) in [(lg::GOLD, gold, p.gold), (lg::XP, xp, p.total_xp), (lg::PURITY, eco, u64::from(p.eco_points))] {
        crate::ledger::note(ctx, &p.address, what, action, change, left);
    }
}

pub fn find_player(ctx: &ReducerContext, address: &str) -> Option<Player> {
    ctx.db.player().address().find(address.to_string()).map(Player::on_curve)
}
