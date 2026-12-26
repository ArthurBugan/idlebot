use super::*;

pub(super) fn drain_notes(channel: Res<AudioChannel<SfxChannel>>, time: Res<Time>, mut sfx: ResMut<Sfx>, mut watch: ResMut<AudioWatch>) {
    let notes: Vec<Note> = match NOTES.lock() {
        Ok(mut q) => q.drain(..).collect(),
        Err(_) => return,
    };
    let dt = time.delta_secs();
    sfx.clock += dt;
    let w = &mut *watch;
    w.inv_quiet = (w.inv_quiet - dt).max(0.0);
    w.chop_recent = (w.chop_recent - dt).max(0.0);
    for n in notes {
        match n {
            Note::Play(s) => sfx.shoot(&channel, s),
            Note::Sent(label) => {
                if label == "chop" {
                    w.chop_recent = FELL_WINDOW_SECS;
                }
                for s in sent_shots(label) {
                    sfx.shoot(&channel, s);
                }
            }
            Note::Expect(label, cue) => {
                let q = w.expect.entry(label).or_default();
                if q.len() < 8 {
                    q.push_back(cue);
                }
            }
            Note::Done(label, ok) => {
                if quiets_inventory(label) {
                    w.inv_quiet = INV_QUIET_SECS;
                }
                let expected = w.expect.get_mut(label).and_then(|q| q.pop_front());
                match (ok, expected) {
                    (true, Some(cue)) => sfx.play(&channel, cue, result_shots(label, true).first().map_or(0.55, |s| s.volume)),
                    _ => {
                        for s in result_shots(label, ok) {
                            sfx.shoot(&channel, s);
                        }
                    }
                }
            }
            Note::WatchObject(id, cue) => {
                if w.objects.len() < 16 {
                    w.objects.push((id, cue, WATCH_OBJECT_SECS));
                }
            }
        }
    }
}

pub(super) fn play_scheduled(channel: Res<AudioChannel<SfxChannel>>, time: Res<Time>, mut sfx: ResMut<Sfx>) {
    if sfx.scheduled.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    let mut due = Vec::new();
    sfx.scheduled.retain_mut(|s| {
        s.delay -= dt;
        if s.delay <= 0.0 {
            due.push(*s);
            false
        } else {
            true
        }
    });
    for s in due {
        sfx.play(&channel, s.cue, s.volume);
    }
}

pub(super) fn play_inventory_sfx(channel: Res<AudioChannel<SfxChannel>>, mut sfx: ResMut<Sfx>, mut watch: ResMut<AudioWatch>, inv: Res<Inventory>) {
    let items: u64 = inv.counts.values().sum();
    let gear = inv.gear.len();
    let w = &mut *watch;
    if w.primed && w.inv_quiet <= 0.0 {
        if gear > w.gear {
            sfx.play(&channel, Cue::LootGear, 0.5);
        } else if items > w.items {
            sfx.play(&channel, Cue::Pickup, 0.4);
        }
    }
    w.primed = w.primed || items > 0 || gear > 0;
    w.items = items;
    w.gear = gear;
}

pub(super) fn combat_sfx(channel: Res<AudioChannel<SfxChannel>>, mut sfx: ResMut<Sfx>, mut watch: ResMut<AudioWatch>, net: Res<Net>) {
    let guard = match net.conn.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    let (Some(conn), Some(addr)) = (guard.as_ref(), net.address.as_ref()) else { return };
    let Some(me) = conn.db.player().address().find(addr) else { return };
    let w = &mut *watch;
    if w.level > 0 && me.level > w.level {
        sfx.play(&channel, Cue::LevelUp, 0.6);
    }
    w.level = me.level;
    if w.gold.is_some_and(|g| me.gold > g) && w.inv_quiet <= 0.0 {
        sfx.play(&channel, Cue::Coins, 0.45);
    }
    w.gold = Some(me.gold);
    let mut fresh: Vec<_> = conn
        .db
        .combat_event()
        .iter()
        .filter(|e| w.last_event.is_none_or(|last| e.event_id > last))
        .collect();
    let Some(newest) = fresh.iter().map(|e| e.event_id).max() else { return };
    let first = w.last_event.is_none();
    w.last_event = Some(newest);
    if first {
        return;
    }
    fresh.sort_by_key(|e| e.event_id);
    let mut played = 0;
    let felled: HashMap<u64, String> = fresh.iter().filter(|e| e.kind == CE_MOB_FELL).map(|e| (e.attacker_mob, e.detail.clone())).collect();
    if w.cries.len() > 256 {
        w.cries.clear();
    }
    for e in &fresh {
        if let Some(m) = conn.db.mob().mob_id().find(&e.attacker_mob) {
            let boss = w.bosses.as_ref().is_some_and(|b| b.contains(&m.mob_id));
            w.cries.insert(m.mob_id, Cry::of(&m.kind, m.elite, boss));
        } else if let Some(kind) = felled.get(&e.attacker_mob) {
            w.cries.entry(e.attacker_mob).or_insert_with(|| Cry::of(kind, false, false));
        }
    }
    let ((lq, lr), radius) = listener((me.hex_q, me.hex_r), ear());
    for e in fresh {
        let target = idlecore_core::grid::TileCoord::from_id(e.target_hex_id);
        let d = (target.x - lq).abs().max((target.y - lr).abs());
        let Some(gain) = gain_within(d, radius) else { continue };
        let mine = match e.kind.as_str() {
            CE_PLAYER_HIT => detail_mentions(&e.detail, addr),
            _ => e.target_hex_id == me.hex_id,
        };
        for l in event_layers(&e.kind, &e.detail, mine, gain, w.cries.get(&e.attacker_mob).copied(), felled.contains_key(&e.attacker_mob)) {
            if played >= MAX_EVENT_SOUNDS_PER_FRAME {
                return;
            }
            if !sfx.rng.roll(l.chance) {
                continue;
            }
            sfx.play_at(&channel, l.cue, l.volume, l.rate);
            played += 1;
        }
    }
}

pub fn newly_felled(prev: &HashSet<u64>, next: &HashSet<u64>) -> usize {
    next.difference(prev).count()
}

pub(super) fn world_sfx(channel: Res<AudioChannel<SfxChannel>>, time: Res<Time>, mut sfx: ResMut<Sfx>, mut watch: ResMut<AudioWatch>, net: Res<Net>) {
    let w = &mut *watch;
    let dt = time.delta_secs();
    w.world_poll -= dt;
    for o in w.objects.iter_mut() {
        o.2 -= dt;
    }
    w.objects.retain(|o| o.2 > 0.0);
    if w.world_poll > 0.0 {
        return;
    }
    w.world_poll = 0.15;
    let Ok(guard) = net.conn.lock() else { return };
    let Some(conn) = guard.as_ref() else { return };
    let mut gone = Vec::new();
    w.objects.retain(|(id, cue, _)| {
        let alive = conn.db.world_object().object_id().find(id).is_some();
        if !alive {
            gone.push(*cue);
        }
        alive
    });
    let now_secs = crate::time_ext::now_unix_secs();
    let felled: HashSet<u64> = conn.db.scenery_stump().iter().filter(|s| s.regrow_at > now_secs).map(|s| s.key).collect();
    drop(guard);
    for cue in gone {
        sfx.play(&channel, cue, 0.7);
    }
    if let Some(prev) = w.felled.as_ref() {
        if w.chop_recent > 0.0 && newly_felled(prev, &felled) > 0 {
            sfx.play(&channel, Cue::TreeFall, 0.7);
            w.chop_recent = 0.0;
        }
    }
    w.felled = Some(felled);
}

pub(super) fn current_biome(net: &Net) -> Option<Option<Biome>> {
    let guard = net.conn.lock().ok()?;
    let (conn, addr) = (guard.as_ref()?, net.address.as_ref()?);
    let me = conn.db.player().address().find(addr)?;
    let ((q, r), _) = listener((me.hex_q, me.hex_r), ear());
    Some(idlecore_core::earth::biome_at_tile(q, r))
}

pub(super) fn play_footsteps(
    channel: Res<AudioChannel<SfxChannel>>,
    time: Res<Time>,
    net: Res<Net>,
    mut sfx: ResMut<Sfx>,
    mut watch: ResMut<AudioWatch>,
    skins: Res<PlayerSkins>,
    me: Query<&crate::player::ClientPlayer>,
    mut wet: Local<(bool, usize)>,
) {
    let (swimming, moving) = me.single().map_or((false, false), |p| (p.swimming, p.velocity.length() > 0.5));
    if swimming && !wet.0 {
        sfx.play(&channel, Cue::Splash, 0.6);
    } else if swimming && moving && skins.swim_frame != wet.1 && skins.swim_frame == 2 {
        sfx.play(&channel, Cue::Stroke, 0.35);
    }
    *wet = (swimming, skins.swim_frame);
    let w = &mut *watch;
    w.surface_poll -= time.delta_secs();
    if w.surface_poll <= 0.0 {
        w.surface_poll = 0.5;
        if let Some(b) = current_biome(&net) {
            w.surface = Some(Surface::of_biome(b));
        }
    }
    let step = w.surface.unwrap_or(Surface::Grass).cue();
    let walk = skins.walk_frame;
    let run = skins.run_frame;
    if !skins.mount && skins.attack.is_none() {
        if walk != w.walk_frame && is_footfall(walk, crate::skins::WALK_FRAMES) {
            sfx.play(&channel, step, 0.26);
        }
        if run != w.run_frame && is_footfall(run, crate::skins::RUN_FRAMES) {
            sfx.play(&channel, step, 0.36);
        }
    }
    w.walk_frame = walk;
    w.run_frame = run;
}

pub(super) fn pose_sfx(channel: Res<AudioChannel<SfxChannel>>, mut sfx: ResMut<Sfx>, mut watch: ResMut<AudioWatch>, skins: Res<PlayerSkins>) {
    let w = &mut *watch;
    if let Some(a) = anim_started(w.attack, w.attack_time, skins.attack, skins.attack_time) {
        for s in anim_shots(a) {
            sfx.shoot(&channel, s);
        }
    }
    w.attack = skins.attack;
    w.attack_time = skins.attack_time;
    if skins.pose != w.pose {
        match (w.pose, skins.pose) {
            (_, Some(AttackAnim::Dead)) => {
                sfx.play(&channel, Cue::Death, 0.6);
                sfx.play(&channel, Cue::Hurt, 0.5);
            }
            (Some(AttackAnim::Dead), _) => sfx.play(&channel, Cue::Respawn, 0.5),
            (_, Some(AttackAnim::FishWait)) => sfx.play(&channel, Cue::FishPlop, 0.35),
            _ => {}
        }
        w.pose = skins.pose;
    }
}

pub(super) fn ui_sfx(
    channel: Res<AudioChannel<SfxChannel>>,
    mut sfx: ResMut<Sfx>,
    q: Query<(Entity, &Interaction, Option<&ThemedButton>), Changed<Interaction>>,
    mut prev: Local<HashMap<Entity, Interaction>>,
) {
    for (e, i, themed) in &q {
        let before = prev.insert(e, *i).unwrap_or(Interaction::None);
        match *i {
            Interaction::Pressed if themed.is_some_and(|t| !t.enabled) => sfx.play(&channel, Cue::UiError, 0.25),
            Interaction::Pressed => sfx.play(&channel, Cue::UiClick, 0.35),
            Interaction::Hovered if before == Interaction::None && themed.is_some_and(|t| t.enabled) => {
                sfx.play(&channel, Cue::UiHover, 0.18)
            }
            _ => {}
        }
    }
    if prev.len() > 4096 {
        prev.clear();
    }
}

pub fn panel_cue(before: CommandPanel, after: CommandPanel) -> Option<Cue> {
    match (before.open, after.open) {
        (false, true) => Some(Cue::UiOpen),
        (true, false) => Some(Cue::UiClose),
        (true, true) if before.tab != after.tab => Some(Cue::UiTab),
        _ => None,
    }
}

pub(super) fn panel_sfx(
    channel: Res<AudioChannel<SfxChannel>>,
    mut sfx: ResMut<Sfx>,
    panel: Res<CommandPanel>,
    drag: Res<DragState>,
    chest: Res<ChestNear>,
    mut last: Local<Option<(CommandPanel, bool, Option<u64>)>>,
) {
    let next = (*panel, drag.item.is_some(), chest.0);
    let Some((before, dragging, near)) = last.replace(next) else { return };
    if let Some(cue) = panel_cue(before, *panel) {
        sfx.play(&channel, cue, 0.4);
    }
    match (dragging, next.1) {
        (false, true) => sfx.play(&channel, Cue::UiDrag, 0.35),
        (true, false) => sfx.play(&channel, Cue::UiDrop, 0.4),
        _ => {}
    }
    if panel.open && near.is_none() && next.2.is_some() {
        sfx.play(&channel, Cue::ChestOpen, 0.45);
    }
}

pub(super) fn hud_sfx(
    channel: Res<AudioChannel<SfxChannel>>,
    time: Res<Time>,
    net: Res<Net>,
    stamina: Option<Res<crate::stamina_hud::StaminaPrediction>>,
    mut sfx: ResMut<Sfx>,
    mut watch: ResMut<AudioWatch>,
) {
    let w = &mut *watch;
    if let Some(s) = stamina {
        let ex = s.exhausted(crate::time_ext::now_unix_ms());
        if ex && !w.exhausted {
            sfx.play(&channel, Cue::Exhausted, 0.5);
        }
        w.exhausted = ex;
    }
    w.hud_poll -= time.delta_secs();
    if w.hud_poll > 0.0 || net.address.is_none() {
        return;
    }
    w.hud_poll = 1.0;
    let ids: HashSet<u64> = crate::boss_hud::bosses(&net).into_iter().map(|b| b.mob_id).collect();
    if let Some(seen) = w.bosses.as_mut() {
        if ids.iter().any(|id| !seen.contains(id)) {
            sfx.play(&channel, Cue::BossRoar, 0.55);
        }
        seen.extend(ids);
    } else {
        w.bosses = Some(ids);
    }
    let invite = crate::party_hud::pending_invite(&net).map(|i| i.1);
    if invite.is_some() && invite != w.invite {
        sfx.play(&channel, Cue::PartyInvite, 0.5);
    }
    w.invite = invite;
}
