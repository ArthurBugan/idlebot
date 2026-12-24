use idlecore_core::meals::{self as ml, Meal};
use idlecore_core::powers::{Power, Powers};
use spacetimedb::{ReducerContext, Table};

use crate::types::{now_secs, player_meal, PlayerMeal};

fn live(ctx: &ReducerContext, who: &str) -> Option<&'static Meal> {
    let row = ctx.db.player_meal().player().find(who.to_string()).filter(|r| r.until > now_secs(ctx))?;
    ml::meal(&row.food)
}

pub fn grant(ctx: &ReducerContext, who: &str, powers: &mut Powers) {
    if let Some(m) = live(ctx, who) {
        m.grant(powers);
    }
}

pub fn start(ctx: &ReducerContext, who: &str, food: &str, powers: &Powers) {
    let Some(m) = ml::meal(food) else { return };
    let row = PlayerMeal { player: who.to_string(), food: food.to_string(), until: now_secs(ctx) + m.secs(powers.of(Power::LongMeal)) };
    if ctx.db.player_meal().player().find(&row.player).is_some() {
        ctx.db.player_meal().player().update(row);
    } else {
        ctx.db.player_meal().insert(row);
    }
    crate::loot::refresh_stats(ctx, who);
}

pub fn tick(ctx: &ReducerContext, now_s: u64) {
    for row in ctx.db.player_meal().until().filter(..=now_s).collect::<Vec<PlayerMeal>>() {
        ctx.db.player_meal().player().delete(&row.player);
        crate::loot::refresh_stats(ctx, &row.player);
    }
}
