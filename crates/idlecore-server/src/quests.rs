use spacetimedb::{ReducerContext, Table};

use idlecore_core::collection as col;
use idlecore_core::landmarks::{self as lm, Site, SiteKind};
use idlecore_core::quests::{self as q, Caps, Event, Facts, Reward};

use crate::economy::{add_gold, add_xp, find_player};
use crate::objects::add_item;
use crate::types::{
    collection_perk, collection_tally, gear_upgrade, house_block, item_known, now_secs, player_home, quest_daily, quest_line, recipe_known,
    site_visit, CollectionPerk, CollectionTally, Mob, QuestDaily, QuestLine,
};

pub fn takes_part(address: &str) -> bool {
    !address.is_empty() && !address.starts_with("bot-")
}

pub fn tally_entry(ev: &Event) -> Option<(String, bool)> {
    match ev {
        Event::Killed { kind, elite, .. } => Some((format!("{}{kind}", col::KILL), *elite)),
        Event::BossDown { place } => Some((format!("{}{place}", col::BOSS), false)),
        Event::Fished { fish } => Some((format!("{}{fish}", col::FISHED), false)),
        Event::Harvested { crop } => Some((format!("{}{crop}", col::CROP), false)),
        _ => None,
    }
}

fn bump_tally(ctx: &ReducerContext, player: &str, entry: String, elite: bool) {
    let key = format!("{player}|{entry}");
    match ctx.db.collection_tally().key().find(&key) {
        Some(mut row) => {
            row.count += 1;
            row.elites += u64::from(elite);
            ctx.db.collection_tally().key().update(row);
        }
        None => {
            ctx.db.collection_tally().insert(CollectionTally { key, player: player.to_string(), entry, count: 1, elites: u64::from(elite) });
        }
    }
}

pub fn record(ctx: &ReducerContext, player: &str, ev: Event) {
    if !takes_part(player) {
        return;
    }
    if let Some((entry, elite)) = tally_entry(&ev) {
        bump_tally(ctx, player, entry, elite);
    }
    crate::tales::record(ctx, player, &ev);
    let me = player.to_string();
    if let Some(mut line) = ctx.db.quest_line().player().find(&me) {
        if let Some(counts) = q::advance_chapter(line.chapter, &line.counts, &ev) {
            line.counts = counts;
            ctx.db.quest_line().player().update(line);
        }
    }
    if let Some(mut d) = ctx.db.quest_daily().player().find(&me).filter(|d| d.day == q::day_of(now_secs(ctx))) {
        if let Some(counts) = q::advance_daily(&d.tasks, &d.counts, d.level, &ev) {
            d.counts = counts;
            ctx.db.quest_daily().player().update(d);
        }
    }
}

pub fn record_kill(ctx: &ReducerContext, player: &str, m: &Mob) {
    let place = idlecore_core::earth::biome_at_tile(m.hex_q, m.hex_r).map(idlecore_core::zones::zone_name);
    record(ctx, player, Event::Killed { kind: &m.kind, elite: m.elite, level: m.mob_level, place });
}

pub fn record_boss(ctx: &ReducerContext, player: &str, m: &Mob) {
    record_kill(ctx, player, m);
    if let Some(s) = lm::site_of_pack(m.pack_id) {
        record(ctx, player, Event::BossDown { place: s.region.place });
    }
}

pub fn record_site(ctx: &ReducerContext, player: &str, s: &Site, opened: bool) {
    let (kind, place) = (s.kind, s.region.place);
    record(ctx, player, if opened { Event::Opened { kind, place } } else { Event::Found { kind, place } });
}

fn tally(ctx: &ReducerContext, player: &str, entry: &str) -> u64 {
    ctx.db.collection_tally().key().find(format!("{player}|{entry}")).map_or(0, |t| t.count)
}

fn knows(ctx: &ReducerContext, player: &str, item: &str) -> bool {
    ctx.db.item_known().key().find(format!("{player}|{item}")).is_some()
}

fn visited(ctx: &ReducerContext, player: &str) -> Vec<(SiteKind, &'static str, bool)> {
    ctx.db
        .site_visit()
        .visits_by_player()
        .filter(player)
        .filter(|v| v.kind != idlecore_core::falls::KIND)
        .filter_map(|v| lm::site_in((v.cell_x, v.cell_y)).map(|s| (s.kind, s.region.place, v.opened_at > 0)))
        .collect()
}

fn line_at(ctx: &ReducerContext, player: &str, chapter: u8) -> QuestLine {
    let counts = q::chapter(chapter).map_or_else(Vec::new, |c| {
        let sum = |names: Vec<String>| names.iter().map(|n| tally(ctx, player, n)).sum::<u64>();
        q::seed_counts(
            c,
            &Facts {
                knows: &|i| knows(ctx, player, i),
                sites: &visited(ctx, player),
                bosses: &|place| tally(ctx, player, &format!("{}{place}", col::BOSS)),
                fish: sum(idlecore_core::fishing::FISH.iter().map(|f| format!("{}{}", col::FISHED, f.name)).collect()),
                crops: sum(idlecore_core::farming::CROPS.iter().map(|c| format!("{}{}", col::CROP, c.name)).collect()),
                best_upgrade: ctx.db.gear_upgrade().upgrade_by_owner().filter(player).map(|u| u.level).max().unwrap_or(0),
                home_tier: ctx.db.player_home().player().find(player.to_string()).map_or(0, |h| h.tier),
            },
        )
    });
    QuestLine { player: player.to_string(), chapter, counts, started_at: now_secs(ctx) }
}

fn caps(ctx: &ReducerContext, player: &str, level: u32) -> Caps {
    let fish = crate::objects::count_item(ctx, player, idlecore_core::fishing::FISHING_ROD) > 0;
    let farm = crate::objects::has_tool(ctx, player, q::HOE_ITEM);
    let learned = |id: &str| ctx.db.recipe_known().key().find(format!("{player}|{id}")).is_some();
    Caps { level, fish, farm, cook: q::can_cook(learned, level, farm, fish) }
}

pub fn fresh_daily(player: &str, day: u32, caps: &Caps) -> QuestDaily {
    let tasks: Vec<u8> = q::daily(player, day, caps).iter().map(|t| *t as u8).collect();
    let n = tasks.len();
    QuestDaily { player: player.to_string(), day, level: caps.level, tasks, counts: vec![0; n], claimed: vec![false; n], rerolled: false }
}

pub fn unpaid(d: &QuestDaily) -> Vec<usize> {
    (0..d.tasks.len()).filter(|i| !d.claimed.get(*i).copied().unwrap_or(false) && q::daily_done(&d.tasks, &d.counts, d.level, *i)).collect()
}

pub(crate) fn pay(ctx: &ReducerContext, player: &str, r: &Reward, action: &str) -> Result<(), String> {
    let mut p = find_player(ctx, player).ok_or("Jogador não encontrado")?;
    add_gold(ctx, &mut p, r.gold, action);
    if r.xp > 0 {
        add_xp(ctx, &mut p, r.xp, action);
    }
    for (item, n) in &r.items {
        add_item(ctx, player, item, *n);
    }
    Ok(())
}

pub fn sync(ctx: &ReducerContext, player: &str) -> Result<(), String> {
    if !takes_part(player) {
        return Ok(());
    }
    let me = player.to_string();
    let level = find_player(ctx, player).ok_or("Jogador não encontrado")?.level.max(1);
    if ctx.db.quest_line().player().find(&me).is_none() {
        let built: std::collections::HashSet<String> = ctx.db.house_block().house_block_by_owner().filter(player).map(|b| b.kind).collect();
        for kind in built {
            know_piece(ctx, player, &kind);
        }
        let line = line_at(ctx, player, 0);
        ctx.db.quest_line().insert(line);
    }
    let day = q::day_of(now_secs(ctx));
    match ctx.db.quest_daily().player().find(&me) {
        Some(d) if d.day == day => {}
        Some(old) => {
            for slot in unpaid(&old) {
                if let Some(t) = q::Task::from_u8(old.tasks[slot]) {
                    pay(ctx, player, &t.reward(old.level), "quest_daily")?;
                }
            }
            ctx.db.quest_daily().player().update(fresh_daily(player, day, &caps(ctx, player, level)));
        }
        None => {
            ctx.db.quest_daily().insert(fresh_daily(player, day, &caps(ctx, player, level)));
        }
    }
    Ok(())
}

pub fn know_piece(ctx: &ReducerContext, player: &str, kind: &str) {
    if takes_part(player) && idlecore_core::housing::buildable(kind).is_some_and(|p| p.role == idlecore_core::housing::Role::Furniture) {
        crate::crafting::mark_known(ctx, player, &format!("{}{kind}", col::PIECE_PREFIX));
    }
}

pub fn claim_chapter(ctx: &ReducerContext, player: &str, chapter: u8) -> Result<(), String> {
    let line = ctx.db.quest_line().player().find(player.to_string()).ok_or("Diário vazio")?;
    if line.chapter != chapter {
        return Err("Essa recompensa já foi recebida".to_string());
    }
    let c = q::chapter(chapter).ok_or("Você já terminou a história")?;
    if !q::chapter_done(chapter, &line.counts) {
        return Err("Ainda faltam objetivos neste capítulo".to_string());
    }
    pay(ctx, player, &c.reward(), "quest_chapter")?;
    let next = line_at(ctx, player, chapter + 1);
    ctx.db.quest_line().player().update(next);
    tracing::info!("QUEST-CHAPTER {player} finished {chapter}");
    Ok(())
}

fn today(ctx: &ReducerContext, player: &str) -> Result<QuestDaily, String> {
    ctx.db
        .quest_daily()
        .player()
        .find(player.to_string())
        .filter(|d| d.day == q::day_of(now_secs(ctx)))
        .ok_or_else(|| "As tarefas de hoje já mudaram".to_string())
}

pub fn claim_daily(ctx: &ReducerContext, player: &str, slot: u8) -> Result<(), String> {
    let mut d = today(ctx, player)?;
    let i = slot as usize;
    let t = d.tasks.get(i).and_then(|t| q::Task::from_u8(*t)).ok_or("Tarefa desconhecida")?;
    if d.claimed.get(i).copied().unwrap_or(true) {
        return Err("Essa recompensa já foi recebida".to_string());
    }
    if !q::daily_done(&d.tasks, &d.counts, d.level, i) {
        return Err("Essa tarefa ainda não terminou".to_string());
    }
    d.claimed[i] = true;
    let reward = t.reward(d.level);
    ctx.db.quest_daily().player().update(d);
    pay(ctx, player, &reward, "quest_daily")
}

pub fn swapped(mut d: QuestDaily, slot: usize, caps: &Caps) -> Result<QuestDaily, String> {
    if d.rerolled {
        return Err("Você já trocou uma tarefa hoje".to_string());
    }
    if slot >= d.tasks.len() {
        return Err("Tarefa desconhecida".to_string());
    }
    if q::daily_done(&d.tasks, &d.counts, d.level, slot) {
        return Err("Essa tarefa já está pronta".to_string());
    }
    let t = q::reroll(&d.player, d.day, &Caps { level: d.level, ..*caps }, &d.tasks).ok_or("Não há outra tarefa para você hoje")?;
    d.tasks[slot] = t as u8;
    d.counts[slot] = 0;
    d.rerolled = true;
    Ok(d)
}

pub fn reroll_daily(ctx: &ReducerContext, player: &str, slot: u8) -> Result<(), String> {
    let d = today(ctx, player)?;
    let now = caps(ctx, player, d.level);
    ctx.db.quest_daily().player().update(swapped(d, slot as usize, &now)?);
    Ok(())
}

fn seen(ctx: &ReducerContext, player: &str) -> col::Seen {
    col::Seen {
        items: ctx.db.item_known().known_by_player().filter(player).map(|k| k.item).collect(),
        recipes: ctx.db.recipe_known().recipes_by_player().filter(player).map(|k| k.recipe).collect(),
        tallies: ctx.db.collection_tally().tally_by_player().filter(player).map(|t| (t.entry, (t.count, t.elites))).collect(),
        sites: visited(ctx, player).into_iter().map(|(k, place, _)| (k, place)).collect(),
    }
}

pub fn claim_set(ctx: &ReducerContext, player: &str, set_id: &str) -> Result<(), String> {
    if !takes_part(player) {
        return Err("Coleção indisponível".to_string());
    }
    let set = col::set(set_id).ok_or("Coleção desconhecida")?;
    let key = format!("{player}|{}", set.id);
    if ctx.db.collection_perk().key().find(&key).is_some() {
        return Err("Esse bônus já é seu".to_string());
    }
    if !seen(ctx, player).complete(&set.entries) {
        return Err("Ainda faltam descobertas nesta coleção".to_string());
    }
    ctx.db.collection_perk().insert(CollectionPerk { key, player: player.to_string(), set_id: set.id, claimed_at: now_secs(ctx) });
    crate::loot::refresh_stats(ctx, player);
    Ok(())
}

pub fn perk(ctx: &ReducerContext, player: &str) -> col::Perk {
    let ids: Vec<String> = ctx.db.collection_perk().perks_by_player().filter(player).map(|p| p.set_id).collect();
    col::total_perk(ids.iter().map(String::as_str))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(level: u32) -> QuestDaily {
        fresh_daily("ana", 20_000, &Caps { level, ..Caps::default() })
    }

    #[test]
    fn bots_never_take_part() {
        assert!(takes_part("ana"));
        assert!(!takes_part("bot-3"));
        assert!(!takes_part(""));
    }

    #[test]
    fn a_fresh_day_starts_clean() {
        let d = row(12);
        assert_eq!((d.tasks.len(), d.counts.len(), d.claimed.len()), (3, 3, 3));
        assert!(d.counts.iter().all(|c| *c == 0) && !d.claimed.contains(&true) && !d.rerolled);
        assert!(unpaid(&d).is_empty());
    }

    #[test]
    fn only_finished_unclaimed_tasks_are_owed() {
        let mut d = row(12);
        d.counts = vec![999, 999, 0];
        d.claimed[0] = true;
        assert_eq!(unpaid(&d), vec![1]);
    }

    #[test]
    fn one_reroll_a_day_and_never_a_finished_task() {
        let caps = Caps { level: 12, ..Caps::default() };
        let mut d = row(12);
        d.counts[1] = 1;
        let before = d.tasks.clone();
        let next = swapped(d.clone(), 1, &caps).unwrap();
        assert!(!before.contains(&next.tasks[1]));
        assert_eq!((next.tasks[0], next.tasks[2], next.counts[1]), (before[0], before[2], 0));
        assert!(swapped(next, 0, &caps).is_err());
        d.counts[1] = 999;
        assert!(swapped(d.clone(), 1, &caps).is_err());
        assert!(swapped(d, 9, &caps).is_err());
    }

    #[test]
    fn only_collected_things_are_tallied() {
        assert_eq!(tally_entry(&Event::Killed { kind: "Slime", elite: true, level: 1, place: None }), Some(("kill:Slime".to_string(), true)));
        assert_eq!(tally_entry(&Event::BossDown { place: "Campos" }), Some(("boss:Campos".to_string(), false)));
        assert_eq!(tally_entry(&Event::Fished { fish: "Carp" }), Some(("fish:Carp".to_string(), false)));
        assert_eq!(tally_entry(&Event::Harvested { crop: "Wheat" }), Some(("crop:Wheat".to_string(), false)));
        assert_eq!(tally_entry(&Event::Mined), None);
        assert_eq!(tally_entry(&Event::Upgraded { level: 3 }), None);
    }
}
