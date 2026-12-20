extends ResultScreen

func then_boot() -> void:
	draw_graph()

func draw_graph() -> void:
	var hit_nodes_inst: Control = $MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGraph/VBoxContainer/MainBox/HBoxContainer/HitNodes
	var hit_nodes_size: Vector2 = hit_nodes_inst.size
	var legends_inst: Control = $MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGraph/VBoxContainer/MainBox/HBoxContainer/Legends
	var legends_size: Vector2 = legends_inst.size
	var graph_bg_inst: Control = $MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGraph/VBoxContainer/MainBox/GraphBg
	var graph_bg_size: Vector2 = graph_bg_inst.size
	var grade_windows: Array[Array] = judgement_provider._get_hit_grade_timing_windows()
	var grade_data := judgement_provider._get_all_hit_grade_data()
	var auto_miss_ms := judgement_provider._get_timing_for_auto_miss_ms()
	
	var center_line := Line2D.new()
	center_line.modulate = Color(1.0, 1.0, 1.0, 0.75)
	center_line.width = 1.0
	graph_bg_inst.add_child(center_line)
	center_line.add_point(Vector2(0.0, 0.5 * graph_bg_size.y))
	center_line.add_point(Vector2(graph_bg_size.x, 0.5 * graph_bg_size.y))
	var split_line := Line2D.new()
	split_line.modulate = Color(1.0, 1.0, 1.0, 0.75)
	split_line.width = 1.0
	graph_bg_inst.add_child(split_line)
	split_line.add_point(Vector2(hit_nodes_size.x, 0.0))
	split_line.add_point(Vector2(hit_nodes_size.x, hit_nodes_size.y))
	var diff_label_base: Label = $MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGraph/VBoxContainer/MainBox/HBoxContainer/Legends/DiffLabel
	for entry in grade_windows:
		var timing_grade: StringName = entry[1]
		var timing_window: float = entry[0]
		if timing_window <= auto_miss_ms:
			var entry_data: Dictionary = grade_data.get(timing_grade)
			var ofs := timing_window / auto_miss_ms / 2.0
			for i: int in range(-1, 2, 2):
				var line := Line2D.new()
				line.modulate = Color(entry_data.frontend_color, 0.5)
				line.width = 1.0
				graph_bg_inst.add_child(line)
				line.add_point(Vector2(0.0, (0.5 + ofs*i) * graph_bg_size.y))
				line.add_point(Vector2(graph_bg_size.x, (0.5 + ofs*i) * graph_bg_size.y))
				var diff_label_clo: Label = diff_label_base.duplicate()
				diff_label_clo.text = ("+" if timing_window*i > 0.0 else "-") + str(abs(timing_window as int)) + "ms"
				diff_label_clo.modulate = entry_data.frontend_color
				diff_label_clo.visible = true
				diff_label_clo.vertical_alignment = (VERTICAL_ALIGNMENT_BOTTOM if i > 0 else VERTICAL_ALIGNMENT_TOP)
				legends_inst.add_child(diff_label_clo)
				diff_label_clo.position = Vector2(
					legends_size.x - diff_label_base.size.x,
					legends_size.y * (0.5 + ofs*i) - (diff_label_base.size.y if i > 0 else 0.0)
				)
	var hit_template: Panel = $MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGraph/HitTemplate
	for entry in notes_hit_history:
		var hit_grade_id := judgement_provider._diff_ms_to_hit_grade(entry.diff)
		var hit_grade_data := grade_data[hit_grade_id]
		var hit_clo: Panel = hit_template.duplicate()
		hit_clo.visible = true
		hit_clo.modulate = Color(hit_grade_data.frontend_color, 0.5)
		hit_nodes_inst.add_child(hit_clo)
		hit_clo.position = Vector2(
			hit_nodes_size.x * clamp(entry.orig_time / chart_data.header.duration_s, 0.0, 1.0),
			hit_nodes_size.y * clamp(0.5 + entry.diff / auto_miss_ms / 2.0, 0.0, 1.0)
		) - hit_template.size / 2.0

## TEST CODE
func _ready() -> void:
#	notes_hit_history = []
#	chart_data = GdChartData.from_cfg_path(GamePathHelper.get_abs_game_directory().path_join("/songs/asdf/EXH.sbc"))
#	judgement_provider = JudgementProvider.new()
#	judgement_provider._write_toml_string(
#		FileAccess.get_file_as_string("res://helpers/defaults/judgement_provider_default.toml")
#	)
	call_deferred("then_boot")
