extends Node2D

const TILE := 17.320508075688772

const SLICER := preload("res://scripts/slicer.gd")
const ATLAS := preload("res://scripts/atlas.gd")

var slicer: RefCounted = null

var tiles: Dictionary = {}
var world_objects: Dictionary = {}
var mobs: Dictionary = {}

var floor_root: Node2D = null
var prop_root: Node2D = null
var mob_root: Node2D = null
var rendered_tiles := {}
var object_sprites := {}
var mob_sprites := {}

const FLOOR_BY_TERRAIN := {
	"Grass": [["floor_grass", 1.0, 1.0, 1.0], ["floor_grass_spring", 0.95, 1.0, 0.92], ["floor_grass_summer2", 0.97, 1.0, 0.93], ["floor_grass_spring2", 0.9, 1.0, 0.88]],
	"Grassland": [["floor_grass", 1.05, 1.02, 0.87], ["floor_grass_fall", 1.12, 1.0, 0.82], ["floor_grass_fall2", 1.08, 0.98, 0.84], ["floor_dirt", 1.0, 1.0, 0.95]],
	"Forest": [["floor_grass", 0.68, 0.84, 0.64], ["floor_grass_spring2", 0.6, 0.82, 0.62], ["floor_grass_spring", 0.64, 0.8, 0.58]],
	"TropicalRainforest": [["floor_grass_spring", 0.88, 1.08, 0.82], ["floor_grass_spring2", 0.82, 1.12, 0.78], ["floor_grass", 0.95, 1.12, 0.88]],
	"Desert": [["floor_sand", 1.0, 1.0, 1.0], ["floor_dirt", 1.05, 0.96, 0.9], ["floor_sand", 1.07, 0.97, 0.86]],
	"Tundra": [["floor_snow", 1.0, 1.0, 1.0], ["floor_snow2", 0.95, 0.98, 1.05]],
	"Taiga": [["floor_snow", 0.82, 0.9, 1.08], ["floor_snow2", 0.78, 0.88, 1.1], ["floor_snow", 0.86, 0.94, 1.12]],
	"Mountain": [["floor_stone", 0.66, 0.66, 0.76], ["floor_stone", 0.6, 0.6, 0.72], ["floor_stone", 0.78, 0.78, 0.88]],
	"City": [["floor_stone", 1.06, 1.06, 1.06]],
	"Polluted": [["floor_dirt", 0.7, 0.85, 0.7], ["floor_stone", 0.85, 1.0, 0.85], ["floor_dirt", 0.62, 0.78, 0.65]],
	"Water": [["water", 1.0, 1.0, 1.0]],
}

const DECO_BY_TERRAIN := {
	"Grass": [
		["deco_wheat2", 1.0], ["deco_strawberry", 1.0], ["deco_broccoli", 1.0],
		["deco_pumpkin", 1.0], ["deco_corn", 1.0], ["deco_eggplant", 1.0],
		["g_flowers_pink", 0.9, 13.0, 15.0, 1.0, 1.0, 1.0],
		["g_flowers_purple", 0.85, 16.0, 15.0, 1.0, 1.0, 1.0],
		["g_flower_white", 0.5, 9.0, 4.0, 1.0, 1.0, 1.0],
		["g_blue_bush", 0.9, 13.0, 12.0, 1.0, 1.05, 1.1],
		["g_bush", 0.8, 13.0, 9.0, 1.0, 1.0, 1.0],
		["g_mush_tan", 0.8, 16.0, 15.0, 1.05, 1.0, 0.95],
		["g_tuft", 0.55, 5.0, 7.0, 1.0, 1.0, 1.0],
	],
	"Grassland": [
		["deco_wheat", 1.1], ["deco_pumpkin", 1.1],
		["g_tuft", 0.6, 5.0, 7.0, 1.2, 1.05, 0.72],
		["g_flower_white", 0.5, 9.0, 4.0, 1.15, 1.05, 0.8],
		["g_pebbles", 0.5, 14.0, 7.0, 1.05, 1.0, 0.95],
	],
	"Forest": [
		["deco_carrot", 0.9], ["deco_onion", 0.8], ["deco_pumpkin", 0.9],
		["deco_corn", 0.9], ["deco_eggplant", 0.9],
		["tree_cherry", 2.5], ["tree_orange", 2.5], ["tree_apple", 2.5],
		["g_bush", 0.85, 13.0, 9.0, 0.85, 1.0, 0.92],
		["g_mush_tan", 0.8, 16.0, 15.0, 0.92, 0.95, 1.0],
		["g_mush_tan2", 0.75, 16.0, 15.0, 0.9, 0.95, 1.0],
		["g_leaf_spray", 0.9, 12.0, 13.0, 0.9, 1.0, 0.95],
		["g_pebbles", 0.45, 14.0, 7.0, 0.8, 0.85, 0.9],
	],
	"TropicalRainforest": [
		["deco_potato", 1.1], ["deco_blueberry", 1.0],
		["tree_cherry", 2.5], ["tree_orange", 2.5], ["tree_apple", 2.5],
		["g_bush", 0.9, 13.0, 9.0, 0.8, 1.15, 0.9],
		["g_leaf_spray", 0.95, 12.0, 13.0, 0.85, 1.1, 0.9],
		["g_mush_tan2", 0.8, 16.0, 15.0, 0.85, 1.05, 0.95],
	],
	"Desert": [
		["deco_stone", 0.9], ["deco_rock2", 1.1],
		["g_pebbles_stone", 1.1, 16.0, 16.0, 1.1, 1.0, 0.9],
		["g_pebbles", 0.55, 14.0, 7.0, 1.05, 1.0, 0.95],
	],
	"Tundra": [
		["deco_rock2", 1.0],
		["g_sparkle", 0.5, 16.0, 16.0, 1.0, 1.0, 1.15],
		["g_pebbles", 0.5, 13.0, 8.0, 1.05, 1.2, 1.3],
	],
	"Taiga": [
		["deco_tree2", 1.8], ["deco_stone", 0.9], ["tree_cherry", 2.5], ["tree_apple", 2.5],
		["g_mush_blue", 0.8, 15.0, 13.0, 1.0, 1.05, 1.1],
		["g_sparkle", 0.55, 16.0, 16.0, 0.95, 1.0, 1.1],
		["g_mush_baby2", 0.75, 12.0, 8.0, 0.95, 1.05, 1.15],
	],
	"Mountain": [
		["deco_stone", 1.0], ["deco_rock2", 1.2],
		["g_pebbles_stone", 1.2, 16.0, 16.0, 1.0, 1.0, 1.05],
		["g_mush_baby", 0.55, 13.0, 8.0, 1.0, 1.0, 1.05],
	],
	"Polluted": [
		["g_pebbles_burnt", 0.9, 16.0, 16.0, 0.75, 1.0, 0.8],
		["g_pebbles", 0.6, 13.0, 8.0, 0.72, 0.95, 0.78],
		["g_droplet", 0.6, 16.0, 16.0, 0.6, 1.1, 0.7],
	],
	"Water": [
		["g_sparkle", 0.45, 16.0, 16.0, 0.95, 1.0, 1.1],
		["g_droplet", 0.55, 16.0, 16.0, 1.15, 1.1, 1.0],
	],
}

const KIND_SPRITE := {
	"Grass": "grass",
	"Rock": "rock",
	"Tree": "tree",
	"Log": "log",
	"CraftBench": "bench",
}

const MOB_SHEETS := {
	"Slime": ["models/Enemy/Slimes/Green/Slime/Idle.png", "models/Enemy/Slimes/Green/Slime/Walk.png"],
	"Blue Slime": ["models/Enemy/Slimes/Blue/Slime/Idle.png", "models/Enemy/Slimes/Blue/Slime/Walk.png"],
	"Pink Slime": ["models/Enemy/Slimes/Pink/Slime/Idle.png", "models/Enemy/Slimes/Pink/Slime/Walk.png"],
	"Pupple Slime": ["models/Enemy/Slimes/Pupple/Slime/Idle.png", "models/Enemy/Slimes/Pupple/Slime/Walk.png"],
	"Black Slime": ["models/Enemy/Slimes/Black/Slime/Idle.png", "models/Enemy/Slimes/Black/Slime/Walk.png"],
	"Big Slime": ["models/Enemy/Slimes/Golden/Big_Slime/Idle.png", "models/Enemy/Slimes/Golden/Big_Slime/Walk.png"],
	"Spear Goblin": ["models/Enemy/Goblins/Spear_Goblin/Idle.png", "models/Enemy/Goblins/Spear_Goblin/Walk.png"],
	"Archer Goblin": ["models/Enemy/Goblins/Archer_Goblin/Idle.png", "models/Enemy/Goblins/Archer_Goblin/Walk.png"],
	"Bomb Goblin": ["models/Enemy/Goblins/Bomb_Goblin/Idle.png", "models/Enemy/Goblins/Bomb_Goblin/Walk_bomb.png"],
	"Myconid": ["models/Enemy/Myconid/Green/Idle.png", "models/Enemy/Myconid/Green/Walk.png"],
	"Myconid Blue": ["models/Enemy/Myconid/Blue/Idle.png", "models/Enemy/Myconid/Blue/Walk.png"],
	"Myconid Pink": ["models/Enemy/Myconid/Pink/Idle.png", "models/Enemy/Myconid/Pink/Walk.png"],
	"Myconid Purple": ["models/Enemy/Myconid/Purple/Idle.png", "models/Enemy/Myconid/Purple/Walk.png"],
	"Myconid Red": ["models/Enemy/Myconid/Red/Idle.png", "models/Enemy/Myconid/Red/Walk.png"],
	"Venom Bloom": ["models/Enemy/Venom_Bloom/Purple/Idle.png", "models/Enemy/Venom_Bloom/Purple/Idle.png"],
}
const MOB_FRAME := 32
const MOB_FRAME_ROOTED := 48
const MOB_WALK_FRAME_TIME := 0.25

signal node_clicked(object_id: int)

signal world_ready()

func _ready() -> void:
	slicer = SLICER.new()
	slicer.load_all()
	floor_root = Node2D.new()
	floor_root.name = "Floor"
	add_child(floor_root)
	prop_root = Node2D.new()
	prop_root.name = "Props"
	prop_root.y_sort_enabled = true
	add_child(prop_root)
	mob_root = Node2D.new()
	mob_root.name = "Mobs"
	mob_root.y_sort_enabled = true
	add_child(mob_root)

func is_ready() -> bool:
	return slicer != null and slicer.has_item("floor_grass")

func upsert_tile(row: Dictionary) -> void:
	var hex_id: Variant = row.get("hex_id", 0)
	tiles[hex_id] = row
	_ensure_tile_sprite(hex_id)

func remove_tile(hex_id: Variant) -> void:
	tiles.erase(hex_id)
	var n: Node = rendered_tiles.get(hex_id)
	if n != null:
		n.queue_free()
		rendered_tiles.erase(hex_id)

func upsert_world_object(row: Dictionary) -> void:
	var oid: Variant = row.get("object_id", 0)
	world_objects[oid] = row
	_ensure_object_sprite(oid)

func remove_world_object(object_id: Variant) -> void:
	world_objects.erase(object_id)
	var n: Node = object_sprites.get(object_id)
	if n != null:
		n.queue_free()
		object_sprites.erase(object_id)

func upsert_mob(row: Dictionary) -> void:
	var mid: Variant = row.get("mob_id", 0)
	var prev: Dictionary = mobs.get(mid, {})
	mobs[mid] = row
	_ensure_mob_sprite(mid)
	if prev.has("position_x"):
		var dx: float = float(row.get("position_x", 0.0)) - float(prev.get("position_x", 0.0))
		var dy: float = float(row.get("position_y", 0.0)) - float(prev.get("position_y", 0.0))
		if dx * dx + dy * dy > 0.0001:
			mob_walk[mid] = {"from": Vector2(float(prev.get("position_x", 0.0)), float(prev.get("position_y", 0.0))),
				"to": Vector2(float(row.get("position_x", 0.0)), float(row.get("position_y", 0.0))), "t": 0.0}

func remove_mob(mob_id: Variant) -> void:
	mobs.erase(mob_id)
	mob_walk.erase(mob_id)
	var n: Node = mob_sprites.get(mob_id)
	if n != null:
		n.queue_free()
		mob_sprites.erase(mob_id)

var mob_walk := {}

func replay_all(rows: Array) -> void:
	for row in rows:
		var table: String = row.get("table", "")
		var data: Variant = row.get("data", {})
		if table == "hex_tile" and data is Dictionary:
			upsert_tile(data)
		elif table == "world_object" and data is Dictionary:
			upsert_world_object(data)
		elif table == "mob" and data is Dictionary:
			upsert_mob(data)

func world_rendered() -> bool:
	return is_ready() and rendered_tiles.size() >= tiles.size()

var _mob_frames: Dictionary = {}

func _mob_texture_set(kind: String) -> Array:
	var cached: Variant = _mob_frames.get(kind)
	if cached != null:
		return cached
	var paths: Variant = MOB_SHEETS.get(kind)
	if paths == null:
		return []
	var paths_a: Array = paths
	var fw: int = MOB_FRAME_ROOTED if kind == "Venom Bloom" else MOB_FRAME
	var idle: Texture2D = load("res://assets/" + str(paths_a[0]))
	var walk: Texture2D = load("res://assets/" + str(paths_a[1]))
	if idle == null or walk == null:
		push_warning("world_floor: missing mob sheets for " + kind)
		return []
	var w0 := _tex_region(walk, 0, fw)
	var w1 := _tex_region(walk, 1, fw)
	var set := [idle, w0, w1]
	_mob_frames[kind] = set
	return set

func _tex_region(sheet: Texture2D, col: int, fw: int) -> Texture2D:
	var at := AtlasTexture.new()
	at.atlas = sheet
	at.region = Rect2(float(col * fw), 0.0, float(fw), float(fw))
	return at

func _ensure_mob_sprite(mid: Variant) -> void:
	if not is_ready():
		return
	var row: Dictionary = mobs.get(mid, {})
	if row.is_empty():
		return
	var kind: String = str(row.get("kind", ""))
	var frames := _mob_texture_set(kind)
	if frames.is_empty():
		return
	var s: Sprite2D = mob_sprites.get(mid)
	if s == null:
		s = Sprite2D.new()
		s.centered = true
		mob_root.add_child(s)
		mob_sprites[mid] = s
	var walk: Dictionary = mob_walk.get(mid, {})
	if walk is Dictionary and walk.has("to"):
		var delta: Vector2 = walk["to"] - walk["from"]
		if absf(delta.x) > 0.01:
			s.flip_h = delta.x < 0.0
	s.position = Vector2(float(row.get("position_x", 0.0)), float(row.get("position_y", 0.0)))
	s.texture = frames[0]

func _process(delta: float) -> void:
	for mid in mob_walk.keys():
		var w: Variant = mob_walk[mid]
		if w is Dictionary and w.has("t"):
			var wd: Dictionary = w
			wd["t"] = minf(1.0, float(wd["t"]) + delta * 4.0)
			var s: Sprite2D = mob_sprites.get(mid)
			if s != null:
				s.position = (wd["from"] as Vector2).lerp(wd["to"] as Vector2, float(wd["t"]))
				var frames: Array = _mob_texture_set(str(mobs.get(mid, {}).get("kind", "")))
				if frames.size() == 3:
					s.texture = frames[1] if int(wd["t"] * 100.0 / (MOB_WALK_FRAME_TIME * 4.0)) % 2 == 0 else frames[2]
			if float(wd["t"]) >= 1.0:
				mob_walk.erase(mid)

func _ensure_object_sprite(oid: Variant) -> void:
	if not is_ready():
		return
	var row: Dictionary = world_objects.get(oid, {})
	if row.is_empty():
		return
	var kind: String = str(row.get("kind", ""))
	var key: Variant = KIND_SPRITE.get(kind)
	if key == null:
		return
	var tex: Texture2D = slicer.get_item(str(key))
	if tex == null:
		return
	var tile: Vector2i = tile_from_id(row.get("hex_id", 0))
	var center := tile_center(tile.x, tile.y)
	var pos := center + Vector2(float(row.get("offset_x", 0.0)), float(row.get("offset_y", 0.0)))

	var s: Sprite2D = object_sprites.get(oid)
	if s == null:
		var area := Area2D.new()
		area.input_pickable = true
		area.input_event.connect(_on_object_input.bind(oid))
		var shape := RectangleShape2D.new()
		shape.size = Vector2(tex.get_width(), tex.get_height())
		var cs := CollisionShape2D.new()
		cs.shape = shape
		area.add_child(cs)
		s = Sprite2D.new()
		s.centered = true
		area.add_child(s)
		area.z_index = 2
		prop_root.add_child(area)
		object_sprites[oid] = area
	s.texture = tex
	s.position = pos
	s.modulate = Color(1, 1, 1, 0.5) if int(row.get("mature_at", 0)) > 0 else Color(1, 1, 1, 1)

func _on_object_input(_vp: Node, event: InputEvent, _shape: int, oid: int) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		emit_signal("node_clicked", oid)
		get_viewport().set_input_as_handled()

static func tile_id_of(x: int, y: int) -> int:
	var ux: int = x & 0xFFFFFFFF
	var uy: int = y & 0xFFFFFFFF
	return (ux << 32) | uy

static func parse_big_id(v: Variant) -> int:
	if typeof(v) == TYPE_STRING:
		var s := String(v).strip_edges()
		var n := 0
		for i in range(s.length()):
			n = n * 10 + (s.unicode_at(i) - 48)
		return n & 0x7FFFFFFFFFFFFFFF if n < (1 << 63) else n - (1 << 64)
	return int(v)

static func tile_from_id(id_v: Variant) -> Vector2i:
	var n := parse_big_id(id_v)
	var ux: int = (n >> 32) & 0xFFFFFFFF
	var uy: int = n & 0xFFFFFFFF
	return Vector2i(_to_i32(ux), _to_i32(uy))

static func _to_i32(u: int) -> int:
	return u - (1 << 32) if u >= (1 << 31) else u

static func tile_center(x: int, y: int) -> Vector2:
	return Vector2(x * TILE + TILE * 0.5, y * TILE + TILE * 0.5)

static func world_to_tile(wx: float, wy: float) -> Vector2i:
	return Vector2i(int(floor(wx / TILE)), int(floor(wy / TILE)))

func _terrain_entry(terrain: String) -> Array:
	return FLOOR_BY_TERRAIN.get(terrain, [["floor_grass", 1.0, 1.0, 1.0]])

static func slot_hash(sx: int, sy: int, salt: int) -> int:
	var x: int = _u32(sx * 0x9E3779B9 ^ _u32(sy * 0x85EBCA6B) ^ _u32(salt * 0xC2B2AE35))
	x ^= x >> 13
	x = _u32(x * 0x27D4EB2F)
	x ^= x >> 16
	return _u32(x)

static func _u32(v: int) -> int:
	return v & 0xFFFFFFFF

const H2_A := -7046029254386353131
const H2_B := -4658895280553007687
const H2_C := -4417276706812531889
const H2_D := 3178200401146765159
const H2_E := 2988751028626871781

static func _hash2(ix: int, iy: int, seed: int) -> int:
	var h: int = ix * H2_A + iy * H2_B + seed * H2_C
	h = h + (h >> 15)
	h ^= h * H2_D
	h = h + (h >> 12)
	h ^= h * H2_E
	h = h + (h >> 15)
	return h

static func _fade(t: float) -> float:
	return t * t * t * (t * (t * 6.0 - 15.0) + 10.0)

static func _grad(ix: int, iy: int, seed: int) -> Vector2:
	var h := _hash2(ix, iy, seed)
	var angle := float(h & 0xFFFF) / 65535.0 * TAU
	return Vector2(cos(angle), sin(angle))

static func _perlin2(x: float, y: float, seed: int) -> float:
	var x0 := floorf(x)
	var y0 := floorf(y)
	var x1 := x0 + 1.0
	var y1 := y0 + 1.0
	var sx := _fade(x - x0)
	var sy := _fade(y - y0)
	var n00 := _grad(int(x0), int(y0), seed).dot(Vector2(x - x0, y - y0))
	var n10 := _grad(int(x1), int(y0), seed).dot(Vector2(x - x1, y - y0))
	var n01 := _grad(int(x0), int(y1), seed).dot(Vector2(x - x0, y - y1))
	var n11 := _grad(int(x1), int(y1), seed).dot(Vector2(x - x1, y - y1))
	var a := lerpf(n00, n10, sx)
	var b := lerpf(n01, n11, sx)
	return lerpf(a, b, sy)

static func _fbm(x: float, y: float, seed: int, octaves: int) -> float:
	var amp := 0.5
	var freq := 1.0
	var sum := 0.0
	var norm := 0.0
	for o in range(octaves):
		sum += amp * _perlin2(x * freq, y * freq, seed + o * 1013)
		norm += amp
		amp *= 0.5
		freq *= 2.0
	return sum / norm if norm != 0.0 else 0.0

const DETAIL_SEED := 0x5F3B8C1DA9E72046

static func floor_detail(wx: float, wy: float, terrain: String, n_variants: int) -> Array:
	if n_variants <= 1:
		return [0, 1.0, 1.0, 1.0]
	var v := clamped_variant(wx, wy, n_variants, 0x11)
	var tr := _fbm(wx * 0.061, wy * 0.061, DETAIL_SEED + 0xA1, 2) * 0.06
	var tg := _fbm(wx * 0.061 + 13.1, wy * 0.061 - 7.7, DETAIL_SEED + 0xB2, 2) * 0.06
	var tb := _fbm(wx * 0.061 - 5.3, wy * 0.061 + 19.4, DETAIL_SEED + 0xC3, 2) * 0.06
	var r := 1.0 + tr
	var g := 1.0 + tg
	var b := 1.0 + tb
	var p := _fbm(wx * 0.012, wy * 0.012, DETAIL_SEED + 0xD4, 2)
	match terrain:
		"Grass":
			if p > 0.55:
				g *= 1.08; r *= 0.96
			elif p < -0.55:
				r *= 1.14; g *= 0.95; b *= 0.8
		"Forest":
			if p > 0.5:
				g *= 1.08; r *= 0.96
		"Desert":
			if p > 0.45:
				r *= 0.9; g *= 0.9; b *= 0.96
	return [v, r, g, b]

static func clamped_variant(x: float, y: float, n: int, salt: int) -> int:
	if n <= 1:
		return 0
	var v := _fbm(x * 0.038, y * 0.038, DETAIL_SEED + salt, 3) * 0.5 + 0.5
	return clampi(int(v * float(n)), 0, n - 1)

func _ensure_tile_sprite(hex_id: Variant) -> void:
	if not is_ready():
		return
	if rendered_tiles.has(hex_id):
		return
	var row: Dictionary = tiles.get(hex_id, {})
	if row.is_empty():
		return
	var q: int = int(row.get("hex_q", 0))
	var r: int = int(row.get("hex_r", 0))
	var terrain: String = str(row.get("terrain", "Grass"))
	var center := tile_center(q, r)

	var variants: Array = FLOOR_BY_TERRAIN.get(terrain, [["floor_grass", 1.0, 1.0, 1.0]])
	var detail: Array = floor_detail(center.x, center.y, terrain, variants.size())
	var vi: int = int(detail[0])
	var v_entry: Array = variants[vi]
	var key: String = str(v_entry[0])
	var tex: Texture2D = slicer.get_item(key)
	if tex == null:
		return

	var s := Sprite2D.new()
	s.texture = tex
	s.position = center
	s.centered = false
	s.position -= Vector2(8.0, 8.0)
	var base := Color(float(v_entry[1]), float(v_entry[2]), float(v_entry[3]))
	var micro := Color(float(detail[1]), float(detail[2]), float(detail[3]))
	var col := base * micro
	if row.get("is_polluted", false) == true:
		col = Color(0.62, 0.72, 0.45)
	if terrain == "Water":
		col = Color(0.75, 0.85, 1.0)
	s.modulate = col
	floor_root.add_child(s)
	rendered_tiles[hex_id] = s

	var set: Array = DECO_BY_TERRAIN.get(terrain, [])
	if set.is_empty():
		return
	var h: int = slot_hash(q, r, 0xDEC0DE0)
	if h % 6 == 0:
		var d: Array = set[(h >> 8) % set.size()]
		var gkey: String = str(d[0])
		var gtext: Texture2D = slicer.get_item(gkey)
		if gtext != null:
			var g := Sprite2D.new()
			g.texture = gtext
			var jx := float((h >> 13) % 9) / 9.0 - 0.4
			var jy := float((h >> 17) % 9) / 9.0 - 0.4
			var scale := TILE * 0.93
			var height: float = float(d[1]) * scale
			var dw: float
			var dh: float
			var dc: Color
			if d.size() >= 7:
				dw = height * (float(d[2]) / float(d[3]))
				dh = height
				dc = Color(float(d[4]), float(d[5]), float(d[6]))
			else:
				dw = height
				dh = height
				dc = Color(1, 1, 1)
			g.scale = Vector2(dw / maxf(1.0, gtext.get_width()), dh / maxf(1.0, gtext.get_height()))
			g.position = center + Vector2(jx * scale, jy * scale + scale * 0.2)
			g.position.y -= dh * 0.5
			g.z_index = 2
			g.z_as_relative = false
			g.modulate = dc
			prop_root.add_child(g)

func set_world_scale(factor: float) -> void:
	scale = Vector2(factor, factor)
