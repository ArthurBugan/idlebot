use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::housing as hs;
use idlecore_core::livestock::{self as ls, Breed, Trough};
use idlecore_core::makers::Shelter;
use idlecore_core::professions as pf;

use crate::economy::find_player;
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{farm_animal, house_block, now_secs, FarmAnimal, Player};

fn herd<'a>(ctx: &'a ReducerContext, who: &'a str) -> impl Iterator<Item = FarmAnimal> + 'a {
    ctx.db.farm_animal().farm_animal_by_owner().filter(who)
}

fn trough(a: &FarmAnimal) -> Trough {
    Trough { feed: a.feed, since: a.since }
}

fn shelter(ctx: &ReducerContext, owner: &str, at: (i32, i32)) -> Shelter {
    let built = crate::housing::farm_buildings(ctx, owner);
    Shelter::around(at, built.iter().map(|b| (b.0.as_str(), b.1)))
}

fn ready_player(ctx: &ReducerContext, who: &str, sx: i32, sy: i32) -> Result<Player, String> {
    let p = find_player(ctx, &who.to_lowercase()).ok_or(nt::NO_PLAYER)?;
    if !crate::combat::is_alive(&p, now_secs(ctx)) {
        return Err(nt::DEAD.wire());
    }
    if crate::vehicles::swimming(&p) {
        return Err(idlecore_core::mounts::NO_SWIM_WORK.to_string());
    }
    let (x, y) = hs::slot_center_global(sx, sy);
    if (x - p.position_x).hypot(y - p.position_y) > ls::REACH + f64::from(idlecore_core::slots::SLOT_SIZE) * 2.0 {
        return Err(nt::CHEGUE_PERTO_ANIMAL.wire());
    }
    Ok(p)
}

pub fn place(ctx: &ReducerContext, who: &str, item: &str, sx: i32, sy: i32) -> Result<(), String> {
    let b = ls::breed(item).ok_or(nt::NO_ANIMAL)?;
    let p = ready_player(ctx, who, sx, sy)?;
    if count_item(ctx, &p.address, b.item) == 0 {
        return Err(nt::NO_TEM.with(&[&b.label]));
    }
    let room = shelter(ctx, &p.address, (sx, sy)).max_animals();
    if herd(ctx, &p.address).count() >= room {
        return Err(nt::CRIA_ANIMAIS.with(&[&room]));
    }
    let home = ctx.db.house_block().house_block_by_owner().filter(&p.address).any(|h| hs::slot_gap((h.slot_x, h.slot_y), (sx, sy)) <= ls::HOME_SLOTS);
    if !home {
        return Err(nt::COLOQUE_ANIMAL_PERTO.wire());
    }
    let (q, r) = idlecore_core::slots::slot_tile(sx, sy);
    let busy = crate::housing::solid_at(ctx, sx, sy).is_some() || ctx.db.farm_animal().farm_animal_by_hex().filter((q, r)).any(|a| (a.slot_x, a.slot_y) == (sx, sy));
    if busy || idlecore_core::mounts::afloat(sx, sy) || idlecore_core::villages::no_building(sx, sy) {
        return Err(nt::ANIMAL_ESPACO_LIVRE.wire());
    }
    remove_item(ctx, &p.address, b.item, 1);
    ctx.db.farm_animal().insert(FarmAnimal { animal_id: 0, owner: p.address, kind: b.item.to_string(), slot_x: sx, slot_y: sy, hex_q: q, hex_r: r, feed: 0, since: now_secs(ctx) });
    Ok(())
}

fn mine(ctx: &ReducerContext, who: &str, id: u64) -> Result<(Player, FarmAnimal, &'static Breed), String> {
    let a = ctx.db.farm_animal().animal_id().find(id).ok_or(nt::NO_ANIMAL_ENCONTRADO)?;
    let p = ready_player(ctx, who, a.slot_x, a.slot_y)?;
    if a.owner != p.address {
        return Err(nt::ANIMAL_OUTRA_PESSOA.wire());
    }
    let b = ls::breed(&a.kind).ok_or(nt::ANIMAL_DESCONHECIDO)?;
    Ok((p, a, b))
}

pub fn tend(ctx: &ReducerContext, who: &str, id: u64) -> Result<(), String> {
    let (p, mut a, b) = mine(ctx, who, id)?;
    let now = now_secs(ctx);
    let home = shelter(ctx, &a.owner, (a.slot_x, a.slot_y));
    let (t, made) = b.collect(trough(&a), now, home);
    let (t, given) = b.serve(t, count_item(ctx, &p.address, ls::FEED), now, home);
    if made == 0 && given == 0 {
        return Err(match b.left_secs(t, now, home) {
            None => format!("{} está com fome: traga ração", b.label),
            Some(s) => format!("{} bem alimentada · próximo produto em {} min", b.label, s.div_ceil(60)),
        });
    }
    if given > 0 {
        remove_item(ctx, &p.address, ls::FEED, u64::from(given));
    }
    if made > 0 {
        add_item(ctx, &p.address, b.product, u64::from(made));
        crate::professions::gain(ctx, &p.address, pf::Prof::Farming, pf::TEND_XP * u64::from(made));
    }
    (a.feed, a.since) = (t.feed, t.since);
    ctx.db.farm_animal().animal_id().update(a);
    Ok(())
}

pub fn take_back(ctx: &ReducerContext, who: &str, id: u64) -> Result<(), String> {
    let (p, a, b) = mine(ctx, who, id)?;
    let made = b.ready(trough(&a), now_secs(ctx), shelter(ctx, &a.owner, (a.slot_x, a.slot_y)));
    if made > 0 {
        add_item(ctx, &p.address, b.product, u64::from(made));
    }
    add_item(ctx, &p.address, b.item, 1);
    ctx.db.farm_animal().animal_id().delete(id);
    Ok(())
}
