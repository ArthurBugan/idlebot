use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::housing::{self as hs, Layer};
use idlecore_core::livestock::Trough;
use idlecore_core::professions as pf;
use idlecore_core::makers::{self as mk, State};
use idlecore_core::slots::slot_tile;

use crate::objects::{add_item, count_item, remove_item};
use crate::types::{maker, now_secs, Maker};

fn trough(m: &Maker) -> Trough {
    Trough { feed: m.load, since: m.since }
}

pub fn install(ctx: &ReducerContext, piece: &str, owner: &str, sx: i32, sy: i32) {
    let Some(m) = mk::maker(piece) else { return };
    let t = m.fresh(now_secs(ctx));
    let (hex_q, hex_r) = slot_tile(sx, sy);
    let key = hs::block_key(sx, sy, Layer::Solid);
    ctx.db.maker().key().delete(key);
    ctx.db.maker().insert(Maker { key, owner: owner.to_string(), kind: m.piece.to_string(), slot_x: sx, slot_y: sy, hex_q, hex_r, load: t.feed, since: t.since });
}

pub fn uninstall(ctx: &ReducerContext, key: u64, to: &str) {
    let Some(row) = ctx.db.maker().key().find(key) else { return };
    ctx.db.maker().key().delete(key);
    let Some(m) = mk::maker(&row.kind) else { return };
    let (left, made) = m.collect(trough(&row), now_secs(ctx));
    if made > 0 {
        add_item(ctx, to, m.output, u64::from(made) * m.gives);
    }
    if let Some(item) = m.wants().filter(|_| left.feed > 0) {
        add_item(ctx, to, item, u64::from(left.feed) * m.need);
    }
}

pub fn split_need(have: &[u64], need: u64) -> Vec<u64> {
    let mut left = need;
    have.iter()
        .map(|h| {
            let take = left.min(*h);
            left -= take;
            take
        })
        .collect()
}

pub fn tend(ctx: &ReducerContext, who: &str, sx: i32, sy: i32) -> Result<(), String> {
    let (p, b) = crate::housing::own_block(ctx, who, sx, sy)?;
    let m = mk::maker(&b.kind).ok_or(nt::NO_PRODUZ_NADA)?;
    let (x, y) = hs::slot_center_global(sx, sy);
    if (x - p.position_x).hypot(y - p.position_y) > mk::REACH + f64::from(idlecore_core::slots::SLOT_SIZE) {
        return Err(nt::CHEGUE_PERTO.wire());
    }
    let mut row = ctx.db.maker().key().find(b.key).ok_or(nt::NO_PRODUZ_NADA)?;
    let now = now_secs(ctx);
    let (t, made) = m.collect(trough(&row), now);
    let have: Vec<u64> = m.input.iter().map(|i| count_item(ctx, &p.address, i)).collect();
    let (t, loads) = m.load(t, have.iter().sum(), now);
    if made == 0 && loads == 0 {
        return Err(match m.state(t, now) {
            State::Busy(s) => format!("Trabalhando · pronto em {} min", s.div_ceil(60)),
            _ => "Falta material para começar".to_string(),
        });
    }
    for (item, n) in m.input.iter().zip(split_need(&have, u64::from(loads) * m.need)) {
        if n > 0 {
            remove_item(ctx, &p.address, item, n);
        }
    }
    if made > 0 {
        add_item(ctx, &p.address, m.output, u64::from(made) * m.gives);
        crate::professions::gain(ctx, &p.address, pf::Prof::Farming, pf::TEND_XP * u64::from(made));
    }
    (row.load, row.since) = (t.feed, t.since);
    ctx.db.maker().key().update(row);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_fruit_is_taken_in_order_and_never_more_than_needed() {
        assert_eq!(split_need(&[2, 9], 6), vec![2, 4]);
        assert_eq!(split_need(&[9, 9], 3), vec![3, 0]);
        assert_eq!(split_need(&[], 0), Vec::<u64>::new());
    }
}
