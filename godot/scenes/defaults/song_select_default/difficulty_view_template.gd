extends MarginContainer

var difficulty_grid: GridContainer
var difficulty_select_button_template: PackedScene = load("uid://bhr4rq64etqhq")
var tween: Tween


func reinit(with_difficulties: Array[Dictionary], no_animate: bool) -> Array[Button]:
	difficulty_grid = $MainHolder/Inner/DifficultyGrid
	for child in difficulty_grid.get_children():
		child.queue_free()
	var new_buttons: Array[Button] = []
	for entry in with_difficulties:
		var but: Button = difficulty_select_button_template.instantiate()
		but.set_inner_text(entry[&"text"])
		but.modulate = Color(3.0, 3.0, 3.0) * entry[&"color"]
		new_buttons.push_back(but)
		difficulty_grid.add_child(but)
	if tween:
		tween.kill()
	if no_animate:
		$MainHolder.offset_transform_position = Vector2(0.0, 0.0)
	else:
		$MainHolder.offset_transform_position = Vector2(35.0, 0.0)
		tween = create_tween().bind_node(self).set_trans(Tween.TRANS_CIRC).set_ease(Tween.EASE_OUT)
		tween.tween_property($MainHolder, ^"offset_transform_position", Vector2(0.0, 0.0), 0.25)
	return new_buttons
