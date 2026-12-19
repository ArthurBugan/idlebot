extends CanvasLayer

signal submit(name: String)
signal cancelled()

const MAX_NAME := 20
const SETTINGS_PATH := "user://settings.cfg"

var name_edit: LineEdit = null
var login_button: Button = null
var status_label: Label = null
var root: Control = null

var connected_state := false
var identity := ""
var pending_name := ""

func _ready() -> void:
	layer = 30
	_build()

func _build() -> void:
	root = Control.new()
	root.name = "LoginRoot"
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(root)

	var bg := ColorRect.new()
	bg.color = Color(0.02, 0.04, 0.07, 0.92)
	bg.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.add_child(bg)

	var panel := PanelContainer.new()
	panel.name = "LoginPanel"
	var vb := VBoxContainer.new()
	vb.add_theme_constant_override("separation", 14)
	panel.add_child(vb)
	var bg_style := StyleBoxFlat.new()
	bg_style.bg_color = Color(0.05, 0.08, 0.15, 0.97)
	bg_style.border_color = Color(0.22, 0.5, 0.32, 0.95)
	bg_style.set_border_width_all(2)
	bg_style.set_content_margin_all(40)
	bg_style.content_margin_left = 56
	bg_style.content_margin_right = 56
	panel.add_theme_stylebox_override("panel", bg_style)
	panel.set_anchors_preset(Control.PRESET_CENTER)
	panel.position = Vector2(-160, -170)
	root.add_child(panel)

	var title := Label.new()
	title.text = "IdleBot"
	title.add_theme_font_size_override("font_size", 36)
	title.add_theme_color_override("font_color", Color(0.45, 0.9, 0.55))
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	vb.add_child(title)

	var subtitle := Label.new()
	subtitle.text = "claim your plot — enter a name"
	subtitle.add_theme_font_size_override("font_size", 14)
	subtitle.add_theme_color_override("font_color", Color(0.7, 0.78, 0.7, 0.9))
	subtitle.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	vb.add_child(subtitle)

	name_edit = LineEdit.new()
	name_edit.placeholder_text = "your name_"
	name_edit.max_length = MAX_NAME
	name_edit.custom_minimum_size.x = 280.0
	name_edit.add_theme_font_size_override("font_size", 18)
	var field_style := StyleBoxFlat.new()
	field_style.bg_color = Color(0.02, 0.04, 0.06)
	field_style.border_color = Color(0.35, 0.4, 0.35, 0.9)
	field_style.set_border_width_all(1)
	field_style.set_content_margin_all(10)
	field_style.content_margin_left = 16
	field_style.content_margin_right = 16
	name_edit.add_theme_stylebox_override("normal", field_style)
	name_edit.add_theme_stylebox_override("focus", field_style)
	name_edit.text_submitted.connect(_on_submit_text)
	name_edit.text_changed.connect(_on_text_changed)
	vb.add_child(name_edit)

	login_button = Button.new()
	login_button.text = "Enter World"
	login_button.custom_minimum_size = Vector2(240.0, 46.0)
	login_button.add_theme_font_size_override("font_size", 18)
	var btn_style := StyleBoxFlat.new()
	btn_style.bg_color = Color(0.16, 0.45, 0.24)
	btn_style.set_corner_radius_all(4)
	login_button.add_theme_stylebox_override("normal", btn_style)
	login_button.add_theme_stylebox_override("hover", btn_style)
	login_button.pressed.connect(_on_submit)
	vb.add_child(login_button)

	status_label = Label.new()
	status_label.text = "connecting…"
	status_label.add_theme_font_size_override("font_size", 13)
	status_label.add_theme_color_override("font_color", Color(0.65, 0.7, 0.65, 0.9))
	status_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	vb.add_child(status_label)

	name_edit.call_deferred("grab_focus")

func load_last_username() -> String:
	var cfg := ConfigFile.new()
	if cfg.load(SETTINGS_PATH) == OK:
		return str(cfg.get_value("login", "last_username", ""))
	return ""

func save_last_username(name: String) -> void:
	var path := SETTINGS_PATH
	var cfg := ConfigFile.new()
	cfg.load(path)
	cfg.set_value("login", "last_username", name)
	cfg.save(path)

func _enter_tree() -> void:
	await get_tree().process_frame
	var last := load_last_username()
	if last != "" and name_edit != null:
		name_edit.text = last

func _unhandled_input(event: InputEvent) -> void:
	if visible_on_layer() and event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_ESCAPE:
			name_edit.text = ""
			name_edit.grab_focus()
			get_viewport().set_input_as_handled()

func visible_on_layer() -> bool:
	return identity == ""

func _on_text_changed(new_text: String) -> void:
	var out := ""
	for ch in new_text:
		var c := ch.to_lower()
		if (ch[0].is_valid_identifier() or ch == "_") and out.length() < MAX_NAME:
			out += ch
	if out != new_text:
		var caret := name_edit.caret_column
		name_edit.text = out
		name_edit.caret_column = mini(caret, out.length())

func _on_submit_text(text: String) -> void:
	_on_submit_with(text)

func _on_submit() -> void:
	_on_submit_with(name_edit.text)

func _on_submit_with(text: String) -> void:
	if visible_on_layer():
		var cleaned: String = text.strip_edges()
		if cleaned == "":
			status_label.text = "enter a name first"
			return
		pending_name = cleaned
		emit_signal("submit", cleaned)
