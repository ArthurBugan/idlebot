# Tasks 022: Grass Regrowth, Logs, Craft Bench & Discovery Crafting

> Corrected on 2026-12-22 to match the code. See [spec.md](spec.md).

- [x] **D1 — Grass regrowth:** `plant_grass` (costs 1 Fiber), `growth_block`, `GRASS_GROWTH_SECS = 75`.
- [x] **D2 — Stations and crafting:** `place_station`, `craft_batch`, `RECIPES` in `idlecore-core/src/crafting.rs`.
      The original 4-log bench, `craft` reducer and `match_recipe` were removed.
- [x] **D3 — Bindings** in `crates/idlecore-client/src/net/gen`.
- [ ] **D4 — Held tool acts on the selected slot:** the code exists in `net/plugin/interact.rs`, but it checks old item names that crafted tools do not have. Plain T gathering works.
- [x] **D5 — Crafting UI:** the Receitas tab in `net/forge.rs`. The 2×2 grid was removed.

## Not done
- [ ] Decorations regrow after being collected.
- [ ] Furnace, Anvil and Cooking Pot can be picked up in the client.
- [ ] The shovel has a use.
