use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use crate::types::{letter, now_secs, Letter};

pub const KEEP: usize = 30;

pub fn send(ctx: &ReducerContext, player: &str, text: String) {
    if !crate::quests::takes_part(player) {
        return;
    }
    let mut old: Vec<u64> = ctx.db.letter().letters_by_player().filter(player).map(|l| l.letter_id).collect();
    old.sort_unstable();
    for id in surplus(&old) {
        ctx.db.letter().letter_id().delete(id);
    }
    ctx.db.letter().insert(Letter { letter_id: 0, player: player.to_string(), text, sent_at: now_secs(ctx) });
}

fn surplus(sorted: &[u64]) -> Vec<u64> {
    sorted[..sorted.len().saturating_sub(KEEP - 1)].to_vec()
}

pub fn read(ctx: &ReducerContext, player: &str, letter_id: u64) -> Result<(), String> {
    let l = ctx.db.letter().letter_id().find(letter_id).ok_or(nt::AVISO_FOI_LIDO)?;
    if l.player != player {
        return Err(nt::NO_AVISO.wire());
    }
    ctx.db.letter().letter_id().delete(letter_id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_letters_are_kept() {
        assert!(surplus(&[1, 2, 3]).is_empty());
        let many: Vec<u64> = (0..KEEP as u64 + 2).collect();
        assert_eq!(surplus(&many), vec![0, 1, 2]);
    }
}
