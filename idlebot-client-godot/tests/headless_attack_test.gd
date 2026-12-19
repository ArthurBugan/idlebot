extends SceneTree

const Skins := preload("res://scripts/skins.gd")
const Marker := preload("res://scripts/player_marker.gd")
var GameClient = null

func weapon_anim_of_id(weapon_id: int) -> String:
	return GameClient.weapon_anim_of_id(weapon_id)

func _init() -> void:
	print("== godot attack headless test ==")
	GameClient = load("res://scripts/game_client.gd")
	var fails := 0
	var skins: RefCounted = Skins.new()
	skins.load_all()

	for ch in Skins.CHARACTERS:
		var set: Variant = sheets_of(skins, ch)
		if set == null:
			print("FAIL no sheets for ", ch); fails += 1; continue
		for sheet_key in Skins.ATTACK_SHEETS:
			var seqs: Array = set.get(sheet_key, [])
			if seqs.size() != 8:
				print("FAIL ", ch, " ", sheet_key, " dirs=", seqs.size()); fails += 1; continue
			var expect: int = Skins.ATTACK_SHEETS[sheet_key]
			var ok := true
			for dir in range(8):
				if seqs[dir].size() != expect:
					ok = false
			if not ok:
				print("FAIL ", ch, " ", sheet_key, " frame count != ", expect); fails += 1

	var cases := [[0, "Throwing_items"], [1, "Sword"], [11, "Axe"],
		[21, "Pickaxe"], [31, "Hoe"], [41, "Shovel"], [51, "Sickle"],
		[61, "Bow_and_Arrow"], [63, "Bow_and_Arrow"], [70, "Bow_and_Arrow"]]
	for c in cases:
		var got: String = weapon_anim_of_id(int(c[0]))
		if got != str(c[1]):
			print("FAIL weapon id ", c[0], " -> ", got, " expect ", c[1]); fails += 1

	var marker := Marker.new()
	root.add_child(marker)
	marker.setup(skins, "attack-test", {"identity": "attack-test",
		"position_x": 0.0, "position_y": 0.0, "avatar": "Cube"}, true)
	marker.start_attack("Sword")
	if marker.attack_anim != "Sword":
		print("FAIL start_attack did not arm"); fails += 1
	for i in range(40):
		marker._process(0.05)
	if marker.attack_anim != "":
		print("FAIL attack clip did not clear"); fails += 1
	if marker.body.texture == null:
		print("FAIL body texture missing after clip"); fails += 1
	marker.queue_free()

	if fails == 0:
		print("== PASS ==")
	else:
		print("== FAIL (", fails, ") ==")
	quit(0 if fails == 0 else 1)

func sheets_of(skins: RefCounted, ch: String) -> Variant:
	var set: Variant = skins.sheets.get(ch)
	if set is Dictionary:
		return set["attack"]
	return null
