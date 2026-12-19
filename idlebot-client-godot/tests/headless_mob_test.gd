extends SceneTree

const WorldFloor := preload("res://scripts/world_floor.gd")

func _init() -> void:
	print("== godot mob headless test ==")
	var fails := 0

	var w := WorldFloor.new()
	root.add_child(w)
	w._ready()

	var Slicer = load("res://scripts/slicer.gd")
	w.slicer = Slicer.new()
	w.slicer.load_all()

	var roster := ["Slime", "Blue Slime", "Pink Slime", "Pupple Slime",
		"Black Slime", "Big Slime", "Spear Goblin", "Archer Goblin",
		"Bomb Goblin", "Myconid", "Myconid Blue", "Myconid Pink",
		"Myconid Purple", "Myconid Red", "Venom Bloom"]
	for kind in roster:
		if not WorldFloor.MOB_SHEETS.has(kind):
			print("FAIL missing roster kind ", kind); fails += 1
			continue
		var frames: Array = w._mob_texture_set(kind)
		if frames.size() != 3 or frames[0] == null or frames[1] == null or frames[2] == null:
			print("FAIL frames for ", kind); fails += 1

	var vb: Array = w._mob_texture_set("Venom Bloom")
	var at: Texture2D = vb[1]
	if at is AtlasTexture and int(at.region.size.x) != 48:
		print("FAIL Venom Bloom frame not rooted 48px"); fails += 1

	w.upsert_mob({"mob_id": 1, "kind": "Slime", "position_x": 10.0, "position_y": 20.0})
	if not w.mob_sprites.has(1):
		print("FAIL mob sprite didn't spawn"); fails += 1
	w.upsert_mob({"mob_id": 1, "kind": "Slime", "position_x": 14.0, "position_y": 20.0})
	if not w.mob_walk.has(1):
		print("FAIL walk lerp not armed"); fails += 1
	for i in range(30):
		w._process(1.0 / 60.0)
	var s: Sprite2D = w.mob_sprites.get(1)
	if s == null or s.position.distance_to(Vector2(14, 20)) > 0.6:
		print("FAIL walk lerp position ", s.position); fails += 1
	w.remove_mob(1)
	if w.mob_sprites.has(1):
		print("FAIL mob sprite didn't free"); fails += 1

	w.replay_all([
		{"table": "mob", "op": "insert", "data": {"mob_id": 2, "kind": "Spear Goblin", "position_x": 0.0, "position_y": 0.0}},
		{"table": "hex_tile", "op": "insert", "data": {"hex_id": 0, "terrain": "Grass"}},
	])
	if not w.mob_sprites.has(2) or not w.tiles.has(0):
		print("FAIL replay_all mob/tile"); fails += 1

	if fails == 0:
		print("== PASS ==")
	else:
		print("== FAIL (", fails, ") ==")
	quit(0 if fails == 0 else 1)
