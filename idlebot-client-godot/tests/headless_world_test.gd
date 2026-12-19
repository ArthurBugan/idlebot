extends SceneTree

var ws = null
var world = null
var slicer = null

var state := "idle"
var login_done := false
var tiles_seen := 0
var tiles_rendered := 0
var quit_code := 0
var _elapsed := 0.0

const TIMEOUT_S := 30.0

func _initialize() -> void:
	print("== godot world headless test ==")

	slicer = load("res://scripts/slicer.gd").new()
	slicer.load_all()
	print("slicer items: ", slicer.items.size())
	if slicer.items.size() == 0:
		print("FAIL: slicer produced no crops")
		state = "failed"
		return

	world = load("res://scripts/world_floor.gd").new()
	root.add_child(world)
	world.slicer = slicer

	ws = load("res://scripts/ws_client.gd").new()
	root.add_child(ws)
	ws.connected.connect(_on_connected)
	ws.error.connect(func(m): print("SIGNAL error: ", m); state = "failed")
	ws.row.connect(_on_row)
	ws.reducer.connect(_on_reducer)
	if not ws.open():
		print("FAIL: could not open WebSocket")
		state = "failed"

func _on_connected(_identity: String) -> void:
	state = "connected"
	ws.send_message({"type": "login", "name": "world-test"})

func _on_reducer(name: String, ok: bool, _m: String) -> void:
	if name == "login" and ok:
		login_done = true

func _on_row(table: String, op: String, data: Variant) -> void:
	if table == "hex_tile" and data is Dictionary:
		if op != "delete":
			world.upsert_tile(data)
		else:
			world.remove_tile(data.get("hex_id", 0))
	elif table == "world_object" and data is Dictionary and op != "delete":
		world.upsert_world_object(data)
	elif table == "player" and data is Dictionary and op == "update":
		pass

func _process(delta: float) -> bool:
	_elapsed += delta
	tiles_seen = world.tiles.size()
	tiles_rendered = world.rendered_tiles.size()
	if tiles_seen > 0 and tiles_seen == tiles_rendered and login_done:
		_done()
		return true
	if state == "failed":
		quit_code = 1
		return true
	if _elapsed > TIMEOUT_S:
		print("FAIL: timeout (tiles=%d rendered=%d login=%s)" % [tiles_seen, tiles_rendered, str(login_done)])
		quit_code = 1
		return true
	return false

var _judged := false
func _done() -> void:
	if _judged:
		return
	_judged = true
	var any_sprite: Sprite2D = null
	for k in world.rendered_tiles:
		any_sprite = world.rendered_tiles[k]
		break
	if any_sprite == null or any_sprite.texture == null:
		print("FAIL: rendered tile has no texture")
		quit_code = 1
		return
	var tex_size: Vector2 = any_sprite.texture.get_size()
	print("sample tile texture size: ", tex_size)
	if tex_size.x != 16 or tex_size.y != 16:
		print("FAIL: expected a 16x16 floor crop")
		quit_code = 1
		return
	print("== PASS ==")
	print("tiles seen=%d rendered=%d" % [tiles_seen, tiles_rendered])
	quit_code = 0
