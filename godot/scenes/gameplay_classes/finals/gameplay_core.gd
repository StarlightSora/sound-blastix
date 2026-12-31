class_name GameplayCore
extends Node

signal key_press(lane: StringName, state: InputState)
signal note_judged(lane: StringName, state: InputState, hit_data: NoteHitData)
signal active_slam_direction_changed(direction: SlamDirection)
signal chart_pth_loaded(chart_pth: String)
signal force_quit_request()
signal chart_playback_resumed()
signal chart_playback_paused()

enum InputState {
	DOWN,
	UP,
	NONE,
}
enum SlamDirection {
	NONE,
	LEFT,
	RIGHT,
}

@export var current_chart: GdChartData = null ## Nullable
@export var current_ch_pth: String = "" ## Can be an empty string

@export var is_playing: bool = false
@export var playback_speed: float = 1.0
@export var timing_offset_inst: TimingOffsets

@export var play_position: float = 0.0 ## Can be negative
@export var play_beat: float = 0.0 ## READ-ONLY
@export var play_scroll: float = 0.0 ## READ-ONLY

var judgement_provider: JudgementProvider ## Set externally

var current_slam_direction: SlamDirection = SlamDirection.NONE
var hit_history_data: Dictionary[StringName, Array] = {
	&"a": [],
	&"b": [],
	&"c": [],
	&"d": [],
	&"ll": [],
	&"lr": [],
	&"fm": [],
}
var hit_history_ptrs: Dictionary[StringName, int] = {
	&"a": 0,
	&"b": 0,
	&"c": 0,
	&"d": 0,
	&"ll": 0,
	&"lr": 0,
	&"fm": 0,
}

var cfg_modifiers: Dictionary[StringName, Variant]
var total_note_count: int = 0
var primary_clear_gauge_progress: float = 0.0
var backup_clear_gauge_progress: float = 0.0
var using_backup_gauge: bool = false
var is_force_quitting: bool = false


## TODO
func load_chart(chart_pth: String) -> void:
	current_ch_pth = chart_pth
	current_chart = GdChartData.from_cfg_path(chart_pth)
	timing_offset_inst.local_song_beat_offset_ms = current_chart.header.beat_offset_ms
	for key in hit_history_ptrs:
		hit_history_ptrs[key] = 0
	for note in current_chart.body.notes:
		var lane := note.lane
		if hit_history_data.has(lane):
			hit_history_data[lane].push_back(NoteHitData.blank_from_note(note))
		else:
			push_error("Invalid or unsupported lane: ", lane)
	using_backup_gauge = false
	primary_clear_gauge_progress = cfg_modifiers[&"clear_gauge_cfg"][&"start_percent"]
	total_note_count = calculate_total_note_count()
	chart_pth_loaded.emit(chart_pth)


func clear_chart() -> void:
	is_playing = false
	for key in hit_history_data:
		hit_history_data[key].resize(0)
	for key in hit_history_ptrs:
		hit_history_ptrs[key] = 0
	current_chart = null


func calculate_total_note_count() -> int:
	var acu := 0
	for note in current_chart.body.notes:
		if note.hold > 0.0:
			acu += 2
		else:
			acu += 1
	return acu


func get_gauge_delta_percent(accuracy_percent: float, is_backup_gauge: bool) -> float:
	var key: StringName = &"backup_gauge_cfg" if is_backup_gauge else &"clear_gauge_cfg"
	var base_affinity := 0.0
	for entry: Array in cfg_modifiers[key][&"hit_accuracy_scaling"]:
		if accuracy_percent >= entry[0]:
			base_affinity = entry[1]
			break
	if base_affinity > 0.0:
		return base_affinity * cfg_modifiers[key][&"gain_rate"] * (
			1.0
			if cfg_modifiers[key][&"gain_rate_absolute"]
			else (100.0 / total_note_count)
		)
	elif base_affinity < 0.0:
		return base_affinity * cfg_modifiers[key][&"drain_rate"] * (
			1.0
			if cfg_modifiers[key][&"drain_rate_absolute"]
			else (100.0 / total_note_count)
		)
	else:
		return 0.0


func calculate_vis_diff_time_ms(hit_beat: float) -> float:
	return (
		play_position
		- (
			GdChartHelper.get_play_position_s_from_current_beat(
				hit_beat,
				current_chart.footer.var_bpm,
				playback_speed,
				timing_offset_inst,
			)
		)
	) * 1000.0


func calculate_vis_diff_time_ms_with_sv(hit_beat: float) -> float:
	return (
		play_scroll
		- (
			GdChartHelper.get_scroll_position_from_current_beat(
				hit_beat,
				current_chart.footer.var_bpm,
				current_chart.footer.var_sv,
				playback_speed,
				timing_offset_inst,
			)
		)
	) * 1000.0


func calculate_hit_diff_time_ms_down(hit_beat: float) -> float:
	return GdChartHelper.undilate_offset_time(
		calculate_vis_diff_time_ms(hit_beat) \
				+ timing_offset_inst.get_input_offset_ms_down(playback_speed),
		playback_speed,
	) * (
		cfg_modifiers[&"judgement_strictness_cfg"][&"dilate_dt_by"]
		if cfg_modifiers[&"judgement_strictness"]
		else 1.0
	)
	# ^ hacky, but it works I guess


func calculate_hit_diff_time_ms_up(hit_beat: float) -> float:
	return GdChartHelper.undilate_offset_time(
		calculate_vis_diff_time_ms(hit_beat) \
				+ timing_offset_inst.get_input_offset_ms_up(playback_speed),
		playback_speed,
	) * (
		cfg_modifiers[&"judgement_strictness_cfg"][&"dilate_dt_by"]
		if cfg_modifiers[&"judgement_strictness"]
		else 1.0
	)


func before_emit_note_judged(
	_lane: StringName,
	_state: InputState,
	_note_hit: NoteHitData,
	diff_ms: float,
) -> void:
	var hit_grade_id := judgement_provider._diff_ms_to_hit_grade(diff_ms)
	var hit_grade_info := judgement_provider._get_data_of_hit_grade(hit_grade_id)
	var delta_pct := get_gauge_delta_percent(hit_grade_info[&"accuracy_percent"], false)
	primary_clear_gauge_progress = clampf(primary_clear_gauge_progress + delta_pct, 0.0, 100.0)
	if cfg_modifiers[&"backup_gauge"]:
		var delta_bct := get_gauge_delta_percent(hit_grade_info[&"accuracy_percent"], true)
		backup_clear_gauge_progress = clampf(backup_clear_gauge_progress + delta_bct, 0.0, 100.0)


func try_judge(lane: StringName, state: InputState) -> void:
	if not hit_history_ptrs.has(lane):
		push_error("Invalid or unsupported lane: ", lane)
		return
	if hit_history_ptrs[lane] >= hit_history_data[lane].size():
		# ran out of notes in this lane!
		return

	var next_hit: NoteHitData = hit_history_data[lane][hit_history_ptrs[lane]]
	if state == InputState.DOWN:
		if next_hit.note_data.hold > 0.0:
			if next_hit.held_started == 0:
				var diff_time_ms: float = calculate_hit_diff_time_ms_down(next_hit.note_data.beat)
				if diff_time_ms < judgement_provider._get_timing_for_input_acceptance_ms():
					return
				next_hit.was_hit_offset_ms = diff_time_ms
				next_hit.was_let_go_offset_ms = -JudgementProvider.get_invalid_timing_window()
				next_hit.interacted_as = 2
				next_hit.held_started = 1
				before_emit_note_judged(lane, state, next_hit, diff_time_ms)
				note_judged.emit(lane, state, next_hit)
				#print(lane, ": ", str(round(diff_time_ms)), "dms (hold start)")
		else:
			var diff_time_ms: float = calculate_hit_diff_time_ms_down(next_hit.note_data.beat)
			if diff_time_ms < judgement_provider._get_timing_for_input_acceptance_ms():
				return
			next_hit.was_hit_offset_ms = diff_time_ms
			next_hit.interacted_as = 2
			hit_history_ptrs[lane] += 1
			before_emit_note_judged(lane, state, next_hit, diff_time_ms)
			note_judged.emit(lane, state, next_hit)
			#print(lane, ": ", str(round(diff_time_ms)), "dms")
	elif state == InputState.UP:
		if next_hit.note_data.hold > 0.0:
			if next_hit.held_started == 1:
				var diff_time_ms: float = calculate_hit_diff_time_ms_up(
					next_hit.note_data.beat + next_hit.note_data.hold
				)
				next_hit.was_let_go_offset_ms = diff_time_ms
				next_hit.interacted_as = 2
				next_hit.held_started = 2
				hit_history_ptrs[lane] += 1
				before_emit_note_judged(lane, state, next_hit, diff_time_ms)
				note_judged.emit(lane, state, next_hit)
				#print(lane, ": ", str(round(diff_time_ms)), "dms (hold end)")
	else:
		var invalid_timing_window := JudgementProvider.get_invalid_timing_window()
		if next_hit.note_data.hold > 0.0:
			if next_hit.held_started == 0:
				next_hit.was_hit_offset_ms = invalid_timing_window
				next_hit.interacted_as = 1
				next_hit.held_started = 1
				before_emit_note_judged(lane, state, next_hit, invalid_timing_window)
				note_judged.emit(lane, state, next_hit)
				#print(lane, ": Missed (hold start)")
			else:
				next_hit.was_let_go_offset_ms = invalid_timing_window
				next_hit.interacted_as = 1
				next_hit.held_started = 2
				hit_history_ptrs[lane] += 1
				before_emit_note_judged(lane, state, next_hit, invalid_timing_window)
				note_judged.emit(lane, state, next_hit)
				#print(lane, ": Missed (hold end)")
		else:
			next_hit.was_hit_offset_ms = invalid_timing_window
			next_hit.interacted_as = 1
			hit_history_ptrs[lane] += 1
			before_emit_note_judged(lane, state, next_hit, invalid_timing_window)
			note_judged.emit(lane, state, next_hit)
			#print(lane, ": Missed")


var _ll_down: bool = false
var _lr_down: bool = false


func reload_slam_direction(changed_lane: SlamDirection) -> void:
	var last_direction: SlamDirection = current_slam_direction
	if _ll_down and _lr_down:
		match changed_lane:
			SlamDirection.LEFT:
				current_slam_direction = SlamDirection.LEFT
			SlamDirection.RIGHT:
				current_slam_direction = SlamDirection.RIGHT
			_:
				pass
	elif _ll_down:
		current_slam_direction = SlamDirection.LEFT
	elif _lr_down:
		current_slam_direction = SlamDirection.RIGHT
	else:
		current_slam_direction = SlamDirection.NONE
	if current_slam_direction != last_direction:
		active_slam_direction_changed.emit(current_slam_direction)


func on_key_press(lane: StringName, state: InputState) -> void:
	match lane:
		&"a", &"b", &"c", &"d", &"fm":
			try_judge(lane, state)
		&"ll", &"lr":
			match state:
				InputState.DOWN:
					if lane == &"ll":
						_ll_down = true
						reload_slam_direction(SlamDirection.LEFT)
					else:
						_lr_down = true
						reload_slam_direction(SlamDirection.RIGHT)
				InputState.UP:
					if lane == &"ll":
						_ll_down = false
						reload_slam_direction(SlamDirection.LEFT)
					else:
						_lr_down = false
						reload_slam_direction(SlamDirection.RIGHT)
				InputState.NONE:
					pass
		_:
			push_error("Invalid lane ID: " + str(lane))


func set_play_position_s(t: float) -> void:
	play_position = t
	play_beat = GdChartHelper.get_current_beat_from_play_position_s(
		play_position,
		current_chart.footer.var_bpm,
		playback_speed,
		timing_offset_inst,
	)
	play_scroll = GdChartHelper.get_scroll_position_from_current_beat(
		play_beat,
		current_chart.footer.var_bpm,
		current_chart.footer.var_sv,
		playback_speed,
		timing_offset_inst,
	)


func inc_play_position_s(dt: float) -> void:
	set_play_position_s(play_position + dt)


func on_core_setup_finished() -> void:
	var current_level_path := GameManagerAutoload.get_level_path() as String

	# FIXME: stop hardcoding this and move this to a config
	# Also move max FPS to a config
	timing_offset_inst = TimingOffsets.blank()
	timing_offset_inst.global_timing_offset_ms = 20.0
	timing_offset_inst.global_input_offset_ms_down = 0.0 #16.0
	timing_offset_inst.global_input_offset_ms_up = -24.0 #-16.0
	key_press.connect(on_key_press)

	if cfg_modifiers[&"static_playback_speed"]:
		playback_speed = cfg_modifiers[&"static_playback_speed_cfg"][&"mutiplier"]

	load_chart.call_deferred(current_level_path)


var _last_dt: float = 0.0


func scan_lanes_for_auto_hit() -> void:
	for lane in hit_history_data:
		if hit_history_ptrs[lane] >= hit_history_data[lane].size():
			continue
		var last_ptr := hit_history_ptrs[lane]
		while true:
			var next_hit: NoteHitData = hit_history_data[lane][hit_history_ptrs[lane]]
			if next_hit.note_data.hold > 0.0:
				if next_hit.held_started == 0:
					var diff_time_ms: float = calculate_hit_diff_time_ms_down(
						next_hit.note_data.beat
					)
					if diff_time_ms > judgement_provider._get_timing_for_auto_miss_ms():
						try_judge(lane, InputState.NONE)
				else:
					var diff_time_ms: float = calculate_hit_diff_time_ms_up(
						next_hit.note_data.beat + next_hit.note_data.hold
					)
					if diff_time_ms > judgement_provider._get_timing_for_auto_miss_ms():
						try_judge(lane, InputState.NONE)
			else:
				match lane:
					&"ll", &"lr":
						var diff_time_ms: float = calculate_hit_diff_time_ms_down(
							next_hit.note_data.beat
						)
						if diff_time_ms > judgement_provider._get_timing_for_auto_miss_ms():
							try_judge(lane, InputState.NONE)
						elif diff_time_ms > 0.0:
							if lane == &"ll" and current_slam_direction == SlamDirection.LEFT:
								try_judge(lane, InputState.DOWN)
							elif lane == &"lr" and current_slam_direction == SlamDirection.RIGHT:
								try_judge(lane, InputState.DOWN)
					_:
						var diff_time_ms: float = calculate_hit_diff_time_ms_down(
							next_hit.note_data.beat
						)
						if diff_time_ms > judgement_provider._get_timing_for_auto_miss_ms():
							try_judge(lane, InputState.NONE)
			if hit_history_ptrs[lane] >= hit_history_data[lane].size():
				break
			if last_ptr == hit_history_ptrs[lane]:
				break
			last_ptr = hit_history_ptrs[lane]


func on_process(delta: float) -> void:
	if is_playing:
		inc_play_position_s(delta * playback_speed)
		scan_lanes_for_auto_hit()
		if not using_backup_gauge:
			if (
				primary_clear_gauge_progress <= 0.0
				and cfg_modifiers[&"clear_gauge_cfg"][&"instant_fail_on_empty"]
			):
				if cfg_modifiers[&"backup_gauge"]:
					print("Switching to backup gauge")
					using_backup_gauge = true
				else:
					print("Chart failed, force quitting")
					_last_dt = delta
					do_force_quit()
					return
		else:
			if (
				backup_clear_gauge_progress <= 0.0
				and cfg_modifiers[&"backup_gauge_cfg"][&"instant_fail_on_empty"]
			):
				print("Chart failed, force quitting")
				_last_dt = delta
				do_force_quit()
				return
		modify_gauge_by_idle(delta)
	_last_dt = delta


func do_force_quit() -> void:
	is_force_quitting = true
	set_play_position_s(current_chart.header.duration_s)
	scan_lanes_for_auto_hit()
	playback_pause()
	force_quit_request.emit()


func modify_gauge_by_idle(delta: float) -> void:
	var gauges_value: Array[float] = [primary_clear_gauge_progress, backup_clear_gauge_progress]
	var reps := 0
	for key: StringName in [&"clear_gauge_cfg", &"backup_gauge_cfg"]:
		if cfg_modifiers[key][&"idle_rate"] < 0.0:
			if gauges_value[reps] > cfg_modifiers[key][&"idle_delta_active_threshold_percent"]:
				if not cfg_modifiers[key][&"idle_rate_absolute"]:
					gauges_value[reps] = maxf(
						gauges_value[reps]
						+ cfg_modifiers[key][&"idle_rate"] * 100.0 * delta
						/ current_chart.header.duration_s,
						cfg_modifiers[key][&"idle_delta_active_threshold_percent"],
					)
				else:
					gauges_value[reps] = maxf(
						gauges_value[reps] + cfg_modifiers[key][&"idle_rate"] * delta,
						cfg_modifiers[key][&"idle_delta_active_threshold_percent"],
					)
		elif cfg_modifiers[key][&"idle_rate"] > 0.0:
			if gauges_value[reps] < cfg_modifiers[key][&"idle_delta_active_threshold_percent"]:
				if not cfg_modifiers[key][&"idle_rate_absolute"]:
					gauges_value[reps] = minf(
						gauges_value[reps]
						+ cfg_modifiers[key][&"idle_rate"] * 100.0 * delta
						/ current_chart.header.duration_s,
						cfg_modifiers[key][&"idle_delta_active_threshold_percent"],
					)
				else:
					gauges_value[reps] = minf(
						gauges_value[reps] + cfg_modifiers[key][&"idle_rate"] * delta,
						cfg_modifiers[key][&"idle_delta_active_threshold_percent"],
					)
		if not cfg_modifiers[&"backup_gauge"]:
			break
		reps += 1
	primary_clear_gauge_progress = gauges_value[0]
	backup_clear_gauge_progress = gauges_value[1]


func playback_resume() -> void:
	is_playing = true
	timing_offset_inst.hardware_offset_ms = AudioServer.get_output_latency() * 1000.0
	timing_offset_inst.mix_offset_ms = AudioServer.get_time_to_next_mix() * 1000.0
	chart_playback_resumed.emit()


func playback_pause() -> void:
	is_playing = false
	chart_playback_paused.emit()


func _unhandled_key_input(event: InputEvent) -> void:
	if event is InputEventKey:
		if event.is_action_pressed(&"bt_a"):
			key_press.emit(&"a", InputState.DOWN)
		elif event.is_action_released(&"bt_a"):
			key_press.emit(&"a", InputState.UP)

		elif event.is_action_pressed(&"bt_b"):
			key_press.emit(&"b", InputState.DOWN)
		elif event.is_action_released(&"bt_b"):
			key_press.emit(&"b", InputState.UP)

		elif event.is_action_pressed(&"bt_c"):
			key_press.emit(&"c", InputState.DOWN)
		elif event.is_action_released(&"bt_c"):
			key_press.emit(&"c", InputState.UP)

		elif event.is_action_pressed(&"bt_d"):
			key_press.emit(&"d", InputState.DOWN)
		elif event.is_action_released(&"bt_d"):
			key_press.emit(&"d", InputState.UP)

		elif event.is_action_pressed(&"sl_l"):
			key_press.emit(&"ll", InputState.DOWN)
		elif event.is_action_released(&"sl_l"):
			key_press.emit(&"ll", InputState.UP)

		elif event.is_action_pressed(&"sl_r"):
			key_press.emit(&"lr", InputState.DOWN)
		elif event.is_action_released(&"sl_r"):
			key_press.emit(&"lr", InputState.UP)

		elif event.is_action_pressed(&"fx_m"):
			key_press.emit(&"fm", InputState.DOWN)
		elif event.is_action_released(&"fx_m"):
			key_press.emit(&"fm", InputState.UP)

		elif event.is_action_pressed(&"menu_back"):
			do_force_quit()
