extends Node2D

const MOVE_STEP_S := 0.1
const HEARTBEAT_S := 10.0
const SPEED := 10.0
const SPRINT_MULTIPLIER := 2.0
const LOGIN_NAME := "godot-client"

const WS_CLIENT_SCRIPT := preload("res://scripts/ws_client.gd")
const WORLD_FLOOR_SCRIPT := preload("res://scripts/world_floor.gd")
const SLICER := preload("res://scripts/slicer.gd")
const SKINS := preload("res://scripts/skins.gd")
const MARKER := preload("res://scripts/player_marker.gd")
const HUD_SCRIPT := preload("res://scripts/hud.gd")
const MINIMAP_SCRIPT := preload("res://scripts/minimap.gd")
const LOGIN_SCRIPT := preload("res://scripts/login_screen.gd")
const WorldFloor := preload("res://scripts/world_floor.gd")

var ws: Node = null
var my_identity: String = ""
var players: Dictionary = {}
var sprites: Dictionary = {}
var _sprite_targets := {}

var world: Node2D = null
var slicer: RefCounted = null
var skins: RefCounted = null

var camera: Camera2D = null
var hud: CanvasLayer = null
var minimap: Control = null
var login: CanvasLayer = null
var _capital_rows: Dictionary = {}

var _hb_acc := 0.0
var _move_acc := 0.0
var _minimap_acc := 0.0

signal player_added(identity: String)
signal player_updated(identity: String)
signal player_removed(identity: String)
signal reducer_result(name: String, ok: bool, message: String)
signal teleported(q: int, r: int)

func _ready() -> void:
	slicer = SLICER.new()
	slicer.load_all()
	skins = SKINS.new()
	skins.load_all()

	world = WORLD_FLOOR_SCRIPT.new()
	world.slicer = slicer
	add_child(world)
	world.node_clicked.connect(_on_node_clicked)
	world.visible = false

	camera = Camera2D.new()
	camera.zoom = Vector2(3.0, 3.0)
	add_child(camera)
	camera.make_current()

	hud = HUD_SCRIPT.new()
	add_child(hud)
	hud.game = self
	hud.visible = false
	var mm_layer := CanvasLayer.new()
	mm_layer.layer = 8
	add_child(mm_layer)
	minimap = MINIMAP_SCRIPT.new()
	mm_layer.add_child(minimap)
	minimap.game = self
	minimap.world = world
	minimap.my_identity = ""
	minimap.visible = false
	minimap.queue_redraw()

	login = LOGIN_SCRIPT.new()
	add_child(login)
	login.submit.connect(_on_login_submit)

	ws = WS_CLIENT_SCRIPT.new()
	add_child(ws)
	if not ws.open():
		push_warning("bridge not reachable; will keep trying in the background")
	ws.socket_connected.connect(_on_socket_connected)
	ws.connected.connect(_on_connected)
	ws.error.connect(_on_error)
	ws.row.connect(_on_row)
	ws.reducer.connect(_on_reducer)
	ws.teleported.connect(_on_teleported)

func _on_socket_connected() -> void:
	if login != null:
		login.connected_state = true
		_set_login_status("connected — enter a name and press Enter")

func _set_login_status(text: String) -> void:
	if login != null and login.status_label != null:
		login.status_label.text = text

func _on_login_submit(name: String) -> void:
	_set_login_status("logging in as %s…" % name)
	ws.send_message({"type": "login", "name": name})

func _on_connected(identity: String) -> void:
	my_identity = identity
	print("bridge handshake, anonymous identity ", identity)

func _on_error(message: String) -> void:
	printerr("bridge error: ", message)

func _on_row(table: String, op: String, data: Variant) -> void:
	match table:
		"player":
			if not (data is Dictionary):
				return
			var snap: Dictionary = data
			var pid: String = str(snap.get("identity", ""))
			if pid == "":
				return
			if op == "delete":
				players.erase(pid)
				_remove_sprite(pid)
				emit_signal("player_removed", pid)
			else:
				players[pid] = snap
				_upsert_sprite(pid)
				emit_signal("player_updated", pid)
		"hex_tile":
			if data is Dictionary and op != "delete":
				world.upsert_tile(data)
			elif data is Dictionary:
				world.remove_tile(data.get("hex_id", 0))
			if minimap != null:
				minimap.queue_redraw()
		"world_object":
			if data is Dictionary and op != "delete":
				world.upsert_world_object(data)
			elif data is Dictionary:
				world.remove_world_object(data.get("object_id", 0))
			if minimap != null:
				minimap.queue_redraw()
		"mob":
			if data is Dictionary and op != "delete":
				world.upsert_mob(data)
			elif data is Dictionary:
				world.remove_mob(data.get("mob_id", 0))
		"capital":
			if data is Dictionary:
				if minimap != null:
					minimap.call("queue_redraw")
				_capital_rows[str(data.get("capital_id", 0))] = data
		_:
			pass

func _on_reducer(name: String, ok: bool, message: String) -> void:
	print("reducer [", name, "] ok=", ok, " ", message)
	if hud != null:
		hud.push_log("[%s] %s" % [name, "ok" if ok else "FAIL: " + message])
	if name == "login" and ok:
		if login != null:
			login.identity = my_identity
			login.visible = false
			var typed: String = login.pending_name
			if typed != "":
				login.save_last_username(typed)
		world.visible = true
		hud.visible = true
		minimap.visible = true
	elif name == "login" and not ok:
		_set_login_status("login failed: %s" % message)
	emit_signal("reducer_result", name, ok, message)

func _on_teleported(q: int, r: int) -> void:
	print("teleported to hex (", q, ", ", r, ")")
	var snap: Dictionary = players.get(my_identity, {})
	if snap.is_empty():
		return
	snap["hex_q"] = q
	snap["hex_r"] = r
	snap["hex_id"] = WorldFloor.tile_id_of(q, r)
	snap["position_x"] = WorldFloor.tile_center(q, r).x
	snap["position_y"] = WorldFloor.tile_center(q, r).y
	players[my_identity] = snap
	var marker: Variant = sprites.get(my_identity)
	if marker != null:
		marker.walking = false
		marker.update_snapshot(snap)
	emit_signal("teleported", q, r)

var _diag_move_ticks := 0
var _diag_facing_calls := 0

func _process(delta: float) -> void:
	if my_identity == "":
		return
	if ws == null or not ws.get_is_connected():
		return
	_interp_sprites(delta)

	if minimap != null:
		minimap.my_identity = my_identity
		minimap.players = players
		_minimap_acc += delta
		if _minimap_acc >= 0.1:
			_minimap_acc = 0.0
			minimap.capitals = _capital_rows
			minimap.queue_redraw()

	_hb_acc += delta
	if _hb_acc >= HEARTBEAT_S:
		_hb_acc = 0.0
		ws.send_message({"type": "heartbeat"})
	var dir := _input_dir()
	var sprinting := Input.is_key_pressed(KEY_SHIFT)
	var speed := SPEED * (SPRINT_MULTIPLIER if sprinting else 1.0)
	if dir != Vector2.ZERO:
		_diag_facing_calls += 1
		var me_marker0: Variant = sprites.get(my_identity)
		if me_marker0 != null:
			me_marker0.set_facing_input(dir)
	_move_acc += delta
	if dir != Vector2.ZERO and _move_acc >= MOVE_STEP_S:
		_move_acc = 0.0
		_diag_move_ticks += 1
		var unit := dir.normalized()
		var m_pos: Variant = sprites.get(my_identity)
		var auth_pos := _my_pos()
		var base_pos := auth_pos
		if m_pos != null:
			var ahead: Vector2 = m_pos.to - auth_pos
			if ahead.length() <= speed * MOVE_STEP_S * 2.0 and Vector2(unit.x, unit.y).dot(ahead.normalized()) > 0.0:
				base_pos = m_pos.position
		var step := speed * MOVE_STEP_S
		var to := base_pos + unit * step
		ws.send_message({
			"type": "move",
			"dir_x": unit.x,
			"dir_y": unit.y,
			"intended_speed": speed,
			"dt": MOVE_STEP_S,
			"to_x": to.x,
			"to_y": to.y,
		})
		var me_marker: Variant = sprites.get(my_identity)
		if me_marker != null:
			me_marker.walking = true
			me_marker.from = me_marker.position
			me_marker.to = to
			me_marker.interp_t = 0.0
			me_marker.walking_speed = speed
	if Input.is_key_pressed(KEY_T) and _tele_cool <= 0.0:
		_tele_cool = 1.0
		var here := _my_pos()
		var target: Vector2i = world.world_to_tile(here.x, here.y)
		ws.send_message({"type": "teleport", "q": target.x, "r": target.y})
	_tele_cool = maxf(0.0, _tele_cool - delta)

	if Input.is_key_pressed(KEY_SPACE) and _gather_cool <= 0.0:
		_gather_cool = 0.4
		var oid := _nearest_gatherable()
		if oid >= 0:
			ws.send_message({"type": "gather", "object_id": oid})
	_gather_cool = maxf(0.0, _gather_cool - delta)

	if (Input.is_key_pressed(KEY_CTRL) or Input.is_key_pressed(KEY_ENTER)) \
			and _attack_cool <= 0.0:
		_attack_cool = 1.0
		_send_attack()
	_attack_cool = maxf(0.0, _attack_cool - delta)

var _attack_cool := 0.0

const WEAPON_KINDS := ["Sword", "Axe", "Pickaxe", "Hoe", "Shovel", "Sickle", "Bow"]
const WEAPON_MATERIALS := ["Wood", "Copper", "Iron", "Gold", "Platinum",
	"Crimson", "Frost", "Shadow", "Fairy", "Obsidian"]

static func weapon_anim_of_id(weapon_id: int) -> String:
	if weapon_id <= 0:
		return "Throwing_items"
	var i: int = weapon_id - 1
	var kind: String = WEAPON_KINDS[i / 10 if i / 10 < WEAPON_KINDS.size() else 0]
	return "Bow_and_Arrow" if kind == "Bow" else kind

func _send_attack() -> void:
	var marker: Variant = sprites.get(my_identity)
	if marker == null:
		return
	var dir_code: int = wrapi(int(marker.facing_dir) + 3, 0, 8)
	var w_id := 0
	var me: Variant = players.get(my_identity)
	if me is Dictionary:
		w_id = int(me.get("weapon", 0))
	ws.send_message({"type": "attack", "direction": dir_code})
	marker.start_attack(weapon_anim_of_id(w_id))

var _gather_cool := 0.0

func _nearest_gatherable() -> int:
	var best_id := -1
	var best_d := 999999.0
	var my_pos := _my_pos()
	for oid in world.world_objects:
		var row: Dictionary = world.world_objects[oid]
		var kind: String = str(row.get("kind", ""))
		if not ["Grass", "Rock", "Log"].has(kind):
			continue
		var tile: Vector2i = WorldFloor.tile_from_id(row.get("hex_id", 0))
		var node_pos: Vector2 = WorldFloor.tile_center(tile.x, tile.y) \
			+ Vector2(float(row.get("offset_x", 0.0)), float(row.get("offset_y", 0.0)))
		var d := my_pos.distance_to(node_pos)
		var our_tile: Vector2i = WorldFloor.world_to_tile(my_pos.x, my_pos.y)
		var cheb: int = maxi(absi(our_tile.x - tile.x), absi(our_tile.y - tile.y))
		if cheb > 1:
			continue
		if d < best_d:
			best_d = d
			best_id = int(oid)
	return best_id

func _on_node_clicked(oid: int) -> void:
	if ws != null and ws.get_is_connected():
		ws.send_message({"type": "gather", "object_id": oid})

var _tele_cool := 0.0

func _input_dir() -> Vector2:
	var dir := Vector2(0.0, 0.0)
	if Input.is_key_pressed(KEY_UP) or Input.is_key_pressed(KEY_W):
		dir.y -= 1.0
	if Input.is_key_pressed(KEY_DOWN) or Input.is_key_pressed(KEY_S):
		dir.y += 1.0
	if Input.is_key_pressed(KEY_LEFT) or Input.is_key_pressed(KEY_A):
		dir.x -= 1.0
	if Input.is_key_pressed(KEY_RIGHT) or Input.is_key_pressed(KEY_D):
		dir.x += 1.0
	return dir

func _my_pos() -> Vector2:
	var me: Variant = players.get(my_identity)
	if me is Dictionary:
		var d: Dictionary = me
		return Vector2(float(d.get("position_x", 0.0)), float(d.get("position_y", 0.0)))
	return Vector2.ZERO

func _interp_sprites(delta: float) -> void:
	const FOLLOW_RATE := 10.0
	const SNAP_DISTANCE := 50.0
	if my_identity != "" and sprites.has(my_identity):
		var target: Vector2 = sprites[my_identity].position
		var d: Vector2 = target - camera.position
		if d.length() > SNAP_DISTANCE:
			camera.position = target
		else:
			var blend := 1.0 - exp(-FOLLOW_RATE * minf(delta, 1.0 / 20.0))
			camera.position += d * blend

func _sprite_color(pid: String) -> Color:
	if pid == my_identity:
		return Color(0.9, 0.2, 0.2)
	return Color(0.2, 0.6, 0.9)

func _upsert_sprite(pid: String) -> void:
	var snap: Dictionary = players.get(pid, {})
	var marker: Node2D = sprites.get(pid)
	if marker == null:
		marker = MARKER.new()
		var band: Node2D = world.prop_root if world != null else self
		band.add_child(marker)
		marker.setup(skins, pid, snap, pid == my_identity)
		sprites[pid] = marker
	else:
		marker.update_snapshot(snap)

func _remove_sprite(pid: String) -> void:
	var s: Node2D = sprites.get(pid)
	if s != null:
		s.queue_free()
	sprites.erase(pid)
	_sprite_targets.erase(pid)
