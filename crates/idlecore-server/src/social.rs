use idlecore_core::notices as nt;
use idlecore_core::combat_event::STATUS_ONLINE;
use idlecore_core::social as so;
use spacetimedb::{ReducerContext, Table, ViewContext};

use crate::economy::find_player;
use crate::types::*;

const UNKNOWN: &str = "Não existe jogador com esse nome";

fn pair(owner: &str, other: &str) -> String {
    format!("{owner}|{other}")
}

pub fn shown(ctx: &ReducerContext, address: &str) -> String {
    ctx.db.hero_name().player().find(address.to_string()).map_or_else(|| address.to_string(), |n| n.shown)
}

pub fn who(ctx: &ReducerContext, raw: &str) -> Option<String> {
    let key = so::name_key(raw);
    let found = ctx.db.hero_name().key().find(&key).map(|n| n.player).or_else(|| find_player(ctx, &key).map(|p| p.address));
    found.filter(|a| crate::quests::takes_part(a))
}

pub fn taken(ctx: &ReducerContext, key: &str, me: &str) -> bool {
    ctx.db.hero_name().key().find(key.to_string()).is_some_and(|n| n.player != me) || (key != me && ctx.db.player().address().find(key.to_string()).is_some())
}

pub fn settle(ctx: &ReducerContext, address: &str) {
    let identity = ctx.sender();
    let row = Viewer { identity, player: address.to_string() };
    if ctx.db.viewer().identity().find(identity).is_some() {
        ctx.db.viewer().identity().update(row);
    } else {
        ctx.db.viewer().insert(row);
    }
    if ctx.db.hero_name().player().find(address.to_string()).is_some() {
        return;
    }
    let Some(mut p) = find_player(ctx, address) else { return };
    let old = p.display_name.clone().filter(|n| so::shown_name(n).is_ok() && !taken(ctx, &so::name_key(n), address));
    let name = old.unwrap_or_else(|| address.to_string());
    if !taken(ctx, &so::name_key(&name), address) {
        ctx.db.hero_name().insert(HeroName { player: address.to_string(), key: so::name_key(&name), shown: name.clone(), changed_at: 0 });
    }
    p.display_name = Some(name);
    p.avatar = so::hero_of(address, &p.avatar).to_string();
    ctx.db.player().address().update(p);
}

pub fn sign_out(ctx: &ReducerContext) {
    ctx.db.viewer().identity().delete(ctx.sender());
}

pub fn forget_absent(ctx: &ReducerContext) {
    let gone: Vec<Viewer> = ctx.db.viewer().iter().filter(|v| ctx.db.presence().player().find(v.player.clone()).is_none()).collect();
    for v in gone {
        ctx.db.viewer().identity().delete(v.identity);
    }
}

pub fn rename(ctx: &ReducerContext, me: &str, raw: &str) -> Result<(), String> {
    let name = so::shown_name(raw)?;
    let key = so::name_key(&name);
    let now = now_secs(ctx);
    let mine = ctx.db.hero_name().player().find(me.to_string());
    if mine.as_ref().is_some_and(|m| m.shown == name) {
        return Err(nt::NOME.wire());
    }
    let wait = mine.as_ref().map_or(0, |m| so::rename_wait(m.changed_at, now));
    if wait > 0 {
        return Err(nt::TROCAR_NOME_NOVO.with(&[&so::days(wait)]));
    }
    if taken(ctx, &key, me) {
        return Err(nt::NAME_TAKEN.with(&[&name]));
    }
    let mut p = find_player(ctx, me).ok_or(nt::NO_PLAYER)?;
    let row = HeroName { player: me.to_string(), key, shown: name.clone(), changed_at: now };
    if mine.is_some() {
        ctx.db.hero_name().player().update(row);
    } else {
        ctx.db.hero_name().insert(row);
    }
    p.display_name = Some(name);
    ctx.db.player().address().update(p);
    Ok(())
}

pub fn choose_hero(ctx: &ReducerContext, me: &str, hero: &str, pay: bool) -> Result<(), String> {
    let mut p = find_player(ctx, me).ok_or(nt::NO_PLAYER)?;
    if p.hero_set && !pay {
        return Err(nt::TROQUE_PERSONAGEM_ABA.wire());
    }
    if let Some(no) = so::hero_refusal(hero, &p.avatar, p.hero_set, p.gold) {
        return Err(no);
    }
    let cost = so::hero_cost(p.hero_set);
    if cost > 0 {
        crate::economy::spend_gold(ctx, &mut p, cost, "hero_change")?;
    }
    p.avatar = hero.to_string();
    p.hero_set = true;
    ctx.db.player().address().update(p);
    Ok(())
}

pub fn silenced(ctx: &ReducerContext, owner: &str, other: &str) -> bool {
    ctx.db.muted().key().find(pair(owner, other)).is_some()
}

pub fn friends(ctx: &ReducerContext, a: &str, b: &str) -> bool {
    ctx.db.friend_tie().key().find(pair(a, b)).is_some_and(|t| t.state == so::FRIENDS)
}

pub fn hears(speaker: &Player, other: &Player) -> bool {
    other.status == STATUS_ONLINE && (speaker.position_x - other.position_x).hypot(speaker.position_y - other.position_y) <= so::CHAT_REACH
}

pub fn say(ctx: &ReducerContext, me: &str, channel: u8, raw: &str) -> Result<(), String> {
    let text = so::clean_text(raw).ok_or(nt::ESCREVA_ALGO_ANTES)?;
    let p = find_player(ctx, me).ok_or(nt::NO_PLAYER)?;
    let at_ms = now_ms(ctx);
    let old = ctx.db.chat_pace().player().find(me.to_string());
    let (window, count) = old.as_ref().map_or((0, 0), |o| (o.window, o.count));
    let (window, count) = so::pace(window, count, at_ms).ok_or(nt::ESPERE_POUCO_FALAR)?;
    let mut ears: Vec<String> = match channel {
        so::NEAR => crate::player::online_players(ctx).filter(|o| hears(&p, o)).map(|o| o.address).collect(),
        so::PARTY => {
            let id = crate::party::party_of(ctx, me).ok_or(nt::NO_GRUPO)?;
            crate::party::members(ctx, id)
        }
        _ => return Err(nt::CANAL_DESCONHECIDO.wire()),
    };
    ears.retain(|a| a != me && crate::quests::takes_part(a) && !silenced(ctx, a, me));
    ears.push(me.to_string());
    let pace = ChatPace { player: me.to_string(), window, count };
    if old.is_some() {
        ctx.db.chat_pace().player().update(pace);
    } else {
        ctx.db.chat_pace().insert(pace);
    }
    let name = shown(ctx, me);
    for to in ears {
        ctx.db.chat_line().insert(ChatLine { id: 0, to, from: me.to_string(), name: name.clone(), channel, text: text.clone(), at_ms });
    }
    Ok(())
}

pub fn sweep(ctx: &ReducerContext) {
    crate::announce::sweep(ctx);
    let now = now_ms(ctx);
    let old: Vec<u64> = ctx.db.chat_line().iter().filter(|l| l.at_ms + so::CHAT_KEEP_MS < now).map(|l| l.id).collect();
    for id in old {
        ctx.db.chat_line().id().delete(id);
    }
    let rested: Vec<String> = ctx.db.chat_pace().iter().filter(|p| p.window + so::CHAT_WINDOW_MS < now).map(|p| p.player).collect();
    for p in rested {
        ctx.db.chat_pace().player().delete(p);
    }
}

fn tie(ctx: &ReducerContext, owner: &str, other: &str, state: u8) {
    let row = FriendTie { key: pair(owner, other), owner: owner.to_string(), other: other.to_string(), state, since: now_secs(ctx) };
    if ctx.db.friend_tie().key().find(&row.key).is_some() {
        ctx.db.friend_tie().key().update(row);
    } else {
        ctx.db.friend_tie().insert(row);
    }
}

fn full(ctx: &ReducerContext, owner: &str) -> bool {
    ctx.db.friend_tie().ties_of().filter(owner).count() >= so::MAX_FRIENDS
}

pub fn befriend(ctx: &ReducerContext, me: &str, raw: &str) -> Result<(), String> {
    let other = who(ctx, raw).ok_or(UNKNOWN)?;
    if other == me {
        return Err(nt::JOGADOR.wire());
    }
    match ctx.db.friend_tie().key().find(pair(me, &other)).map(|t| t.state) {
        Some(so::FRIENDS) => return Err(nt::AMIGO.with(&[&shown(ctx, &other)])),
        Some(so::ASKED) => return Err(nt::PEDIDO_FOI_ENVIADO.wire()),
        Some(_) => {
            tie(ctx, me, &other, so::FRIENDS);
            tie(ctx, &other, me, so::FRIENDS);
            return Ok(());
        }
        None => {}
    }
    if silenced(ctx, me, &other) {
        return Err(nt::SILENCIOU_JOGADOR.wire());
    }
    if full(ctx, me) {
        return Err(nt::LISTA_AMIGOS_CHEIA.wire());
    }
    if silenced(ctx, &other, me) || full(ctx, &other) {
        return Err(nt::NO_JOGADOR_RECEBER_B.wire());
    }
    tie(ctx, me, &other, so::ASKED);
    tie(ctx, &other, me, so::WAITING);
    Ok(())
}

pub fn unfriend(ctx: &ReducerContext, me: &str, other: &str) -> Result<(), String> {
    ctx.db.friend_tie().key().delete(pair(me, other));
    ctx.db.friend_tie().key().delete(pair(other, me));
    Ok(())
}

pub fn silence(ctx: &ReducerContext, me: &str, other: &str, on: bool) -> Result<(), String> {
    let key = pair(me, other);
    if !on {
        ctx.db.muted().key().delete(key);
        return Ok(());
    }
    if other == me || find_player(ctx, other).is_none() {
        return Err(UNKNOWN.into());
    }
    if silenced(ctx, me, other) {
        return Ok(());
    }
    if ctx.db.muted().muted_by().filter(me).count() >= so::MAX_MUTED {
        return Err(nt::LISTA_SILENCIADOS.wire());
    }
    ctx.db.muted().insert(Muted { key, owner: me.to_string(), other: other.to_string() });
    ctx.db.party_invitation().key().delete(pair(me, other));
    if !friends(ctx, me, other) {
        unfriend(ctx, me, other)?;
    }
    Ok(())
}

pub fn viewer_of(ctx: &ViewContext) -> Option<String> {
    ctx.db.viewer().identity().find(ctx.sender()).map(|v| v.player)
}

fn name_in(ctx: &ViewContext, address: &str) -> String {
    ctx.db.hero_name().player().find(address.to_string()).map_or_else(|| address.to_string(), |n| n.shown)
}

#[spacetimedb::view(accessor = my_chat, public)]
pub fn my_chat(ctx: &ViewContext) -> Vec<ChatLine> {
    viewer_of(ctx).map_or(Vec::new(), |me| ctx.db.chat_line().lines_to().filter(me.as_str()).collect())
}

#[spacetimedb::view(accessor = my_friends, public)]
pub fn my_friends(ctx: &ViewContext) -> Vec<FriendCard> {
    let Some(me) = viewer_of(ctx) else { return Vec::new() };
    ctx.db
        .friend_tie()
        .ties_of()
        .filter(me.as_str())
        .map(|t| FriendCard {
            name: name_in(ctx, &t.other),
            online: t.state == so::FRIENDS && ctx.db.presence().player().find(t.other.clone()).is_some_and(|s| s.leave_at == 0),
            state: t.state,
            player: t.other,
        })
        .collect()
}

#[spacetimedb::view(accessor = my_muted, public)]
pub fn my_muted(ctx: &ViewContext) -> Vec<MutedCard> {
    let Some(me) = viewer_of(ctx) else { return Vec::new() };
    ctx.db.muted().muted_by().filter(me.as_str()).map(|m| MutedCard { name: name_in(ctx, &m.other), player: m.other }).collect()
}

#[spacetimedb::view(accessor = my_name, public)]
pub fn my_name(ctx: &ViewContext) -> Option<NameCard> {
    let me = viewer_of(ctx)?;
    ctx.db.hero_name().player().find(me).map(|n| NameCard { shown: n.shown, changed_at: n.changed_at })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_only_carries_so_far() {
        let a = crate::player::resolve_login(None, "ana", "1", 100).unwrap().player;
        let mut b = crate::player::resolve_login(None, "beto", "2", 100).unwrap().player;
        assert!(hears(&a, &b));
        b.position_x = a.position_x + so::CHAT_REACH + 1.0;
        assert!(!hears(&a, &b));
        b.position_x = a.position_x;
        b.status = "offline".into();
        assert!(!hears(&a, &b));
    }

    #[test]
    fn each_side_of_a_friendship_has_its_own_row() {
        assert_ne!(pair("ana", "beto"), pair("beto", "ana"));
        assert_ne!(pair("a", "b_c"), pair("a_b", "c"));
    }
}
