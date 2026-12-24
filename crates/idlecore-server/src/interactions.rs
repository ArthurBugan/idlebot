use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};
use crate::economy::{add_gold, add_xp};
use crate::types::{player, hex_tile, thirsty_hex, ThirstyHex,
    now_secs, PlotState, HexTile, ACTION_COOLDOWN_SECS, ITEM_SEED,
};

#[derive(Clone)]
pub enum Outcome {
    Ok(String),
    Err(String),
}

impl Outcome {
    pub fn ok(msg: impl Into<String>) -> Self {
        Outcome::Ok(msg.into())
    }
    pub fn err(msg: impl Into<String>) -> Self {
        Outcome::Err(msg.into())
    }
    pub fn into_result(self) -> Result<(), String> {
        match self {
            Outcome::Ok(_) => Ok(()),
            Outcome::Err(e) => Err(e),
        }
    }
}

fn interaction_checks(
    dist_to_hex: i32,
    now: u64,
    last_action_at: u64,
) -> Result<(), String> {
    if dist_to_hex > 1 {
        return Err(nt::TOO_FAR.wire());
    }
    if now.saturating_sub(last_action_at) < ACTION_COOLDOWN_SECS {
        return Err(nt::WAIT.wire());
    }
    Ok(())
}

fn preflight(
    ctx: &ReducerContext,
    address: &str,
    hex_id: u64,
) -> Result<(crate::types::Player, HexTile), String> {
    let now = now_secs(ctx);
    let mut p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| nt::NO_PLAYER.wire())?;

    let (hq, hr) = crate::types::hex_coords_of(hex_id);
    crate::world::ensure_hex(ctx, hq, hr);
    let dist = crate::types::tile_distance(p.hex_q, p.hex_r, hq, hr);
    let hex = crate::world::tile(ctx, hex_id)
        .ok_or_else(|| nt::NO_PLACE.wire())?;
    interaction_checks(dist, now, p.last_action_at)?;

    p.last_action_at = now;
    Ok((p, hex))
}

fn commit_hex(ctx: &ReducerContext, mut hex: HexTile, now: u64) {
    hex.last_interaction = now;
    crate::world::keep_tile(ctx, hex);
}

fn load_plot_map(hex: &HexTile) -> std::collections::HashMap<String, PlotState> {
    hex.plots
        .as_deref()
        .map(crate::types::plot_map_from_json)
        .unwrap_or_default()
}

fn commit_plot_map(ctx: &ReducerContext, mut hex: HexTile, plots: &std::collections::HashMap<String, PlotState>, now: u64) {
    hex.plots = crate::types::plot_map_to_json(plots);
    commit_hex(ctx, hex, now);
}

pub fn furrow(q: i32, r: i32, at: (i32, i32), width: usize, open: impl Fn((i32, i32)) -> bool) -> Vec<(i32, i32)> {
    let mut beside: Vec<(i32, i32)> = idlecore_core::slots::tile_slots(q, r).filter(|s| *s != at && s.1 == at.1).collect();
    beside.sort_by_key(|s| (s.0 - at.0).abs());
    let mut row = vec![at];
    for s in beside {
        let joined = row.iter().any(|o| (o.0 - s.0).abs() == 1);
        if row.len() < width && joined && open(s) {
            row.push(s);
        }
    }
    row
}

pub fn till(ctx: &ReducerContext, address: &str, hex_id: u64, slot_x: i32, slot_y: i32) -> Outcome {
    let (mut p, hex) = match preflight(ctx, address, hex_id) {
        Ok(v) => v,
        Err(e) => return Outcome::err(e),
    };
    if let Err(e) = crate::land::guest(ctx, &p.address, (hex.hex_q, hex.hex_r)) {
        return Outcome::err(e);
    }
    if !crate::objects::has_tool(ctx, &p.address, idlecore_core::crafting::HOE) {
        return Outcome::err(nt::HOE_NEEDED.wire());
    }

    if !idlecore_core::farming::TILLABLE.contains(&hex.terrain.as_str()) {
        return Outcome::err(nt::CANNOT_TILL.wire());
    }
    if crate::housing::built_at(ctx, slot_x, slot_y) || idlecore_core::landmarks::covers(slot_x, slot_y) {
        return Outcome::err(nt::EXISTE_CONSTRUCAO_AQUI.wire());
    }
    let mut plots = load_plot_map(&hex);
    if plots.get(&PlotState::key(slot_x, slot_y)).map(|p| p.tilled).unwrap_or(false) {
        return Outcome::err(nt::TILLED.wire());
    }
    let width = idlecore_core::materials::furrows(crate::objects::tool_tier(ctx, &p.address, idlecore_core::player_combat::WeaponAnim::Hoe)).max(1);
    let row = furrow(hex.hex_q, hex.hex_r, (slot_x, slot_y), width, |(x, y)| {
        !plots.contains_key(&PlotState::key(x, y)) && crate::objects::slot_open(ctx, hex_id, x, y)
    });
    let now = now_secs(ctx);
    for (x, y) in &row {
        plots.insert(
            PlotState::key(*x, *y),
            PlotState::fallow(now),
        );
    }
    commit_plot_map(ctx, hex, &plots, now);
    for (x, y) in row {
        crate::objects::clear_deco_at(ctx, hex_id, x, y);
    }

    add_xp(ctx, &mut p, 2, "till");
    ctx.db.player().address().update(p);

    Outcome::ok("Tilled the soil — plant a seed with a Seed item")
}

pub fn plant_plot(
    ctx: &ReducerContext,
    address: &str,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
    kind: Option<String>,
) -> Outcome {
    let (mut p, hex) = match preflight(ctx, address, hex_id) {
        Ok(v) => v,
        Err(e) => return Outcome::err(e),
    };
    let mut plots = load_plot_map(&hex);
    let key = PlotState::key(slot_x, slot_y);
    let Some(mut plot) = plots.get(&key).cloned() else {
        return Outcome::err(nt::TILL_FIRST.wire());
    };
    if !plot.tilled {
        return Outcome::err(nt::NOT_TILLED.wire());
    }
    if plot.kind.is_some() {
        return Outcome::err(nt::PLANTED.wire());
    }
    let requested = kind.unwrap_or_else(|| ITEM_SEED.to_string());
    let (crop, seed_item) = match idlecore_core::farming::crop_of_seed(&requested) {
        Some(c) => (c, c.seed),
        None => (idlecore_core::farming::wild_crop(&hex.terrain, ctx.random::<u64>()), ITEM_SEED),
    };
    let pt = crop.name;
    if !crate::objects::remove_item(ctx, &p.address, seed_item, 1) {
        return Outcome::err(if seed_item == ITEM_SEED {
            "No seeds — destroy tall grass first".to_string()
        } else {
            format!("Sem {seed_item}")
        });
    }

    let now = now_secs(ctx);
    plot.kind = Some(pt.to_string());
    plot.planted_at = now;
    plot.watered_at = None;
    let built = crate::housing::farm_buildings(ctx, &p.address);
    let glass = idlecore_core::makers::greenhouse_near((slot_x, slot_y), built.iter().map(|b| (b.0.as_str(), b.1)));
    let growth = idlecore_core::constellation::cut(crop.growth_secs, if glass { idlecore_core::makers::GREENHOUSE_CUT_PCT } else { 0 });
    let growth = idlecore_core::constellation::cut(growth, crate::powers::of(ctx, &p.address).of(idlecore_core::powers::Power::QuickGrowth));
    plot.growth_time = crate::works::growth_secs(ctx, hex.hex_q, hex.hex_r, growth);
    plot.planted_by = Some(p.address.clone());
    plots.insert(key, plot.clone());
    commit_plot_map(ctx, hex, &plots, now);
    mark_thirsty(ctx, hex_id);

    add_xp(ctx, &mut p, 5, "plant");
    ctx.db.player().address().update(p);

    Outcome::ok(format!("Planted {pt} — water it to grow (-1 Seed)"))
}

pub fn water_plot(
    ctx: &ReducerContext,
    address: &str,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Outcome {
    let (mut p, hex) = match preflight(ctx, address, hex_id) {
        Ok(v) => v,
        Err(e) => return Outcome::err(e),
    };
    let mut plots = load_plot_map(&hex);
    let key = PlotState::key(slot_x, slot_y);
    let Some(mut plot) = plots.get(&key).cloned() else {
        return Outcome::err(nt::NO_PLOT_TILL.wire());
    };
    let Some(kind) = plot.kind.clone() else {
        return Outcome::err(nt::NOTHING_TO_WATER.wire());
    };
    let now = now_secs(ctx);
    if let Some(wa) = plot.watered_at {
        return Outcome::err(if now < plot.mature_at(wa) { "Essa plantação já está regada" } else { "Já está pronta: colha antes de regar de novo" });
    }
    plot.watered_at = Some(now);
    plot.planted_at = plot.planted_at.max(1);
    plots.insert(key, plot.clone());
    commit_plot_map(ctx, hex, &plots, now);

    add_xp(ctx, &mut p, 1, "water");
    ctx.db.player().address().update(p);

    Outcome::ok(format!("Watered the {kind} — it is now growing"))
}

pub fn harvest_plot(
    ctx: &ReducerContext,
    address: &str,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Outcome {
    let (mut p, hex) = match preflight(ctx, address, hex_id) {
        Ok(v) => v,
        Err(e) => return Outcome::err(e),
    };
    let now = now_secs(ctx);
    let mut plots = load_plot_map(&hex);
    let key = PlotState::key(slot_x, slot_y);
    let Some(plot) = plots.get(&key).cloned() else {
        return Outcome::err(nt::NO_PLOT.wire());
    };
    let Some(kind) = plot.kind.clone() else {
        return Outcome::err(nt::NOTHING_TO_HARVEST.wire());
    };
    let Some(watered_at) = plot.watered_at else {
        return Outcome::err(nt::CROP_THIRSTY.wire());
    };
    if now < plot.mature_at(watered_at) {
        return Outcome::err(nt::STILL_GROWING.with(&[&plot.mature_at(watered_at).saturating_sub(now)]));
    }
    let planter = plot.planted_by.clone().unwrap_or_default();
    if planter != p.address {
        return Outcome::err(nt::NOT_YOUR_PLANT.wire());
    }

    plots.insert(key, PlotState::fallow(now));
    commit_plot_map(ctx, hex, &plots, now);

    let (gold, xp) = idlecore_core::farming::crop(&kind).map_or((1, 1), idlecore_core::farming::reward);
    add_gold(ctx, &mut p, gold, "harvest");
    add_xp(ctx, &mut p, xp, "harvest");
    let mut produce = String::new();
    if let Some(crop) = idlecore_core::farming::crop(&kind) {
        let (qty, seed_back) = idlecore_core::farming::harvest_yield(crop, ctx.random::<u64>());
        let qty = qty + u32::from(crate::objects::reaped(ctx, &p.address));
        let green = crate::powers::of(ctx, &p.address).hits(idlecore_core::powers::Power::GreenThumb, ctx.random::<u32>());
        let qty = if green || crate::professions::perk(ctx, &p.address, idlecore_core::professions::Prof::Farming) { qty * 2 } else { qty };
        crate::objects::add_item(ctx, &p.address, crop.name, qty as u64);
        crate::quests::record(ctx, &p.address, idlecore_core::quests::Event::Harvested { crop: crop.name });
        produce = format!(" +{qty} {}", crop.label);
        if seed_back {
            crate::objects::add_item(ctx, &p.address, crop.seed, 1 + qty as u64 / 2);
            produce.push_str(" + sementes");
        }
    }
    ctx.db.player().address().update(p);

    Outcome::ok(format!(
        "Harvested {kind}{produce} (+{gold}G, +{xp} XP)"
    ))
}

fn thirsty(p: &PlotState) -> bool {
    p.kind.is_some() && p.watered_at.is_none()
}

fn mark_thirsty(ctx: &ReducerContext, hex_id: u64) {
    if ctx.db.thirsty_hex().hex_id().find(hex_id).is_none() {
        ctx.db.thirsty_hex().insert(ThirstyHex { hex_id });
    }
}

fn rain_on(plots: &mut std::collections::HashMap<String, PlotState>, now: u64) {
    for p in plots.values_mut().filter(|p| thirsty(p)) {
        p.watered_at = Some(now);
        p.planted_at = p.planted_at.max(1);
    }
}

pub fn water_by_rain(ctx: &ReducerContext) {
    let now = now_secs(ctx);
    for id in ctx.db.thirsty_hex().iter().map(|t| t.hex_id).collect::<Vec<_>>() {
        let (q, r) = crate::types::hex_coords_of(id);
        if idlecore_core::weather::at(q, r, now) != idlecore_core::weather::Sky::Rain {
            continue;
        }
        ctx.db.thirsty_hex().hex_id().delete(id);
        let Some(mut hex) = ctx.db.hex_tile().hex_id().find(id) else { continue };
        let mut plots = load_plot_map(&hex);
        if plots.values().any(thirsty) {
            rain_on(&mut plots, now);
            hex.plots = crate::types::plot_map_to_json(&plots);
            ctx.db.hex_tile().hex_id().update(hex);
        }
    }
}

pub fn reclaim_plots(ctx: &ReducerContext) {
    let now = now_secs(ctx);
    for mut hex in ctx.db.hex_tile().iter().filter(|h| h.plots.is_some()).collect::<Vec<_>>() {
        let mut plots = load_plot_map(&hex);
        let before = plots.len();
        plots.retain(|_, p| !p.reclaimed(hex.last_interaction, now));
        if plots.values().any(thirsty) {
            mark_thirsty(ctx, hex.hex_id);
        }
        if plots.len() != before {
            hex.plots = crate::types::plot_map_to_json(&plots);
            ctx.db.hex_tile().hex_id().update(hex);
        }
    }
}

pub fn retire_old_planting(ctx: &ReducerContext) {
    for mut hex in ctx.db.hex_tile().iter().filter(|h| h.plant.is_some()).collect::<Vec<_>>() {
        let cost = crate::types::old_planting_cost(hex.plant.as_deref().unwrap_or_default());
        if let Some(mut p) = hex.planted_by.as_deref().and_then(|who| crate::economy::find_player(ctx, who)) {
            add_gold(ctx, &mut p, cost, "planting_refund");
        }
        hex.plant = None;
        hex.planted_by = None;
        ctx.db.hex_tile().hex_id().update(hex);
    }
}

pub fn release_lock(_ctx: &ReducerContext, _hex_id: u64) {
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rain_waters_only_the_dry_crops() {
        let plot = |kind: Option<&str>, watered_at| PlotState { kind: kind.map(str::to_string), watered_at, growth_time: 60, ..PlotState::fallow(5) };
        let mut plots = std::collections::HashMap::from([("a".to_string(), plot(Some("Wheat"), None)), ("b".to_string(), plot(None, None)), ("c".to_string(), plot(Some("Corn"), Some(7)))]);
        rain_on(&mut plots, 100);
        assert_eq!((plots["a"].watered_at, plots["b"].watered_at, plots["c"].watered_at), (Some(100), None, Some(7)));
        assert!(!plots.values().any(thirsty));
    }

    #[test]
    fn a_better_hoe_opens_a_longer_furrow_in_the_same_tile() {
        let all: Vec<(i32, i32)> = idlecore_core::slots::tile_slots(3, 5).collect();
        let at = all[0];
        assert_eq!(furrow(3, 5, at, 1, |_| true), vec![at]);
        let long = furrow(3, 5, at, 3, |_| true);
        assert_eq!(long.len(), 3);
        assert!(long.iter().all(|s| s.1 == at.1 && all.contains(s)));
        assert_eq!(furrow(3, 5, at, 4, |s| (s.0 - at.0).abs() != 1), vec![at], "a blocked slot ends the furrow");
    }

    #[test]
    fn mock_adjacent_hex_passes() {
        assert!(interaction_checks(1, 1000, 990).is_ok());
    }

    #[test]
    fn mock_non_adjacent_hex_rejected() {
        let err = interaction_checks(2, 1000, 990).unwrap_err();
        assert!(nt::is(&err, nt::TOO_FAR));
    }

    #[test]
    fn mock_action_cooldown_rejected() {
        let err = interaction_checks(1, 1000, 1000).unwrap_err();
        assert!(nt::is(&err, nt::WAIT));
    }
}

#[cfg(test)]
mod perf_tests {
    use super::*;

    #[test]
    fn many_interactions_fit_frame_budget() {
        let start = std::time::Instant::now();
        let mut ok = 0usize;
        for i in 0..10_000u32 {
            let now = 100_000 + i as u64;
            let dist = (i % 3) as i32;
            if interaction_checks(dist, now, now - 6).is_ok() {
                ok += 1;
            }
        }
        let elapsed = start.elapsed();
        assert!(ok > 0);
        assert!(
            elapsed.as_millis() < 250,
            "10k interaction checks took {elapsed:?}"
        );
    }
}
