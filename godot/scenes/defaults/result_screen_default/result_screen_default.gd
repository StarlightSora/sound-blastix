extends ResultScreen

var star_difficulty: float = 0.0
var ultimate_chain: int = 0
var max_chain: int = 0
var worst_hit_diff: float = 0.0


func then_boot() -> void:
	star_difficulty = JudgementProvider.get_star_difficulty_from_kson_difficulty(
		chart_data.header.difficulty_rating
	)
	draw_graph()
	populate_hit_breakdown()
	populate_end_stats()
	populate_jacket_side()


func float_sec_to_min_and_sec(float_sec: float) -> Array[float]:
	var min_ := floorf(float_sec / 60.0)
	var sec := fmod(float_sec, 60.0)
	return [min_, sec]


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
				line.add_point(Vector2(0.0, (0.5 + ofs * i) * graph_bg_size.y))
				line.add_point(Vector2(graph_bg_size.x, (0.5 + ofs * i) * graph_bg_size.y))
				var diff_label_clo: Label = diff_label_base.duplicate()
				diff_label_clo.text = ("+" if timing_window * i > 0.0 else "-") + str(
					abs(timing_window as int)
				) + "ms"
				diff_label_clo.modulate = entry_data.frontend_color
				diff_label_clo.visible = true
				diff_label_clo.vertical_alignment = (
					VERTICAL_ALIGNMENT_BOTTOM if i > 0 else VERTICAL_ALIGNMENT_TOP
				)
				legends_inst.add_child(diff_label_clo)
				diff_label_clo.position = Vector2(
					legends_size.x - diff_label_base.size.x,
					legends_size.y * (0.5 + ofs * i) - (diff_label_base.size.y if i > 0 else 0.0),
				)
	var hit_template: Panel = $MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGraph/HitTemplate
	var total_valid_hits: int = 0
	var buckets: Array[int] = []
	const BUCKET_LENGTH = 96
	buckets.resize(BUCKET_LENGTH)
	for entry in notes_hit_history:
		var hit_grade_id := judgement_provider._diff_ms_to_hit_grade(entry.diff)
		var hit_grade_data := grade_data[hit_grade_id]
		var hit_clo: Panel = hit_template.duplicate()
		hit_clo.visible = true
		hit_clo.modulate = Color(hit_grade_data.frontend_color, 1.0 / 3.0)
		hit_nodes_inst.add_child(hit_clo)
		hit_clo.position = Vector2(
			hit_nodes_size.x * clampf(entry.orig_time / chart_data.header.duration_s, 0.0, 1.0),
			hit_nodes_size.y * clampf(0.5 + entry.diff / auto_miss_ms / 2.0, 0.0, 1.0),
		) - hit_template.size / 2.0
		var dhit_ratio: float = clampf(entry.diff / auto_miss_ms / 2.0 + 0.5, 0.0, 1.0)
		if dhit_ratio != 0 and dhit_ratio != 1:
			buckets[(dhit_ratio * BUCKET_LENGTH) as int] += 1
			total_valid_hits += 1
	var dhit_line := Line2D.new()
	dhit_line.width = 1
	dhit_line.modulate = Color(1.0, 1.0, 0.5)
	#dhit_line.joint_mode = Line2D.LINE_JOINT_ROUND
	legends_inst.add_child(dhit_line)
	dhit_line.add_point(Vector2(0.0, 0.0))
	for i in range(BUCKET_LENGTH):
		var entry := buckets[i]
		dhit_line.add_point(
			Vector2(
				pow((entry as float) / (total_valid_hits as float), 0.5) * legends_size.x,
				((i as float) + 0.5) / ((BUCKET_LENGTH + 1) as float) * legends_size.y,
			),
		)
	dhit_line.add_point(Vector2(0.0, legends_size.y))


func populate_hit_breakdown() -> void:
	var entry_template: Control = $MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGradesBreakdown/GradeEntryTemplate
	var grid_container: GridContainer = $MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGradesBreakdown/GridContainer
	for entry in grid_container.get_children():
		entry.queue_free()
	var grade_assocs: Dictionary[StringName, Label] = { }
	var grade_windows: Array[Array] = judgement_provider._get_hit_grade_timing_windows()
	var grade_data := judgement_provider._get_all_hit_grade_data()
	var hit_grades_acu: Dictionary[StringName, int] = { }
	for entry in grade_windows:
		match entry[1]:
			&"F":
				continue
			_:
				var cloned: Control = entry_template.duplicate()
				cloned.visible = true
				grid_container.add_child(cloned)
				cloned.get_node(^"Key/KText").text = grade_data[entry[1]].frontend_ident
				cloned.get_node(^"Key/KText").modulate = grade_data[entry[1]].frontend_color
				grade_assocs.set(entry[1], cloned.get_node(^"Value/VText"))
				hit_grades_acu.set(entry[1], 0)
	var current_chain := 0
	for entry in notes_hit_history:
		var hit_grade_id := judgement_provider._diff_ms_to_hit_grade(entry.diff)
		var hit_grade_data := grade_data[hit_grade_id]
		if hit_grade_data.should_keep_chain:
			current_chain += 1
		else:
			current_chain = 0
		ultimate_chain += 1
		if current_chain > max_chain:
			max_chain = current_chain
		if abs(entry.diff) > worst_hit_diff:
			worst_hit_diff = abs(entry.diff)
		if hit_grade_id == &"F":
			hit_grade_id = &"E"
		hit_grades_acu[hit_grade_id] += 1
	for entry in hit_grades_acu:
		grade_assocs[entry].text = "%04d" % hit_grades_acu[entry]


## Run after populate_hit_breakdown
func populate_end_stats() -> void:
	var score_data := judgement_provider._calculate_score_data(notes_hit_history)
	var clear_message: String = "WIP"
	if gauge_info[&"is_force_quitting"]:
		clear_message = "Fail"
	else:
		if not gauge_info[&"using_backup_gauge"]:
			if gauge_info[&"primary_clear_gauge_progress"] >= cfg_modifiers[&"clear_gauge_cfg"][
				&"pass_threshold_percent"
			]:
				clear_message = "Clear"
			else:
				clear_message = "Fail"
		else:
			if gauge_info[&"backup_clear_gauge_progress"] >= cfg_modifiers[&"backup_gauge_cfg"][
				&"pass_threshold_percent"
			]:
				clear_message = "Clear"
			else:
				clear_message = "Fail"
	if not gauge_info[&"using_backup_gauge"]:
		clear_message += " (" + cfg_modifiers[&"clear_gauge_cfg"][&"display_name"] + ")"
	else:
		clear_message += " (" + cfg_modifiers[&"backup_gauge_cfg"][&"display_name"] + ")"
	# WIP
	$MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/EndStats/GridContainer/PlayerName/Value/VText.text = "Anonymous"
	$MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/EndStats/GridContainer/ClearStatus/Value/VText.text = clear_message
	var worst_grade_data_col: Color = judgement_provider \
			._get_data_of_hit_grade(judgement_provider._diff_ms_to_hit_grade(worst_hit_diff)) \
			.frontend_color
	$MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/EndStats/GridContainer/MaxChain/Value/VText.text \
			= ("%04d" % max_chain) + (
		(" ([color=%s][b]UC[/b][/color])") % [worst_grade_data_col.to_html(false)]
		if ultimate_chain == max_chain
		else ""
	)
	$MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/EndStats/GridContainer/BForce/Value/VText.text \
			= "%.3f" % judgement_provider._get_bforce_from_star_difficulty_and_accuracy(
		star_difficulty,
		score_data[0],
	)
	@warning_ignore("integer_division")
	$MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/ScorePanel/ScoreCounter.text \
			= "[code]%03d[font_size=38],[color=eeaaff]%03d[/color],[color=eeaaff]%03d[/color][/font_size][/code]" % [
		floorf(score_data[0] * 100.0) as int,
		(floorf(score_data[0] * 100.0 * 1_000_000.0) as int % 1_000_000) / 1_000,
		(floorf(score_data[0] * 100.0 * 1_000_000.0) as int % 1_000),
	]
	var acc_grade_data := judgement_provider._get_accuracy_grade_entry_from_accuracy(
		score_data[0] * 100.0
	)
	$MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/ScorePanel/GradeText.text = acc_grade_data.letter_grade
	$MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/ScorePanel/GradeText.modulate = acc_grade_data.frontend_color

	var duration_min_sec := float_sec_to_min_and_sec(chart_data.header.duration_s)
	$MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGraph/VBoxContainer/FooterBox/DurationT/Value/VText.text \
			= "%01d:%02d" % duration_min_sec
	$MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGraph/VBoxContainer/FooterBox/AvgHit/Value/VText.text \
			= ("+" if score_data[1] > 0.0 else "-") + str(roundf(absf(score_data[1])) as int) + "ms"
	$MainUi/MarginContainer/InnerControl/HBoxContainer/ScoreInfoPanel/VBoxContainer/HitGraph/VBoxContainer/FooterBox/StDevHit/Value/VText.text \
			= str(roundf(score_data[2]) as int) + "ms"


func populate_jacket_side() -> void:
	var min_bpm: float = INF
	var max_bpm: float = 0.0
	for entry in chart_data.footer.var_bpm:
		var local_bpm := entry.bpm
		if local_bpm < min_bpm:
			min_bpm = local_bpm
		if local_bpm > max_bpm:
			max_bpm = local_bpm
	$MainUi/MarginContainer/InnerControl/HBoxContainer/JacketPanel/DifficultyPanel/DifficultyText.text \
			= "[b]%.2f[/b] [img=22]uid://dkiv6vagb02ls[/img]" % star_difficulty
	$MainUi/MarginContainer/InnerControl/HBoxContainer/JacketPanel/DifficultyPanel/DifficultyText.modulate \
			= judgement_provider._get_star_difficulty_color(star_difficulty)
	$MainUi/MarginContainer/InnerControl/HBoxContainer/JacketPanel/SongNamePanel/SongNameText.text \
			= "[color=ffaaff][b]%s[/b][/color]" % chart_data.header.audio_title_original # TODO: use _locale
	$MainUi/MarginContainer/InnerControl/HBoxContainer/JacketPanel/SongArtistPanel/SongArtistText.text \
			= "[color=ffaaff][b]Artist[/b][/color] %s" % chart_data.header.audio_artist
	$MainUi/MarginContainer/InnerControl/HBoxContainer/JacketPanel/ChartAuthorPanel/ChartAuthorText.text \
			= "[color=ffaaff][b]Effected By[/b][/color] %s" % chart_data.header.effect_author
	$MainUi/MarginContainer/InnerControl/HBoxContainer/JacketPanel/SongBpmPanel/SongBpmText.text \
			= "[color=ffaaff][b]BPM[/b][/color] %s" % \
			(
				str(min_bpm as int)
				if min_bpm == max_bpm
				else (str(min_bpm as int) + "~" + str(max_bpm as int))
			)
	var jacket_filename := chart_data.header.jacket_path
	var jacket_pth := chart_pth.get_base_dir().path_join(jacket_filename)
	if FileAccess.file_exists(jacket_pth):
		var image_jacket := Image.load_from_file(jacket_pth)
		var img_tex := ImageTexture.create_from_image(image_jacket)
		$MainUi/MarginContainer/InnerControl/HBoxContainer/JacketPanel/JacketIcon/Panel/TextureRect.texture = img_tex
	else:
		$MainUi/MarginContainer/InnerControl/HBoxContainer/JacketPanel/JacketIcon/Panel/TextureRect.texture = PlaceholderTexture2D.new()


func _ready() -> void:
	call_deferred("then_boot")


func _unhandled_key_input(event: InputEvent) -> void:
	if event is InputEventKey:
		if event.is_action_pressed(&"menu_ok"):
			var song_select_pck: PackedScene = load("uid://ett45cprl75m")
			var song_select_node: SongSelect = song_select_pck.instantiate()
			song_select_node.inject_data(judgement_provider)
			get_tree().change_scene_to_node(song_select_node)
