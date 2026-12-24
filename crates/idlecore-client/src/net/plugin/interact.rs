use super::*;

pub const HOLD_SECS: f64 = 0.5;

#[derive(Default)]
pub(super) struct StationHold(Option<(u64, f64)>);

#[derive(Debug, PartialEq)]
pub(super) enum Press {
    Nothing,
    Quick,
    PickUp(u64),
}

impl StationHold {
    pub(super) fn step(&mut self, pressed: bool, held: bool, station: Option<u64>, now: f64) -> Press {
        if pressed {
            self.0 = station.map(|id| (id, now));
            return if station.is_some() && held { Press::Nothing } else { Press::Quick };
        }
        let Some((id, since)) = self.0 else { return Press::Nothing };
        if held && now - since < HOLD_SECS {
            return Press::Nothing;
        }
        self.0 = None;
        if held { Press::PickUp(id) } else { Press::Quick }
    }
}

pub(crate) fn station_at(net: &Net, target: &crate::world_floor::ActionTarget) -> Option<(u64, String)> {
    let hex_id = idlecore_core::grid::TileCoord::new(target.x, target.y).to_id();
    let (cx, cy) = idlecore_core::grid::WorldGrid::tile_center(target.x, target.y, WorldGenConfig::TILE_SIZE);
    let slot = Vec2::from(idlecore_core::slots::slot_center(target.slot_x, target.slot_y)) - Vec2::new(cx, cy);
    let guard = net.conn.lock().unwrap();
    let conn = guard.as_ref()?;
    let found = conn
        .db
        .world_object()
        .iter()
        .filter(|o| o.hex_id == hex_id && idlecore_core::crafting::Station::of_object(&o.kind).is_some())
        .find(|o| Vec2::new(o.offset_x, o.offset_y).distance(slot) < idlecore_core::slots::SLOT_SIZE * 0.5);
    found.map(|o| (o.object_id, o.kind.clone()))
}

pub fn is_hoe(name: &str) -> bool {
    name == HOE || name.strip_suffix(HOE).is_some_and(|m| m.ends_with(' '))
}

fn hoe_in_hand(inv: &crate::inventory::Inventory) -> bool {
    let active = inv.active_item().and_then(|n| inv.gear.get(n));
    inv.equipped_in(idlecore_core::action_combat::SLOT_WEAPON).into_iter().chain(active).any(|g| is_hoe(&g.base))
}

fn owns_shovel(inv: &crate::inventory::Inventory) -> bool {
    inv.gear.values().any(|g| g.base == SHOVEL || g.base.ends_with(" Shovel"))
}

fn soil_takes_a_hoe(terrain: &str) -> bool {
    idlecore_core::farming::TILLABLE.contains(&terrain)
}

pub(super) fn interact_key_press(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    fishing: Res<crate::net::fishing::FishingSeen>,
    mut net: ResMut<Net>,
    mut panel: ResMut<crate::ui::panel::CommandPanel>,
    player: Option<Query<&ClientPlayer>>,
    target: Res<crate::world_floor::ActionTarget>,
    inventory: Res<crate::inventory::Inventory>,
    mut places: ResMut<crate::places::Places>,
    themes: Res<crate::themes::Themes>,
    (herd, workshop): (Res<crate::beasts::Herd>, Res<crate::housing::workshop::Workshop>),
    mut company: ResMut<crate::beasts::Company>,
    mut hold: Local<StationHold>,
) {
    let pressed = keyboard.just_pressed(crate::skills_ui::INTERACT_KEY);
    let held = keyboard.pressed(crate::skills_ui::INTERACT_KEY);
    let station = if pressed && !panel.open { station_at(&net, &target).map(|s| s.0).or(herd.near.map(|id| id | crate::beasts::TAKE_FLAG)) } else { None };
    match hold.step(pressed, held, station, time.elapsed_secs_f64()) {
        Press::Nothing => return,
        Press::Quick => {}
        Press::PickUp(id) if id & crate::beasts::TAKE_FLAG != 0 => {
            use crate::net::gen::take_animal_reducer::take_animal;
            let tx = net.sender();
            send_reducer(&mut net, |r| r.take_animal_then(id & !crate::beasts::TAKE_FLAG, reducer_report("farm", tx, 0)));
            return;
        }
        Press::PickUp(id) => {
            use crate::net::gen::pick_up_station_reducer::pick_up_station;
            let tx = net.sender();
            send_reducer(&mut net, |r| r.pick_up_station_then(id, reducer_report("pickup_bench", tx, 0)));
            return;
        }
    }
    if panel.is_open(crate::ui::panel::Tab::Forge) {
        panel.open = false;
        return;
    }
    if panel.open {
        return;
    }
    let hex_id = idlecore_core::grid::TileCoord::new(target.x, target.y).to_id();
    if let Some(me) = player.as_ref().and_then(|q| q.single().ok()) {
        let tx = net.sender();
        let now = now_unix_secs();
        if let Some(mate) = crate::party_hud::revive_target(&net, me.position.truncate()) {
            net.push(NetEvent::Notice(format!("Revivendo {mate}")));
            use crate::net::gen::revive_ally_reducer::revive_ally;
            crate::net::hud::send_reducer(&mut net, |r| r.revive_ally_then(mate, crate::net::hud::reducer_report("revive", tx.clone(), 0)));
            return;
        }
        if crate::housing::sites::chest_near(me.position.truncate()) {
            use crate::net::gen::open_site_chest_reducer::open_site_chest;
            crate::net::hud::send_reducer(&mut net, |r| r.open_site_chest_then(crate::net::hud::reducer_report("site_chest", tx.clone(), 0)));
            return;
        }
        if crate::themes::interact(&themes, me.position.truncate(), &mut net, &mut panel) {
            return;
        }
        if places.interact(me.position.truncate(), &mut panel) {
            return;
        }
        if let Some(breed) = inventory.active_item().and_then(|i| idlecore_core::livestock::breed(i)) {
            use crate::net::gen::place_animal_reducer::place_animal;
            send_reducer(&mut net, |r| r.place_animal_then(breed.item.to_string(), target.slot_x, target.slot_y, reducer_report("farm", tx.clone(), 0)));
            return;
        }
        if let Some(id) = herd.near {
            use crate::net::gen::tend_animal_reducer::tend_animal;
            send_reducer(&mut net, |r| r.tend_animal_then(id, reducer_report("farm", tx.clone(), 0)));
            return;
        }
        if let Some((sx, sy)) = workshop.near {
            use crate::net::gen::tend_maker_reducer::tend_maker;
            send_reducer(&mut net, |r| r.tend_maker_then(sx, sy, reducer_report("farm", tx.clone(), 0)));
            return;
        }
        if let Some((sx, sy)) = crate::housing::bed_near(&net, me.position.truncate()) {
            use crate::net::gen::rest_in_bed_reducer::rest_in_bed;
            crate::net::hud::send_reducer(&mut net, |r| r.rest_in_bed_then(sx, sy, crate::net::hud::reducer_report("rest", tx.clone(), 0)));
            return;
        }

        let (hex_cx, hex_cy) = idlecore_core::grid::WorldGrid::tile_center(
            target.x,
            target.y,
            idlecore_core::world_gen::WorldGenConfig::TILE_SIZE,
        );
        let slot_dx = idlecore_core::slots::slot_center(target.slot_x, target.slot_y).0 - hex_cx;
        let slot_dy = idlecore_core::slots::slot_center(target.slot_x, target.slot_y).1 - hex_cy;
        let nodes: Vec<(f32, u64, String, bool)> = {
            let guard = net.conn.lock().unwrap();
            let Some(conn) = guard.as_ref() else {
                net.push(NetEvent::ServerMessage("Você não está conectado".to_string()));
                return;
            };
            let mut nodes = Vec::new();
            for obj in conn.db.world_object().iter().filter(|o| o.hex_id == hex_id) {
                let dx = obj.offset_x - slot_dx;
                let dy = obj.offset_y - slot_dy;
                let dist2 = dx * dx + dy * dy;
                let mature = obj.mature_at == 0 || now >= obj.mature_at;
                let Some(kind) = idlecore_core::world_object::ObjectKind::parse(&obj.kind).map(|k| k.as_str()) else {
                    continue;
                };
                nodes.push((dist2, obj.object_id, kind.to_string(), mature));
            }
            nodes
        };
        let half_slot = idlecore_core::slots::SLOT_SIZE * 0.5;
        let nearest = |kind: &str| -> Option<(u64, bool)> {
            nodes
                .iter()
                .filter(|(_, _, k, _)| k == kind)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, id, _, m)| (*id, *m))
        };

        let held = inventory.active_item().cloned();
        if let Some(mount) = held.as_deref().filter(|h| crate::inventory::is_vehicle_item(h)) {
            crate::mounts::ride(&mut net, me.owned_vehicle.as_ref(), mount);
            return;
        }
        if let Some(item) = held.as_deref().filter(|i| idlecore_core::crafting::usable(i)) {
            let item = item.to_string();
            let cue = crate::audio::use_cue(&item);
            crate::places::travel::hold_for(&item);
            crate::net::hud::send_reducer(&mut net, |r| {
                crate::audio::expect_ok("use", cue);
                r.use_item_then(item.clone(), crate::net::hud::reducer_report("use", tx.clone(), hex_id))
            });
            return;
        }
        if me.swimming {
            net.push(NetEvent::Notice(idlecore_core::mounts::NO_SWIM_WORK.to_string()));
            return;
        }
        if let Some(scroll) = held.as_deref().filter(|h| idlecore_core::blueprints::scroll_of(h).is_some()) {
            let item = scroll.to_string();
            crate::net::hud::send_reducer(&mut net, |r| {
                r.read_scroll_then(item.clone(), crate::net::hud::reducer_report("read_scroll", tx.clone(), hex_id))
            });
            return;
        }
        if held.as_deref() == Some(idlecore_core::crafting::FISHING_ROD) {
            let mine = Vec2::new(me.position.x, me.position.y);
            let prefer = Vec2::from(idlecore_core::slots::slot_center(target.slot_x, target.slot_y));
            match crate::net::fishing::rod_action(&net, &fishing, mine, prefer, time.elapsed_secs_f64()) {
                crate::net::fishing::RodAction::Reel(bit) => {
                    crate::skins::queue_action(if bit { crate::skins::AttackAnim::Caught } else { crate::skins::AttackAnim::Missed });
                    crate::net::hud::send_reducer(&mut net, |r| {
                        r.fish_reel_then(crate::net::hud::reducer_report("fish", tx.clone(), hex_id))
                    })
                }
                crate::net::fishing::RodAction::Cast(x, y) => crate::net::hud::send_reducer(&mut net, |r| {
                    r.fish_cast_then(x, y, crate::net::hud::reducer_report("cast", tx.clone(), hex_id))
                }),
                crate::net::fishing::RodAction::NoWater => {
                    net.push(NetEvent::ServerMessage("Nenhuma água ao alcance para pescar".to_string()))
                }
            }
            return;
        }
        match held.as_deref() {
            Some(PICKAXE) => {
                match nearest(OBJ_ROCK) {
                    Some((object_id, _)) => {
                        crate::audio::watch_object(object_id, crate::audio::Cue::RockBreak);
                        crate::net::hud::send_reducer(&mut net, |r| {
                            r.gather_object_then(
                                object_id,
                                crate::net::hud::reducer_report("mine", tx.clone(), hex_id),
                            )
                        })
                    }
                    None => net.push(NetEvent::ServerMessage("Nenhuma pedra aqui para minerar".to_string())),
                }
                return;
            }
            Some(AXE) => {
                match nearest(OBJ_TREE) {
                    Some((object_id, true)) => crate::net::hud::send_reducer(&mut net, |r| {
                        r.gather_object_then(
                            object_id,
                            crate::net::hud::reducer_report("harvest_tree", tx.clone(), hex_id),
                        )
                    }),
                    Some((_, false)) => {
                        net.push(NetEvent::ServerMessage("Essa árvore ainda está crescendo".to_string()))
                    }
                    None => match nearest_scenery_tree(&net, Vec2::new(me.position.x, me.position.y)) {
                        Some((sx, sy)) => crate::net::hud::send_reducer(&mut net, |r| {
                            r.chop_scenery_then(sx, sy, crate::net::hud::reducer_report("chop", tx.clone(), hex_id))
                        }),
                        None => net.push(NetEvent::ServerMessage("Nenhuma árvore aqui para cortar".to_string())),
                    },
                }
                return;
            }
            Some(SHOVEL) => {
                match nearest(OBJ_GRASS) {
                    Some((object_id, true)) => crate::net::hud::send_reducer(&mut net, |r| {
                        r.gather_object_then(
                            object_id,
                            crate::net::hud::reducer_report("gather", tx.clone(), hex_id),
                        )
                    }),
                    Some((_, false)) => {
                        net.push(NetEvent::ServerMessage("Esse capim ainda está crescendo".to_string()))
                    }
                    None => net.push(NetEvent::ServerMessage("Nenhum capim aqui para colher".to_string())),
                }
                return;
            }
            Some(HOE) => {
                let cell_free = !nodes.iter().any(|(d, _, _, _)| *d < half_slot * half_slot);
                if cell_free {
                    crate::net::hud::send_reducer(&mut net, |r| {
                        r.till_then(
                            hex_id,
                            target.slot_x,
                            target.slot_y,
                            crate::net::hud::reducer_report("till", tx.clone(), hex_id),
                        )
                    });
                } else {
                    net.push(NetEvent::ServerMessage("Limpe o canteiro antes de arar".to_string()));
                }
                return;
            }
            Some(WATERING_CAN) => {
                crate::net::hud::send_reducer(&mut net, |r| {
                    r.water_plot_then(
                        hex_id,
                        target.slot_x,
                        target.slot_y,
                        crate::net::hud::reducer_report("water", tx.clone(), hex_id),
                    )
                });
                return;
            }
            _ => {}
        }

        let is_station = |k: &str| k != OBJ_CAMPFIRE && idlecore_core::crafting::Station::of_object(k).is_some();
        if nodes.iter().any(|(d, _, k, _)| is_station(k) && *d < half_slot * half_slot) {
            panel.open = true;
            panel.tab = crate::ui::panel::Tab::Forge;
            return;
        }

        let rank = |kind: &str, mature: bool| match (kind, mature) {
            (OBJ_TREE, true) => 0,
            (OBJ_TREE, false) => 2,
            _ => 1,
        };
        let node = nodes
            .iter()
            .filter(|(d, _, k, _)| !is_station(k) && *d < half_slot * half_slot)
            .min_by(|a, b| {
                let ka = rank(&a.2, a.3);
                let kb = rank(&b.2, b.3);
                ka.cmp(&kb).then(a.0.total_cmp(&b.0))
            })
            .map(|(_, id, kind, mature)| (*id, kind.clone(), *mature));
        if let Some((object_id, kind, mature)) = node {
            if !mature {
                net.push(NetEvent::ServerMessage("Ainda está crescendo".to_string()));
                return;
            }
            let action = match kind.as_str() {
                OBJ_GRASS => "gather",
                OBJ_ROCK => "mine",
                OBJ_LOG => "gather_log",
                OBJ_CAMPFIRE => "rest",
                _ => "harvest_tree",
            };
            if action == "mine" {
                crate::audio::watch_object(object_id, crate::audio::Cue::RockBreak);
            }
            crate::net::hud::send_reducer(&mut net, |r| {
                r.gather_object_then(
                    object_id,
                    crate::net::hud::reducer_report(action, tx.clone(), hex_id),
                )
            });
            return;
        }
        if crate::world_floor::dig_spot_near(&net, me.position.truncate()).is_some() {
            if owns_shovel(&inventory) {
                use crate::net::gen::dig_reducer::dig;
                send_reducer(&mut net, |r| r.dig_then(reducer_report("dig", tx.clone(), hex_id)));
                return;
            }
            net.push(NetEvent::Notice("Precisa de uma pá para cavar aqui".to_string()));
            return;
        }
        let sowing = held_seed(held.as_deref());
        if hoe_in_hand(&inventory) && !sowing && tillable_slot(&net, hex_id, target.slot_x, target.slot_y) {
            send_reducer(&mut net, |r| {
                r.till_then(hex_id, target.slot_x, target.slot_y, reducer_report("till", tx.clone(), hex_id))
            });
            return;
        }
        let deco = {
            let guard = net.conn.lock().unwrap();
            guard.as_ref().and_then(|conn| {
                use crate::net::gen::GroundDecoTableAccess;
                let mine = Vec2::new(me.position.x, me.position.y);
                conn.db
                    .ground_deco()
                    .iter()
                    .filter(|d| idlecore_core::crafting::deco_yield(&d.kind).is_some())
                    .filter_map(|d| {
                        let c = idlecore_core::grid::TileCoord::from_id(d.hex_id);
                        let (cx, cy) = idlecore_core::grid::tile_center_global(c.x, c.y);
                        let at = crate::floating_origin::server_to_local(cx + d.offset_x as f64, cy + d.offset_y as f64);
                        let dist = at.distance(mine);
                        (dist <= 2.3).then_some((dist, d.deco_id))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, id)| id)
            })
        };
        if let Some(deco_id) = deco {
            crate::net::hud::send_reducer(&mut net, |r| {
                r.gather_deco_then(deco_id, crate::net::hud::reducer_report("forage", tx.clone(), hex_id))
            });
            return;
        }
        if let Some((sx, sy)) = nearest_scenery_tree(&net, Vec2::new(me.position.x, me.position.y)) {
            crate::net::hud::send_reducer(&mut net, |r| {
                r.chop_scenery_then(sx, sy, crate::net::hud::reducer_report("chop", tx.clone(), hex_id))
            });
            return;
        }
        let stored_plots = {
            let guard = net.conn.lock().unwrap();
            let Some(conn) = guard.as_ref() else {
                net.push(NetEvent::ServerMessage("Você não está conectado".to_string()));
                return;
            };
            conn.db.hex_tile().hex_id().find(&hex_id).and_then(|h| h.plots)
        };
        let slot_key = format!("{}:{}", target.slot_x, target.slot_y);
        let plots: std::collections::HashMap<String, ClientPlotState> = stored_plots
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();
        if let Some(plot) = plots.get(&slot_key) {
            if let Some(kind) = &plot.kind {
                if let Some(wa) = plot.watered_at {
                    if now >= plot.mature_at(wa) {
                        crate::net::hud::send_reducer(&mut net, |r| {
                            r.harvest_plot_then(
                                hex_id,
                                target.slot_x,
                                target.slot_y,
                                crate::net::hud::reducer_report("harvest", tx.clone(), hex_id),
                            )
                        });
                        return;
                    }
                    net.push(NetEvent::ServerMessage(format!(
                        "{} ainda está crescendo: faltam {} s",
                        crate::net::forge::item_label(kind),
                        plot.mature_at(wa).saturating_sub(now)
                    )));
                    return;
                }
                if held.as_deref() != Some("WateringCan") {
                    net.push(NetEvent::ServerMessage(format!(
                        "{} precisa de água para crescer", crate::net::forge::item_label(kind)
                    )));
                    return;
                }
            }
        }

        let (slot_x, slot_y) = (target.slot_x, target.slot_y);
        match held.as_deref() {
            Some(seed) if seed == idlecore_core::crafting::SEED || idlecore_core::farming::crop_of_seed(seed).is_some() => {
                let tilled = plots.get(&slot_key).map(|p| p.tilled).unwrap_or(false);
                let seed = seed.to_string();
                if tilled {
                    crate::net::hud::send_reducer(&mut net, |r| {
                        r.plant_plot_then(
                            hex_id,
                            slot_x,
                            slot_y,
                            Some(seed.clone()),
                            crate::net::hud::reducer_report("plant", tx.clone(), hex_id),
                        )
                    });
                } else if seed == idlecore_core::crafting::SEED {
                    send_reducer(&mut net, |r| r.plant_tree_then(hex_id, slot_x, slot_y, reducer_report("plant_tree", tx.clone(), hex_id)));
                } else {
                    net.push(NetEvent::Notice("Are a terra com uma enxada antes de plantar".to_string()));
                }
            }
            Some("Fiber") => crate::net::hud::send_reducer(&mut net, |r| {
                r.plant_grass_then(
                    hex_id,
                    slot_x,
                    slot_y,
                    crate::net::hud::reducer_report("plant_grass", tx.clone(), hex_id),
                )
            }),
            Some(item) if idlecore_core::crafting::Station::of_item(item).is_some() => {
                let item = item.to_string();
                crate::net::hud::send_reducer(&mut net, |r| {
                    r.place_station_then(
                        hex_id,
                        slot_x,
                        slot_y,
                        item.clone(),
                        crate::net::hud::reducer_report("place_station", tx.clone(), hex_id),
                    )
                });
            }
            _ if company.near => {
                use crate::net::gen::cuddle_pet_reducer::cuddle_pet;
                company.cuddled = true;
                send_reducer(&mut net, |r| r.cuddle_pet_then(reducer_report("pet", tx.clone(), hex_id)));
            }
            _ => {
                net.push(NetEvent::ServerMessage("Nada para usar aqui".to_string()));
            }
        }
    }
}

fn held_seed(item: Option<&str>) -> bool {
    item.is_some_and(|i| i == idlecore_core::crafting::SEED || idlecore_core::farming::crop_of_seed(i).is_some())
}

pub fn terrain_of(stored: Option<&str>, hex_id: u64) -> Option<String> {
    let t = idlecore_core::grid::TileCoord::from_id(hex_id);
    stored.map(str::to_string).or_else(|| idlecore_core::earth::terrain_at_tile(t.x, t.y).map(|t| idlecore_core::earth::terrain_name(t).to_string()))
}

fn tillable_slot(net: &Net, hex_id: u64, sx: i32, sy: i32) -> bool {
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return false };
    let hex = conn.db.hex_tile().hex_id().find(&hex_id);
    let Some(terrain) = terrain_of(hex.as_ref().map(|h| h.terrain.as_str()), hex_id) else { return false };
    let plots: HashMap<String, ClientPlotState> = hex.and_then(|h| h.plots).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    soil_takes_a_hoe(&terrain) && !plots.get(&format!("{sx}:{sy}")).is_some_and(|p| p.tilled)
}

pub fn stump_blocks(net: &Net, sx: i32, sy: i32) -> bool {
    use crate::net::gen::SceneryStumpTableAccess;
    let now = crate::time_ext::now_unix_secs();
    let guard = net.conn.lock().unwrap();
    guard
        .as_ref()
        .and_then(|c| c.db.scenery_stump().key().find(&idlecore_core::scenery::stump_key(sx, sy)))
        .is_some_and(|s| s.regrow_at > now)
}

pub fn scenery_trunk_local(sx: i32, sy: i32, spot: &idlecore_core::scenery::TreeSpot) -> Vec2 {
    let (q, r) = idlecore_core::slots::slot_tile(sx, sy);
    let (cx, cy) = idlecore_core::grid::tile_center_global(q, r);
    let (ox, oy) = idlecore_core::scenery::trunk_offset_in_tile(sx, sy, spot);
    crate::floating_origin::server_to_local(cx + ox as f64, cy + oy as f64)
}

pub(crate) fn scenery_tree_in_swing(net: &Net, me: Vec2, angle: f32) -> Option<(i32, i32)> {
    let facing = Vec2::from_angle(angle);
    let (psx, psy) = idlecore_core::slots::world_pos_to_slot(me.x, me.y);
    let reach = idlecore_core::scenery::CHOP_REACH as f32 - 0.4;
    let mut best: Option<(f32, i32, i32)> = None;
    for sx in psx - 2..=psx + 2 {
        for sy in psy - 2..=psy + 2 {
            let Some(spot) = idlecore_core::scenery::tree_at_slot(sx, sy) else { continue };
            let to = scenery_trunk_local(sx, sy, &spot) - me;
            let d = to.length();
            let ahead = d < 0.8 || to.normalize_or_zero().dot(facing) > 0.2;
            if d <= reach && ahead && best.is_none_or(|b| d < b.0) && !stump_blocks(net, sx, sy) {
                best = Some((d, sx, sy));
            }
        }
    }
    best.map(|(_, sx, sy)| (sx, sy))
}

pub(super) fn nearest_scenery_tree(net: &Net, me: Vec2) -> Option<(i32, i32)> {
    let (psx, psy) = idlecore_core::slots::world_pos_to_slot(me.x, me.y);
    let reach = idlecore_core::scenery::CHOP_REACH as f32 - 0.4;
    let mut best: Option<(f32, i32, i32)> = None;
    for sx in psx - 2..=psx + 2 {
        for sy in psy - 2..=psy + 2 {
            let Some(spot) = idlecore_core::scenery::tree_at_slot(sx, sy) else { continue };
            let d = scenery_trunk_local(sx, sy, &spot).distance(me);
            if d <= reach && best.is_none_or(|b| d < b.0) && !stump_blocks(net, sx, sy) {
                best = Some((d, sx, sy));
            }
        }
    }
    best.map(|(_, sx, sy)| (sx, sy))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_uses_the_station_and_a_long_press_packs_it() {
        let mut h = StationHold::default();
        assert_eq!(h.step(true, true, Some(9), 1.0), Press::Nothing);
        assert_eq!(h.step(false, true, None, 1.3), Press::Nothing);
        assert_eq!(h.step(false, false, None, 1.4), Press::Quick);
        assert_eq!(h.step(false, false, None, 1.5), Press::Nothing);
        h.step(true, true, Some(9), 2.0);
        assert_eq!(h.step(false, true, None, 2.0 + HOLD_SECS), Press::PickUp(9));
        assert_eq!(h.step(false, true, None, 3.0), Press::Nothing);
    }

    #[test]
    fn everything_else_still_answers_at_once() {
        let mut h = StationHold::default();
        assert_eq!(h.step(true, true, None, 1.0), Press::Quick);
        assert_eq!(h.step(false, true, None, 9.0), Press::Nothing);
        assert_eq!(h.step(true, false, Some(4), 10.0), Press::Quick);
    }

    #[test]
    fn crafted_hoes_are_hoes() {
        assert!(is_hoe("Hoe") && is_hoe("Wood Hoe") && is_hoe("Obsidian Hoe"));
        assert!(!is_hoe("Shoe") && !is_hoe("Wood Sword") && !is_hoe(""));
        let mut inv = crate::inventory::Inventory::default();
        assert!(!hoe_in_hand(&inv));
        inv.gear.insert("gear:1".into(), crate::inventory::GearInfo {
            id: 1, slot: idlecore_core::action_combat::SLOT_WEAPON, weapon_id: 0, base: "Wood Hoe".into(), name: "Wood Hoe".into(),
            rarity: 0, item_level: 1, dmg: 0, def: 0, hp: 0, crit_pct: 0, equipped: true, plus: 0, progress: 0,
        });
        assert!(hoe_in_hand(&inv));
        assert!(!owns_shovel(&inv));
        inv.gear.get_mut("gear:1").unwrap().base = "Iron Shovel".into();
        assert!(owns_shovel(&inv));
        assert!(soil_takes_a_hoe("Grass") && !soil_takes_a_hoe("Water"));
        let v = idlecore_core::villages::VILLAGES[0].center_tile();
        let id = idlecore_core::grid::TileCoord::new(v.0, v.1).to_id();
        assert!(soil_takes_a_hoe(&terrain_of(None, id).unwrap()), "a tile with no row still takes a hoe");
        assert_eq!(terrain_of(Some("Water"), id).as_deref(), Some("Water"));
    }
}
