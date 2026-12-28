extends Button

var file_folder_name: Label
var star_diff: RichTextLabel
var letter_grade: Label
var anim_tween: Tween


func bootstrap(lit_name: String) -> Button:
	file_folder_name = $MainHolder/HBoxContainer/FileFolderName
	star_diff = $MainHolder/HBoxContainer/StarDiff
	letter_grade = $MainHolder/HBoxContainer/LetterGrade
	file_folder_name.text = ""
	star_diff.text = ""
	letter_grade.text = ""
	self.set_meta(&"lit_name", lit_name)
	self.set_meta(&"display_name", "")
	#self.mouse_entered.connect(pop_open)
	#self.mouse_exited.connect(pop_close)
	return self


func set_display_name(strn: String) -> void:
	file_folder_name.text = strn
	self.set_meta(&"display_name", strn)


func set_star_difficulty_text(sd: float) -> void:
	if sd < 0.0:
		star_diff.text = ""
	else:
		star_diff.text = "[b]%.2f[/b] [img=16]uid://dkiv6vagb02ls[/img]" % sd


func set_star_difficulty_color(col: Color) -> void:
	star_diff.modulate = col


func set_letter_grade(score_ratio: float) -> void:
	if score_ratio < 0.0:
		letter_grade.text = ""
	else:
		push_warning("set_letter_grade TODO")


func pop_open() -> void:
	if anim_tween:
		anim_tween.kill()
	anim_tween = create_tween().bind_node(self).set_trans(Tween.TRANS_CIRC).set_ease(Tween.EASE_OUT)
	anim_tween.tween_property($MainHolder, ^"offset_transform_position", Vector2(0.0, 0.0), 0.25)


func pop_close() -> void:
	if anim_tween:
		anim_tween.kill()
	anim_tween = create_tween().bind_node(self).set_trans(Tween.TRANS_CIRC).set_ease(Tween.EASE_OUT)
	anim_tween.tween_property($MainHolder, ^"offset_transform_position", Vector2(35.0, 0.0), 0.25)
