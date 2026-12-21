use super::*;

pub(super) fn interact_key_press(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    fishing: Res<crate::net::fishing::FishingSeen>,
    mut net: ResMut<Net>,
    mut panel: ResMut<crate::ui::panel::CommandPanel>,
    player: Option<Query<&ClientPlayer>>,
    target: Res<crate::world_floor::ActionTarget>,
    inventory: Res<crate::inventory::Inventory>,
    td: Res<crate::net::td::TdTerritory>,
    build_mode: Res<crate::net::td::TdBuildMode>,
    mut touch: ResMut<crate::touch::TouchControls>,
) {
    let e_pressed = keyboard.just_pressed(crate::skills_ui::INTERACT_KEY) || touch.interact;
    let touch_used = touch.interact;
    if !e_pressed {
        return;
    }
    if touch_used {
        touch.interact = false;
    }
    if panel.is_open(crate::ui::panel::Tab::Forge) {
        panel.open = false;
        return;
    }
    let hex_id = idlecore_core::grid::TileCoord::new(target.x, target.y).to_id();
    if let Some(me) = player.as_ref().and_then(|q| q.single().ok()) {
        let tx = net.sender();
        let now = now_unix_secs();
        if let Some(mate) = crate::party_hud::revive_target(&net, me.position.truncate()) {
            net.push(NetEvent::ServerMessage(format!("Revivendo {mate}")));
            use crate::net::gen::revive_ally_reducer::revive_ally;
            crate::net::hud::send_reducer(&mut net, |r| r.revive_ally_then(mate, crate::net::hud::reducer_report("revive", tx.clone(), 0)));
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
                net.push(NetEvent::ServerMessage("[T] not connected".to_string()));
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
        if let Some(item) = held.as_deref().filter(|i| idlecore_core::crafting::heal_of(i).is_some()) {
            let item = item.to_string();
            let cue = crate::audio::use_cue(&item);
            crate::net::hud::send_reducer(&mut net, |r| {
                crate::audio::expect_ok("use", cue);
                r.use_item_then(item.clone(), crate::net::hud::reducer_report("use", tx.clone(), hex_id))
            });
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
                    net.push(NetEvent::ServerMessage("[T] nenhuma água ao alcance para pescar".to_string()))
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
                    None => net.push(NetEvent::ServerMessage("[T] no rock here to mine".to_string())),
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
                        net.push(NetEvent::ServerMessage("[T] tree still growing".to_string()))
                    }
                    None => match nearest_scenery_tree(&net, Vec2::new(me.position.x, me.position.y)) {
                        Some((sx, sy)) => crate::net::hud::send_reducer(&mut net, |r| {
                            r.chop_scenery_then(sx, sy, crate::net::hud::reducer_report("chop", tx.clone(), hex_id))
                        }),
                        None => net.push(NetEvent::ServerMessage("[T] no tree here to chop".to_string())),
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
                        net.push(NetEvent::ServerMessage("[T] grass still growing".to_string()))
                    }
                    None => net.push(NetEvent::ServerMessage("[T] no grass here to dig".to_string())),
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
                    net.push(NetEvent::ServerMessage("[T] clear the plot before tilling".to_string()));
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
                net.push(NetEvent::ServerMessage(format!("[T] {kind} still growing")));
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
        let hex_opt = {
            let guard = net.conn.lock().unwrap();
            let Some(conn) = guard.as_ref() else {
                net.push(NetEvent::ServerMessage("[T] not connected".to_string()));
                return;
            };
            conn.db.hex_tile().hex_id().find(&hex_id)
        };
        let Some(hex) = hex_opt else {
            net.push(NetEvent::ServerMessage(format!(
                "[T] hex {hex_id} not found"
            )));
            return;
        };
        let slot_key = format!("{}:{}", target.slot_x, target.slot_y);
        let plots: std::collections::HashMap<String, ClientPlotState> = hex
            .plots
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
                        "[T] {kind} still growing ({}s left)",
                        plot.mature_at(wa).saturating_sub(now)
                    )));
                    return;
                }
                if held.as_deref() != Some("WateringCan") {
                    net.push(NetEvent::ServerMessage(format!(
                        "[T] {kind} needs water before it can grow"
                    )));
                    return;
                }
            }
        }

        if let Some(plant_json) = &hex.plant {
            match serde_json::from_str::<HexPlant>(plant_json) {
                Ok(plant) => {
                    if now >= plant.planted_at + plant.growth_time {
                        crate::net::hud::send_reducer(&mut net, |r| {
                            r.harvest_then(
                                hex_id,
                                crate::net::hud::reducer_report("harvest", tx.clone(), hex_id),
                            )
                        });
                    } else {
                        net.push(NetEvent::ServerMessage(format!(
                            "[T] {} still growing ({}s left)",
                            plant.plant_type,
                            plant.planted_at + plant.growth_time - now
                        )));
                    }
                }
                Err(_) => net.push(NetEvent::ServerMessage("[T] corrupt plant data".to_string())),
            }
            return;
        }
        if hex.is_polluted {
            crate::net::hud::send_reducer(&mut net, |r| {
                r.clean_then(
                    hex_id,
                    crate::net::hud::reducer_report("clean", tx.clone(), hex_id),
                )
            });
            return;
        }
        let (slot_x, slot_y) = (target.slot_x, target.slot_y);
        let building = build_mode.kind.filter(|k| crate::net::td::BUILDABLES.contains(k));
        let claim_target_coord = idlecore_core::grid::TileCoord::new(target.x, target.y);
        let claim_adjacent_owned = net.address.as_deref().is_some_and(|address| {
            td.owners
                .iter()
                .any(|(&h, owner)| {
                    owner == address
                        && idlecore_core::grid::TileCoord::from_id(h)
                            .distance(&claim_target_coord)
                            == 1
                })
        });
        let claim_prepared = inventory
            .counts
            .get(idlecore_core::defense_config::ITEM_WOOD)
            .copied()
            .unwrap_or(0) >= idlecore_core::defense_config::CLAIM_WOOD_COST
            && inventory
                .counts
                .get(idlecore_core::defense_config::ITEM_STONE)
                .copied()
                .unwrap_or(0) >= idlecore_core::defense_config::CLAIM_STONE_COST;
        match held.as_deref() {
            _ if building.is_some() => {
                let kind = building.unwrap().to_string();
                crate::net::hud::send_reducer(&mut net, {
                    let tx = tx.clone();
                    move |r| {
                        r.build_defense_then(
                            hex_id,
                            slot_x,
                            slot_y,
                            kind.clone(),
                            crate::net::hud::reducer_report("build_defense", tx, hex_id),
                        )
                    }
                });
            }
            None if claim_prepared
                && claim_adjacent_owned
                && building.is_none()
                && td.owners.get(&hex_id).is_none() =>
            {
                crate::net::hud::send_reducer(&mut net, {
                    let tx = tx.clone();
                    move |r| {
                        r.claim_land_then(
                            hex_id,
                            crate::net::hud::reducer_report("claim_land", tx, hex_id),
                        )
                    }
                });
            }
            Some("CapitalCore") => crate::net::hud::send_reducer(&mut net, {
                let tx = tx.clone();
                move |r| {
                    r.place_capital_then(
                        hex_id,
                        crate::net::hud::reducer_report("place_capital", tx, hex_id),
                    )
                }
            }),
            Some("ArrowTower") | Some("Ballista") | Some("BoneBarricade") => {
                let kind = held.clone().unwrap_or_default();
                crate::net::hud::send_reducer(&mut net, {
                    let tx = tx.clone();
                    move |r| {
                        r.build_defense_then(
                            hex_id,
                            slot_x,
                            slot_y,
                            kind.clone(),
                            crate::net::hud::reducer_report("build_defense", tx, hex_id),
                        )
                    }
                });
            }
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
                } else {
                    net.push(NetEvent::ServerMessage(
                        "[T] till the soil with a Hoe before planting".to_string(),
                    ));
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
            _ => {
                net.push(NetEvent::ServerMessage(format!(
                    "[T] nothing to interact with on {}",
                    hex.terrain
                )));
            }
        }
    }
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
