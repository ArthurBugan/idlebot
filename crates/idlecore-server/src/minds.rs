use idlecore_core::live_brain::Style;
use idlecore_core::live_mind::{self as lm, Mind};
use spacetimedb::{ReducerContext, Table};

use crate::types::{bot_mind, BotMind};

pub fn load(ctx: &ReducerContext, address: &str, style: Style, level: u32, at: (f64, f64), now_ms: u64) -> BotMind {
    ctx.db.bot_mind().address().find(address.to_string()).unwrap_or_else(|| {
        let m = lm::fresh(style, now_ms);
        let row = BotMind { address: address.to_string(), purpose: m.purpose, target: m.target, progress: 0, state: m.state, since_ms: now_ms, social_ms: now_ms, done: 0, base_level: level, heading: (address.len() as f64) * 0.7, mark_x: at.0, mark_y: at.1 };
        ctx.db.bot_mind().insert(row.clone());
        row
    })
}

pub fn mind_of(r: &BotMind) -> Mind {
    Mind { purpose: r.purpose, target: r.target, progress: r.progress, state: r.state, since_ms: r.since_ms, social_ms: r.social_ms }
}

pub fn put(r: &mut BotMind, m: &Mind) {
    r.purpose = m.purpose;
    r.target = m.target;
    r.progress = m.progress;
    r.state = m.state;
    r.since_ms = m.since_ms;
    r.social_ms = m.social_ms;
}

pub fn change(ctx: &ReducerContext, mut r: BotMind, f: impl FnOnce(Mind) -> Mind) {
    let m = f(mind_of(&r));
    put(&mut r, &m);
    ctx.db.bot_mind().address().update(r);
}

pub fn save(ctx: &ReducerContext, r: BotMind) {
    upsert!(ctx, bot_mind.address, r);
}

pub fn credit(ctx: &ReducerContext, address: &str, purpose: u8, amount: u32) {
    if let Some(mut r) = ctx.db.bot_mind().address().find(address.to_string()) {
        if r.purpose == purpose {
            r.progress = r.progress.saturating_add(amount);
            ctx.db.bot_mind().address().update(r);
        }
    }
}
