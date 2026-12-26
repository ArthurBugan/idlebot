use idlecore_core::notices as nt;
use crate::economy::{add_xp, find_player};
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{fishing_cast, now_ms, FishingCast};
use idlecore_core::fishing as fi;
use idlecore_core::powers::Power;
use spacetimedb::{ReducerContext, Table};

pub fn cast(ctx: &ReducerContext, address: &str, x: f64, y: f64) -> Result<(), String> {
    let address = address.to_lowercase();
    let p = find_player(ctx, &address).ok_or(nt::NO_PLAYER)?;
    if !crate::combat::is_alive(&p, crate::types::now_secs(ctx)) {
        return Err(nt::DEAD.wire());
    }
    if crate::vehicles::swimming(&p) {
        return Err(idlecore_core::mounts::NO_SWIM_WORK.to_string());
    }
    if count_item(ctx, &address, fi::FISHING_ROD) == 0 {
        return Err(nt::VARA_PESCA.wire());
    }
    if (x - p.position_x).hypot(y - p.position_y) > fi::CAST_REACH {
        return Err(nt::LONGE_DEMAIS_AGUA.wire());
    }
    let (q, r) = crate::movement::tile_at(x, y);
    if fi::water_at_tile(q, r).is_none() {
        return Err(nt::JOGUE_LINHA_AGUA.wire());
    }
    let now = now_ms(ctx);
    let baited = remove_item(ctx, &address, idlecore_core::crafting::BAIT, 1);
    let wait = idlecore_core::weather::bite_ms(fi::bite_delay_ms(ctx.random::<u64>()), idlecore_core::weather::at(q, r, now / 1_000));
    let wait = idlecore_core::constellation::cut(wait, crate::powers::of(ctx, &address).of(Power::QuickBite));
    let row = FishingCast { address: address.clone(), x, y, cast_at_ms: now, bite_at_ms: now + wait, baited };
    if ctx.db.fishing_cast().address().find(&address).is_some() {
        ctx.db.fishing_cast().address().update(row);
    } else {
        ctx.db.fishing_cast().insert(row);
    }
    Ok(())
}

pub fn drop_line(ctx: &ReducerContext, address: &str) {
    if ctx.db.fishing_cast().address().find(address.to_string()).is_some() {
        ctx.db.fishing_cast().address().delete(address.to_string());
    }
}

pub fn reel(ctx: &ReducerContext, address: &str) -> Result<String, String> {
    let address = address.to_lowercase();
    let row = ctx.db.fishing_cast().address().find(&address).ok_or(nt::NENHUMA_LINHA_AGUA)?;
    ctx.db.fishing_cast().address().delete(&address);
    let mut p = find_player(ctx, &address).ok_or(nt::NO_PLAYER)?;
    match fi::reel_result(now_ms(ctx), row.bite_at_ms) {
        fi::Reel::TooEarly => Err(nt::PUXOU_CEDO_DEMAIS.wire()),
        fi::Reel::Escaped => Err(nt::PEIXE_ESCAPOU.wire()),
        fi::Reel::Caught => {
            let (q, r) = crate::movement::tile_at(row.x, row.y);
            let water = fi::water_at_tile(q, r).unwrap_or(fi::Water::River);
            let cold = idlecore_core::earth::temperature_at_lat(idlecore_core::earth::tile_lonlat(q, r).1) < -0.1;
            let mut fish = fi::roll_fish(water, cold, ctx.random::<u64>());
            let powers = crate::powers::of(ctx, &address);
            let tries = u8::from(row.baited) + u8::from(powers.hits(Power::RareCatch, ctx.random::<u32>())) + u8::from(crate::professions::perk(ctx, &address, idlecore_core::professions::Prof::Fishing));
            for _ in 0..tries {
                let other = fi::roll_fish(water, cold, ctx.random::<u64>());
                if other.weight < fish.weight {
                    fish = other;
                }
            }
            let two = powers.hits(Power::DoubleCatch, ctx.random::<u32>());
            add_item(ctx, &address, fish.name, 1 + u64::from(two));
            add_xp(ctx, &mut p, fish.xp, "fish");
            crate::quests::record(ctx, &address, idlecore_core::quests::Event::Fished { fish: fish.name });
            Ok(format!("Pescou {}{}!", if two { "2 × " } else { "" }, fish.label))
        }
    }
}
