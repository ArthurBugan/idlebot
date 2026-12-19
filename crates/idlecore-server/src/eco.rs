use spacetimedb::{ReducerContext, Table};
use crate::types::{now_secs, hex_tile, player, POLLUTION_RESPAWN_SECS};

pub fn hourly_eco_tick(ctx: &ReducerContext) {
    let now = now_secs(ctx);
    let day_scale = 1.0 / 24.0;

    let hex_ids: Vec<u64> = ctx.db.hex_tile().iter().map(|h| h.hex_id).collect();
    let mut repolluted = 0u64;
    let mut decayed = 0u64;

    for id in hex_ids {
        let Some(mut hex) = ctx.db.hex_tile().hex_id().find(id) else {
            continue;
        };
        if hex.terrain == "Water" {
            continue;
        }

        let mut changed = false;

        if hex.eco_rating > 0 {
            let delta = ((now.saturating_sub(hex.last_interaction)) as f64 / 86_400.0).floor() as i32;
            if delta > 0 {
                hex.eco_rating = (hex.eco_rating - delta).max(0);
                changed = true;
                decayed += 1;
            }
        }
        let _ = day_scale;

        if !hex.is_polluted
            && hex.cleaned_at.is_some()
            && now.saturating_sub(hex.last_interaction) >= POLLUTION_RESPAWN_SECS
            && hex.eco_rating < 50
        {
            hex.is_polluted = true;
            hex.eco_rating = 10;
            changed = true;
            repolluted += 1;
            tracing::info!("ECO-TICK: hex {id} re-polluted (48h neglect)");
        }

        if let Some(cleaned) = hex.cleaned_at {
            if cleaned + POLLUTION_RESPAWN_SECS <= now && !hex.is_polluted && changed {
                let _ = cleaned;
            }
        }

        if changed {
            ctx.db.hex_tile().hex_id().update(hex);
        }
    }

    tracing::info!("ECO-TICK: {decayed} hexes decayed, {repolluted} re-polluted");
}

pub fn weekly_audit(ctx: &ReducerContext) {
    let total_gold: u64 = ctx.db.player().iter().map(|p| p.gold).sum();
    let total_xp: u64 = ctx.db.player().iter().map(|p| p.total_xp).sum();
    tracing::info!(
        "AUDIT: {} players, {total_gold}G in circulation, {total_xp} total XP",
        ctx.db.player().iter().count()
    );
}
