extends SceneTree

var ws = null
var world = null
var quit_code := 0
var _elapsed := 0.0

var my_id := ""
var my_pos := Vector2.ZERO
var phase := "wait_rows"
var gathered_oid := -1
var delete_seen := false

const TIMEOUT_S := 40.0

func _initialize() -> void:
	print("== godot gather headless test ==")
	world = load("res://scripts/world_floor.gd").new()
	root.add_child(world)
	ws = load("res://scripts/ws_client.gd").new()
	root.add_child(ws)
	ws.connected.connect(_on_connected)
	ws.error.connect(func(m): print("error: ", m))
	ws.row.connect(_on_row)
	ws.reducer.connect(_on_reducer)
	if not ws.open():
		print("FAIL: no ws")
		quit_code = 1

func _on_connected(identity: String) -> void:
	my_id = identity
	ws.send_message({"type": "login", "name": "gather-test"})

func _on_row(table: String, op: String, data: Variant) -> void:
	if not (data is Dictionary):
		return
	if table == "hex_tile" and op != "delete":
		world.upsert_tile(data)
	elif table == "world_object":
		if op == "delete":
			if world.parse_big_id(data.get("object_id", 0)) == gathered_oid:
				delete_seen = true
			world.remove_world_object(data.get("object_id", 0))
		else:
			world.upsert_world_object(data)
	elif table == "player" and op != "delete":
		if str(data.get("identity", "")) == my_id:
			my_pos = Vector2(float(data.get("position_x", 0.0)), float(data.get("position_y", 0.0)))

func _on_reducer(name: String, ok: bool, message: String) -> void:
	print("reducer [", name, "] ok=", ok, " ", message)
	if name == "login":
		phase = "teleporting"

func _process(delta: float) -> bool:
	_elapsed += delta
	if quit_code != 0:
		return true
	if _elapsed > TIMEOUT_S:
		print("FAIL: timeout phase=", phase, " gathered=", gathered_oid)
		quit_code = 1
		return true

	match phase:
		"teleporting":
			if my_pos != Vector2.ZERO:
				var target := _find_grass_target()
				if target != Vector2i(999999, 999999):
					print("teleporting to grass-adjacent hex ", target)
					ws.send_message({"type": "teleport", "q": target.x, "r": target.y})
					phase = "gathering"
				else:
					print("SKIP: no Grass node found on map (world has none)")
					quit_code = 0
					return true
		"gathering":
			var oid := _grass_near(1)
			if oid >= 0:
				gathered_oid = oid
				print("space-press equivalent: gather object ", oid)
				ws.send_message({"type": "gather", "object_id": oid})
				phase = "confirm"
		"confirm":
			if delete_seen:
				print("== PASS ==")
				quit_code = 0
				return true
	return false

func _find_grass_target() -> Vector2i:
	for oid in world.world_objects:
		var row: Dictionary = world.world_objects[oid]
		if str(row.get("kind", "")) != "Grass":
			continue
		var tile: Vector2i = world.tile_from_id(row.get("hex_id", 0))
		return tile
	return Vector2i(999999, 999999)

func _grass_near(cheb: int) -> int:
	var our_tile: Vector2i = world.world_to_tile(my_pos.x, my_pos.y)
	for oid in world.world_objects:
		var row: Dictionary = world.world_objects[oid]
		if str(row.get("kind", "")) != "Grass":
			continue
		var tile: Vector2i = world.tile_from_id(row.get("hex_id", 0))
		var d: int = maxi(absi(our_tile.x - tile.x), absi(our_tile.y - tile.y))
		if d <= cheb:
			return world.parse_big_id(oid)
	return -1
