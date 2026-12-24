use bevy::prelude::*;
use idlecore_core::action_combat as ac;
use idlecore_core::mastery as ms;
use idlecore_core::skills::{self as sk, Block, Kind, Levels, Loadout, Skill, Slot, SLOTS};
use idlecore_core::stamina as st;
use spacetimedb_sdk::Table;

use crate::net::gen::{SkillLoadoutTableAccess, WeaponMasteryTableAccess};
use crate::net::plugin::{Net, NetEvent};
use crate::player::ClientPlayer;
use crate::skill_art::SkillGlyphs;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::ui::theme;

pub const PRIME_AFTER_SECS: f64 = 3.0;
pub const LOCAL_GRACE_MS: u64 = 1500;
pub const DIVIDER_W: f32 = 13.0;
const COST_TEXT: Color = Color::srgb(0.70, 0.92, 0.52);
pub const TAB_KEY: &str = "H";
pub const INTERACT_KEY: KeyCode = KeyCode::KeyT;
pub const INTERACT_LABEL: &str = "T";
pub const REQ_UNMET: Color = Color::srgb(1.0, 0.42, 0.36);

#[derive(Resource, Debug, Clone, PartialEq)]
pub struct SkillState {
    pub loadout: Loadout,
    pub levels: Levels,
    pub known: bool,
    pub primed: bool,
    pub local: [(u64, u64); 3],
    pub rhythm_pct: u32,
    pub sweep_pct: u32,
}

impl Default for SkillState {
    fn default() -> Self {
        SkillState { loadout: Loadout::starter(), levels: Levels::default(), known: false, primed: false, local: [(0, 0); 3], rhythm_pct: 0, sweep_pct: 0 }
    }
}

impl SkillState {
    pub fn effective(&self, now_ms: u64) -> Loadout {
        let mut l = self.loadout.clone();
        for (i, (ready, sent)) in self.local.iter().enumerate() {
            l.ready_ms[i] = merged_ready(l.ready_ms[i], *ready, *sent, now_ms);
        }
        l
    }
}

pub fn merged_ready(server: u64, local: u64, sent: u64, now_ms: u64) -> u64 {
    if now_ms.saturating_sub(sent) < LOCAL_GRACE_MS {
        server.max(local)
    } else {
        server
    }
}

pub fn levels_from(me: &str, rows: impl Iterator<Item = (String, u8, u64)>, vigor_xp: u64, player_level: u32) -> Levels {
    let mut l = Levels { vigor: st::level_for(vigor_xp), player: player_level, ..Levels::default() };
    for (player, t, xp) in rows {
        if player.eq_ignore_ascii_case(me) {
            if let Some(slot) = l.mastery.get_mut(t as usize) {
                *slot = ms::level_for(xp);
            }
        }
    }
    l
}

pub fn unlock_toasts(prev: &Levels, next: &Levels) -> Vec<String> {
    sk::newly_unlocked(prev, next).into_iter().map(sk::unlock_message).collect()
}

pub fn slot_pressed(q: bool, e: bool, r: bool, right_click: bool) -> Option<Slot> {
    if q {
        Some(Slot::Q)
    } else if e {
        Some(Slot::E)
    } else if r || right_click {
        Some(Slot::R)
    } else {
        None
    }
}

pub fn empty_slot_hint(slot: Slot) -> String {
    format!("Nenhuma habilidade em [{}] — equipe em Habilidades [{TAB_KEY}]", slot.key())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Ready,
    Cooling,
    Blocked,
    Empty,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChipView {
    pub name: String,
    pub sub: String,
    pub tone: Tone,
    pub veil: f32,
}

pub fn chip_view(l: &Loadout, slot: Slot, weapon_type: u8, levels: &Levels, now_ms: u64) -> ChipView {
    let Some(skill) = l.skill(slot) else {
        return ChipView { name: "Vazio".to_string(), sub: crate::settings::hint(&format!("Equipe em [{TAB_KEY}]")), tone: Tone::Empty, veil: 0.0 };
    };
    let name = skill.name.to_string();
    match sk::check_use(l, slot, weapon_type, levels, now_ms) {
        Ok(_) => ChipView { name, sub: format!("Pronta · {} fôlego", skill.stamina.round() as u32), tone: Tone::Ready, veil: 0.0 },
        Err(Block::Cooldown(left)) => ChipView {
            name,
            sub: format!("{:.1}s", left as f32 / 1000.0),
            tone: Tone::Cooling,
            veil: theme::cooldown_fraction(l.ready_ms[slot as usize], now_ms, skill.cooldown_ms),
        },
        Err(b) => ChipView { name, sub: sk::block_message(b), tone: Tone::Blocked, veil: 0.0 },
    }
}

pub fn equip_options(skill: &Skill, l: &Loadout, unlocked: bool) -> Vec<(Slot, String, bool)> {
    SLOTS
        .iter()
        .copied()
        .filter(|s| sk::can_equip(*s, skill))
        .map(|s| {
            let here = l.ids[s as usize] == skill.id;
            let label = if here { crate::settings::hint(&format!("Em [{}]", s.key())) } else { crate::settings::hint(&format!("Equipar em [{}]", s.key())) };
            (s, label, unlocked && !here)
        })
        .collect()
}

pub fn stats_line(skill: &Skill) -> String {
    format!("Recarga {} · Fôlego {} · {}", sk::cooldown_label(skill.cooldown_ms), skill.stamina.round() as u32, sk::weapon_label(skill))
}

pub fn group_title(weapon: Option<u8>, held_type: u8) -> String {
    let base = match weapon {
        Some(t) => ms::type_label(t).to_string(),
        None => "Qualquer arma".to_string(),
    };
    if weapon == Some(held_type) {
        format!("{base} · em mãos")
    } else {
        base
    }
}

pub fn slot_accent(slot: Slot) -> Color {
    accent(slot.kind())
}

pub fn slot_view(state: &SkillState, slot: Slot, weapon: u8) -> ChipView {
    let now_ms = crate::time_ext::now_unix_ms();
    chip_view(&state.effective(now_ms), slot, ms::weapon_type(weapon), &state.levels, now_ms)
}

fn accent(kind: Kind) -> Color {
    match kind {
        Kind::Special => theme::ARCANE,
        Kind::Normal => theme::GOLD,
    }
}

#[derive(Component)]
struct SkillSummary;

#[derive(Component)]
struct SkillList;

#[derive(Component, Clone, Copy)]
struct SkillEquipButton {
    slot: Slot,
    id: &'static str,
    enabled: bool,
}

#[derive(Component)]
pub struct SkillChip(pub Slot);

#[derive(Component)]
pub struct SkillChipTime(pub Slot);

#[derive(Component)]
pub struct SkillChipCost(pub Slot);

#[derive(Component)]
pub struct SkillTip(pub Slot);

#[derive(Component)]
pub struct SkillTipText(pub Slot, pub usize);

#[derive(Component)]
struct SkillFace(Slot);

#[derive(Component)]
struct SkillChipEmpty(Slot);

#[derive(Component)]
pub struct SkillChipVeil(pub Slot);

pub struct SkillsUiPlugin;

impl Plugin for SkillsUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SkillState>()
            .init_resource::<SkillGlyphs>()
            .add_systems(Startup, spawn_skills_tab)
            .add_systems(Update, (skills_key, sync_skills, equip_clicks, open_from_slots, rebuild_skills_tab, update_skill_slots).chain());
    }
}

fn skills_key(keys: Res<ButtonInput<KeyCode>>, mut panel: ResMut<CommandPanel>, net: Res<Net>) {
    if net.address.is_some() && keys.just_pressed(KeyCode::KeyH) {
        panel::on_key(&mut panel, Tab::Skills);
    }
}

fn sync_skills(
    time: Res<Time>,
    net: Res<Net>,
    stamina: Option<Res<crate::stamina_hud::StaminaPrediction>>,
    player: Query<&ClientPlayer>,
    mut state: ResMut<SkillState>,
    mut first_seen: Local<Option<f64>>,
    mut next: Local<f64>,
) {
    let now = time.elapsed_secs_f64();
    if now < *next {
        return;
    }
    *next = now + 0.25;
    let Some(me) = net.address.clone() else { return };
    let level = player.single().map(|p| p.level).unwrap_or(0);
    let vigor_xp = stamina.map(|s| s.vigor_xp).unwrap_or(0);
    let (row, rows) = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let row = conn.db.skill_loadout().iter().find(|r| r.player.eq_ignore_ascii_case(&me)).map(|r| Loadout {
            ids: [r.q, r.e, r.r],
            ready_ms: [r.q_ready_ms, r.e_ready_ms, r.r_ready_ms],
        });
        let rows: Vec<(String, u8, u64)> = conn.db.weapon_mastery().iter().map(|r| (r.player, r.weapon_type, r.xp)).collect();
        (row, rows)
    };
    let levels = levels_from(&me, rows.into_iter(), vigor_xp, level);
    if let Some(l) = row {
        if state.loadout != l {
            state.loadout = l;
        }
        if !state.known {
            state.known = true;
        }
        let since = *first_seen.get_or_insert(now);
        if !state.primed && now - since > PRIME_AFTER_SECS {
            state.primed = true;
        }
    }
    if state.primed {
        for msg in unlock_toasts(&state.levels, &levels) {
            net.push(NetEvent::ServerMessage(msg));
        }
    }
    if state.levels != levels {
        state.levels = levels;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn fire_skill(
    slot: Slot,
    angle: f32,
    state: &mut SkillState,
    player: &mut ClientPlayer,
    stamina: Option<&mut crate::stamina_hud::StaminaPrediction>,
    net: &mut Net,
    skins: &mut crate::skins::PlayerSkins,
    orientation: &mut crate::player::PlayerOrientation,
) {
    let now_ms = crate::time_ext::now_unix_ms();
    let loadout = state.effective(now_ms);
    let skill = match sk::check_use(&loadout, slot, ms::weapon_type(player.weapon), &state.levels, now_ms) {
        Ok(s) => s,
        Err(Block::Cooldown(_)) => return,
        Err(Block::Empty) => {
            net.push(NetEvent::ServerMessage(empty_slot_hint(slot)));
            return;
        }
        Err(b) => {
            net.push(NetEvent::ServerMessage(sk::block_message(b)));
            return;
        }
    };
    if crate::mounts::refuses_fight(net, player) {
        return;
    }
    let w = player.weapon_def();
    let class = ac::weapon_class(w.anim);
    if let Some(ammo) = w.ammo.filter(|_| sk::needs_ammo(skill, class == ac::WeaponClass::Ranged)) {
        if crate::inventory::ammo_count(ammo) == 0 {
            net.push(NetEvent::ServerMessage(format!("Sem {ammo}s! Crie na forja [G] ou troque de arma na hotbar.")));
            return;
        }
    }
    if let Some(s) = stamina {
        if !s.spend_skill(skill.stamina, now_ms) {
            net.push(NetEvent::ServerMessage(st::EMPTY_MSG.to_string()));
            return;
        }
    }
    orientation.facing_angle = angle;
    crate::skins::start_attack(skins, crate::skins::AttackAnim::of_weapon(w.anim));
    let mut sw = sk::swing(skill, class);
    sw.size *= 1.0 + state.sweep_pct as f32 / 100.0;
    player.attack_cd_until_ms = now_ms + sw.recovery_ms;
    player.move_lock_until_ms = now_ms + sw.commit_ms;
    if skill.guard_ms > 0 {
        player.dodge_until_ms = player.dodge_until_ms.max(now_ms + skill.guard_ms);
    }
    if skill.dash {
        player.dash_burst_secs = now_ms as f64 / 1000.0 + idlecore_core::player_combat::DASH_DURATION_SECS as f64;
        player.dash_dir = Vec2::from_angle(angle);
    }
    if skill.weapon_special {
        player.special_cd_until_ms = now_ms + idlecore_core::constellation::cut(skill.cooldown_ms, state.rhythm_pct);
    }
    player.combo_step = 0;
    player.combo_until_ms = 0;
    state.local[slot as usize] = (now_ms + idlecore_core::constellation::cut(skill.cooldown_ms, state.rhythm_pct), now_ms);
    let step = if skill.kind == Kind::Special { 9 } else { 2 };
    crate::net::telegraph::queue_swing_at(Vec2::new(player.position.x, player.position.y), angle, sw, step, sk::aim_reach(skill), w.id);
    crate::particles::request(
        crate::particles::effects::Effect::Skill(crate::particles::effects::skill_fx(skill, class == ac::WeaponClass::Ranged)),
        Vec2::new(player.position.x, player.position.y),
        Some(angle),
    );
    let tx = net.sender();
    let (dx, dy) = (angle.cos(), angle.sin());
    use crate::net::gen::use_skill;
    crate::net::hud::send_reducer(net, |r| r.use_skill_then(slot as u8, dx, dy, crate::net::hud::reducer_report("skill", tx, 0)));
}

fn equip_clicks(
    q: Query<(&Interaction, &SkillEquipButton), Changed<Interaction>>,
    mut net: ResMut<Net>,
    mut state: ResMut<SkillState>,
) {
    for (i, b) in &q {
        if *i != Interaction::Pressed || !b.enabled {
            continue;
        }
        if let Ok(next) = sk::equip(&state.loadout, b.slot, b.id, &state.levels) {
            state.loadout = next;
        }
        let tx = net.sender();
        let (slot, id) = (b.slot as u8, b.id.to_string());
        use crate::net::gen::equip_skill;
        crate::net::hud::send_reducer(&mut net, |r| r.equip_skill_then(slot, id, crate::net::hud::reducer_report("equip_skill", tx, 0)));
    }
}

fn label(font: &Handle<Font>, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), TextFont { font: font.clone().into(), font_size: size.into(), ..default() }, TextColor(color))
}

const SLOT_HELP: &str = "[Q] e [E] aceitam habilidades normais; [R] aceita uma especial. Cada habilidade exige a arma indicada.";

fn spawn_skills_tab(mut commands: Commands) {
    let font = panel::ui_font();
    commands
        .spawn((
            Name::new("skills_tab"),
            TabContent(Tab::Skills),
            Node { width: Val::Px(520.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), display: Display::None, ..default() },
        ))
        .with_children(|c| {
            c.spawn((label(&font, "Habilidades", theme::FONT_TITLE, panel::HEAD_TEXT), theme::shadow()));
            c.spawn((
                crate::settings::HintText(SLOT_HELP),
                label(&font, SLOT_HELP, theme::FONT_LABEL, panel::MUTED_TEXT),
                theme::shadow(),
            ));
            c.spawn((SkillSummary, Node { column_gap: Val::Px(theme::SPACE_3), margin: UiRect::vertical(Val::Px(theme::SPACE_2)), ..default() }));
            c.spawn((
                SkillList,
                Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2 + 1.0), max_height: Val::Vh(panel::list_height(46.0)), overflow: Overflow::scroll_y(), ..default() },
                panel::scroll_area(),
            ));
        });
}

fn spawn_page_face(parent: &mut ChildSpawnerCommands, size: f32, glyph: Option<Handle<Image>>) {
    parent.spawn(Node { width: Val::Px(size), height: Val::Px(size), flex_shrink: 0.0, ..default() }).with_child(face(glyph));
}

type ShownKey = ([String; 3], Levels, u8);

fn rebuild_skills_tab(
    mut commands: Commands,
    panel_state: Res<CommandPanel>,
    state: Res<SkillState>,
    glyphs: Res<SkillGlyphs>,
    player: Query<&ClientPlayer>,
    summary: Query<Entity, With<SkillSummary>>,
    list: Query<Entity, With<SkillList>>,
    mut shown: Local<Option<ShownKey>>,
) {
    if !panel_state.is_open(Tab::Skills) {
        *shown = None;
        return;
    }
    let held = player.single().map(|p| ms::weapon_type(p.weapon)).unwrap_or(ms::TYPE_FISTS);
    let key = (state.loadout.ids.clone(), state.levels, held);
    if shown.as_ref() == Some(&key) {
        return;
    }
    let (Ok(summary), Ok(list)) = (summary.single(), list.single()) else { return };
    *shown = Some(key);
    let font = panel::ui_font();
    commands.entity(summary).despawn_children();
    commands.entity(summary).with_children(|row| {
        for slot in SLOTS {
            spawn_summary_slot(row, &font, slot, state.loadout.skill(slot), held, state.loadout.skill(slot).map(|s| glyphs.get(s)));
        }
    });
    commands.entity(list).despawn_children();
    commands.entity(list).with_children(|col| {
        for (weapon, skills) in sk::grouped() {
            col.spawn(theme::section_header(group_title(weapon, held)));
            for skill in skills {
                spawn_skill_card(col, &font, skill, &state, glyphs.get(skill));
            }
        }
    });
}

fn spawn_summary_slot(row: &mut ChildSpawnerCommands, font: &Handle<Font>, slot: Slot, skill: Option<&'static Skill>, held: u8, glyph: Option<Handle<Image>>) {
    let tint = accent(slot.kind());
    let (name, sub, sub_color) = match skill {
        Some(s) if !sk::usable_with(s, held) => (s.name.to_string(), sk::requires_text(s), REQ_UNMET),
        Some(s) => (s.name.to_string(), sk::weapon_label(s).to_string(), panel::MUTED_TEXT),
        None => ("Vazio".to_string(), sk::kind_label(slot.kind()).to_string(), panel::MUTED_TEXT),
    };
    row.spawn((
        Node {
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            align_items: AlignItems::Center,
            column_gap: Val::Px(theme::SPACE_3),
            padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_2 + 2.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
            ..default()
        },
        theme::vgrad(Color::srgba(0.0, 0.0, 0.0, 0.55), Color::srgba(0.12, 0.09, 0.06, 0.6)),
        BorderColor::all(tint.with_alpha(if skill.is_some() { 0.8 } else { 0.3 })),
    ))
    .with_children(|b| {
        b.spawn(key_square(font, slot, 24.0));
        spawn_page_face(b, 34.0, glyph);
        b.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(1.0), ..default() }).with_children(|t| {
            t.spawn((label(font, name, theme::FONT_BODY, if skill.is_some() { panel::HEAD_TEXT } else { panel::MUTED_TEXT }), theme::shadow()));
            t.spawn(label(font, sub, theme::FONT_CAPTION, sub_color));
        });
    });
}

fn key_square(font: &Handle<Font>, slot: Slot, size: f32) -> impl Bundle {
    let tint = accent(slot.kind());
    (
        Node {
            min_width: Val::Px(size),
            height: Val::Px(size),
            padding: UiRect::horizontal(Val::Px(3.0)),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(1.0), Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)),
            ..default()
        },
        theme::vgrad(Color::srgba(0.24, 0.18, 0.13, 0.95), Color::srgba(0.08, 0.06, 0.045, 0.95)),
        BorderColor { top: tint.with_alpha(0.8), left: tint.with_alpha(0.55), right: tint.with_alpha(0.55), bottom: Color::srgba(0.0, 0.0, 0.0, 0.85) },
        Pickable::IGNORE,
        children![(crate::settings::KeyHint::named(slot.key()), label(font, slot.key(), theme::FONT_BODY, theme::TEXT_TITLE), theme::shadow())],
    )
}

fn spawn_skill_card(col: &mut ChildSpawnerCommands, font: &Handle<Font>, skill: &'static Skill, state: &SkillState, glyph: Handle<Image>) {
    let open = sk::unlocked(skill, &state.levels);
    let tint = accent(skill.kind);
    col.spawn((
        Node { border: UiRect::new(Val::Px(3.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)), ..theme::card_node() },
        theme::vgrad(
            if open { theme::CARD_TOP } else { Color::srgba(0.12, 0.10, 0.09, 0.5) },
            if open { theme::CARD_BOTTOM } else { Color::srgba(0.07, 0.06, 0.05, 0.5) },
        ),
        BorderColor { left: tint.with_alpha(if open { 0.9 } else { 0.3 }), top: theme::CARD_BORDER, right: theme::CARD_BORDER, bottom: theme::CARD_BORDER },
    ))
    .with_children(|card| {
        card.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|h| {
            spawn_page_face(h, 32.0, Some(glyph));
            h.spawn((label(font, skill.name, theme::FONT_HEADING, if open { panel::HEAD_TEXT } else { panel::MUTED_TEXT }), theme::shadow()));
            h.spawn((
                Node {
                    height: Val::Px(16.0),
                    padding: UiRect::horizontal(Val::Px(theme::SPACE_3 - 1.0)),
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(tint.with_alpha(0.14)),
                BorderColor::all(tint.with_alpha(0.7)),
                children![label(font, sk::kind_label(skill.kind), theme::FONT_CAPTION, tint)],
            ));
            h.spawn(Node { flex_grow: 1.0, ..default() });
            if open {
                for (slot, text, enabled) in equip_options(skill, &state.loadout, open) {
                    let kind = if !enabled {
                        theme::ButtonKind::Secondary
                    } else if slot == Slot::R {
                        theme::ButtonKind::Arcane
                    } else {
                        theme::ButtonKind::Primary
                    };
                    h.spawn((
                        Interaction::default(),
                        SkillEquipButton { slot, id: skill.id, enabled },
                        theme::button_node(),
                        theme::button_paint(kind, enabled),
                        children![theme::button_label(text, kind, enabled)],
                    ));
                }
            } else {
                h.spawn(label(font, "Bloqueada", theme::FONT_LABEL, REQ_UNMET));
            }
        });
        card.spawn(label(font, skill.desc, theme::FONT_LABEL, if open { panel::BODY_TEXT } else { panel::MUTED_TEXT }));
        card.spawn(label(font, stats_line(skill), theme::FONT_CAPTION, panel::MUTED_TEXT));
        card.spawn(Node { column_gap: Val::Px(theme::SPACE_3), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|reqs| {
            if skill.reqs.is_empty() {
                reqs.spawn(label(font, "Disponível desde o início", theme::FONT_CAPTION, panel::GOOD));
            }
            for r in skill.reqs {
                let met = sk::req_met(*r, &state.levels);
                reqs.spawn(label(font, sk::req_progress(*r, &state.levels), theme::FONT_CAPTION, if met { panel::GOOD } else { REQ_UNMET }));
            }
        });
    });
}

pub fn spawn_skill_slots(row: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    if crate::touch::is_touch_device() {
        return;
    }
    row.spawn((
        Name::new("skill-divider"),
        Node { width: Val::Px(1.0), margin: UiRect::axes(Val::Px((DIVIDER_W - 1.0) / 2.0), Val::Px(5.0)), ..default() },
        BackgroundColor(theme::GOLD.with_alpha(0.45)),
        Pickable::IGNORE,
    ));
    for slot in SLOTS {
        spawn_skill_slot(row, font, slot, crate::inventory::bar_slot());
    }
}

fn spawn_skill_slot(row: &mut ChildSpawnerCommands, font: &Handle<Font>, slot: Slot, size: f32) {
    let corner = |right: bool| Node {
        position_type: PositionType::Absolute,
        left: if right { Val::Auto } else { Val::Px(4.0) },
        right: if right { Val::Px(3.0) } else { Val::Auto },
        top: if right { Val::Auto } else { Val::Px(1.0) },
        bottom: if right { Val::Px(0.0) } else { Val::Auto },
        ..default()
    };
    row.spawn((
        SkillChip(slot),
        Interaction::default(),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            margin: UiRect::all(Val::Px(2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM + 1.0)),
            ..default()
        },
        theme::vgrad(Color::srgba(0.0, 0.0, 0.0, 0.72), accent(slot.kind()).with_alpha(0.16)),
        BorderColor::all(accent(slot.kind()).with_alpha(0.7)),
    ))
    .with_children(|chip| {
        chip.spawn((SkillFace(slot), face(None))).insert(Node { position_type: PositionType::Absolute, left: Val::Percent(8.0), top: Val::Percent(8.0), width: Val::Percent(84.0), height: Val::Percent(84.0), ..default() });
        chip.spawn((SkillChipEmpty(slot), label(font, "+", 20.0, theme::TEXT_MUTED.with_alpha(0.7)), Pickable::IGNORE));
        chip.spawn((
            SkillChipVeil(slot),
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), bottom: Val::Px(0.0), height: Val::Percent(0.0), ..default() },
            BackgroundColor(Color::srgba(0.02, 0.015, 0.01, 0.72)),
            Pickable::IGNORE,
        ));
        chip.spawn((SkillChipTime(slot), label(font, "", 15.0, Color::srgb(1.0, 0.95, 0.82)), theme::deep_shadow(), Pickable::IGNORE));
        chip.spawn((
            crate::settings::KeyHint::named(slot.key()),
            label(font, slot.key(), theme::FONT_CAPTION, theme::TEXT_TITLE),
            theme::deep_shadow(),
            corner(false),
            Pickable::IGNORE,
        ));
        chip.spawn((SkillChipCost(slot), label(font, "", theme::FONT_CAPTION, COST_TEXT), theme::deep_shadow(), corner(true), Pickable::IGNORE));
        chip.spawn((
            SkillTip(slot),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(size + 10.0),
                right: Val::Px(-6.0),
                width: Val::Px(250.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(theme::SPACE_1),
                padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                display: Display::None,
                ..default()
            },
            theme::surface(),
            GlobalZIndex(30),
            Pickable::IGNORE,
        ))
        .with_children(|t| {
            t.spawn((SkillTipText(slot, 0), label(font, "", theme::FONT_HEADING, theme::TEXT_TITLE), theme::shadow(), Pickable::IGNORE));
            t.spawn((SkillTipText(slot, 1), label(font, "", theme::FONT_LABEL, theme::TEXT_BODY), Pickable::IGNORE));
            t.spawn((SkillTipText(slot, 2), label(font, "", theme::FONT_LABEL, theme::TEXT_MUTED), Pickable::IGNORE));
        });
    });
}

fn face(glyph: Option<Handle<Image>>) -> impl Bundle {
    let shown = glyph.is_some();
    (
        Node { width: Val::Percent(84.0), height: Val::Percent(84.0), ..default() },
        ImageNode { image: glyph.unwrap_or_default(), ..default() },
        if shown { Visibility::Inherited } else { Visibility::Hidden },
        Pickable::IGNORE,
    )
}

pub fn tip_lines(skill: Option<&Skill>, view: &ChipView) -> [String; 3] {
    match skill {
        Some(s) => [view.name.clone(), s.desc.to_string(), if view.tone == Tone::Blocked { view.sub.clone() } else { stats_line(s) }],
        None => ["Vazio".to_string(), view.sub.clone(), String::new()],
    }
}

pub fn tone_colors(tone: Tone, kind: Kind) -> (Color, Color, Color) {
    let a = accent(kind);
    match tone {
        Tone::Ready => (a.with_alpha(0.9), theme::TEXT_TITLE, if kind == Kind::Special { a } else { theme::GOOD }),
        Tone::Cooling => (Color::srgba(0.45, 0.40, 0.35, 0.5), theme::TEXT_MUTED, theme::TEXT_BODY),
        Tone::Blocked => (theme::BAD.with_alpha(0.65), theme::TEXT_MUTED, theme::BAD),
        Tone::Empty => (Color::srgba(0.45, 0.40, 0.35, 0.35), theme::TEXT_MUTED, theme::TEXT_MUTED),
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn update_skill_slots(
    state: Res<SkillState>,
    glyphs: Res<SkillGlyphs>,
    player: Query<&ClientPlayer>,
    mut chips: Query<(&SkillChip, &Interaction, &mut BorderColor)>,
    mut faces: Query<(&SkillFace, &mut ImageNode, &mut Visibility)>,
    mut empties: Query<(&SkillChipEmpty, &mut Visibility), Without<SkillFace>>,
    mut texts: ParamSet<(Query<(&SkillChipTime, &mut Text)>, Query<(&SkillChipCost, &mut Text)>, Query<(&SkillTipText, &mut Text, &mut TextColor)>)>,
    mut veils: Query<(&SkillChipVeil, &mut Node), Without<SkillTip>>,
    mut tips: Query<(&SkillTip, &mut Node), Without<SkillChipVeil>>,
) {
    let Ok(p) = player.single() else { return };
    let now_ms = crate::time_ext::now_unix_ms();
    let loadout = state.effective(now_ms);
    let held = ms::weapon_type(p.weapon);
    let views = SLOTS.map(|s| chip_view(&loadout, s, held, &state.levels, now_ms));
    let skills = SLOTS.map(|s| loadout.skill(s));
    let mut pointed = None;
    for (chip, hover, mut border) in &mut chips {
        let on = *hover != Interaction::None;
        if on {
            pointed = Some(chip.0);
        }
        let want = BorderColor::all(if on { theme::GOLD_BRIGHT } else { tone_colors(views[chip.0 as usize].tone, chip.0.kind()).0 });
        if *border != want {
            *border = want;
        }
    }
    for (empty, mut vis) in &mut empties {
        vis.set_if_neq(if skills[empty.0 as usize].is_none() { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (face, mut image, mut vis) in &mut faces {
        let want = skills[face.0 as usize].map(|s| glyphs.get(s));
        vis.set_if_neq(if want.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        let tint = if views[face.0 as usize].tone == Tone::Blocked { Color::srgba(0.55, 0.50, 0.50, 0.55) } else { Color::WHITE };
        if let Some(want) = want.filter(|w| image.image != *w) {
            image.image = want;
        }
        if image.color != tint {
            image.color = tint;
        }
    }
    for (t, mut text) in &mut texts.p0() {
        let v = &views[t.0 as usize];
        text.set_if_neq(Text(if v.tone == Tone::Cooling { v.sub.trim_end_matches('s').to_string() } else { String::new() }));
    }
    for (c, mut text) in &mut texts.p1() {
        let want = skills[c.0 as usize].filter(|_| views[c.0 as usize].tone != Tone::Cooling).map(|s| (s.stamina.round() as u32).to_string());
        text.set_if_neq(Text(want.unwrap_or_default()));
    }
    for (veil, mut node) in &mut veils {
        let want = Val::Percent(100.0 * views[veil.0 as usize].veil);
        if node.height != want {
            node.height = want;
        }
    }
    for (tip, mut node) in &mut tips {
        let want = if pointed == Some(tip.0) { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    for (t, mut text, mut color) in &mut texts.p2() {
        if pointed != Some(t.0) {
            continue;
        }
        let v = &views[t.0 as usize];
        text.set_if_neq(Text(tip_lines(skills[t.0 as usize], v)[t.1].clone()));
        if t.1 == 2 {
            color.set_if_neq(TextColor(if v.tone == Tone::Blocked { REQ_UNMET } else { theme::TEXT_MUTED }));
        }
    }
}

fn open_from_slots(slots: Query<&Interaction, (With<SkillChip>, Changed<Interaction>)>, mut panel: ResMut<CommandPanel>) {
    if slots.iter().any(|i| *i == Interaction::Pressed) {
        panel::on_key(&mut panel, Tab::Skills);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use idlecore_core::mastery::{TYPE_AXE, TYPE_BOW, TYPE_SICKLE};

    fn all() -> Levels {
        Levels { mastery: [ms::MAX_LEVEL; ms::TYPE_COUNT as usize], vigor: 50, player: 99 }
    }

    #[test]
    fn local_cooldown_holds_only_until_the_server_catches_up() {
        assert_eq!(merged_ready(0, 9_000, 1_000, 1_500), 9_000);
        assert_eq!(merged_ready(0, 9_000, 1_000, 1_000 + LOCAL_GRACE_MS), 0);
        assert_eq!(merged_ready(12_000, 9_000, 1_000, 1_200), 12_000);
        let mut s = SkillState::default();
        s.local[2] = (7_000, 1_000);
        assert_eq!(s.effective(1_100).ready_ms, [0, 0, 7_000]);
        assert_eq!(s.effective(5_000).ready_ms, [0, 0, 0]);
    }

    #[test]
    fn default_state_uses_the_starter_loadout() {
        let s = SkillState::default();
        assert_eq!(s.loadout, Loadout::starter());
        assert!(!s.known && !s.primed);
    }

    #[test]
    fn levels_come_from_my_rows_only() {
        let rows = vec![
            ("Me".to_string(), TYPE_AXE, ms::xp_for_level(3)),
            ("other".to_string(), TYPE_BOW, ms::xp_for_level(9)),
            ("me".to_string(), 99u8, 1_000_000),
        ];
        let l = levels_from("me", rows.into_iter(), st::xp_for_level(4), 12);
        assert_eq!(l.mastery[TYPE_AXE as usize], 3);
        assert_eq!(l.mastery[TYPE_BOW as usize], 0);
        assert_eq!(l.vigor, 4);
        assert_eq!(l.player, 12);
    }

    #[test]
    fn unlock_toasts_name_each_new_skill() {
        let before = Levels { vigor: 2, ..Levels::default() };
        let mut after = before;
        after.mastery[TYPE_AXE as usize] = 2;
        assert_eq!(unlock_toasts(&before, &after), vec!["Nova habilidade desbloqueada: Machadada!".to_string()]);
        assert!(unlock_toasts(&after, &after).is_empty());
    }

    #[test]
    fn interact_moved_off_the_skill_keys() {
        assert_eq!(INTERACT_KEY, KeyCode::KeyT);
        assert_eq!(INTERACT_LABEL, "T");
        for step in crate::onboarding::STEPS {
            assert!(!step.contains("[E]"), "{step}");
        }
    }

    #[test]
    fn keys_map_to_slots() {
        assert_eq!(slot_pressed(true, false, false, false), Some(Slot::Q));
        assert_eq!(slot_pressed(false, true, false, false), Some(Slot::E));
        assert_eq!(slot_pressed(false, false, true, false), Some(Slot::R));
        assert_eq!(slot_pressed(false, false, false, true), Some(Slot::R));
        assert_eq!(slot_pressed(false, false, false, false), None);
        assert_eq!(empty_slot_hint(Slot::E), "Nenhuma habilidade em [E] — equipe em Habilidades [H]");
    }

    #[test]
    fn chip_shows_ready_cooldown_mismatch_and_empty() {
        let mut l = sk::equip(&Loadout::starter(), Slot::E, "machadada", &all()).unwrap();
        let ready = chip_view(&l, Slot::E, TYPE_AXE, &all(), 0);
        assert_eq!(ready.tone, Tone::Ready);
        assert_eq!(ready.name, "Machadada");
        assert_eq!(ready.sub, "Pronta · 12 fôlego");
        let wrong = chip_view(&l, Slot::E, TYPE_SICKLE, &all(), 0);
        assert_eq!(wrong.tone, Tone::Blocked);
        assert_eq!(wrong.sub, "Requer Machado");
        l.ready_ms[1] = 2_300;
        let cooling = chip_view(&l, Slot::E, TYPE_AXE, &all(), 0);
        assert_eq!(cooling.tone, Tone::Cooling);
        assert_eq!(cooling.sub, "2.3s");
        assert!((cooling.veil - 2_300.0 / 4_500.0).abs() < 1e-6);
        l.ids[1] = String::new();
        let empty = chip_view(&l, Slot::E, TYPE_AXE, &all(), 0);
        assert_eq!(empty.tone, Tone::Empty);
        assert_eq!(empty.name, "Vazio");
    }

    #[test]
    fn equip_options_follow_slot_rules() {
        let l = Loadout::starter();
        let normal = sk::by_id(sk::STARTER_NORMAL).unwrap();
        assert_eq!(
            equip_options(normal, &l, true),
            vec![(Slot::Q, "Em [Q]".to_string(), false), (Slot::E, "Equipar em [E]".to_string(), true)]
        );
        let special = sk::by_id("terremoto").unwrap();
        assert_eq!(equip_options(special, &l, true), vec![(Slot::R, "Equipar em [R]".to_string(), true)]);
        assert_eq!(equip_options(special, &l, false), vec![(Slot::R, "Equipar em [R]".to_string(), false)]);
    }

    #[test]
    fn texts_are_portuguese() {
        let s = sk::by_id("machadada").unwrap();
        assert_eq!(stats_line(s), "Recarga 4.5s · Fôlego 12 · Machado");
        assert_eq!(group_title(Some(TYPE_AXE), TYPE_AXE), "Machado · em mãos");
        assert_eq!(group_title(None, TYPE_AXE), "Qualquer arma");
        assert_eq!(group_title(Some(TYPE_BOW), TYPE_AXE), "Arco");
    }

    #[test]
    fn the_tip_tells_the_skill_or_what_blocks_it() {
        let skill = &sk::SKILLS[0];
        let view = |tone| ChipView { name: skill.name.into(), sub: "Exige arco".into(), tone, veil: 0.0 };
        assert_eq!(tip_lines(Some(skill), &view(Tone::Ready)), [skill.name.to_string(), skill.desc.to_string(), stats_line(skill)]);
        assert_eq!(tip_lines(Some(skill), &view(Tone::Blocked))[2], "Exige arco");
        assert_eq!(tip_lines(None, &view(Tone::Empty))[0], "Vazio");
    }

    #[test]
    fn tones_signal_state() {
        assert_eq!(tone_colors(Tone::Blocked, Kind::Normal).2, theme::BAD);
        assert_eq!(tone_colors(Tone::Ready, Kind::Special).2, theme::ARCANE);
        assert_eq!(tone_colors(Tone::Ready, Kind::Normal).2, theme::GOOD);
        assert_ne!(tone_colors(Tone::Ready, Kind::Normal).0, tone_colors(Tone::Cooling, Kind::Normal).0);
    }
}
