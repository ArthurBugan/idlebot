use idlecore_core::account::{self as ac, Budget};
use idlecore_core::combat_event::{STATUS_OFFLINE, STATUS_ONLINE};
use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use crate::economy::find_player;
use crate::types::*;

const TILES_PER_RUN: usize = 2_000;

pub fn closing(ctx: &ReducerContext, address: &str) -> bool {
    ctx.db.farewell().player().find(address.to_string()).is_some()
}

pub fn ask(ctx: &ReducerContext, address: &str, typed: &str) -> Result<(), String> {
    let mut p = find_player(ctx, address).ok_or(nt::NO_PLAYER)?;
    if closing(ctx, address) {
        return Err(nt::ACCOUNT_CLOSING.into());
    }
    if !ac::confirms(typed, &crate::social::shown(ctx, address)) {
        return Err(nt::ACCOUNT_NAME.into());
    }
    let now = now_secs(ctx);
    if p.hostile_until > now {
        return Err(nt::ACCOUNT_FIGHT.into());
    }
    ctx.db.farewell().insert(Farewell { player: address.to_string(), asked_at: now, cursor: 0 });
    let _ = crate::party::leave(ctx, address);
    crate::steam::close(ctx, address);
    ctx.db.presence().player().delete(address.to_string());
    let views: Vec<_> = ctx.db.viewer().iter().filter(|v| v.player == address).map(|v| v.identity).collect();
    for v in views {
        ctx.db.viewer().identity().delete(v);
    }
    p.identity = String::new();
    p.status = STATUS_OFFLINE.to_string();
    ctx.db.player().address().update(p);
    tracing::info!("ACCOUNT-CLOSING asked");
    Ok(())
}

macro_rules! wipe_one {
    ($ctx:ident, $who:ident, $budget:ident; $($table:ident.$pk:ident),* $(,)?) => {
        $(if $ctx.db.$table().$pk().delete($who.to_string()) {
            $budget.spend(1);
        })*
    };
}

macro_rules! wipe_many {
    ($ctx:ident, $who:ident, $budget:ident; $($table:ident.$index:ident by $pk:ident),* $(,)?) => {
        $({
            let gone: Vec<_> = $ctx.db.$table().$index().filter($who).take($budget.left()).map(|r| r.$pk).collect();
            $budget.spend(gone.len());
            for id in gone {
                $ctx.db.$table().$pk().delete(id);
            }
        })*
    };
}

macro_rules! wipe_scan {
    ($ctx:ident; $($table:ident by $pk:ident if $keep:expr),* $(,)?) => {
        $({
            let test = $keep;
            let gone: Vec<_> = $ctx.db.$table().iter().filter(|r| test(r)).map(|r| r.$pk).collect();
            for id in gone {
                $ctx.db.$table().$pk().delete(id);
            }
        })*
    };
}

fn wipe_rows(ctx: &ReducerContext, who: &str, budget: &mut Budget) {
    for t in ctx.db.friend_tie().ties_of().filter(who).collect::<Vec<_>>() {
        ctx.db.friend_tie().key().delete(format!("{}|{}", t.other, t.owner));
    }
    for l in ctx.db.gear_listing().gear_listings_by_seller().filter(who).collect::<Vec<_>>() {
        ctx.db.gear().gear_id().delete(l.gear_id);
        ctx.db.gear_upgrade().gear_id().delete(l.gear_id);
    }
    wipe_many! { ctx, who, budget;
        friend_tie.ties_of by key,
        muted.muted_by by key,
        chat_line.lines_to by id,
        letter.letters_by_player by letter_id,
        scroll_listing.listings_by_seller by listing_id,
        gear_listing.gear_listings_by_seller by gear_id,
        market_listing.listing_by_seller by listing_id,
        player_item.items_by_player by key,
        item_lock.locks_by_player by key,
        item_known.known_by_player by key,
        recipe_known.recipes_by_player by key,
        gear.gear_by_owner by gear_id,
        gear_upgrade.upgrade_by_owner by gear_id,
        player_vehicle.vehicle_by_player by vehicle_id,
        player_cosmetic.cosmetic_by_player by cosmetic_id,
        farm_animal.farm_animal_by_owner by animal_id,
        profession_xp.professions_by_player by key,
        weapon_mastery.mastery_by_player by key,
        collection_tally.tally_by_player by key,
        collection_perk.perks_by_player by key,
        site_visit.visits_by_player by key,
        dig_log.digs_by_player by key,
        explored.explored_by_player by key,
        eco_transaction.eco_tx_by_player by tx_id,
        gain_log.gains_by_player by key,
    }
    wipe_one! { ctx, who, budget;
        party_member.player,
        chat_pace.player,
        idle_gain.player,
        respawn_point.player,
        player_home.player,
        player_stamina.player,
        player_meal.player,
        skill_loadout.player,
        talent_pick.player,
        star_chart.player,
        blessing.player,
        quest_line.player,
        quest_daily.player,
        tale_line.player,
        village_log.player,
        depth_diver.player,
        depth_best.player,
        depth_record.player,
        pet.owner,
        fishing_cast.address,
        keeper.player,
        presence.player,
        live_viewer.address,
        live_aura.address,
        live_score.address,
        bot_mind.address,
    }
}

fn wipe_mentions(ctx: &ReducerContext, who: &str) {
    wipe_scan! { ctx;
        muted by key if |r: &Muted| r.other == who,
        chat_line by id if |r: &ChatLine| r.from == who,
        live_event by event_id if |r: &crate::types::LiveEvent| r.address == who,
        live_camera by seq if |r: &crate::types::LiveCamera| r.address == who,
        live_speech by say_id if |r: &crate::types::LiveSpeech| r.address == who,
        live_duel by a if |r: &crate::types::LiveDuel| r.a == who || r.b == who,
        party_invitation by key if |r: &PartyInvite| r.from == who || r.to == who,
        news_pace by key if |r: &NewsPace| r.key.split('|').next() == Some(who),
        boss_hit by key if |r: &BossHit| r.player == who,
        event_deed by key if |r: &EventDeed| r.player == who,
        purifier by key if |r: &Purifier| r.player == who,
        work_donor by key if |r: &WorkDonor| r.player == who,
        maker by key if |r: &Maker| r.owner == who,
        hero_fire by fire_id if |r: &HeroFire| r.owner == who,
        transaction by tx_id if |r: &Transaction| r.player == who,
        steam_account by steam_id if |r: &SteamAccount| r.address == who,
    }
    for mut o in ctx.db.world_object().iter().filter(|o| o.planted_by.as_deref() == Some(who)).collect::<Vec<_>>() {
        o.planted_by = None;
        ctx.db.world_object().object_id().update(o);
    }
    for mut g in ctx.db.ground_item().iter().filter(|g| g.owner_lock == who || idlecore_core::bag::tossed_by(&g.owner_lock) == Some(who)).collect::<Vec<_>>() {
        g.owner_lock = String::new();
        ctx.db.ground_item().drop_id().update(g);
    }
}

pub fn forget_planter(mut t: HexTile, who: &str) -> Option<HexTile> {
    let mut changed = false;
    if t.planted_by.as_deref() == Some(who) {
        t.planted_by = None;
        changed = true;
    }
    if let Some(json) = t.plots.as_deref().filter(|j| j.contains(who)) {
        let mut plots = plot_map_from_json(json);
        let mut mine = false;
        for p in plots.values_mut().filter(|p| p.planted_by.as_deref() == Some(who)) {
            p.planted_by = None;
            mine = true;
        }
        if mine {
            t.plots = plot_map_to_json(&plots);
            changed = true;
        }
    }
    changed.then_some(t)
}

fn wipe_fields(ctx: &ReducerContext, who: &str, from: u64) -> Option<u64> {
    let tiles: Vec<HexTile> = ctx.db.hex_tile().tile_by_id().filter(from..).take(TILES_PER_RUN).collect();
    let next = (tiles.len() == TILES_PER_RUN).then(|| tiles.last().and_then(|t| t.hex_id.checked_add(1))).flatten();
    for t in tiles.into_iter().filter_map(|t| forget_planter(t, who)) {
        ctx.db.hex_tile().hex_id().update(t);
    }
    next
}

pub fn tick(ctx: &ReducerContext) {
    let Some(mut bye) = ctx.db.farewell().iter().min_by_key(|f| f.asked_at) else { return };
    let who = bye.player.clone();
    if crate::housing::dismantle_all(ctx, &who) > 0 {
        return;
    }
    crate::land::release_all(ctx, &who);
    let mut budget = Budget::new(ac::ROWS_PER_RUN);
    wipe_rows(ctx, &who, &mut budget);
    if !budget.finished() {
        return;
    }
    if let Some(next) = wipe_fields(ctx, &who, bye.cursor) {
        bye.cursor = next;
        ctx.db.farewell().player().update(bye);
        return;
    }
    wipe_mentions(ctx, &who);
    ctx.db.hero_name().player().delete(who.clone());
    ctx.db.player().address().delete(who.clone());
    ctx.db.farewell().player().delete(who);
    tracing::info!("ACCOUNT-DELETED");
}

fn holds_ground(ctx: &ReducerContext, who: &str) -> bool {
    ctx.db.house_block().house_block_by_owner().filter(who).next().is_some() || ctx.db.land_plot().land_by_owner().filter(who).next().is_some()
}

pub fn retire_homes(ctx: &ReducerContext) {
    let now = now_secs(ctx);
    let gone: Vec<(u64, String)> = ctx.db.player().iter().filter(|p| ac::lapsed(p.status == STATUS_ONLINE, p.last_seen, now) && crate::quests::takes_part(&p.address)).map(|p| (p.last_seen, p.address)).filter(|(_, who)| !closing(ctx, who) && holds_ground(ctx, who)).collect();
    for who in ac::turn(gone) {
        let land: u64 = ctx.db.land_plot().land_by_owner().filter(&who).map(|l| idlecore_core::land::resale(l.paid)).sum();
        let pieces = crate::housing::dismantle_all(ctx, &who);
        crate::land::release_all(ctx, &who);
        if let Some(mut p) = find_player(ctx, &who).filter(|_| land > 0) {
            crate::economy::add_gold(ctx, &mut p, land, "land_lapsed");
        }
        crate::letters::send(ctx, &who, ac::left_home(pieces, land));
        tracing::info!("HOME-RETIRED {pieces} pieces, {land} gold of land");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWNER_COLUMNS: [&str; 11] = ["player", "owner", "seller", "address", "to", "from", "other", "planted_by", "owner_lock", "buyer", "who"];
    const ELSEWHERE: [(&str, &str); 6] = [
        ("bot", "test players, never a person"),
        ("house_block", "housing::dismantle_all"),
        ("defense_structure", "chests, housing::dismantle_all"),
        ("land_plot", "land::release_all"),
        ("viewer", "removed in ask"),
        ("farewell", "removed at the end"),
    ];

    fn tables() -> Vec<(String, Vec<String>)> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/types");
        let mut out = Vec::new();
        for file in std::fs::read_dir(dir).unwrap().flatten() {
            let text = std::fs::read_to_string(file.path()).unwrap();
            for part in text.split("#[spacetimedb::table(").skip(1) {
                let name = part.split("accessor = ").nth(1).unwrap().split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap();
                let name = if part.trim_start().starts_with("scheduled(") { continue } else { name };
                let body = part.split_once('{').unwrap().1.split_once("\n}").unwrap().0;
                let columns = body.lines().filter_map(|l| l.trim().strip_prefix("pub ")?.split_once(':')).filter(|(_, t)| t.contains("String")).map(|(c, _)| c.to_string()).collect();
                out.push((name.to_string(), columns));
            }
        }
        out
    }

    #[test]
    fn no_table_with_an_owner_is_forgotten() {
        let code = include_str!("account.rs").split("#[cfg(test)]").next().unwrap();
        let all = tables();
        assert!(all.len() > 80);
        for (table, columns) in all {
            let owned = columns.iter().any(|c| OWNER_COLUMNS.contains(&c.as_str()));
            let handled = code.contains(&format!("{table}()")) || code.contains(&format!("{table}.")) || code.contains(&format!("{table} by"));
            assert!(!owned || handled || ELSEWHERE.iter().any(|(t, _)| *t == table), "account.rs does not delete the rows of {table}");
        }
    }

    fn tile(planted_by: Option<&str>, plots: Option<String>) -> HexTile {
        HexTile { hex_id: 1, hex_q: 0, hex_r: 0, terrain: "Grass".into(), elevation: 0.0, eco_rating: 0, is_polluted: false, plant: None, planted_by: planted_by.map(str::to_string), plots, cleaned_at: None, last_interaction: 5 }
    }

    fn plots(who: &[&str]) -> Option<String> {
        let one = |w: &str| PlotState { tilled: true, kind: Some("Corn".into()), planted_at: 1, watered_at: None, growth_time: 9, planted_by: Some(w.to_string()) };
        plot_map_to_json(&who.iter().enumerate().map(|(i, w)| (format!("{i}:0"), one(w))).collect())
    }

    #[test]
    fn crops_lose_the_name_of_who_left_and_of_nobody_else() {
        let t = forget_planter(tile(Some("ana"), plots(&["ana", "ana2", "bia"])), "ana").unwrap();
        assert_eq!(t.planted_by, None);
        let left = plot_map_from_json(t.plots.as_deref().unwrap());
        let mut names: Vec<_> = left.values().map(|p| p.planted_by.clone().unwrap_or_default()).collect();
        names.sort();
        assert_eq!(names, ["", "ana2", "bia"]);
        assert!(left.values().all(|p| p.kind.is_some()), "the crops stay");
    }

    #[test]
    fn fields_of_others_are_not_touched() {
        assert!(forget_planter(tile(Some("bia"), plots(&["bia", "ana2"])), "ana").is_none());
        assert!(forget_planter(tile(None, None), "ana").is_none());
    }
}
