extends RefCounted

const CHARACTERS := ["Alex", "Josh", "Lyria", "Manu", "Tori"]

const FRAME_W := 32
const FRAME_H := 32
const IDLE_FRAMES := 4
const WALK_FRAMES := 6
const RUN_FRAMES := 8

const ATTACK_SHEETS := {
	"Sword": 10,
	"Bow_and_Arrow": 7,
	"Axe": 6,
	"Sickle": 6,
	"Pickaxe": 6,
	"Hoe": 6,
	"Shovel": 5,
	"Throwing_items": 5,
}
const ATTACK_FRAME_TIME := 0.07

const ROW_DOWN := 0
const ROW_UP := 1
const ROW_SIDE := 2

const DIR_SELECT := [
	[ROW_UP, false],
	[ROW_SIDE, true],
	[ROW_SIDE, true],
	[ROW_DOWN, false],
	[ROW_SIDE, false],
	[ROW_SIDE, false],
	[ROW_UP, false],
	[ROW_UP, false],
]

const WALK_FRAME_TIME := 0.12
const SPRINT_FRAME_TIME := 0.08
const IDLE_FRAME_TIME := 0.6

const SHEET_BASE := "models/Character/Character/Pre-made/"

var sheets: Dictionary = {}

const AVATAR_TO_CHARACTER := {
	"Tetrahedron": "Alex",
	"Cube": "Josh",
	"Sphere": "Lyria",
	"Cylinder": "Manu",
	"Cone": "Tori",
}

static func weapon_anim_of(weapon: String) -> String:
	var w: String = weapon
	if w.begins_with("Fists") or w == "":
		return "Throwing_items"
	for frag in ATTACK_SHEETS:
		if w.contains(frag.replace("_and_Arrow", "")):
			return frag
	return "Sword"

static func character_for_identity(identity: String) -> String:
	var h := 0
	for i in range(identity.length()):
		h = (h * 31 + identity.unicode_at(i)) & 0x7FFFFFFF
	return CHARACTERS[h % CHARACTERS.size()]

static func character_for(snap: Dictionary, my_identity: String = "") -> String:
	var avatar: String = str(snap.get("avatar", ""))
	if AVATAR_TO_CHARACTER.has(avatar):
		return AVATAR_TO_CHARACTER[avatar]
	return character_for_identity(str(snap.get("identity", my_identity)))

static func frame_tex(sheet: Texture2D, col: int, row: int, mirror: bool) -> AtlasTexture:
	var at := AtlasTexture.new()
	at.atlas = sheet
	var x: float = sheet.get_width() - float((col + 1) * FRAME_W) if mirror else float(col * FRAME_W)
	at.region = Rect2(x, float(row * FRAME_H), float(FRAME_W), float(FRAME_H))
	return at

func load_character(name: String) -> bool:
	if sheets.has(name):
		return true
	var idle_path := "res://assets/" + SHEET_BASE + name + "/Idle.png"
	var walk_path := "res://assets/" + SHEET_BASE + name + "/Walk.png"
	var run_path := "res://assets/" + SHEET_BASE + name + "/Run.png"
	var idle: Texture2D = load(idle_path)
	var walk: Texture2D = load(walk_path)
	var run: Texture2D = load(run_path)
	if idle == null or walk == null:
		push_warning("skins: missing sheets for " + name)
		return false

	var idle_frames := []
	for dir in range(8):
		var sel: Array = DIR_SELECT[dir]
		var row: int = sel[0]
		var mirror: bool = sel[1]
		var seq := []
		for f in range(IDLE_FRAMES):
			seq.append(frame_tex(idle, f, row, mirror))
		idle_frames.append(seq)

	var walk_frames := []
	for dir in range(8):
		var sel: Array = DIR_SELECT[dir]
		var row: int = sel[0]
		var mirror: bool = sel[1]
		var seq := []
		for f in range(WALK_FRAMES):
			seq.append(frame_tex(walk, f, row, mirror))
		walk_frames.append(seq)

	var run_frames := []
	for dir in range(8):
		var sel: Array = DIR_SELECT[dir]
		var row: int = sel[0]
		var mirror: bool = sel[1]
		var seq := []
		for f in range(RUN_FRAMES):
			if run != null:
				seq.append(frame_tex(run, f, row, mirror))
			else:
				seq.append(frame_tex(walk, f % WALK_FRAMES, row, mirror))
		run_frames.append(seq)

	var attack_frames := {}
	for sheet_name in ATTACK_SHEETS:
		var tex: Texture2D = load("res://assets/" + SHEET_BASE + name + "/" + sheet_name + ".png")
		if tex == null:
			continue
		var cols: int = ATTACK_SHEETS[sheet_name]
		var frames := []
		for dir in range(8):
			var sel: Array = DIR_SELECT[dir]
			var row: int = sel[0]
			var mirror: bool = sel[1]
			var seq := []
			for f in range(cols):
				seq.append(frame_tex(tex, f, row, mirror))
			frames.append(seq)
		attack_frames[sheet_name] = frames

	sheets[name] = { "idle": idle_frames, "walk": walk_frames, "run": run_frames, "attack": attack_frames }
	return true

func load_all() -> void:
	for name in CHARACTERS:
		var _ok := load_character(name)

func get_frames(name: String, clip: String) -> Array:
	var set: Variant = sheets.get(name)
	if set == null:
		return []
	var s: Dictionary = set
	return s.get(clip, [])

func get_attack_frames(name: String, anim: String) -> Array:
	var set: Variant = sheets.get(name)
	if set is Dictionary:
		var atks: Variant = set["attack"]
		if atks is Dictionary:
			return atks.get(anim, [])
	return []
