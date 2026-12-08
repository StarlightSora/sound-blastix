class_name GameplayCore
extends Node

signal key_press(lane: StringName, state: InputState)
signal note_judged(lane: StringName, state: InputState, hit_data: NoteHitData)
signal active_slam_direction_changed(direction: SlamDirection)
signal chart_pth_loaded(chart_pth: String)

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

# TODO: Where do we keep this?
static var judgement_timings_ms: Array[Array] = [
	[25.0, &"A"],  # S-CRIT 101%
	[50.0, &"B"],  # CRIT 100%
	[125.0, &"C"],  # NEAR 66%
	[200.0, &"D"],  # FAR 33%
	[350.0, &"E"],  # ERROR (BAD) 0%
	[INF, &"F"],  # ERROR (MISS) 0%
]
static var timing_for_bad_ms: float = -350.0
static var timing_for_miss_ms: float = 200.0

@export var current_chart: GdChartData = null  ## Nullable
@export var current_ch_pth: String = "" ## Can be an empty string

@export var is_playing: bool = false
@export var playback_speed: float = 1.0
@export var timing_offset_ms: float = 0.0
@export var hardware_audio_offset_ms: float = 0.0
@export var mix_offset_ms: float = 0.0

@export var play_position: float = 0.0  ## Can be negative
@export var play_beat: float = 0.0  ## READ-ONLY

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


static func diff_ms_to_hit_grade(diff_ms: float) -> StringName:
	if diff_ms > timing_for_miss_ms:
		return judgement_timings_ms[judgement_timings_ms.size() - 1][1]
	var abs_diff_ms := absf(diff_ms)
	for entry in judgement_timings_ms:
		if abs_diff_ms <= entry[0]:
			return entry[1]
	return judgement_timings_ms[judgement_timings_ms.size() - 1][1]


func get_audio_offset_ms() -> float:
	return timing_offset_ms - hardware_audio_offset_ms - mix_offset_ms


## TODO
func load_chart(chart_pth: String) -> void:
	current_ch_pth = chart_pth
	current_chart = GdChartData.from_cfg_path(chart_pth)
	for key in hit_history_ptrs:
		hit_history_ptrs[key] = 0
	for note in current_chart.body.notes:
		var lane := note.lane
		if hit_history_data.has(lane):
			hit_history_data[lane].push_back(NoteHitData.blank_from_note(note))
		else:
			push_error("Invalid or unsupported lane: ", lane)
	chart_pth_loaded.emit(chart_pth)


func clear_chart() -> void:
	is_playing = false
	for key in hit_history_data:
		hit_history_data[key].resize(0)
	for key in hit_history_ptrs:
		hit_history_ptrs[key] = 0
	current_chart = null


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
				var diff_time_ms: float = (
					(
						play_position
						- (
							GdChartHelper
							. get_play_position_s_from_current_beat(
								next_hit.note_data.beat,
								current_chart.footer.var_bpm,
								playback_speed,
								get_audio_offset_ms(),
							)
						)
					)
					* 1000.0
				)
				if diff_time_ms < timing_for_bad_ms:
					return
				next_hit.was_hit_offset_ms = diff_time_ms
				next_hit.was_let_go_offset_ms = -32767.0
				next_hit.interacted_as = 2
				next_hit.held_started = 1
				note_judged.emit(lane, state, next_hit)
				print(lane, ": ", str(round(diff_time_ms)), "dms (hold start)")
		else:
			var diff_time_ms: float = (
				(
					play_position
					- (
						GdChartHelper
						. get_play_position_s_from_current_beat(
							next_hit.note_data.beat,
							current_chart.footer.var_bpm,
							playback_speed,
							get_audio_offset_ms(),
						)
					)
				)
				* 1000.0
			)
			if diff_time_ms < timing_for_bad_ms:
				return
			next_hit.was_hit_offset_ms = diff_time_ms
			next_hit.interacted_as = 2
			hit_history_ptrs[lane] += 1
			note_judged.emit(lane, state, next_hit)
			print(lane, ": ", str(round(diff_time_ms)), "dms")
	elif state == InputState.UP:
		if next_hit.note_data.hold > 0.0:
			if next_hit.held_started == 1:
				var diff_time_ms: float = (
					(
						play_position
						- (
							GdChartHelper
							. get_play_position_s_from_current_beat(
								next_hit.note_data.beat + next_hit.note_data.hold,
								current_chart.footer.var_bpm,
								playback_speed,
								get_audio_offset_ms(),
							)
						)
					)
					* 1000.0
				)
				next_hit.was_let_go_offset_ms = diff_time_ms
				next_hit.interacted_as = 2
				next_hit.held_started = 2
				hit_history_ptrs[lane] += 1
				note_judged.emit(lane, state, next_hit)
				print(lane, ": ", str(round(diff_time_ms)), "dms (hold end)")
	else:
		if next_hit.note_data.hold > 0.0:
			if next_hit.held_started == 0:
				# FIXME: Adding 0.001 is a dirty hack that will not play well once the judgement system becomes fully configurable!
				next_hit.was_hit_offset_ms = absf(timing_for_bad_ms) + 0.001
				next_hit.interacted_as = 1
				next_hit.held_started = 1
				note_judged.emit(lane, state, next_hit)
				print(lane, ": Missed (hold start)")
			else:
				next_hit.was_let_go_offset_ms = absf(timing_for_bad_ms) + 0.001
				next_hit.interacted_as = 1
				next_hit.held_started = 2
				hit_history_ptrs[lane] += 1
				note_judged.emit(lane, state, next_hit)
				print(lane, ": Missed (hold end)")
		else:
			next_hit.was_hit_offset_ms = absf(timing_for_bad_ms) + 0.001
			next_hit.interacted_as = 1
			hit_history_ptrs[lane] += 1
			note_judged.emit(lane, state, next_hit)
			print(lane, ": Missed")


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
		play_position, current_chart.footer.var_bpm, playback_speed, get_audio_offset_ms()
	) # FIXME: Seems to be broken?


func inc_play_position_s(dt: float) -> void:
	set_play_position_s(play_position + dt)


func _ready() -> void:
	key_press.connect(on_key_press)
	#load_chart.call_deferred(GamePathHelper.get_charts_pth()[0]) # FIXME: Needs to be dynamically loaded eventually
	load_chart.call_deferred(GamePathHelper.get_abs_game_directory().path_join("songs/asdf/EXH.sbc")) 


var _last_dt: float = 0.0


func _process(delta: float) -> void:
	if is_playing:
		inc_play_position_s(delta * playback_speed)
		for lane in hit_history_data:
			if hit_history_ptrs[lane] >= hit_history_data[lane].size():
				continue
			var next_hit: NoteHitData = hit_history_data[lane][hit_history_ptrs[lane]]
			if next_hit.note_data.hold > 0.0:
				if next_hit.held_started == 0:
					var diff_time_ms: float = (
						(
							play_position
							- (
								GdChartHelper
								. get_play_position_s_from_current_beat(
									next_hit.note_data.beat,
									current_chart.footer.var_bpm,
									playback_speed,
									get_audio_offset_ms(),
								)
							)
						)
						* 1000.0
					)
					if diff_time_ms > timing_for_miss_ms:
						try_judge(lane, InputState.NONE)
				else:
					var diff_time_ms: float = (
						(
							play_position
							- (
								GdChartHelper
								. get_play_position_s_from_current_beat(
									next_hit.note_data.beat + next_hit.note_data.hold,
									current_chart.footer.var_bpm,
									playback_speed,
									get_audio_offset_ms(),
								)
							)
						)
						* 1000.0
					)
					if diff_time_ms > timing_for_miss_ms:
						try_judge(lane, InputState.NONE)
			else:
				match lane:
					&"ll", &"lr":
						var diff_time_ms: float = (
							(
								play_position
								- (
									GdChartHelper
									. get_play_position_s_from_current_beat(
										next_hit.note_data.beat,
										current_chart.footer.var_bpm,
										playback_speed,
										get_audio_offset_ms(),
									)
								)
							)
							* 1000.0
						)
						if diff_time_ms > timing_for_miss_ms:
							try_judge(lane, InputState.NONE)
						elif diff_time_ms > 0.0:
							if lane == &"ll" and current_slam_direction == SlamDirection.LEFT:
								try_judge(lane, InputState.DOWN)
							elif lane == &"lr" and current_slam_direction == SlamDirection.RIGHT:
								try_judge(lane, InputState.DOWN)
					_:
						var diff_time_ms: float = (
							(
								play_position
								- (
									GdChartHelper
									. get_play_position_s_from_current_beat(
										next_hit.note_data.beat,
										current_chart.footer.var_bpm,
										playback_speed,
										get_audio_offset_ms(),
									)
								)
							)
							* 1000.0
						)
						if diff_time_ms > timing_for_miss_ms:
							try_judge(lane, InputState.NONE)
	_last_dt = delta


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
