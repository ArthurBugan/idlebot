extends RefCounted

const ATLAS := preload("res://scripts/atlas.gd")

var items: Dictionary = {}

func load_crop(key: String, path: String, x: int, y: int, w: int, h: int) -> bool:
	if items.has(key):
		return true
	var tex: Texture2D = load("res://assets/" + path)
	if tex == null:
		push_warning("slice: missing sheet " + path)
		return false
	var at := AtlasTexture.new()
	at.atlas = tex
	at.region = Rect2(x, y, w, h)
	items[key] = at
	return true

func load_all() -> void:
	var misses: Array[String] = []
	for entry in ATLAS.SLICES:
		var key: String = entry[0]
		var path: String = entry[1]
		var x: int = entry[2]
		var y: int = entry[3]
		var w: int = entry[4]
		var h: int = entry[5]
		if not load_crop(key, path, x, y, w, h):
			misses.append(key + " <- " + path)
	if misses.size() > 0:
		push_warning("slice: %d missing crops: %s" % [misses.size(), ", ".join(misses)])

func get_item(key: String) -> Texture2D:
	return items.get(key)

func has_item(key: String) -> bool:
	return items.has(key)
