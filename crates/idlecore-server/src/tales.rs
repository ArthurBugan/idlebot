use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::folk as fk;
use idlecore_core::quests::Event;
use idlecore_core::tales::{self as tl, Bag, Errand, Tale};

use crate::economy::find_player;
use crate::types::{depth_best, now_secs, tale_line, TaleLine};

pub fn line(ctx: &ReducerContext, player: &str) -> TaleLine {
    ctx.db.tale_line().player().find(player.to_string()).unwrap_or_else(|| TaleLine { player: player.to_string(), step: 0, count: 0, accepted: false, since: 0, plot: tl::PLOT })
}

fn keep(ctx: &ReducerContext, row: TaleLine) {
    if ctx.db.tale_line().player().find(&row.player).is_some() {
        ctx.db.tale_line().player().update(row);
    } else {
        ctx.db.tale_line().insert(row);
    }
}

pub fn counted(row: &TaleLine, ev: &Event) -> Option<u32> {
    let t = tl::tale(row.step).filter(|_| row.accepted)?;
    let gain = t.gain(ev);
    (gain > 0 && row.count < t.need()).then(|| (row.count + gain).min(t.need()))
}

pub fn record(ctx: &ReducerContext, player: &str, ev: &Event) {
    let Some(mut row) = ctx.db.tale_line().player().find(player.to_string()) else { return };
    if let Some(n) = counted(&row, ev) {
        row.count = n;
        ctx.db.tale_line().player().update(row);
    }
}

fn beside(ctx: &ReducerContext, player: &str, who: fk::Folk) -> Result<u32, String> {
    let p = find_player(ctx, player).ok_or(nt::NO_PLAYER)?;
    if !fk::within(p.position_x, p.position_y, who) {
        return Err(nt::FALE_QUALQUER_VILA.with(&[&who.the()]));
    }
    Ok(p.level.max(1))
}

fn current(row: &TaleLine) -> Result<&'static Tale, String> {
    tl::tale(row.step).ok_or_else(|| nt::VIVEU_HISTORIA_ATE_FIM.wire())
}

pub fn accept(ctx: &ReducerContext, player: &str) -> Result<(), String> {
    if !crate::quests::takes_part(player) {
        return Err(nt::HISTORIA_INDISPONIVEL.wire());
    }
    let mut row = line(ctx, player);
    let t = current(&row)?;
    if row.accepted {
        return Err(nt::ACEITOU_PEDIDO.wire());
    }
    let level = beside(ctx, player, t.giver)?;
    if level < t.min_level() {
        return Err(nt::VOLTE_NIVEL.with(&[&t.min_level()]));
    }
    row.accepted = true;
    row.count = 0;
    row.since = now_secs(ctx);
    keep(ctx, row);
    Ok(())
}

pub fn finish(ctx: &ReducerContext, player: &str) -> Result<(), String> {
    let mut row = line(ctx, player);
    let t = current(&row)?;
    if !row.accepted {
        return Err(nt::ACEITE_PEDIDO_PRIMEIRO.wire());
    }
    let level = beside(ctx, player, t.ends_at())?;
    let bag = Bag {
        count: row.count,
        item: if let Errand::Bring(item, _) = t.errand { crate::objects::count_item(ctx, player, item) } else { 0 },
        deepest: ctx.db.depth_best().player().find(player.to_string()).map_or(0, |d| d.best),
    };
    if !t.ready(&bag) {
        return Err(nt::FALTA_TERMINAR_PEDIDO.wire());
    }
    if let Errand::Bring(item, n) = t.errand {
        if !crate::objects::remove_item(ctx, player, item, u64::from(n)) {
            return Err(nt::NO_TEM_QUANTIDADE.wire());
        }
    }
    row.step += 1;
    row.plot = tl::PLOT;
    row.count = 0;
    row.accepted = false;
    row.since = now_secs(ctx);
    let step = row.step;
    keep(ctx, row);
    crate::quests::pay(ctx, player, &t.reward(), "tale")?;
    if t.finale() {
        crate::powers::gift(ctx, player, level.max(t.min_level()));
    }
    tracing::info!("TALE {player} reached {step}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(step: u32, count: u32, accepted: bool) -> TaleLine {
        TaleLine { player: "ana".into(), step, count, accepted, since: 0, plot: tl::PLOT }
    }

    #[test]
    fn deeds_count_only_after_accepting_and_stop_at_the_goal() {
        let boar = Event::Killed { kind: "Boar", elite: false, level: 2, place: Some("Campos") };
        assert_eq!(counted(&row(0, 0, false), &boar), None);
        assert_eq!(counted(&row(0, 0, true), &boar), Some(1));
        assert_eq!(counted(&row(0, 5, true), &boar), None);
        assert_eq!(counted(&row(1, 0, true), &boar), None);
        assert_eq!(counted(&row(9_999, 0, true), &boar), None);
    }

    #[test]
    fn the_story_has_an_end() {
        assert!(current(&row(0, 0, false)).is_ok());
        assert!(current(&row(tl::TALES.len() as u32, 0, false)).is_err());
    }
}
