extends SceneTree

var game = null
var state := "idle"
var elapsed := 0.0
var press_sent := false
var frames_after_press := 0
var start_pos := Vector2.ZERO
var got_login := false
var quit_code := 0
var facing_before := -1

const TIMEOUT := 30.0
const HOLD_FRAMES := 60

func _initialize() -> void:
	print("== godot move headless test ==")
	game = load("res://scripts/game_client.gd").new()
	root.add_child(game)
	game.ready.connect(_wire_late)

func _wire_late() -> void:
	game.reducer_result.connect(_on_reducer)
	await process_frame
	if game.ws != null:
		game.ws.row.connect(_on_row)

func _on_reducer(name: String, ok: bool, _msg: String) -> void:
	if name == "login" and ok:
		got_login = true

func _on_row(table: String, op: String, data: Variant) -> void:
	if table != "player" or not (data is Dictionary):
		return
	if str(data.get("address", "")) != "move-e2e":
		return
	var px := float(data.get("position_x", 0.0))
	if state == "watching":
		print("row update x=", px)

func _process(_delta: float) -> bool:
	elapsed += _delta
	if elapsed > TIMEOUT:
		print("FAIL timeout state=", state, " pos=", game._my_pos() if game else Vector2.ZERO)
		quit(1)
		return true
	match state:
		"idle":
			if game.ws.get_is_connected() and not press_sent:
				game.ws.send_message({"type": "login", "name": "move-e2e"})
				press_sent = true
				state = "logging_in"
		"logging_in":
			if got_login and game.my_identity != "":
				var m = game.sprites.get(game.my_identity)
				if m == null:
					return true
				start_pos = game._my_pos()
				facing_before = m.facing_dir
				print("start_pos=", start_pos, " facing_before=", facing_before)
				var ev := InputEventKey.new()
				ev.physical_keycode = KEY_A
				ev.keycode = KEY_A
				ev.pressed = true
				Input.parse_input_event(ev)
				state = "watching"
				frames_after_press = 0
		"watching":
			frames_after_press += 1
			game._process(_delta)
			if frames_after_press >= HOLD_FRAMES:
				var ev2 := InputEventKey.new()
				ev2.physical_keycode = KEY_A
				ev2.keycode = KEY_A
				ev2.pressed = false
				Input.parse_input_event(ev2)
				var m2 = game.sprites.get(game.my_identity)
				var end_pos: Vector2 = game._my_pos()
				var moved: bool = end_pos.x < start_pos.x - 0.5
				var turned: bool = m2.facing_dir == 1
				var ticks: int = game._diag_move_ticks
				var calls: int = game._diag_facing_calls
				print("after ", frames_after_press, " frames: pos=", end_pos, " facing=", m2.facing_dir, " move_ticks=", ticks, " facing_calls=", calls)
				if not turned:
					print("FAIL: facing did not turn to west (1)")
					quit_code = 1
				if not moved:
					print("FAIL: player did not move left")
					quit_code = 1
				if ticks <= 0:
					print("FAIL: no move ticks")
					quit_code = 1
				print("== PASS ==" if quit_code == 0 else "== FAIL ==")
				quit(quit_code)
				state = "done"
	return false
