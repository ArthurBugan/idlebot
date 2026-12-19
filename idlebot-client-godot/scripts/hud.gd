extends CanvasLayer

const PENDING_SHOW_S := 4.0

const WorldFloor := preload("res://scripts/world_floor.gd")

var stats_label: Label = null
var status_label: Label = null
var log_label: Label = null

var game: Node = null

var _log_lines: Array[String] = []

func _ready() -> void:
	layer = 10
	build_panels()

func build_panels() -> void:
	var root := Control.new()
	root.name = "Root"
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(root)

	var dbg_panel := _make_panel("DebugPanel", Vector2(9999, 16), Vector2(260, 0))
	dbg_panel.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	dbg_panel.position = Vector2(-276, 16)
	root.add_child(dbg_panel)
	var dbg_label := _make_label(12)
	dbg_label.name = "DebugHint"
	dbg_label.text = "🛠 DEBUG (F1/Z to hide)\nWASD move · T teleport"
	dbg_label.visible = false
	dbg_panel.add_child(dbg_label)

	var move_diag := _make_label(11)
	move_diag.name = "MoveDiag"
	move_diag.visible = false
	dbg_panel.add_child(move_diag)

	var stats_panel := _make_panel("StatsPanel", Vector2(16, 16), Vector2(320, 0))
	root.add_child(stats_panel)
	stats_label = _make_label(14)
	stats_label.name = "StatsLabel"
	stats_panel.add_child(stats_label)

	var status_panel := _make_panel("StatusPanel", Vector2(16, 0), Vector2(280, 0))
	status_panel.set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	status_panel.position = Vector2(16, -110)
	root.add_child(status_panel)
	status_label = _make_label(12)
	status_label.name = "StatusLabel"
	status_panel.add_child(status_label)

	var log_panel := _make_panel("LogPanel", Vector2(16, 0), Vector2(420, 0))
	log_panel.set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	log_panel.position = Vector2(16, -230)
	root.add_child(log_panel)
	log_label = _make_label(11)
	log_label.name = "LogLabel"
	log_label.text = "(reducer log)"
	log_panel.add_child(log_label)

static func _make_panel(pname: String, at: Vector2, size: Vector2) -> PanelContainer:
	var p := PanelContainer.new()
	p.name = pname
	p.position = at
	p.custom_minimum_size = size
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.05, 0.08, 0.15, 0.85)
	sb.border_color = Color(0.3, 0.55, 0.7)
	sb.set_border_width_all(1)
	sb.set_corner_radius_all(9)
	sb.set_content_margin_all(10)
	p.add_theme_stylebox_override("panel", sb)
	p.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return p

static func _make_label(sz: int) -> Label:
	var l := Label.new()
	l.add_theme_font_size_override("font_size", sz)
	l.add_theme_color_override("font_color", Color(0.88, 0.92, 1.0))
	l.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.7))
	l.add_theme_constant_override("outline_size", 3)
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return l

func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_F1 or event.keycode == KEY_Z:
			$Root/DebugPanel.visible = not $Root/DebugPanel.visible

func _process(_delta: float) -> void:
	_refresh_stats()
	_refresh_status()
	_refresh_move_diag()

func _refresh_move_diag() -> void:
	var diag: Variant = $Root/DebugPanel.get_node_or_null("MoveDiag")
	if diag == null or not is_instance_valid(diag):
		return
	if game == null:
		diag.text = "no game"
		return
	var d_keys := ""
	if Input.is_key_pressed(KEY_A): d_keys += "A"
	if Input.is_key_pressed(KEY_W): d_keys += "W"
	if Input.is_key_pressed(KEY_S): d_keys += "S"
	if Input.is_key_pressed(KEY_D): d_keys += "D"
	if Input.is_key_pressed(KEY_SHIFT): d_keys += " SHIFT"
	var my_pos: Variant = game._my_pos()
	var m: Variant = game.sprites.get(game.my_identity)
	var facing: int = int(m.facing_dir) if m != null else -1
	var marker_pos: Vector2 = m.position if m != null else Vector2.INF
	var walking: bool = m.walking if m != null else false
	var wspeed: float = m.walking_speed if m != null else 0.0
	diag.text = "keys=[%s] facing=%d" % [d_keys, facing]
	diag.text += "\nmove_ticks=%d facing_calls=%d" % [game._diag_move_ticks, game._diag_facing_calls]
	diag.text += "\nauth=(%.1f, %.1f) marker=(%.1f, %.1f)" % [
		float(my_pos.x), float(my_pos.y), marker_pos.x, marker_pos.y]
	diag.text += "\nwalking=%s wspeed=%.1f" % [str(walking), wspeed]
	diag.text += "\nws=%s" % ("UP" if game.ws.get_is_connected() else "DOWN")

func _refresh_stats() -> void:
	if game == null or game.players == null:
		return
	var mine: Variant = game.players.get(game.my_identity)
	if mine is not Dictionary:
		stats_label.text = "Connecting..."
		return
	var p: Dictionary = mine
	var level := int(p.get("level", 0))
	var xp := int(float(p.get("total_xp", 0.0)))
	var gold := int(float(p.get("gold", 0.0)))
	var eco := int(p.get("eco_points", 0)) if p.has("eco_points") else 0
	var veh: String = str(p.get("vehicle", "None"))
	var s := "LV %d | XP %s | Gold %s | Vehicle %s" % [
		level, _short_num(xp), _short_num(gold), veh
	]
	if level < 100:
		var need := 100 * level * level
		s += "\nXP %d/%d to Level %d" % [mini(xp, need), need, level + 1]
	var rank := eco_rank(eco)
	s += "\nEco: %s (%d EP)" % [rank, eco]
	var tile: Vector2i = game.world.world_to_tile(_my_pos().x, _my_pos().y)
	var hex_id: int = WorldFloor.tile_id_of(tile.x, tile.y)
	var row: Variant = game.world.tiles.get(hex_id)
	if row is Dictionary:
		var h: Dictionary = row
		var er := int(h.get("eco_rating", 0))
		s += "\nHex eco: %d %s" % [er, eco_title(er)]
	stats_label.text = s

func _my_pos() -> Vector2:
	var mine: Variant = game.players.get(game.my_identity)
	if mine is Dictionary:
		return Vector2(float(mine.get("position_x", 0.0)), float(mine.get("position_y", 0.0)))
	return Vector2.ZERO

func _refresh_status() -> void:
	if game == null:
		return
	var online := 0
	for pid in game.players:
		var p: Variant = game.players[pid]
		if p is Dictionary and str(p.get("status", "")) == "online":
			online += 1
	var ident: String = game.my_identity.substr(0, 8) if game.my_identity != "" else "?"
	status_label.text = "players: %d online\nidentity %s" % [online, ident]

func push_log(line: String) -> void:
	_log_lines.append(line)
	while _log_lines.size() > 8:
		_log_lines.pop_front()
	log_label.text = "\n".join(_log_lines)

static func eco_rank(ep: int) -> String:
	if ep >= 1000: return "Forest Guardian"
	if ep >= 500: return "Warden"
	if ep >= 250: return "Steward"
	if ep >= 100: return "Keeper"
	if ep >= 50: return "Gardener"
	if ep >= 10: return "Sprout"
	return "Seedling"

static func eco_title(er: int) -> String:
	if er >= 100: return "Eco-Friendly"
	if er >= 50: return "Thriving"
	if er >= 20: return "Healthy"
	return "Barren"

static func _short_num(n: int) -> String:
	if n >= 1_000_000:
		return "%.1fM" % (n / 1_000_000.0)
	if n >= 10_000:
		return "%.1fk" % (n / 1000.0)
	return str(n)
