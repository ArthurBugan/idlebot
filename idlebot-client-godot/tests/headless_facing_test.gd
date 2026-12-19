extends SceneTree

var fails := 0

func _initialize() -> void:
	print("== godot facing headless test ==")
	var Skins = load("res://scripts/skins.gd").new()
	Skins.load_all()
	if Skins.sheets.is_empty():
		print("FAIL: no sheets"); quit(1); return
	var Marker = load("res://scripts/player_marker.gd")
	var m: Node2D = Marker.new()
	root.add_child(m)
	m.setup(Skins, "me", {"identity": "me", "position_x": 0.0, "position_y": 0.0, "avatar": "Cube"}, true)

	var cases = [
		[Vector2(1, 0), 5], [Vector2(-1, 0), 1],
		[Vector2(0, 1), 3], [Vector2(0, -1), 7],
		[Vector2(0.7, -0.7), 6], [Vector2(-0.7, 0.7), 2],
		[Vector2(1, 1), 4], [Vector2(-1, -1), 0],
	]
	for c in cases:
		m.set_facing_input(c[0])
		if m.facing_dir != c[1]:
			print("FAIL dir ", c[0], " -> facing_dir ", m.facing_dir, " expect ", c[1])
			fails += 1

	m.set_facing_input(Vector2(1, 0))
	m.walking = true
	m.walking_speed = 10.0
	m.from = Vector2(0, 0)
	m.to = Vector2(1, 0)
	m.interp_t = 0.0
	for i in range(3):
		m._process(0.016)
	if not m.walking:
		print("FAIL marker not walking mid-step"); fails += 1
	var walk_clip: Array = m._current_frames
	for i in range(80):
		m._process(0.016)
	if m.walking:
		print("FAIL marker still walking after step complete"); fails += 1

	m.walking = true
	m.walking_speed = 20.0
	m.from = Vector2(0, 0)
	m.to = Vector2(2, 0)
	m.interp_t = 0.0
	m._update_body_frames()
	var run_clip: Array = m._current_frames
	if walk_clip == run_clip or run_clip.is_empty():
		print("FAIL run clip not selected at sprint speed"); fails += 1
	elif int(run_clip[m.facing_dir].size()) != 8:
		print("FAIL run clip frame count ", run_clip[m.facing_dir].size(), " != 8"); fails += 1

	if fails == 0:
		print("== PASS ==")
	else:
		print("== FAIL (", fails, ") ==")
	quit(0 if fails == 0 else 1)
