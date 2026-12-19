# Godot client port — session notes (2026-11-08)

## Verified working end-to-end
- Bridge → Godot: WS round-trip (connect/login/row/reducer), 3652 hex_tiles
  + 62 world_objects + 14 players snapshot replayed on connect.
- move_player walk is authoritative; last_seen + position_x persist.
- gather_object full loop (march next to node → reducer ok → world_object delete).
- Skins (Alex/Josh/Lyria/Manu/Tori): 8-dir cycle from 3-view sheets, 32×32,
  west mirrored. HUD with F1 Debug panel; real scene runs clean headless+window.

## Found issues (upstream, server-side — repos to spec/issue)
1. `teleport_player` reducer (crates/idlecore-server/src/lib.rs:506) catches
   and *discards* errors:
	 match crate::teleport::teleport(...) { Ok(_) => info, Err(e) => warn }
   → bridge callback reports `ok` even when the server rejected
   (cooldown/cost/destination). Silently nothing persisted.
   Fix: make teleport_player return Result<(), String> like gather_object so
   the reducer outcome is observationable, or expect the caller to verify via
   row delta. Also the host log renderer apparently only surfaces ERROR level
   lines, making warn-level failure invisible for debugging.
2. Server log surface truncates to recent ERROR lines (?), removing any
   ability to diagnose silent reducer rejection via `spacetime logs`.

## Godot-side workarounds/notes
- Godot's JSON parser converts every number to f64 (no BigInt). The bridge
  now stringifies any u64 > 2^53 (e.g. hex_id/object_id) to exact decimal
  text; world.floor.parse_big_id() decodes both forms.
- World-object click targets: `input_pickable` lives on `CollisionObject2D`
  (Area2D) in Godot 4, NOT on Sprite2D — clickable nodes are Area2D shells
  with a RectangleShape + the sprite as a child (world_floor.gd).
  Ambient world click (camera drag) still not wired.

## Web export (Godot Dockerfile)
- `Dockerfile` builds the Web export headlessly: Godot 4.7.2 linux binary
  (arch-aware via TARGETARCH — the x86_64 build does NOT run under Rosetta
  inside Docker on Apple Silicon; use the arm64 artifact) + export
  templates. Templates MUST land in
  `~/.local/share/godot/export_templates/4.7.2.stable/` (dotted version
  dir). The export target dir (`export_web/`) must pre-exist; Godot 4.7's
  exporter refuses to create it.
- COPY dereferences the assets/fonts + assets/models symlinks to the real
  sprite packs, so the pck (index.pck ~8.6 MB, 10k assets) contains the art.
- Build/run: `docker build -f idlebot-client-godot/Dockerfile -t
  idlebot-godot-web .` then `docker run --rm -p 3012:3012
  idlebot-godot-web`. docker/server.ts gained COOP/COEP headers (Godot web
  wants them for SharedArrayBuffer) + .pck/.side MIME entries.

## Movement/floor parity pass (dev iteration)
- Player facing is input-driven (set_facing_input per key press), matching
  Bevy's `finish_movement` — NOT server-row-derived. Server rows only nudge
  position; if facing were row-derived the sprite lags a full tick behind.
- Run sheet: characters carry Run.png (8 col x 3 rows). Marker switches to
  the "run" clip when walking_speed > 12 (Bevy RUN_SPEED = 1.6x BASE_SPEED)
  with SPRINT_FRAME_TIME 0.08.
- World floor is now a 1:1 port of the Bevy `world_floor`/`world_detail`
  generator: slot_hash (u32 mix), Perlin fbm (hash2/grad/fade identical
  constants, SEED 0x5F3B8C1DA9E72046), floor_detail (clumped variants +
  micro-tint + micro-patch per terrain). DECO_BY_TERRAIN mirrors the Bevy
  DecoSet (plants only, 1-in-6 slots, jitter (h>>13/17)%9/9-0.4, bottom-
  center anchor). Slicer atlas gained the DECO_* crops + missing garnish
  (burnt pebbles, planks, leaf spray, baby mushrooms, tan2).

## Rapier2D physics (added)
- Installed addons/godot-rapier2d via GDExtension from appsinacup
  godot-rapier-physics v0.36.1 (godot-rapier-2d-single.zip). project.godot
  sets `physics/2d/physics_engine = "Rapier2D"`, so every RigidBody2D /
  Area2D / StaticBody2D runs through the Rapier server (confirmed by the
  `PHYSICS ENGINE 2D: Rapier2D v0.36.1` boot banner + headless_rapier_test
  PASS).
- plugin.cfg shipped upstream without a real script binding (older versions
  referenced plugin_info.gd); a cleaned-up cfg is committed.
- Web export paths in godot-rapier2d.gdextension need `threads` contexts:
  web.debug.threads.wasm32 uses bin/godot_rapier.wasm; nothreads variant
  also shipped for single-threaded exports. Docker export currently runs
  the nothreads branch (no COOP/COEP threading).
