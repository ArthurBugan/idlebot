extends SceneTree

var ws = null
var marker_script = null
var skins = null
var markers := {}
var quit_code := 0
var _elapsed := 0.0
var _players_seen := 0

const TIMEOUT_S := 20.0
const JUDGE_AFTER_S := 3.0

func _initialize() -> void:
	print("== godot skin headless test ==")
	skins = load("res://scripts/skins.gd").new()
	skins.load_all()
	if skins.sheets.size() == 0:
		print("FAIL: no character sheets loaded")
		quit_code = 1
		return
	marker_script = load("res://scripts/player_marker.gd")
	ws = load("res://scripts/ws_client.gd").new()
	root.add_child(ws)
	ws.connected.connect(_on_connected)
	ws.error.connect(_on_error)
	ws.row.connect(_on_row)
	if not ws.open():
		print("FAIL: could not open")
		quit_code = 1

func _on_connected(_id: String) -> void:
	ws.send_message({"type": "login", "name": "skin-test"})

func _on_error(m: String) -> void:
	print("error: ", m)
	quit_code = 1

func _on_row(table: String, op: String, data: Variant) -> void:
	if table != "player" or not (data is Dictionary):
		return
	var snap: Dictionary = data
	var pid := str(snap.get("identity", ""))
	if pid == "":
		return
	if op == "delete":
		markers.erase(pid)
		return
	_players_seen += 1
	var marker: Node2D = markers.get(pid)
	if marker == null:
		marker = marker_script.new()
		root.add_child(marker)
		marker.setup(skins, pid, snap, false)
		markers[pid] = marker
	else:
		marker.update_snapshot(snap)

func _process(delta: float) -> bool:
	_elapsed += delta
	if quit_code != 0:
		return true
	if _elapsed > TIMEOUT_S:
		print("FAIL: timeout; seen=%d markers=%d" % [_players_seen, markers.size()])
		quit_code = 1
		return true
	if _elapsed < JUDGE_AFTER_S:
		return false
	for pid in markers:
		var m: Node2D = markers[pid]
		if m.body != null and m.body.texture != null:
			var size: Vector2 = m.body.texture.get_size()
			if size.x != 32 or size.y != 32:
				print("FAIL: frame texture %s not 32x32" % str(size))
				quit_code = 1
				return true
			print("== PASS ==")
			print("players seen=%d, markers=%d, sample nameplate='%s'" % [_players_seen, markers.size(), m.label.text])
			quit_code = 0
			return true
	return false
