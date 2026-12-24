use super::*;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_slot_tooltip(
    inv: Res<Inventory>,
    drag: Res<DragState>,
    view: Res<crate::net::forge::CraftView>,
    tooltip: Res<TooltipRoot>,
    mut tip: Query<(&mut Text, &mut Node, &mut Visibility, &mut BorderColor, &ComputedNode), With<SlotTooltip>>,
    hot_q: Query<(&Interaction, &HotbarSlot)>,
    inv_q: Query<(&Interaction, &InvSlot)>,
    equip_q: Query<(&Interaction, &EquipSlot)>,
    windows: Query<&Window>,
    mut card: Query<(&mut Node, &mut Visibility, &mut BorderColor, &ComputedNode), (With<compare::CompareCard>, Without<SlotTooltip>)>,
    mut card_body: Query<&mut Text, (With<compare::CompareBody>, Without<compare::CompareRow>, Without<SlotTooltip>)>,
    mut card_rows: Query<(&compare::CompareRow, &mut Text, &mut TextColor, &mut Node), (Without<compare::CompareBody>, Without<SlotTooltip>, Without<compare::CompareCard>)>,
) {
    let Some(entity) = tooltip.0 else { return };
    let Ok((mut text, mut node, mut vis, mut border, computed)) = tip.get_mut(entity) else {
        return;
    };
    let hovered = hot_q
        .iter()
        .find(|(i, _)| **i == Interaction::Hovered)
        .map(|(_, s)| HOTBAR_BASE + s.0)
        .or_else(|| {
            inv_q
                .iter()
                .find(|(i, _)| **i == Interaction::Hovered)
                .map(|(_, s)| s.0)
        });

    let worn = equip_q
        .iter()
        .find(|(i, _)| **i == Interaction::Hovered)
        .and_then(|(_, s)| inv.equipped_in(s.0).map(|g| gear_key(g.id)).or_else(|| Some(format!("empty:{}", s.0))));
    let item = worn.or_else(|| hovered.and_then(|idx| inv.slots[idx].clone()));
    let rival = item.as_ref().and_then(|k| inv.gear.get(k)).filter(|g| !g.equipped);
    let show = item
        .clone()
        .filter(|_| drag.item.is_none())
        .map(|item| {
            if let Some(slot) = item.strip_prefix("empty:").and_then(|s| s.parse::<u8>().ok()) {
                return (format!("{} — vazio", ac::slot_name(slot)), None);
            }
            describe(&inv, &view, &item)
        });
    let window = windows.single().ok();
    let cursor = window.and_then(|w| w.cursor_position()).map(|c| c / crate::settings::ui_scale());
    let screen = window.map(|w| Vec2::new(w.width(), w.height()) / crate::settings::ui_scale()).unwrap_or(Vec2::splat(f32::MAX));
    let size = computed.size() * computed.inverse_scale_factor();
    match (show, cursor) {
        (Some((label, rarity)), Some(cursor)) => {
            if text.0 != label {
                text.set_if_neq(Text(label));
            }
            let edge = rarity.map(theme::rarity_frame).unwrap_or(theme::GOLD);
            let want_border = BorderColor { top: edge, left: edge.with_alpha(0.6), right: edge.with_alpha(0.6), bottom: edge.with_alpha(0.6) };
            if *border != want_border {
                *border = want_border;
            }
            let want = Visibility::Visible;
            if *vis != want {
                *vis = want;
            }
            let mut at = tooltip_anchor(cursor, size, screen);
            if let Ok((mut card_node, mut card_vis, mut card_border, card_size)) = card.single_mut() {
                if let Some(new) = rival {
                    let worn = inv.equipped_in(new.slot);
                    compare::fill_card(new, worn, &mut card_body, &mut card_rows);
                    let (tip_at, card_at) = compare::side_by_side(cursor, size, card_size.size() * card_size.inverse_scale_factor(), screen);
                    at = tip_at;
                    let (left, top) = (Val::Px(card_at.x), Val::Px(card_at.y));
                    if card_node.left != left || card_node.top != top {
                        card_node.left = left;
                        card_node.top = top;
                    }
                    let frame = worn.map_or(theme::TEXT_MUTED, |g| theme::rarity_frame(g.rarity));
                    card_border.set_if_neq(BorderColor { top: frame, left: frame.with_alpha(0.6), right: frame.with_alpha(0.6), bottom: frame.with_alpha(0.6) });
                }
                card_vis.set_if_neq(if rival.is_some() { Visibility::Visible } else { Visibility::Hidden });
            }
            let left = Val::Px(at.x);
            let top = Val::Px(at.y);
            if node.left != left {
                node.left = left;
            }
            if node.top != top {
                node.top = top;
            }
        }
        _ => {
            if let Ok((_, mut card_vis, ..)) = card.single_mut() {
                card_vis.set_if_neq(Visibility::Hidden);
            }
            let want = Visibility::Hidden;
            if *vis != want {
                *vis = want;
            }
        }
    }
}

pub(super) fn describe(inv: &Inventory, view: &crate::net::forge::CraftView, item: &str) -> (String, Option<u8>) {
    if let Some(g) = inv.gear.get(item) {
        return (with_lock_note(gear_tooltip(g), inv.locked.contains(item)), Some(g.rarity));
    }
    let count = inv.counts.get(item).copied().unwrap_or(0);
    let name = normalize_item_name(item);
    let mut label = format!("{} ×{}", crate::net::forge::display_label(name), count);
    if let Some(line) = crate::net::forge::food_line(name) {
        label.push_str(&format!("\n{line}"));
    }
    if idlecore_core::blueprints::scroll_of(name).is_some() {
        label.push_str(&crate::settings::hint("\nSegure e aperte [T] para aprender a receita.\nPode ser vendido ou trocado."));
    }
    if name == idlecore_core::crafting::RETURN_SCROLL {
        label.push_str(&crate::settings::hint("\nLeva você à última vila que visitou.\nSegure e aperte [T] para usar."));
    }
    let uses: Vec<&str> = idlecore_core::crafting::used_in(name)
        .filter(|r| view.recipes.contains(r.id))
        .map(|r| r.label)
        .collect();
    if !uses.is_empty() {
        let shown = uses.iter().take(4).copied().collect::<Vec<_>>().join(", ");
        let more = if uses.len() > 4 { format!(" +{}", uses.len() - 4) } else { String::new() };
        label.push_str(&format!("\nUsado em: {shown}{more}"));
    }
    (with_lock_note(label, inv.locked.contains(item)), None)
}

pub fn with_lock_note(mut label: String, locked: bool) -> String {
    if locked {
        label.push_str("\nTravado: não desmonta, não vai junto para o baú e não pode ser anunciado.");
    }
    label
}

pub fn tooltip_anchor(cursor: Vec2, size: Vec2, screen: Vec2) -> Vec2 {
    let mut x = cursor.x + 16.0;
    let mut y = cursor.y + 12.0;
    if x + size.x > screen.x - 4.0 {
        x = (cursor.x - size.x - 12.0).max(4.0);
    }
    if y + size.y > screen.y - 4.0 {
        y = (cursor.y - size.y - 8.0).max(4.0);
    }
    Vec2::new(x, y)
}
