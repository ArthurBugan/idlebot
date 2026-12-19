extends SceneTree

const WorldFloor := preload("res://scripts/world_floor.gd")
var MinimapScript: GDScript = null

func _init() -> void:
	MinimapScript = load("res://scripts/minimap.gd")
	print("== godot minimap headless test ==")
	var fails := 0

	var mm: Control = MinimapScript.new()

	for rot in [0.0, 0.5, PI / 2.0]:
		var player_pos := Vector2(-100290.0, -50290.0)
		for target in [Vector2(-100290, -50290), Vector2(-100250, -50300), Vector2(-100300, -50270)]:
			var px: Vector2 = mm.world_to_map_pixel(target, player_pos, 100.0, rot)
			var back: Vector2 = mm.map_pixel_to_world(px, player_pos, 100.0, rot)
			if back.distance_to(target) > 0.5:
				print("FAIL roundtrip rot=", rot, " target=", target, " got=", back)
				fails += 1
	var a: Vector2 = mm.world_to_map_pixel(Vector2(-100280, -50290), Vector2(-100290, -50290), 100.0, 0.0)
	var b: Vector2 = mm.world_to_map_pixel(Vector2(-100300, -50290), Vector2(-100290, -50290), 100.0, 0.0)
	if not (a.x > b.x):
		print("FAIL screen x monotonic"); fails += 1
	var c: Vector2 = mm.world_to_map_pixel(Vector2(-100290, -50280), Vector2(-100290, -50290), 100.0, 0.0)
	var d: Vector2 = mm.world_to_map_pixel(Vector2(-100290, -50300), Vector2(-100290, -50290), 100.0, 0.0)
	if not (c.y < d.y):
		print("FAIL screen y flip"); fails += 1

	mm.rotation_mode = 0
	if mm.map_rotation() != 0.0:
		print("FAIL NorthUp map rotation"); fails += 1
	mm.facing_angle_mock = PI / 6.0
	mm.rotation_mode = 1
	if absf(mm.map_rotation() - (PI / 2.0 - PI / 6.0)) > 1e-4:
		print("FAIL PlayerUp map rotation"); fails += 1

	for steps in [[0, 1, -1], [1, 2, -1], [2, 1, 1]]:
		mm.zoom_level = int(steps[0])
		mm._zoom(int(steps[2]))
		if mm.zoom_level != int(steps[1]):
			print("FAIL zoom ", steps[0], " ", steps[2], " -> ", mm.zoom_level, " expect ", steps[1]); fails += 1

	mm.players = {"me": {"identity": "me", "position_x": 0.0, "position_y": 0.0}}
	mm.my_identity = "me"
	mm.capitals = {"1": {"capital_id": 1.0, "hex_id": 0}}
	if mm.is_inside_tree():
		mm.queue_redraw()

	if fails == 0:
		print("== PASS ==")
	else:
		print("== FAIL (", fails, ") ==")
	quit(0 if fails == 0 else 1)
