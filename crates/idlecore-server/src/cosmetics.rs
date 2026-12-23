use spacetimedb::{ReducerContext, Table};
use crate::economy::spend_gold;
use crate::types::{now_secs, player, player_cosmetic, CosmeticOwned};

pub fn catalog() -> [(&'static str, &'static str, u64, u32); 6] {
    [
        ("Hat", "Basic", 200, 0),
        ("Hat", "Premium", 800, 100),
        ("Aura", "Basic", 500, 0),
        ("Aura", "Premium", 2_000, 1_000),
        ("Trail", "Basic", 300, 0),
        ("Trail", "Premium", 1_200, 500),
    ]
}

pub fn buy_cosmetic(
    ctx: &ReducerContext,
    address: &str,
    category: &str,
    tier: &str,
) -> Result<String, String> {
    let Some(&(cat, t, gold_cost, purity)) = catalog().iter().find(|(c, t, _, _)| *c == category && *t == tier)
    else {
        return Err("Unknown cosmetic".to_string());
    };

    let mut p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;

    if p.eco_points < purity {
        return Err(format!("Requer {purity} pontos de purificação (você tem {})", p.eco_points));
    }

    let owned = ctx
        .db
        .player_cosmetic()
        .iter()
        .any(|c| c.player == p.address && c.category == cat && c.tier == t);
    if owned {
        return Err("Cosmetic already owned".to_string());
    }

    spend_gold(ctx, &mut p, gold_cost, "buy_cosmetic")?;

    let cid = ctx.db.player_cosmetic().insert(CosmeticOwned {
        cosmetic_id: 0,
        player: p.address.clone(),
        category: cat.to_string(),
        tier: t.to_string(),
        purchased_at: now_secs(ctx),
        equipped: false,
    });

    let cid = cid.cosmetic_id;
    tracing::info!("COSMETIC: {} bought {cat}/{t} (id {})", address, cid);
    Ok(format!("Purchased {cat} ({t})"))
}

pub fn equip_cosmetic(ctx: &ReducerContext, address: &str, cosmetic_id: u32) -> Result<(), String> {
    let p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;

    let Some(mut c) = ctx
        .db
        .player_cosmetic()
        .cosmetic_id()
        .find(cosmetic_id)
    else {
        return Err("Cosmetic not found".to_string());
    };
    if c.player != p.address {
        return Err("Not your cosmetic".to_string());
    }

    for mut other in ctx.db.player_cosmetic().iter() {
        if other.player == p.address && other.category == c.category && other.equipped {
            other.equipped = false;
            ctx.db.player_cosmetic().cosmetic_id().update(other);
        }
    }
    let entry = format!("{}/{}", c.category, c.tier);
    c.equipped = true;
    ctx.db.player_cosmetic().cosmetic_id().update(c);

    let mut equipped: Vec<String> = serde_json::from_str(&p.cosmetics).unwrap_or_default();
    equipped.retain(|e| e != &entry);
    equipped.push(entry);
    let mut p = p;
    p.cosmetics = serde_json::to_string(&equipped).unwrap();
    ctx.db.player().address().update(p);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_costs_gold_and_only_premium_needs_purity() {
        for (_, tier, gold, purity) in catalog() {
            assert!(gold > 0);
            assert_eq!(purity > 0, tier == "Premium");
        }
    }
}
