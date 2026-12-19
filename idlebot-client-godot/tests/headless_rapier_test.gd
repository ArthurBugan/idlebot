extends SceneTree

var fails := 0

func _initialize() -> void:
	print("== rapier2d headless smoke ==")
	var rb := RigidBody2D.new()
	rb.gravity_scale = 0.0
	var cs := CollisionShape2D.new()
	var shape := CircleShape2D.new()
	shape.radius = 4.0
	cs.shape = shape
	rb.add_child(cs)
	root.add_child(rb)
	rb.position = Vector2(0, 0)
	rb.linear_velocity = Vector2(20, 0)
	var start_x := rb.position.x
	for i in range(12):
		await process_frame
	var moved := rb.position.x > start_x + 0.01
	if not moved:
		print("FAIL rigid body did not move under Rapier (start=", start_x, " end=", rb.position.x, ")")
		fails += 1
	else:
		print("rigid body impulse moved body to x=", rb.position.x)
	print("== PASS ==" if fails == 0 else "== FAIL (%d) ==" % fails)
	quit(0 if fails == 0 else 1)
