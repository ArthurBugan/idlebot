extends Control

const WorldFloor := preload("res://scripts/world_floor.gd")

const ZOOM_LOCAL := 0
const ZOOM_MID := 1
const ZOOM_GLOBAL := 2

const ZOOM_SCALE := [1.0, 0.5, 0.25]

const ROT_NORTH_UP := 0
const ROT_PLAYER_UP := 1

const MM_SIZE := 200.0
const MM_EXPANDED := 340.0

const TERRAIN_COLORS := {
	"Grass": Color(0.496, 0.792, 0.322),
	"Forest": Color(0.133, 0.545, 0.133),
	"Water": Color(0.255, 0.404, 0.882),
	"City": Color(0.502, 0.502, 0.502),
	"Desert": Color(0.953, 0.643, 0.376),
	"Polluted": Color(0.294, 0.0, 0.514),
	"Tundra": Color(0.9, 0.95, 1.0),
	"Taiga": Color(0.2, 0.4, 0.2),
	"Grassland": Color(0.6, 0.8, 0.3),
	"TropicalRainforest": Color(0.1, 0.5, 0.1),
	"Mountain": Color(0.5, 0.5, 0.5),
}
const FOG_COLOR := Color(10.0 / 255.0, 12.0 / 255.0, 16.0 / 255.0)

var game: Node = null
var world: Node2D = null

var my_identity := ""
var players: Dictionary = {}
var capitals: Dictionary = {}

var zoom_level := ZOOM_LOCAL
var rotation_mode := ROT_NORTH_UP
var expanded := false
var waypoints: Array = []
var selected_hex := {}

var facing_angle_mock: Variant = null

signal hex_picked(q: int, r: int)

var _last_click_ms := 0

func mm_size() -> float:
	return MM_EXPANDED if expanded else MM_SIZE

func pixel_scale() -> float:
	return float(ZOOM_SCALE[zoom_level])

func world_to_map_pixel(world_pos: Vector2, player_pos: Vector2, mm_center: float, rotation: float) -> Vector2:
	var dx: float = (world_pos.x - player_pos.x) * pixel_scale()
	var dy: float = (world_pos.y - player_pos.y) * pixel_scale()
	if absf(rotation) > 1e-6:
		var c := cos(rotation)
		var s := sin(rotation)
		return Vector2(mm_center + dx * c - dy * s, mm_center - (dx * s + dy * c))
	return Vector2(mm_center + dx, mm_center - dy)

func map_pixel_to_world(px: Vector2, player_pos: Vector2, mm_center: float, rotation: float) -> Vector2:
	var dx: float = px.x - mm_center
	var dy: float = mm_center - px.y
	if absf(rotation) > 1e-6:
		var c := cos(rotation)
		var s := sin(rotation)
		var wx := dx * c + dy * s
		var wy := -dx * s + dy * c
		return Vector2(player_pos.x + wx / pixel_scale(), player_pos.y + wy / pixel_scale())
	return Vector2(player_pos.x + dx / pixel_scale(), player_pos.y + dy / pixel_scale())

func facing_angle() -> float:
	if facing_angle_mock != null:
		return float(facing_angle_mock)
	var marker: Variant = game.sprites.get(my_identity) if game != null else null
	if marker == null:
		return 0.0
	var dir: int = int(marker.facing_dir)
	var dirs := [Vector2(-1, -1), Vector2(-1, 0), Vector2(-1, 1), Vector2(0, 1),
		Vector2(1, 1), Vector2(1, 0), Vector2(1, -1), Vector2(0, -1)]
	return dirs[dir].angle()

func map_rotation() -> float:
	if rotation_mode == ROT_NORTH_UP:
		return 0.0
	return PI / 2.0 - facing_angle()

func marker_rotation() -> float:
	if rotation_mode == ROT_NORTH_UP:
		return PI / 2.0 - facing_angle()
	return 0.0

func _apply_layout() -> void:
	var s := mm_size()
	custom_minimum_size = Vector2(s, s)
	size = Vector2(s, s)
	anchor_left = 1.0
	anchor_right = 1.0
	anchor_top = 0.0
	anchor_bottom = 0.0
	offset_left = -s - 16.0
	offset_right = -16.0
	offset_top = 16.0
	offset_bottom = 16.0 + s

func _ready() -> void:
	set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_apply_layout()
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	z_index = 20

func _input(event: InputEvent) -> void:
	if game == null or world == null or not game.ws.get_is_connected():
		return
	if event is InputEventMouseButton and event.pressed:
		var local := _local_mouse()
		if local == Vector2.INF:
			return
		if event.button_index == MOUSE_BUTTON_LEFT:
			_on_map_click(local, true)
		elif event.button_index == MOUSE_BUTTON_RIGHT:
			_on_map_click(local, false)
		elif event.button_index == MOUSE_BUTTON_WHEEL_UP and _over(local):
			_zoom(-1)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN and _over(local):
			_zoom(1)
	elif event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_N:
			rotation_mode = (rotation_mode + 1) % 2
		elif event.keycode == KEY_M:
			expanded = not expanded
			_apply_layout()
		elif event.keycode == KEY_EQUAL or event.keycode == KEY_PLUS:
			_zoom(-1)
		elif event.keycode == KEY_MINUS:
			_zoom(1)

func _zoom(dir: int) -> void:
	zoom_level = clampi(zoom_level - dir, ZOOM_LOCAL, ZOOM_GLOBAL)

func _local_mouse() -> Vector2:
	var vp := get_viewport().get_mouse_position()
	var local := get_global_rect().position
	var lp := vp - local
	return lp if _over(lp) else Vector2.INF

func _over(local: Vector2) -> bool:
	return local.x >= 0 and local.y >= 0 and local.x < size.x and local.y < size.y

func _on_map_click(local: Vector2, left: bool) -> void:
	var me: Variant = players.get(my_identity)
	if me == null:
		return
	var me_d: Dictionary = me
	var player_pos := Vector2(float(me_d.get("position_x", 0)), float(me_d.get("position_y", 0)))
	var world_pos := map_pixel_to_world(local, player_pos, mm_size() * 0.5, map_rotation())
	var q_r: Vector2i = world.world_to_tile(world_pos.x, world_pos.y)
	if left:
		var now := Time.get_ticks_msec()
		if now - _last_click_ms < 450 and (selected_hex.has("q") and selected_hex["q"] == q_r.x and selected_hex["r"] == q_r.y):
			teleport_pending(q_r)
			selected_hex = {}
			_last_click_ms = 0
		else:
			selected_hex = {"q": q_r.x, "r": q_r.y}
			_last_click_ms = now
		emit_signal("hex_picked", q_r.x, q_r.y)
	else:
		waypoints.append({"q": q_r.x, "r": q_r.y, "world": world_pos})

func teleport_pending(q_r: Vector2i) -> void:
	if game != null and game.ws != null and game.ws.get_is_connected():
		game.ws.send_message({"type": "teleport", "q": q_r.x, "r": q_r.y})

func _draw() -> void:
	var mm := size.x
	var center := mm * 0.5
	draw_rect(Rect2(Vector2.ZERO, Vector2(mm, mm)), Color(0.06, 0.08, 0.10, 0.92))
	draw_rect(Rect2(Vector2.ZERO, Vector2(mm, mm)), Color(0.7, 0.75, 0.8, 0.5), false, 1.5)

	var me: Variant = players.get(my_identity)
	if me == null:
		_draw_center_text("Connecting…", center)
		return
	var me_d: Dictionary = me
	var player_pos := Vector2(float(me_d.get("position_x", 0)), float(me_d.get("position_y", 0)))
	var rotation := map_rotation()

	var s: float = 8.0 * pixel_scale()
	var hex_size: float = maxf(2.0, s * 0.5)
	for row_v in world.tiles.values():
		if not (row_v is Dictionary):
			continue
		var row: Dictionary = row_v
		var q: int = int(row.get("hex_q", 0))
		var r: int = int(row.get("hex_r", 0))
		var tile: Vector2 = world.tile_center(q, r)
		var px: Vector2 = world_to_map_pixel(tile, player_pos, center, rotation)
		if px.x < -hex_size or px.y < -hex_size or px.x > mm + hex_size or px.y > mm + hex_size:
			continue
		var terrain: String = str(row.get("terrain", ""))
		var col: Color = TERRAIN_COLORS.get(terrain, FOG_COLOR)
		draw_circle(px, hex_size, col)

	_draw_player_arrow(Vector2(center, center), marker_rotation())

	for pid in players:
		if pid == my_identity:
			continue
		var p: Variant = players[pid]
		if p is Dictionary:
			var pd: Dictionary = p
			var pos := Vector2(float(pd.get("position_x", 0)), float(pd.get("position_y", 0)))
			var px_pos: Vector2 = world_to_map_pixel(pos, player_pos, center, rotation)
			if _over(px_pos):
				draw_circle(px_pos, 3.0, Color(0.2, 0.6, 0.9))

	for cid in capitals:
		var cap: Variant = capitals[cid]
		if cap is Dictionary:
			var cd: Dictionary = cap
			var cap_tile: Vector2i = world.tile_from_id(cd.get("hex_id", 0))
			var cap_pos: Vector2 = world.tile_center(cap_tile.x, cap_tile.y)
			var px_cap: Vector2 = world_to_map_pixel(cap_pos, player_pos, center, rotation)
			if _over(px_cap):
				draw_rect(Rect2(px_cap - Vector2(3, 3), Vector2(6, 6)), Color(0.9, 0.75, 0.2))

	for wp in waypoints:
		var wp_d: Dictionary = wp
		var wp_pos: Vector2 = wp_d["world"]
		var px_wp: Vector2 = world_to_map_pixel(wp_pos, player_pos, center, rotation)
		if _over(px_wp):
			draw_circle(px_wp, 2.5, Color(0.3, 0.85, 0.4))

	if selected_hex.has("q"):
		var sel_q: int = selected_hex["q"]
		var sel_r: int = selected_hex["r"]
		var sel_center: Vector2 = world.tile_center(sel_q, sel_r)
		var px_sel: Vector2 = world_to_map_pixel(sel_center, player_pos, center, rotation)
		draw_arc(px_sel, 5.0, 0, TAU, 12, Color(1, 1, 0.4), 1.5)

func _draw_player_arrow(center_px: Vector2, rot: float) -> void:
	var forward := Vector2(0, -1).rotated(rot)
	var tip: Vector2 = center_px + forward * 7.0
	var left: Vector2 = center_px + Vector2(-forward.y, forward.x) * 4.0 - forward * 3.0
	var right: Vector2 = center_px + Vector2(forward.y, -forward.x) * 4.0 - forward * 3.0
	draw_colored_polygon(PackedVector2Array([tip, left, right]), Color(0.95, 0.3, 0.3))

func _draw_center_text(text: String, center: float) -> void:
	var f: Font = ThemeDB.fallback_font
	draw_string(f, Vector2(8, center), text, HORIZONTAL_ALIGNMENT_CENTER, size.x - 16, 12, Color(1, 1, 1, 0.6))

func minimap_image(size_px: int = 400) -> Image:
	var img := Image.create(size_px, size_px, false, Image.FORMAT_RGBA8)
	var vp := get_viewport()
	if vp == null:
		return img
	var tex := vp.get_texture().get_image()
	return tex if tex != null else img
