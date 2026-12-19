extends Node2D

const SKINS := preload("res://scripts/skins.gd")
const WorldFloor := preload("res://scripts/world_floor.gd")

const GROUND_LABEL_LIFT := 26.0

var skins: RefCounted
var identity := ""
var is_me := false
var last_snap := {}
var from := Vector2.ZERO
var to := Vector2.ZERO
var interp_t := 0.0
var walking_speed := 10.0
var _idle_grace := 0.12

var body: Sprite2D
var label: Label
var label_root: Node2D
var vehicle_badge: Sprite2D

var facing_dir := 3
var anim_time := 0.0
var walking := false

var attack_anim := ""
var attack_time := 0.0

var _current_frames: Array = []

func setup(p_skins: RefCounted, p_identity: String, p_snap: Dictionary, p_me: bool) -> void:
	skins = p_skins
	identity = p_identity
	is_me = p_me
	last_snap = p_snap
	from = _snap_pos(p_snap)
	to = from
	position = from

	body = Sprite2D.new()
	add_child(body)

	label_root = Node2D.new()
	add_child(label_root)
	label = Label.new()
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	label.add_theme_font_size_override("font_size", 10)
	label.add_theme_color_override("font_color", Color(1, 1, 1, 0.9) if not is_me else Color(1, 0.85, 0.6))
	label.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.8))
	label.add_theme_constant_override("outline_size", 3)
	label_root.add_child(label)

	update_snapshot(p_snap)

func _snap_pos(snap: Dictionary) -> Vector2:
	return Vector2(float(snap.get("position_x", 0.0)), float(snap.get("position_y", 0.0)))

func set_facing_input(input_dir: Vector2) -> void:
	if input_dir == Vector2.ZERO:
		return
	var angle := input_dir.angle()
	var oct := wrapi(roundi((angle + TAU) / (TAU / 8.0)), 0, 8)
	var dir_map := [5, 4, 3, 2, 1, 0, 7, 6]
	var nd: int = dir_map[oct]
	if nd != facing_dir:
		facing_dir = nd
		anim_time = 0.0
		_update_body_frames()

func update_snapshot(snap: Dictionary) -> void:
	last_snap = snap
	var next := _snap_pos(snap)
	var delta := next - to
	if delta.length_squared() > 0.0001:
		attack_anim = ""
		attack_time = 0.0
		var angle := atan2(delta.y, delta.x)
		var oct := wrapi(roundi((angle + TAU) / (TAU / 8.0)), 0, 8)
		var dir_map := [5, 4, 3, 2, 1, 0, 7, 6]
		facing_dir = dir_map[oct]
		if not walking or facing_dir != dir_map[oct]:
			anim_time = 0.0
			_update_body_frames()
		walking = true
		_idle_grace = 0.12
	elif walking and interp_t >= 1.0:
		walking = false
		_update_body_frames()
	var diff := next - position
	if diff.length() < 0.05:
		to = next if next.distance_to(to) < (to - position).length() else to
	elif diff.length() < 2.5:
		from = position
		to = next
		interp_t = 0.0
	else:
		from = next
		to = next
		position = next
		interp_t = 1.0
		walking = false

	_update_label()

func _update_body_frames() -> void:
	if skins == null:
		return
	var ch: String = SKINS.character_for(last_snap, identity)
	if attack_anim != "":
		var seq_a: Array = skins.get_attack_frames(ch, attack_anim)
		if facing_dir < seq_a.size() and not seq_a[facing_dir].is_empty():
			var clip: Array = seq_a[facing_dir]
			var idx_a := clampi(int(attack_time), 0, clip.size() - 1)
			body.texture = clip[idx_a]
			return
	var clip_key := "idle"
	if walking:
		clip_key = "run" if walking_speed > 12.0 else "walk"
	_current_frames = skins.get_frames(ch, clip_key)
	if _current_frames.is_empty() or facing_dir >= _current_frames.size():
		return
	var seq: Array = _current_frames[facing_dir]
	if seq.is_empty():
		return
	anim_time = fmod(anim_time, float(seq.size()))
	var idx := int(anim_time) % seq.size()
	body.texture = seq[idx]

func start_attack(anim: String) -> void:
	if anim == "":
		anim = "Throwing_items"
	attack_anim = anim
	attack_time = 0.0

func _update_label() -> void:
	var dn: Variant = last_snap.get("display_name")
	var text: String = ""
	if dn != null and str(dn) != "":
		text = str(dn)
	elif last_snap.has("address"):
		text = str(last_snap.get("address", ""))
	else:
		text = identity.substr(0, 8)
	var veh: String = str(last_snap.get("vehicle", "None"))
	var extra := ""
	if veh != "None":
		extra = " • " + veh.replace("_", " ").to_lower()
	label.text = text + extra

func _process(delta: float) -> void:
	var step_len := (to - from).length()
	if step_len > 0.0001:
		interp_t = minf(1.0, interp_t + delta * maxf(8.0, walking_speed / step_len))
	else:
		interp_t = minf(1.0, interp_t + delta * 8.0)
	if walking:
		var k := 1.0 - pow(1.0 - interp_t, 2.0)
		position = from.lerp(to, k)
		if interp_t >= 1.0:
			_idle_grace -= delta
			if _idle_grace <= 0.0:
				walking = false
				position = to
				_update_body_frames()
	else:
		position = to

	if attack_anim != "":
		attack_time += delta / SKINS.ATTACK_FRAME_TIME
		var ch_a: String = SKINS.character_for(last_snap, identity)
		var seq_a: Array = skins.get_attack_frames(ch_a, attack_anim)
		if facing_dir < seq_a.size() and not seq_a[facing_dir].is_empty():
			var clip: Array = seq_a[facing_dir]
			if attack_time >= float(clip.size()):
				attack_anim = ""
				attack_time = 0.0
				_update_body_frames()
			else:
				var idx_a := clampi(int(attack_time), 0, clip.size() - 1)
				body.texture = clip[idx_a]
				label.position = Vector2(-label.size.x * 0.5, -GROUND_LABEL_LIFT)
				return
		else:
			attack_anim = ""
			attack_time = 0.0

	var clip_running := walking and walking_speed > 12.0
	var frame_time: float = SKINS.IDLE_FRAME_TIME if not walking else (SKINS.SPRINT_FRAME_TIME if clip_running else SKINS.WALK_FRAME_TIME)
	anim_time += delta / frame_time
	if _current_frames.is_empty() or facing_dir >= _current_frames.size():
		_update_body_frames()
		return
	var seq: Array = _current_frames[facing_dir]
	if seq.is_empty():
		return
	var idx := int(anim_time) % seq.size()
	var tex: Texture2D = seq[idx]
	if tex != body.texture:
		body.texture = tex

	label.position = Vector2(-label.size.x * 0.5, -GROUND_LABEL_LIFT)

	var veh: String = str(last_snap.get("vehicle", "None"))
	if veh != "None" and vehicle_badge == null:
		vehicle_badge = Sprite2D.new()
		vehicle_badge.texture = _diamond_texture(4)
		vehicle_badge.position = Vector2(0, -GROUND_LABEL_LIFT - 18.0)
		vehicle_badge.modulate = _vehicle_color(veh)
		add_child(vehicle_badge)
	elif veh == "None" and vehicle_badge != null:
		vehicle_badge.queue_free()
		vehicle_badge = null

func _diamond_texture(size: int) -> ImageTexture:
	var img := Image.create(size * 2, size * 2, false, Image.FORMAT_RGBA8)
	img.fill(Color(0, 0, 0, 0))
	for y in range(size * 2):
		for x in range(size * 2):
			if absi(x - size) + absi(y - size) <= size:
				img.set_pixel(x, y, Color(1, 1, 1))
	return ImageTexture.create_from_image(img)

const VEHICLE_COLORS := {
	"Bicycle": Color(0.30, 0.80, 0.40),
	"Scooter": Color(0.95, 0.75, 0.20),
	"Motorcycle": Color(0.90, 0.30, 0.30),
	"Boat": Color(0.30, 0.60, 0.95),
	"Airplane": Color(0.75, 0.60, 0.95),
}

func _vehicle_color(veh: String) -> Color:
	return VEHICLE_COLORS.get(veh, Color(0.7, 0.7, 0.7))
