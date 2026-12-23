# Spec 029 tasks — unified command panel

Checked against the code on 2026-12-22. See `spec.md` for the current behaviour. Paths are under `crates/idlecore-client/src/`.

## Phase A — shell + look
- [x] A1 `ui/panel.rs`: `CommandPanel` + `Tab`, frame, `on_key`, chip clicks, `PanelPlugin` registered in `main.rs`
- [x] A2 shared colours; they now live in `ui/theme.rs`

## Phase B — tabs
- [x] B1 one open state for all tabs; `Esc` closes; `Inventory.open` only mirrors it. Each tab reads its own key: `Tab` / `I` / `G` in `ui/panel.rs`, the others in their own module
- [x] B2 Mochila tab (`inventory/panel.rs`)
- [x] B3 Receitas tab (`net/forge.rs`), now recipes instead of the weapon shop
- [x] B4 Construir tab: the tower-defence list was removed; the tab now opens the house builder (`housing/build.rs`)
- [x] B5 later tabs: Mercado, Ofícios, Habilidades, Diário, Coleção

## Phase C — polish
- [x] C1 hover border, active underline, `X` button
- [x] C2 duplicate panel colour removed
- [x] C3 unit tests for the panel rules in `ui/panel.rs` (not run in this review)
- [ ] C4 tab icons (see D2 in `spec.md`)
- [ ] C5 mouse-wheel and touch scrolling in the Mercado, Ofícios and Habilidades lists
