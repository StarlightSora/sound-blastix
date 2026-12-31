extends GameplayVisual

var playfield_2d: Node2D

var chart_lookahead_ptr: int = 0 ## next note idx to render
var measures_lookahead: int = 0
var alive_notes: Dictionary[GdChartNote, Array] = { }
var chart_pth: String = ""

var simple_note: PackedScene = load("uid://brj6mcx1314de")
var note_trail: PackedScene = load("uid://c1c1tpog7h7w5")
var simple_fx_note: PackedScene = load("uid://bret216m3urji")
var fx_note_trail: PackedScene = load("uid://83q3hpprkhc7")
var slam_note_l: PackedScene = load("uid://h3sttylkxtjd")
var slam_note_r: PackedScene = load("uid://ce3akmgvql4y7")
var slam_indi_l: PackedScene = load("uid://cka5lyusn6xqs")
var slam_indi_r: PackedScene = load("uid://lwaoc1h0semo")
var measure_ind: PackedScene = load("uid://y2a1lnnbuoyi")

var lane_nodes: Dictionary[StringName, Control]
var indi_nodes: Dictionary[StringName, Control]
var hit_feedback_nodes: Dictionary[StringName, Array]
var current_camera: Camera3D
var slam_sfx_player: AudioStreamPlayer
@onready var dbg_time: Label = $DbgInfo/Time

const judgement_px: int = 5700
const bottom_of_playfield_px: int = 6000
const base_scroll_speed_px_per_sec: float = 750.0
const three_d_grid_size_m: Vector2 = Vector2(0.8, 6.0)
const three_d_px_per_m: Vector2 = Vector2(100.0, 100.0)

var notes_hit_history: Array[Dictionary] = []
var chain_num: int = 0
var worst_hit_diff: float = 0.0
var best_chain: int = 0
var current_star_difficulty: float = 0.0
var last_measure_beat: Array[float] = [-1.0, 0.0]

var dbg_acu_dt := 0.0
var dbg_acu_frm := 0


func update_dbg_info() -> void:
	dbg_time.text = "Time: %.3f" % core.play_position \
			+ "\nBeat: %.2f" % core.play_beat \
			+ "\nScroll: %.3f" % core.play_scroll \
			+ "\nFPS: %.0f" % (dbg_acu_frm as float / dbg_acu_dt)


func update_gauge() -> void:
	var clear_gauge: TextureProgressBar = $MainPanel/CenterRightPanel/HBoxContainer/RightSide/ClearGauge
	if core.using_backup_gauge:
		clear_gauge.value = core.backup_clear_gauge_progress
		$MainPanel/CenterRightPanel/HBoxContainer/LeftSide/LabelMargin/LabelContainer/PercentLabel.text = (
			"%.f"
		) % core.backup_clear_gauge_progress + "%"
		$MainPanel/CenterRightPanel/HBoxContainer/LeftSide/LabelMargin/LabelContainer/GaugeName.text = cfg_modifiers[
			&"backup_gauge_cfg"
		][&"display_name"] + " (Backup)"
		$MainPanel/CenterRightPanel/HBoxContainer/RightSide/ClearGauge/ClearGoal.position.y = (
			100.0 - cfg_modifiers[&"backup_gauge_cfg"][&"pass_threshold_percent"]
		) / 100.0 * clear_gauge.size.y
	else:
		$MainPanel/CenterRightPanel/HBoxContainer/RightSide/ClearGauge.value = core.primary_clear_gauge_progress
		$MainPanel/CenterRightPanel/HBoxContainer/LeftSide/LabelMargin/LabelContainer/PercentLabel.text = (
			"%.f"
		) % core.primary_clear_gauge_progress + "%"
		$MainPanel/CenterRightPanel/HBoxContainer/LeftSide/LabelMargin/LabelContainer/GaugeName.text = cfg_modifiers[
			&"clear_gauge_cfg"
		][&"display_name"]
		$MainPanel/CenterRightPanel/HBoxContainer/RightSide/ClearGauge/ClearGoal.position.y = (
			100.0 - cfg_modifiers[&"clear_gauge_cfg"][&"pass_threshold_percent"]
		) / 100.0 * clear_gauge.size.y


func update_song_playback_progress() -> void:
	var cur_m_s := float_sec_to_min_and_sec(core.play_position)
	var tgt_m_s := float_sec_to_min_and_sec(core.current_chart.header.duration_s)
	$MainPanel/TopLeftPanel/VBoxContainer/ChartInfo/HBoxContainer/ChartInfoSub/VBoxContainer/ProgressHolder/ProgressText.text \
			= "%01d:%02d / %01d:%02d" % [cur_m_s[0], cur_m_s[1], tgt_m_s[0], tgt_m_s[1]]
	$MainPanel/TopLeftPanel/VBoxContainer/ChartInfo/HBoxContainer/ChartInfoSub/VBoxContainer/ProgressHolder/ProgressBar.value \
			= 100.0 * core.play_position / core.current_chart.header.duration_s


func update_chain_display() -> void:
	var center_chain_ind: Label = $MainPanel/HitCenterStat/VBoxContainer/ChainInd/ChainLabel
	var center_chain_hea: Label = $MainPanel/HitCenterStat/VBoxContainer/ChainHeader/Label
	if chain_num >= 5:
		center_chain_ind.visible = true
		center_chain_hea.visible = true
		center_chain_ind.text = "%03d" % chain_num
	else:
		center_chain_ind.visible = false
		center_chain_hea.visible = false
	if worst_hit_diff >= core.judgement_provider._get_timing_for_auto_miss_ms():
		center_chain_ind.modulate = Color(0.75, 0.75, 0.75)
	else:
		center_chain_ind.modulate = core \
				.judgement_provider \
				._get_data_of_hit_grade(core.judgement_provider._diff_ms_to_hit_grade(
			worst_hit_diff
		)) \
				.frontend_color
	var trp_max_chain_counter: Label = $MainPanel/TopRightPanel/VBoxContainer/FooterContainer/MaxChain/HBoxContainer/Value/TextFg
	trp_max_chain_counter.text = "%04d" % best_chain


func update_score_display() -> void:
	var score_data := core.judgement_provider._calculate_score_data(notes_hit_history)
	var trp_score_counter: RichTextLabel = $MainPanel/TopRightPanel/VBoxContainer/ScorePanel/ScoreCounter
	var trp_grade_text: Label = $MainPanel/TopRightPanel/VBoxContainer/HeaderContainer/GradeHolder/GradeText
	@warning_ignore("integer_division")
	trp_score_counter.text = "[code]%03d[font_size=38],[color=eeaaff]%03d[/color],[color=eeaaff]%03d[/color][/font_size][/code]" % [
		floorf(score_data[0] * 100.0) as int,
		(floorf(score_data[0] * 100.0 * 1_000_000.0) as int % 1_000_000) / 1_000,
		(floorf(score_data[0] * 100.0 * 1_000_000.0) as int % 1_000),
	]
	var acc_grade_data := core.judgement_provider._get_accuracy_grade_entry_from_accuracy(
		score_data[0] * 100.0
	)
	trp_grade_text.text = acc_grade_data.letter_grade
	trp_grade_text.modulate = acc_grade_data.frontend_color


func update_bforce(acc: float) -> void:
	$MainPanel/TopRightPanel/VBoxContainer/FooterContainer/BForce/HBoxContainer/Value/TextFg.text \
			= "%.3f" % core.judgement_provider._get_bforce_from_star_difficulty_and_accuracy(
		current_star_difficulty,
		acc,
	)


func push_hit_history_ball(grade_data: Dictionary) -> void:
	var hit_history_bar: Control = $MainPanel/ErrorBar/HitHistory
	var new_ball: AspectRatioContainer = $MainPanel/ErrorBar/HitBallInd.duplicate()
	var bar_children_arr: Array = hit_history_bar.get_children()
	const HISTORY_BAR_PADDING: float = 2.0
	var history_bar_width := hit_history_bar.size.x
	var history_bar_height := hit_history_bar.size.y
	var most_left_ball_x := 0.0
	for ball: Control in bar_children_arr:
		var bpos := ball.position.x
		if bpos < most_left_ball_x:
			most_left_ball_x = bpos
	new_ball.visible = true
	hit_history_bar.add_child(new_ball)
	new_ball.set_anchors_and_offsets_preset(Control.PRESET_LEFT_WIDE)
	new_ball.set_deferred(&"size", Vector2(history_bar_height, history_bar_height))
	new_ball.position.x = -(HISTORY_BAR_PADDING + history_bar_height) + most_left_ball_x
	new_ball.set_meta(&"target_pos_x", -(HISTORY_BAR_PADDING + history_bar_height))
	new_ball.modulate = grade_data.frontend_color
	bar_children_arr.push_back(new_ball)
	for ball: Control in bar_children_arr:
		var target_x: float = ball.get_meta(&"target_pos_x", 0.0)
		if target_x >= history_bar_width:
			ball.queue_free()
			continue
		target_x += HISTORY_BAR_PADDING + history_bar_height
		if ball.has_meta(&"tween_inst"):
			ball.get_meta(&"tween_inst").kill()
		var tw2 := (
			create_tween().set_trans(Tween.TRANS_CIRC).set_ease(Tween.EASE_IN_OUT).bind_node(ball)
		)
		tw2.tween_property(ball, ^"position", Vector2(target_x, 0.0), 0.1)
		ball.set_meta(&"tween_inst", tw2)
		ball.set_meta(&"target_pos_x", target_x)


func try_exit() -> void:
	if core.current_chart:
		if core.play_position > core.current_chart.header.duration_s:
			go_to_results()


func go_to_results() -> void:
	var result_screen_pck: PackedScene = load("uid://d0opu4tky3jfe")
	var result_screen_node: ResultScreen = result_screen_pck.instantiate()
	result_screen_node.inject_data(
		core.judgement_provider,
		core.current_chart,
		notes_hit_history,
		chart_pth,
		cfg_modifiers,
		{
			&"total_note_count": core.total_note_count,
			&"primary_clear_gauge_progress": core.primary_clear_gauge_progress,
			&"backup_clear_gauge_progress": core.backup_clear_gauge_progress,
			&"using_backup_gauge": core.using_backup_gauge,
			&"is_force_quitting": core.is_force_quitting,
		},
	)
	get_tree().change_scene_to_node(result_screen_node)


func on_force_quit_request() -> void:
	var score_data := core.judgement_provider._calculate_score_data(notes_hit_history)
	update_chain_display()
	update_score_display()
	update_bforce(score_data[0])
	if core.current_chart:
		go_to_results()
	else:
		# kick to song select
		var song_select_pck: PackedScene = load("uid://ett45cprl75m")
		var song_select_node: SongSelect = song_select_pck.instantiate()
		song_select_node.inject_data(core.judgement_provider)
		get_tree().change_scene_to_node(song_select_node)


func on_process(delta: float) -> void:
	dbg_acu_dt += delta
	dbg_acu_frm += 1
	if dbg_acu_dt >= 0.05:
		try_exit()
		update_dbg_info()
		update_song_playback_progress()
		update_gauge()
		dbg_acu_dt = 0.0
		dbg_acu_frm = 0
	while true:
		var notes_list := core.current_chart.body.notes
		if chart_lookahead_ptr < notes_list.size():
			var next_note: GdChartNote = notes_list[chart_lookahead_ptr]
			var ahead_time := -GdChartHelper.ms_to_s(
				core.calculate_vis_diff_time_ms_with_sv(next_note.beat)
			)
			if ahead_time <= get_lookahead_sec():
				assert(next_note)
				var note_inst: Variant = make_note(next_note)
				if cfg_modifiers[&"beat_visualizer"]:
					var local_measure_beat := GdChartHelper.transpose_global_beat_to_measures_beats(
						next_note.beat,
						core.current_chart.footer.var_ts,
					)
					for c: Node in note_inst:
						if c is Control:
							c.modulate *= get_beat_color(local_measure_beat[1]) * Color(
								1.15,
								1.15,
								1.15,
							)
				alive_notes[next_note] = note_inst
				chart_lookahead_ptr += 1
			else:
				break
		else:
			break
	while true:
		var beats_lookahead := GdChartHelper.transpose_measures_beat_to_global_beats(
			[measures_lookahead, 0.0],
			core.current_chart.footer.var_ts,
		)
		var ahead_time := -GdChartHelper.ms_to_s(
			core.calculate_vis_diff_time_ms_with_sv(beats_lookahead)
		)
		if ahead_time <= get_lookahead_sec():
			var note_inst: Variant = make_visual(&"measure")
			var dummy_note := GdChartNote.new()
			dummy_note.lane = &"measure"
			dummy_note.beat = beats_lookahead
			alive_notes[dummy_note] = note_inst
			measures_lookahead += 1
		else:
			break
	for note_data: GdChartNote in alive_notes.keys():
		var ahead_time := -GdChartHelper.ms_to_s(
			core.calculate_vis_diff_time_ms_with_sv(note_data.beat + note_data.hold)
		)
		var note_inst_arr := alive_notes[note_data]
		if ahead_time < get_bottom_playfield_sec():
			remove_note(note_data, note_inst_arr)
		else:
			position_note(note_data, note_inst_arr)
	var this_measure_beat := GdChartHelper.transpose_global_beat_to_measures_beats(
		core.play_beat,
		core.current_chart.footer.var_ts,
	)
	if core.is_playing:
		if cfg_modifiers[&"metronome"]:
			if (
				ceili(last_measure_beat[0]) != ceili(this_measure_beat[0])
				or ceili(last_measure_beat[1]) != ceili(this_measure_beat[1])
			):
				if ceili(last_measure_beat[0]) != ceili(this_measure_beat[0]):
					$MetronomeHigh.play()
				else:
					$MetronomeLow.play()
		last_measure_beat[0] = this_measure_beat[0]
		last_measure_beat[1] = this_measure_beat[1]


func handle_input(_lane: StringName, _state: GameplayCore.InputState) -> void:
	pass


func get_scroll_speed_px_per_sec() -> float:
	return base_scroll_speed_px_per_sec / core.playback_speed * cfg_modifiers[&"hi_speed_cfg"][
		&"multiplier"
	]


func get_lookahead_sec() -> float:
	return judgement_px as float / get_scroll_speed_px_per_sec()


func get_bottom_playfield_sec() -> float:
	return (judgement_px - bottom_of_playfield_px) as float / get_scroll_speed_px_per_sec()


func float_sec_to_min_and_sec(float_sec: float) -> Array[float]:
	var min_ := floorf(float_sec / 60.0)
	var sec := fmod(float_sec, 60.0)
	return [min_, sec]


func make_error_bars() -> void:
	var bars_holder := $MainPanel/ErrorBar/EBCanvas/BarsHolder
	var panel_template := $MainPanel/ErrorBar/PanelTemplate
	for entry: Node in bars_holder.get_children():
		entry.queue_free()
	# Clone so we don't screw with the upstream array's order (since we reverse here)
	var grade_windows: Array[Array] = core \
			.judgement_provider \
			._get_hit_grade_timing_windows() \
			.duplicate()
	var grade_data := core.judgement_provider._get_all_hit_grade_data()
	var auto_miss_ms := core.judgement_provider._get_timing_for_auto_miss_ms()
	grade_windows.reverse()
	for entry: Array[Variant] in grade_windows:
		var timing_grade: StringName = entry[1]
		var timing_window: float = entry[0]
		if timing_window <= auto_miss_ms:
			var entry_data: Dictionary = grade_data.get(timing_grade)
			var panel: Panel = panel_template.duplicate()
			panel.visible = true
			bars_holder.add_child(panel)
			panel.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
			panel.set_deferred(
				&"size",
				Vector2(bars_holder.size.x * timing_window / auto_miss_ms, panel.size.y),
			)
			panel.self_modulate = entry_data.frontend_color


func remove_note(note_data: GdChartNote, note_arr: Array) -> void:
	var maybe := alive_notes.erase(note_data)
	if not maybe:
		push_warning("remove_note tried to remove an entry in alive_notes that did not exist")
	for node: Node in note_arr:
		node.queue_free()


## (StringName) -> Array<Control or Node3D>?
func make_visual(idx: StringName) -> Variant:
	var new_parent: Control = lane_nodes[idx] ## Nullable
	if new_parent:
		match idx:
			&"measure":
				var note_inst: Control = measure_ind.instantiate()
				new_parent.add_child(note_inst)
				return [note_inst]
			_:
				return null
	else:
		return null


## (GdChartNote) -> Array<Control or Node3D>?
func make_note(note_data: GdChartNote) -> Variant:
	var new_parent: Control = lane_nodes[note_data.lane] ## Nullable
	if new_parent:
		match note_data.lane:
			&"a", &"b", &"c", &"d", &"fm":
				var note_hold_beats := note_data.hold
				if note_hold_beats <= 0.0:
					var note_inst: Control
					if note_data.lane == &"fm":
						note_inst = simple_fx_note.instantiate()
					else:
						note_inst = simple_note.instantiate()
					new_parent.add_child(note_inst)
					return [note_inst]
				else:
					var note_inst: Control
					if note_data.lane == &"fm":
						note_inst = simple_fx_note.instantiate()
					else:
						note_inst = simple_note.instantiate()
					new_parent.add_child(note_inst)
					var note_length_sec_with_sv := (
						(
							GdChartHelper.get_scroll_position_from_current_beat(
								note_data.beat + note_data.hold,
								core.current_chart.footer.var_bpm,
								core.current_chart.footer.var_sv,
								core.playback_speed,
								core.timing_offset_inst,
							)
						)
						- (
							GdChartHelper.get_scroll_position_from_current_beat(
								note_data.beat,
								core.current_chart.footer.var_bpm,
								core.current_chart.footer.var_sv,
								core.playback_speed,
								core.timing_offset_inst,
							)
						)
					)
					var trail_inst: Control
					if note_data.lane == &"fm":
						trail_inst = fx_note_trail.instantiate()
					else:
						trail_inst = note_trail.instantiate()
					trail_inst.set_meta(&"is_trail", true)
					note_inst.add_child(trail_inst)
					var len_y: float = get_scroll_speed_px_per_sec() * note_length_sec_with_sv
					trail_inst.set_deferred(&"size", Vector2(trail_inst.size.x, len_y))
					trail_inst.set_deferred(&"position", Vector2(0.0, -len_y))
					return [note_inst]
			&"ll", &"lr":
				var note_inst: Control
				var indi_inst: Control
				var indi_parent := indi_nodes[note_data.lane]
				if note_data.lane == &"ll":
					note_inst = slam_note_l.instantiate()
					indi_inst = slam_indi_l.instantiate()
				else:
					note_inst = slam_note_r.instantiate()
					indi_inst = slam_indi_r.instantiate()
				new_parent.add_child(note_inst)
				indi_parent.add_child(indi_inst)
				return [note_inst, indi_inst]
			_:
				push_error("Unsupported lane id: ", note_data.lane)
				return null
	else:
		return null


func dilate_note_pos_ratio(pos_ratio: float) -> float:
	if not cfg_modifiers[&"approach_mode"]:
		return pos_ratio
	match cfg_modifiers[&"approach_mode_cfg"][&"behavior"]:
		&"quad":
			return pos_ratio * pos_ratio
		&"cube":
			return pos_ratio * pos_ratio * pos_ratio
		&"quart":
			return pos_ratio * pos_ratio * pos_ratio * pos_ratio
		&"sine":
			return 1.0 - sin(TAU / 4.0 * (1.0 - pos_ratio))
		&"exp":
			return (1.0 - exp(pos_ratio)) / (1.0 - exp(1.0))
		_:
			return pos_ratio


## (GdChartNote, Array<Control or Node3D>) -> void
func position_note(note_data: GdChartNote, note_inst_arr: Array[Variant]) -> void:
	var delta_time := -GdChartHelper.ms_to_s(
		core.calculate_vis_diff_time_ms_with_sv(note_data.beat)
	)
	for note_inst: Node in note_inst_arr:
		if note_inst is Control:
			if cfg_modifiers[&"approach_mode"]:
				var pos_ratio := (judgement_px - delta_time * get_scroll_speed_px_per_sec()) / judgement_px
				var dilated_pos_ratio := dilate_note_pos_ratio(pos_ratio)
				note_inst.position.y = dilated_pos_ratio * judgement_px
				if note_data.hold > 0.0:
					var h_delta_time := -GdChartHelper.ms_to_s(
						core.calculate_vis_diff_time_ms_with_sv(note_data.beat + note_data.hold)
					)
					pos_ratio = (judgement_px - h_delta_time * get_scroll_speed_px_per_sec()) / judgement_px
					dilated_pos_ratio = dilate_note_pos_ratio(pos_ratio)
					for child in note_inst.get_children():
						if child.get_meta(&"is_trail", false):
							child.size.y = note_inst.position.y - dilated_pos_ratio * judgement_px
							child.position.y = -child.size.y
			else:
				note_inst.position.y = judgement_px - delta_time * get_scroll_speed_px_per_sec()
		elif note_inst is Node3D:
			pass
		else:
			push_error("Unsupported node type encountered: ", note_inst.get_class())


func close_enough(a: float, b: float = 0.0) -> bool:
	return absf(a - b) < 0.005


func fmod_closer(a: float, b: float) -> float:
	var f := fmod(a, b)
	return minf(f, b - f)


func get_beat_color(beat: float) -> Color:
	var beat_deci := fmod(beat, 1.0)
	var col := Color(1.0, 1.0, 1.0)
	# kson crate defines 1 tick = 1/240 beats,
	# where 240 = 2^4 * 3 * 5,
	# so in practice we likely won't encounter 7-, 11-, .. plets,
	# and 1/32, 1/64, .. th of a beat
	# N-plets
	if close_enough(fmod_closer(beat_deci, 1.0)):
		pass
	elif close_enough(fmod_closer(beat_deci, 1.0 / 3.0)):
		col *= Color(0.5, 1.0, 0.5)
	elif close_enough(fmod_closer(beat_deci, 1.0 / 5.0)):
		col *= Color(0.5, 1.0, 1.0)
	# 1/2^n beats
	if close_enough(fmod_closer(beat_deci, 1.0)):
		pass
	elif close_enough(fmod_closer(beat_deci, 1.0 / 2.0)):
		col *= Color(1.0, 0.5, 0.5)
	elif close_enough(fmod_closer(beat_deci, 1.0 / 4.0)):
		col *= Color(0.5, 0.5, 1.0)
	elif close_enough(fmod_closer(beat_deci, 1.0 / 8.0)):
		col *= Color(1.0, 0.5, 1.0)
	elif close_enough(fmod_closer(beat_deci, 1.0 / 16.0)):
		col *= Color(1.0, 1.0, 0.5)
	return col


# TODO: Move these ad-hoc node reference bindings to be inherent of this class instead so we don't waste CPU cycles
# re-binding every time this is called
func do_hit_feedback(
	lane: StringName,
	_state: GameplayCore.InputState,
	hit_data: NoteHitData,
) -> void:
	var feedback_arr: Array[Variant] = hit_feedback_nodes.get(lane)
	if feedback_arr:
		var feedback_obj: TextureRect = feedback_arr[0]
		if not hit_data:
			feedback_obj.modulate = Color(1.000, 1.000, 1.000, 0.000)
			feedback_arr[2].visible = false
			return
		if not core.is_force_quitting:
			if feedback_arr[1]:
				feedback_arr[1].kill()
			feedback_arr[1] = (
				create_tween().set_trans(Tween.TRANS_EXPO).set_ease(Tween.EASE_IN_OUT).bind_node(
					feedback_obj
				)
			)
			if alive_notes.has(hit_data.note_data):
				if hit_data.held_started == 2 or hit_data.note_data.hold == 0.0:
					for node: Node in alive_notes[hit_data.note_data]:
						if node is Control:
							node.modulate = node.modulate * Color(1.0, 1.0, 1.0, 0.5)
		var hit_grade: StringName
		var hit_diff_ms: float
		if hit_data.held_started == 2:
			hit_diff_ms = hit_data.was_let_go_offset_ms
		else:
			hit_diff_ms = hit_data.was_hit_offset_ms
		hit_grade = core.judgement_provider._diff_ms_to_hit_grade(hit_diff_ms)
		notes_hit_history.push_back(
			{
				&"orig_time": GdChartHelper.get_play_position_s_from_current_beat(
					hit_data.note_data.beat,
					core.current_chart.footer.var_bpm,
					core.playback_speed,
					core.timing_offset_inst,
				),
				&"diff": hit_diff_ms,
				&"hit_data": hit_data,
			}
		)
		if not core.is_force_quitting:
			var score_data := core.judgement_provider._calculate_score_data(notes_hit_history)
			var grade_data: Dictionary[String, Variant] = core \
					.judgement_provider \
					._get_data_of_hit_grade(hit_grade)
			if grade_data:
				if grade_data.has("gradient_cpy"): # WIP
					feedback_arr[2].visible = true
					pass # TODO
				else:
					feedback_arr[2].visible = false
				feedback_obj.modulate = Color(grade_data.frontend_color, 0.667)
				feedback_arr[1].tween_property(
					feedback_obj,
					^"modulate",
					Color(grade_data.frontend_color, 0.0),
					0.25,
				)
				match lane:
					&"ll", &"lr":
						if grade_data.should_keep_chain:
							slam_sfx_player.play()
					_:
						pass
			else:
				push_error("Unknown hit_grade ", str(hit_grade))
				return
			if abs(hit_diff_ms) > worst_hit_diff:
				worst_hit_diff = abs(hit_diff_ms)
			# TODO: Relocate this to a function
			var auto_miss_threshold := core.judgement_provider._get_timing_for_auto_miss_ms()
			var bars_hit: Control = $MainPanel/ErrorBar/BarsHit
			var new_bar: Panel = $MainPanel/ErrorBar/HitTemplate.duplicate()
			var hit_pos_ratio := 0.5 + hit_diff_ms / auto_miss_threshold / 2.0
			new_bar.visible = true
			bars_hit.add_child(new_bar)
			new_bar.set_anchors_and_offsets_preset(Control.PRESET_VCENTER_WIDE)
			new_bar.set_deferred(&"size", Vector2(2.0, new_bar.size.y))
			new_bar.position.x = bars_hit.size.x * clampf(hit_pos_ratio, 0.0, 1.0)
			var is_missed := hit_pos_ratio < 0.0 or hit_pos_ratio > 1.0
			if is_missed:
				new_bar.modulate = Color(1.0, 0.5, 0.5)
			var tw := (
				create_tween().set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT).bind_node(
					new_bar
				)
			)
			tw.tween_property(
				new_bar,
				^"modulate",
				Color(new_bar.modulate.r, new_bar.modulate.g, new_bar.modulate.b, 0.0),
				1.0,
			)
			tw.tween_callback(new_bar.queue_free)
			var center_hit_ind: Label = $MainPanel/HitCenterStat/VBoxContainer/HitInd/HitLabel
			if abs(hit_diff_ms) < core \
					.judgement_provider \
					._get_timing_for_close_enough_to_center_ms():
				center_hit_ind.visible = false
				if cfg_modifiers[&"note_hit_sound"] and not core.is_force_quitting:
					$NoteHit.pitch_scale = 1.0
					$NoteHit.play()
			else:
				var is_late := hit_diff_ms >= 0.0
				center_hit_ind.visible = true
				if cfg_modifiers[&"note_hit_sound"] and not core.is_force_quitting:
					if is_late:
						if is_missed:
							$NoteHit.pitch_scale = 0.5
						else:
							$NoteHit.pitch_scale = 0.707
					else:
						if is_missed:
							$NoteHit.pitch_scale = 2.0
						else:
							$NoteHit.pitch_scale = 1.414
					$NoteHit.play()
				if is_missed:
					center_hit_ind.text = "Late" if is_late else "Early"
				else:
					center_hit_ind.text = ("+" if is_late else "-") \
							+ str(roundf(abs(hit_diff_ms)) as int) + "ms"
				if is_missed:
					center_hit_ind.modulate = Color(1.0, 0.5, 0.5)
				elif is_late:
					center_hit_ind.modulate = Color(1.0, 0.75, 1.0)
				else:
					center_hit_ind.modulate = Color(0.75, 1.0, 1.0)

			push_hit_history_ball(grade_data)

			if grade_data.should_keep_chain:
				chain_num += 1
			else:
				chain_num = 0
			if chain_num > best_chain:
				best_chain = chain_num
			update_chain_display()
			update_score_display()
			update_bforce(score_data[0])

			# Debug crap
			$DbgInfo/LastHit.text = "%.2f%%\n%d Chain\nAvg %c%dms\n Stdev %dms" % [
				score_data[0] * 100.0,
				chain_num,
				'+' if score_data[1] >= 0.0 else '-',
				absf(round(score_data[1])),
				absf(round(score_data[2])),
			]
	else:
		push_error("No lane id exists: ", lane)


var _cam_tween: Tween = null


func on_active_slam_direction_changed(direction: GameplayCore.SlamDirection) -> void:
	if _cam_tween:
		_cam_tween.kill()
	_cam_tween = create_tween().bind_node(current_camera).set_trans(Tween.TRANS_CIRC).set_ease(
		Tween.EASE_OUT
	)
	# This might not suffice if the camera has to move in other ways in the future.
	# Better to update the camera every _process by that point and use a damped spring library instead of tweens.
	match direction:
		GameplayCore.SlamDirection.NONE:
			_cam_tween.tween_property(
				current_camera,
				^"rotation_degrees",
				Vector3(-25.5, 0.0, 0.0),
				0.25,
			)
		GameplayCore.SlamDirection.LEFT:
			_cam_tween.tween_property(
				current_camera,
				^"rotation_degrees",
				Vector3(-25.5, 0.0, -3.0),
				0.25,
			)
		GameplayCore.SlamDirection.RIGHT:
			_cam_tween.tween_property(
				current_camera,
				^"rotation_degrees",
				Vector3(-25.5, 0.0, 3.0),
				0.25,
			)


func on_chart_playback_resumed() -> void:
	$ChartMusic.pitch_scale = core.playback_speed
	$ChartMusic.play()


func on_chart_playback_paused() -> void:
	$ChartMusic.stop()


func on_chart_pth_loaded(chart_pth_: String) -> void:
	chart_pth = chart_pth_
	var audio_filename := core.current_chart.header.audio_path
	var audio_pth := chart_pth.get_base_dir().path_join(audio_filename)
	var splitted := audio_filename.split(".")
	splitted.reverse()
	var file_format := splitted.get(0).to_lower()
	var audio_stream: AudioStream
	match file_format:
		"ogg":
			audio_stream = AudioStreamOggVorbis.load_from_file(audio_pth)
		"mp3":
			audio_stream = AudioStreamMP3.load_from_file(audio_pth)
		"wav":
			audio_stream = AudioStreamWAV.load_from_file(audio_pth)
		_:
			push_error("Unrecognized audio file format: " + file_format)
	$ChartMusic.stream = audio_stream
	var jacket_filename := core.current_chart.header.jacket_path
	var jacket_pth := chart_pth.get_base_dir().path_join(jacket_filename)
	if FileAccess.file_exists(jacket_pth):
		var image_jacket := Image.load_from_file(jacket_pth)
		var img_tex := ImageTexture.create_from_image(image_jacket)
		$MainPanel/TopLeftPanel/VBoxContainer/ChartInfo/HBoxContainer/JacketPanel/JacketIcon/Panel/TextureRect.texture = img_tex
	else:
		$MainPanel/TopLeftPanel/VBoxContainer/ChartInfo/HBoxContainer/JacketPanel/JacketIcon/Panel/TextureRect.texture \
				= PlaceholderTexture2D.new()
	# TODO: What about audio_title_translated?
	$MainPanel/TopLeftPanel/VBoxContainer/ChartInfo/HBoxContainer/ChartInfoSub/VBoxContainer/SongNameHolder/SongNameText.text \
			= core.current_chart.header.audio_title_original
	$MainPanel/TopLeftPanel/VBoxContainer/ChartInfo/HBoxContainer/ChartInfoSub/VBoxContainer/SongArtistHolder/SongArtistText.text \
			= core.current_chart.header.audio_artist
	var min_max_bpm := GdChartHelper.get_min_max_bpm(core.current_chart.footer.var_bpm)
	$MainPanel/TopLeftPanel/VBoxContainer/ChartInfo/HBoxContainer/ChartInfoSub/VBoxContainer/ExtraInfo/HBoxContainer/BPM/BPMText.text \
			= (
		str(min_max_bpm[0] as int)
		if min_max_bpm[0] == min_max_bpm[1]
		else (str(min_max_bpm[0] as int) + "~" + str(min_max_bpm[1] as int))
	) + " BPM"
	update_song_playback_progress()
	current_star_difficulty = JudgementProvider.get_star_difficulty_from_kson_difficulty(
		core.current_chart.header.difficulty_rating
	)
	$MainPanel/TopLeftPanel/VBoxContainer/ChartInfo/HBoxContainer/JacketPanel/DifficultyPanel/DifficultyText.text \
			= "[b]%.2f[/b] [img=11]uid://dkiv6vagb02ls[/img]" % current_star_difficulty
	$MainPanel/TopLeftPanel/VBoxContainer/ChartInfo/HBoxContainer/JacketPanel/DifficultyPanel/DifficultyText.modulate \
			= core.judgement_provider._get_star_difficulty_color(current_star_difficulty)
	update_bforce(0.0)


func on_core_setup_finished() -> void:
	playfield_2d = $PlayFieldSubVP/PlayField2D
	current_camera = $MainCamera
	slam_sfx_player = $SlamSfx
	lane_nodes = {
		&"a": $PlayFieldSubVP/PlayField2D/Control/Lanes/BT_A,
		&"b": $PlayFieldSubVP/PlayField2D/Control/Lanes/BT_B,
		&"c": $PlayFieldSubVP/PlayField2D/Control/Lanes/BT_C,
		&"d": $PlayFieldSubVP/PlayField2D/Control/Lanes/BT_D,
		&"fm": $PlayFieldSubVP/PlayField2D/Control/FX_M,
		&"ll": $PlayFieldSubVP/PlayField2D/Control/SL_L,
		&"lr": $PlayFieldSubVP/PlayField2D/Control/SL_R,
		&"measure": $PlayFieldSubVP/PlayField2D/Control/MeasureDrop,
	}
	indi_nodes = {
		&"ll": $PlayFieldSubVP/PlayField2D/Control/Lanes/SL_L,
		&"lr": $PlayFieldSubVP/PlayField2D/Control/Lanes/SL_R,
	}
	hit_feedback_nodes = {
		&"a": [
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/BT_A/HitRect,
			null,
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/BT_A/HitRect/SubViewport/SCrit,
		],
		&"b": [
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/BT_B/HitRect,
			null,
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/BT_B/HitRect/SubViewport/SCrit,
		],
		&"c": [
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/BT_C/HitRect,
			null,
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/BT_C/HitRect/SubViewport/SCrit,
		],
		&"d": [
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/BT_D/HitRect,
			null,
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/BT_D/HitRect/SubViewport/SCrit,
		],
		&"ll": [
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/SL_L/HitRect,
			null,
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/SL_L/HitRect/SubViewport/SCrit,
		],
		&"lr": [
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/SL_R/HitRect,
			null,
			$PlayFieldSubVP/PlayField2D/Control/Lanes_Visual/SL_R/HitRect/SubViewport/SCrit,
		],
		&"fm": [
			$PlayFieldSubVP/PlayField2D/Control/FX_M_Visual/HitRect,
			null,
			$PlayFieldSubVP/PlayField2D/Control/FX_M_Visual/HitRect/SubViewport/SCrit,
		],
	}
	make_error_bars()
	worst_hit_diff = 0.0
	for entry: StringName in hit_feedback_nodes.keys():
		do_hit_feedback(entry, GameplayCore.InputState.NONE, null)
	update_chain_display()
	update_score_display()
	$MainPanel/HitCenterStat/VBoxContainer/HitInd/HitLabel.text = ""
