use idlecore_core::news as nw;
use spacetimedb::{ReducerContext, Table};

use crate::types::*;

const EVERYONE: &str = "*";

fn pace_row(ctx: &ReducerContext, key: &str) -> NewsPace {
    ctx.db.news_pace().key().find(key.to_string()).unwrap_or_else(|| NewsPace { key: key.to_string(), at: 0, count: 0 })
}

fn keep(ctx: &ReducerContext, row: NewsPace) {
    if ctx.db.news_pace().key().find(&row.key).is_some() {
        ctx.db.news_pace().key().update(row);
    } else {
        ctx.db.news_pace().insert(row);
    }
}

fn personal(who: &str, topic: &str) -> String {
    format!("{who}|{topic}")
}

fn tell(ctx: &ReducerContext, from: &str, ears: impl Iterator<Item = String>, text: &str) {
    let at_ms = now_ms(ctx);
    for to in ears.filter(|e| crate::quests::takes_part(e)) {
        ctx.db.chat_line().insert(ChatLine { id: 0, to, from: from.to_string(), name: nw::SPEAKER.to_string(), channel: nw::CHANNEL, text: text.to_string(), at_ms });
    }
}

fn tell_others(ctx: &ReducerContext, who: &str, topic: &str, text: &str) {
    if !crate::quests::takes_part(who) {
        return;
    }
    let now = now_secs(ctx);
    let mut mine = pace_row(ctx, &personal(who, topic));
    if !nw::rested(mine.at, nw::SAME_PERSON_SECS, now) {
        return;
    }
    let all = pace_row(ctx, EVERYONE);
    let Some((at, count)) = nw::pace(all.at, all.count, now) else { return };
    keep(ctx, NewsPace { at, count, ..all });
    mine.at = now;
    keep(ctx, mine);
    let ears: Vec<String> = crate::player::online_players(ctx).map(|p| p.address).filter(|a| a != who && !crate::social::silenced(ctx, a, who)).collect();
    tell(ctx, who, ears.into_iter(), text);
}

pub fn leveled(ctx: &ReducerContext, who: &str, level: u32) {
    let Some(party) = crate::party::party_of(ctx, who) else { return };
    let now = now_secs(ctx);
    let mut mine = pace_row(ctx, &personal(who, "level"));
    if !crate::quests::takes_part(who) || !nw::rested(mine.at, nw::PARTY_GAP_SECS, now) {
        return;
    }
    mine.at = now;
    keep(ctx, mine);
    let ears: Vec<String> = crate::party::members(ctx, party).into_iter().filter(|a| a != who && !crate::social::silenced(ctx, a, who)).collect();
    tell(ctx, who, ears.into_iter(), &nw::level_line(&crate::social::shown(ctx, who), level));
}

pub fn found(ctx: &ReducerContext, who: &str, item: &str, rarity: u8) {
    if nw::loud_item(rarity) {
        tell_others(ctx, who, "item", &nw::item_line(&crate::social::shown(ctx, who), item));
    }
}

pub fn upgraded(ctx: &ReducerContext, who: &str, item: &str, level: u8) {
    if nw::loud_upgrade(level) {
        tell_others(ctx, who, "upgrade", &nw::upgrade_line(&crate::social::shown(ctx, who), item, level));
    }
}

pub fn boss_fell(ctx: &ReducerContext, boss: &str, winners: &[String]) {
    let names: Vec<String> = winners.iter().filter(|w| crate::quests::takes_part(w)).map(|w| crate::social::shown(ctx, w)).collect();
    let ears: Vec<String> = crate::player::online_players(ctx).map(|p| p.address).collect();
    tell(ctx, "", ears.into_iter(), &nw::boss_line(boss, &names));
}

pub fn sweep(ctx: &ReducerContext) {
    let now = now_secs(ctx);
    let old: Vec<String> = ctx.db.news_pace().iter().filter(|p| p.at + nw::SAME_PERSON_SECS.max(nw::WINDOW_SECS) < now).map(|p| p.key).collect();
    for key in old {
        ctx.db.news_pace().key().delete(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_topic_of_each_person_rests_alone() {
        assert_ne!(personal("ana", "item"), personal("ana", "upgrade"));
        assert_ne!(personal("ana", "item"), personal("beto", "item"));
        assert_ne!(personal("ana", "item"), EVERYONE);
    }
}
