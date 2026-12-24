use crate::economy::{add_xp, find_player};
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{fishing_cast, now_ms, FishingCast};
use idlecore_core::fishing as fi;
use spacetimedb::{ReducerContext, Table};

pub fn cast(ctx: &ReducerContext, address: &str, x: f64, y: f64) -> Result<(), String> {
    let address = address.to_lowercase();
    let p = find_player(ctx, &address).ok_or("Player not found")?;
    if !crate::combat::is_alive(&p, crate::types::now_secs(ctx)) {
        return Err("Morto".to_string());
    }
    if crate::vehicles::swimming(&p) {
        return Err(idlecore_core::mounts::NO_SWIM_WORK.to_string());
    }
    if count_item(ctx, &address, fi::FISHING_ROD) == 0 {
        return Err("Precisa de uma Vara de pesca".to_string());
    }
    if (x - p.position_x).hypot(y - p.position_y) > fi::CAST_REACH {
        return Err("Longe demais da água".to_string());
    }
    let (q, r) = crate::movement::tile_at(x, y);
    if fi::water_at_tile(q, r).is_none() {
        return Err("Jogue a linha na água".to_string());
    }
    let now = now_ms(ctx);
    let baited = remove_item(ctx, &address, idlecore_core::crafting::BAIT, 1);
    let wait = idlecore_core::weather::bite_ms(fi::bite_delay_ms(ctx.random::<u64>()), idlecore_core::weather::at(q, r, now / 1_000));
    let row = FishingCast { address: address.clone(), x, y, cast_at_ms: now, bite_at_ms: now + wait, baited };
    if ctx.db.fishing_cast().address().find(&address).is_some() {
        ctx.db.fishing_cast().address().update(row);
    } else {
        ctx.db.fishing_cast().insert(row);
    }
    Ok(())
}

pub fn reel(ctx: &ReducerContext, address: &str) -> Result<String, String> {
    let address = address.to_lowercase();
    let row = ctx.db.fishing_cast().address().find(&address).ok_or("Nenhuma linha na água")?;
    ctx.db.fishing_cast().address().delete(&address);
    let mut p = find_player(ctx, &address).ok_or("Player not found")?;
    match fi::reel_result(now_ms(ctx), row.bite_at_ms) {
        fi::Reel::TooEarly => Err("Puxou cedo demais".to_string()),
        fi::Reel::Escaped => Err("O peixe escapou".to_string()),
        fi::Reel::Caught => {
            let (q, r) = crate::movement::tile_at(row.x, row.y);
            let water = fi::water_at_tile(q, r).unwrap_or(fi::Water::River);
            let cold = idlecore_core::earth::temperature_at_lat(idlecore_core::earth::tile_lonlat(q, r).1) < -0.1;
            let mut fish = fi::roll_fish(water, cold, ctx.random::<u64>());
            let tries = u8::from(row.baited) + u8::from(crate::professions::perk(ctx, &address, idlecore_core::professions::Prof::Fishing));
            for _ in 0..tries {
                let other = fi::roll_fish(water, cold, ctx.random::<u64>());
                if other.weight < fish.weight {
                    fish = other;
                }
            }
            add_item(ctx, &address, fish.name, 1);
            add_xp(ctx, &mut p, fish.xp, "fish");
            crate::quests::record(ctx, &address, idlecore_core::quests::Event::Fished { fish: fish.name });
            Ok(format!("Pescou {}!", fish.label))
        }
    }
}
