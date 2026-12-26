use idlecore_core::combat_event::STATUS_ONLINE;
use idlecore_core::live as lv;
use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use crate::types::{bot, bot_mind, fishing_cast, live_aura, live_camera, live_bridge, live_event, live_feed, live_score, live_show, live_speech, live_stage, live_viewer, player, now_ms, now_secs, tile_id_of, Bot, LiveAura, LiveCamera, LiveEvent, LiveFeed, LiveScore, LiveShow, LiveSpeech, LiveStage, LiveViewer};

pub fn guard(ctx: &ReducerContext) -> Result<(), String> {
    let listed = ctx.db.live_bridge().identity().find(ctx.sender().to_string()).is_some();
    if lv::bridge_allowed(listed, crate::steam::required(ctx)) { Ok(()) } else { Err(nt::LIVE_BRIDGE_ONLY.wire()) }
}

fn show(ctx: &ReducerContext) -> Option<LiveShow> {
    ctx.db.live_show().id().find(0).filter(|s| s.on)
}

pub fn host_spot(ctx: &ReducerContext) -> Option<(f64, f64)> {
    let s = show(ctx)?;
    let p = crate::economy::find_player(ctx, &s.host)?;
    Some((p.position_x, p.position_y))
}

fn feed(ctx: &ReducerContext, nickname: &str, text: &str) {
    ctx.db.live_feed().insert(LiveFeed { feed_id: 0, at: now_secs(ctx), nickname: nickname.to_string(), text: text.to_string() });
    let mut ids: Vec<u64> = ctx.db.live_feed().iter().map(|f| f.feed_id).collect();
    if ids.len() > lv::FEED_KEEP {
        ids.sort_unstable();
        for id in &ids[..ids.len() - lv::FEED_KEEP] {
            ctx.db.live_feed().feed_id().delete(id);
        }
    }
}

pub fn event(ctx: &ReducerContext, kind: u8, nickname: &str, address: &str, amount: u32) {
    ctx.db.live_event().insert(LiveEvent { event_id: 0, at: now_secs(ctx), kind, nickname: nickname.to_string(), address: address.to_string(), amount });
    let mut ids: Vec<u64> = ctx.db.live_event().iter().map(|e| e.event_id).collect();
    if ids.len() > lv::EVENT_KEEP {
        ids.sort_unstable();
        for id in &ids[..ids.len() - lv::EVENT_KEEP] {
            ctx.db.live_event().event_id().delete(id);
        }
    }
}

pub fn leveled(ctx: &ReducerContext, address: &str, level: u32) {
    let Some(v) = ctx.db.live_viewer().address().find(address.to_string()) else { return };
    event(ctx, lv::EVENT_LEVEL, &v.nickname, address, level);
    feed(ctx, &v.nickname, &format!("subiu para o nível {level}!"));
    if let Some(mut row) = ctx.db.bot_mind().address().find(address.to_string()) {
        let m = idlecore_core::live_mind::celebrate(&crate::minds::mind_of(&row), now_ms(ctx));
        crate::minds::put(&mut row, &m);
        ctx.db.bot_mind().address().update(row);
    }
}

fn greet_newcomer(ctx: &ReducerContext, address: &str) {
    let Some(me) = ctx.db.player().address().find(address.to_string()) else { return };
    let at = (me.position_x, me.position_y);
    let crowd: Vec<(String, (f64, f64))> = ctx
        .db
        .live_viewer()
        .iter()
        .filter(|v| v.active && v.address != address && ctx.db.bot().address().find(&v.address).is_some())
        .filter_map(|v| ctx.db.player().address().find(v.address.clone()).map(|p| (v.address, (p.position_x, p.position_y))))
        .collect();
    let now = now_ms(ctx);
    let mut sent = 0;
    for host in idlecore_core::live_mind::nearest_others(&crowd, address, at, idlecore_core::live_mind::WELCOME_REACH, crowd.len()) {
        if sent >= idlecore_core::live_mind::WELCOMERS {
            break;
        }
        if crate::bots::welcome(ctx, &host, address, now) {
            sent += 1;
        }
    }
}

pub fn aura_of(ctx: &ReducerContext, address: &str, now: u64) -> Option<LiveAura> {
    ctx.db.live_aura().address().find(address.to_string()).filter(|a| a.until > now)
}

pub fn say_as(ctx: &ReducerContext, address: &str, text: &str) {
    if let Some(v) = ctx.db.live_viewer().address().find(address.to_string()) {
        feed(ctx, &v.nickname, text);
        speak(ctx, address, text);
    }
}

pub fn speak(ctx: &ReducerContext, address: &str, text: &str) {
    ctx.db.live_speech().insert(LiveSpeech { say_id: 0, address: address.to_string(), text: lv::bubble_text(text), at_ms: now_ms(ctx) });
    let mut ids: Vec<u64> = ctx.db.live_speech().iter().map(|s| s.say_id).collect();
    if ids.len() > lv::SPEECH_KEEP {
        ids.sort_unstable();
        for id in &ids[..ids.len() - lv::SPEECH_KEEP] {
            ctx.db.live_speech().say_id().delete(id);
        }
    }
}

pub fn sweep(ctx: &ReducerContext, now: u64) {
    for v in ctx.db.live_viewer().iter().filter(|v| v.active && lv::idle(v.last_seen, now)).collect::<Vec<_>>() {
        let nick = v.nickname.clone();
        park(ctx, v);
        feed(ctx, &nick, "foi descansar");
    }
    for v in ctx.db.live_viewer().iter().filter(|v| v.active).collect::<Vec<_>>() {
        clock_in(ctx, &v.address);
    }
    for c in ctx.db.fishing_cast().iter().filter(|c| lv::is_live(&c.address) && ctx.db.bot().address().find(&c.address).is_none()).collect::<Vec<_>>() {
        crate::fishing::drop_line(ctx, &c.address);
    }
    let mut shots: Vec<LiveCamera> = ctx.db.live_camera().iter().collect();
    shots.sort_by_key(|c| c.seq);
    let extra = shots.len().saturating_sub(lv::CAMERA_QUEUE_MAX);
    for (i, c) in shots.iter().enumerate() {
        if i < extra || now >= c.at + lv::CAMERA_KEEP_SECS {
            ctx.db.live_camera().seq().delete(c.seq);
        }
    }
    for a in ctx.db.live_aura().iter().filter(|a| a.until <= now).collect::<Vec<_>>() {
        ctx.db.live_aura().address().delete(&a.address);
    }
}

pub fn cheer(ctx: &ReducerContext, tiktok_id: &str, nickname: &str, kind: u8, amount: u32) -> Result<(), String> {
    let v = join(ctx, tiktok_id, nickname)?;
    let Some(g) = lv::gift_of(kind, amount) else { return Ok(()) };
    if kind == lv::CHEER_GIFT {
        let mut s = score_of(ctx, &v.address);
        s.gifts = s.gifts.saturating_add(u64::from(amount.clamp(1, 1000)));
        put_score(ctx, s);
    }
    let now = now_secs(ctx);
    let now_ms_val = now_ms(ctx);
    if let Some(mut p) = ctx.db.player().address().find(v.address.clone()) {
        let max = crate::combat::max_hp_of(&p);
        let cur = crate::combat::hp_of(&p);
        p.player_hp = (cur + max * g.heal_pct / 100).min(max).max(1);
        if g.empower_ms > 0 {
            p.empowered_until_ms = p.empowered_until_ms.max(now_ms_val + g.empower_ms);
        }
        ctx.db.player().address().update(p.clone());
        if g.xp > 0 {
            crate::economy::add_xp(ctx, &mut p, g.xp, "live_cheer");
        }
        if g.potions > 0 {
            crate::objects::add_item(ctx, &v.address, idlecore_core::crafting::POTION, g.potions);
        }
    }
    let until = aura_of(ctx, &v.address, now).map_or(now, |a| a.until.max(now)) + g.aura_secs;
    let kind_now = aura_of(ctx, &v.address, now).map_or(kind, |a| if a.kind == lv::CHEER_GIFT { a.kind } else { kind });
    let row = LiveAura { address: v.address.clone(), kind: kind_now, until: until.min(now + 900) };
    match ctx.db.live_aura().address().find(&v.address) {
        Some(_) => ctx.db.live_aura().address().update(row),
        None => ctx.db.live_aura().insert(row),
    };
    let last_same = ctx.db.live_event().iter().filter(|e| e.address == v.address && e.kind == kind).map(|e| e.at).max();
    if lv::loud(kind, last_same, now) {
        event(ctx, kind, &v.nickname, &v.address, amount);
        feed(ctx, &v.nickname, lv::cheer_text(kind));
    }
    Ok(())
}

pub fn start(ctx: &ReducerContext, host: &str) -> Result<(), String> {
    open(ctx, host, lv::PLATFORM_TIKTOK)
}

pub fn open(ctx: &ReducerContext, host: &str, platform: u8) -> Result<(), String> {
    guard(ctx)?;
    let host = host.trim().to_lowercase();
    let mut cam = ctx.db.player().address().find(host.clone()).ok_or(nt::NO_PLAYER)?;
    if lv::is_camera(&host) {
        let at = lv::outside((cam.position_x, cam.position_y), idlecore_core::villages::safe);
        place(&mut cam, at);
        cam.grace_until = now_secs(ctx) + lv::CAMERA_GRACE_SECS;
        cam.display_name = Some("Câmera".to_string());
        ctx.db.player().address().update(cam);
    }
    let now = now_secs(ctx);
    let stage = LiveStage { platform, host: host.clone(), on: true, started_at: now };
    match ctx.db.live_stage().platform().find(platform) {
        Some(_) => ctx.db.live_stage().platform().update(stage),
        None => ctx.db.live_stage().insert(stage),
    };
    match ctx.db.live_show().id().find(0) {
        Some(s) if s.on => {
            feed(ctx, "", &format!("A live da {} entrou", lv::platform_name(platform)));
        }
        Some(_) => {
            ctx.db.live_show().id().update(LiveShow { id: 0, host, on: true, started_at: now });
            feed(ctx, "", "A live começou");
        }
        None => {
            ctx.db.live_show().insert(LiveShow { id: 0, host, on: true, started_at: now });
            feed(ctx, "", "A live começou");
        }
    }
    Ok(())
}

pub fn stop(ctx: &ReducerContext) -> Result<(), String> {
    close(ctx, lv::PLATFORM_TIKTOK)
}

pub fn close(ctx: &ReducerContext, platform: u8) -> Result<(), String> {
    guard(ctx)?;
    if let Some(mut st) = ctx.db.live_stage().platform().find(platform) {
        st.on = false;
        ctx.db.live_stage().platform().update(st);
    }
    let open: Vec<LiveStage> = ctx.db.live_stage().iter().filter(|s| s.on).collect();
    let everyone = open.is_empty();
    for v in ctx.db.live_viewer().iter().filter(|v| v.active && (everyone || lv::platform_of(&v.address) == platform)).collect::<Vec<_>>() {
        park(ctx, v);
    }
    if let Some(mut s) = ctx.db.live_show().id().find(0) {
        match lv::next_host(open.iter().map(|o| o.host.as_str()), &s.host) {
            Some(host) => {
                s.host = host;
                feed(ctx, "", &format!("A live da {} saiu", lv::platform_name(platform)));
            }
            None => {
                s.on = false;
                feed(ctx, "", "A live terminou");
            }
        }
        ctx.db.live_show().id().update(s);
    }
    Ok(())
}

fn score_of(ctx: &ReducerContext, address: &str) -> LiveScore {
    ctx.db.live_score().address().find(address.to_string()).unwrap_or(LiveScore { address: address.to_string(), gifts: 0, online_secs: 0, since: 0 })
}

fn put_score(ctx: &ReducerContext, s: LiveScore) {
    if ctx.db.live_score().address().find(&s.address).is_some() {
        ctx.db.live_score().address().update(s);
    } else {
        ctx.db.live_score().insert(s);
    }
}

fn clock_in(ctx: &ReducerContext, address: &str) {
    let mut s = score_of(ctx, address);
    if s.since == 0 {
        s.since = now_secs(ctx);
        put_score(ctx, s);
    }
}

fn clock_out(ctx: &ReducerContext, address: &str) {
    let mut s = score_of(ctx, address);
    if s.since != 0 {
        s.online_secs = lv::leave_session(s.online_secs, s.since, now_secs(ctx));
        s.since = 0;
        put_score(ctx, s);
    }
}

fn park(ctx: &ReducerContext, mut v: LiveViewer) {
    clock_out(ctx, &v.address);
    v.active = false;
    v.order = lv::ORDER_FREE;
    v.order_until = 0;
    ctx.db.bot().address().delete(&v.address);
    crate::fishing::drop_line(ctx, &v.address);
    crate::player::logout(ctx, &v.address);
    ctx.db.live_viewer().address().update(v);
}

fn make_room(ctx: &ReducerContext, keep: &str) {
    let active: Vec<(String, u64)> = ctx.db.live_viewer().iter().filter(|v| v.active && v.address != keep).map(|v| (v.address, v.last_seen)).collect();
    for address in lv::to_park(active.iter().map(|(a, s)| (a.as_str(), *s)), lv::MAX_ACTIVE) {
        if let Some(v) = ctx.db.live_viewer().address().find(&address) {
            park(ctx, v);
        }
    }
}

fn place(p: &mut crate::types::Player, at: (f64, f64)) {
    let (q, r) = crate::movement::tile_at(at.0, at.1);
    p.position_x = at.0;
    p.position_y = at.1;
    p.hex_q = q;
    p.hex_r = r;
    p.hex_id = tile_id_of(q, r);
}

fn wake(ctx: &ReducerContext, address: &str, tiktok_id: &str, nickname: &str, host: (f64, f64)) -> Result<(), String> {
    let now = now_secs(ctx);
    let spot = lv::ring_spot(host, tiktok_id);
    let home = match ctx.db.player().address().find(address.to_string()) {
        None => {
            let mut p = crate::player::resolve_login(None, address, "live", now)?.player;
            place(&mut p, spot);
            p.display_name = Some(nickname.to_string());
            p.avatar = lv::skin_of(tiktok_id).to_string();
            p.status = STATUS_ONLINE.to_string();
            p.weapon = 0;
            ctx.db.player().insert(p);
            spot
        }
        Some(mut p) => {
            p.display_name = Some(nickname.to_string());
            p.status = STATUS_ONLINE.to_string();
            p.last_seen = now;
            if (p.position_x - host.0).hypot(p.position_y - host.1) > lv::FAR_FROM_HOST {
                place(&mut p, spot);
            }
            let at = (p.position_x, p.position_y);
            ctx.db.player().address().update(p);
            at
        }
    };
    let (q, r) = crate::movement::tile_at(home.0, home.1);
    crate::world::ensure_tiles_around(ctx, q, r);
    crate::world::ensure_deco_around(ctx, q, r);
    let row = Bot { address: address.to_string(), home_x: home.0, home_y: home.1, goal_x: home.0, goal_y: home.1, task: 0, target_id: 0, next_think_ms: 0 };
    match ctx.db.bot().address().find(address.to_string()) {
        Some(_) => ctx.db.bot().address().update(row),
        None => ctx.db.bot().insert(row),
    };
    Ok(())
}

pub fn join(ctx: &ReducerContext, tiktok_id: &str, nickname: &str) -> Result<LiveViewer, String> {
    guard(ctx)?;
    let host = host_spot(ctx).ok_or(nt::LIVE_OFF)?;
    let address = lv::address_of(tiktok_id).ok_or(nt::LIVE_BAD_ID)?;
    let nick = lv::clean_nick(nickname, tiktok_id);
    let now = now_secs(ctx);
    let (row, woke) = match ctx.db.live_viewer().address().find(&address) {
        Some(mut v) => {
            let woke = !v.active;
            v.nickname = nick.clone();
            v.last_seen = now;
            v.active = true;
            (v, woke)
        }
        None => {
            let v = LiveViewer { address: address.clone(), nickname: nick.clone(), order: lv::ORDER_FREE, order_arg: String::new(), order_until: 0, joined_at: now, last_seen: now, last_said_ms: 0, active: true };
            ctx.db.live_viewer().insert(v.clone());
            feed(ctx, &nick, "entrou no jogo");
            event(ctx, lv::EVENT_JOIN, &nick, &address, 0);
            (v, true)
        }
    };
    if woke {
        make_room(ctx, &address);
        wake(ctx, &address, tiktok_id, &nick, host)?;
        let back = row.joined_at != now;
        if back {
            feed(ctx, &nick, "voltou para o jogo");
            event(ctx, lv::EVENT_BACK, &nick, &address, 0);
        } else {
            greet_newcomer(ctx, &address);
        }
        speak(ctx, &address, lv::greeting(back, &address));
    }
    if woke {
        clock_in(ctx, &address);
    }
    ctx.db.live_viewer().address().update(row.clone());
    Ok(row)
}

fn random_heading(ctx: &ReducerContext) -> String {
    ["norte", "sul", "leste", "oeste"][(ctx.random::<u64>() % 4) as usize].to_string()
}

pub fn say(ctx: &ReducerContext, tiktok_id: &str, nickname: &str, text: &str) -> Result<(), String> {
    let mut v = join(ctx, tiktok_id, nickname)?;
    let now = now_ms(ctx);
    if v.last_said_ms != 0 && now < v.last_said_ms + lv::SAY_GAP_MS {
        return Ok(());
    }
    v.last_said_ms = now;
    let Some(text) = lv::clean_text(text) else {
        ctx.db.live_viewer().address().update(v);
        return Ok(());
    };
    match lv::parse(&text) {
        Some(order) if order.kind == lv::ORDER_CAMERA => {
            if ask_camera(ctx, &v.address, now / 1000) {
                feed(ctx, &v.nickname, &lv::label(order.kind, ""));
            }
        }
        Some(order) if order.kind == lv::ORDER_WHERE => {
            ask_camera(ctx, &v.address, now / 1000);
            if let Some(line) = lv::shout(order.kind, "") {
                speak(ctx, &v.address, &line);
            }
            if let (Some(host), Some(p)) = (host_spot(ctx), ctx.db.player().address().find(v.address.clone())) {
                feed(ctx, &v.nickname, &lv::whereabouts(host, (p.position_x, p.position_y), &doing(ctx, &v, now / 1000)));
            }
        }
        Some(mut order) => {
            if order.kind == lv::ORDER_EXPLORE && order.arg.is_empty() {
                order.arg = random_heading(ctx);
            }
            v.order = order.kind;
            v.order_until = if order.kind == lv::ORDER_FREE { 0 } else { now / 1000 + lv::ORDER_SECS };
            v.order_arg = order.arg;
            if order.kind == lv::ORDER_HOME {
                if let (Some(host), Some(mut b)) = (host_spot(ctx), ctx.db.bot().address().find(&v.address)) {
                    (b.home_x, b.home_y) = lv::ring_spot(host, tiktok_id);
                    b.next_think_ms = 0;
                    ctx.db.bot().address().update(b);
                }
            }
            if let Some(line) = lv::shout(v.order, &v.order_arg) {
                speak(ctx, &v.address, &line);
            }
            feed(ctx, &v.nickname, &lv::news(v.order, &v.order_arg));
        }
        None => {
            feed(ctx, &v.nickname, &text);
            speak(ctx, &v.address, &text);
        }
    }
    ctx.db.live_viewer().address().update(v);
    Ok(())
}

fn ask_camera(ctx: &ReducerContext, address: &str, now_s: u64) -> bool {
    let pending: Vec<(String, u64)> = ctx.db.live_camera().iter().map(|c| (c.address, c.at)).collect();
    if !lv::wants_camera(&pending, address, now_s) {
        return false;
    }
    ctx.db.live_camera().insert(LiveCamera { seq: 0, address: address.to_string(), at: now_s });
    true
}

fn doing(ctx: &ReducerContext, v: &LiveViewer, now_s: u64) -> String {
    if lv::stored(v.order) && v.order != lv::ORDER_FREE && lv::order_live(v.order_until, now_s) {
        return lv::label(v.order, &v.order_arg);
    }
    ctx.db.bot_mind().address().find(v.address.clone()).map_or_else(|| lv::label(lv::ORDER_FREE, ""), |m| idlecore_core::live_mind::state_label(m.state).to_string())
}

pub fn order_of(ctx: &ReducerContext, address: &str, now_s: u64) -> Option<(u8, String)> {
    if !lv::is_live(address) {
        return None;
    }
    let v = ctx.db.live_viewer().address().find(address.to_string())?;
    (v.active && lv::order_live(v.order_until, now_s)).then_some((v.order, v.order_arg))
}

pub fn find_mate(ctx: &ReducerContext, name: &str) -> Option<(f64, f64)> {
    let want = name.to_lowercase();
    let address = ctx
        .db
        .live_viewer()
        .iter()
        .find(|v| v.active && (v.nickname.to_lowercase() == want || v.address == format!("{}{}", lv::ADDRESS_PREFIX, lv::tag(&want))))
        .map(|v| v.address)
        .unwrap_or(want);
    let p = crate::economy::find_player(ctx, &address)?;
    Some((p.position_x, p.position_y))
}
