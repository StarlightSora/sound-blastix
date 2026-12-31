extends Node3D

var core: GameplayCore
var visual: GameplayVisual

var cfg_modifiers: Dictionary[StringName, Variant] = {
	&"hi_speed_cfg": { &"multiplier": 5.0, &"scale_by_bpm": false, &"reference_bpm": 120.0 },
	&"clear_gauge_cfg": {
		&"display_name": "Ascensive",
		# nofail, easy, normal, hard, veryhard, insane / monotonic, dynamic / constant, ascending, descending
		&"attribute_hints": [&"normal", &"dynamic", &"ascending"],
		&"gain_rate": 2.5,
		&"gain_rate_absolute": false,
		&"drain_rate": 20.0,
		&"drain_rate_absolute": false,
		&"idle_rate": 0.0,
		&"idle_rate_absolute": false,
		&"start_percent": 1.0,
		&"pass_threshold_percent": 70.0,
		# [ [minimum_accuracy, scale], ... ]
		&"hit_accuracy_scaling": [[100.0, 1.0], [0.01, 0.25], [-INF, -1.0]],
		&"idle_delta_active_threshold_percent": 10.0,
		&"instant_fail_on_empty": true,
	},
	&"backup_gauge": true,
	&"backup_gauge_cfg": {
		&"display_name": "NoFail",
		&"attribute_hints": [&"nofail", &"monotonic", &"constant"],
		&"gain_rate": 0.0,
		&"gain_rate_absolute": false,
		&"drain_rate": 0.0,
		&"drain_rate_absolute": false,
		&"idle_rate": 0.0,
		&"idle_rate_absolute": false,
		&"start_percent": 100.0,
		&"pass_threshold_percent": 0.0,
		&"hit_accuracy_scaling": [[-INF, 1.0]],
		&"idle_delta_active_threshold_percent": 100.0,
		&"instant_fail_on_empty": false,
	},
	&"metronome": true,
	&"beat_visualizer": true,
	&"static_playback_speed": false,
	&"static_playback_speed_cfg": { &"mutiplier": 0.7 },
	&"approach_mode": false,
	&"approach_mode_cfg": { &"behavior": &"quad" },
	&"judgement_strictness": false,
	&"judgement_strictness_cfg": { &"dilate_dt_by": 1.5 },
	&"note_hit_sound": true,
}


func _ready() -> void:
	core = $GameplayCore
	core.cfg_modifiers = cfg_modifiers
	# TODO: Make this be set by SongSelect instead
	core.judgement_provider = JudgementProvider.new()
	core.judgement_provider._write_toml_string(
		FileAccess.get_file_as_string("res://helpers/defaults/judgement_provider_default.toml")
	)
	core.on_core_setup_finished()
	visual = $GameplayVisual
	visual.core = core
	visual.cfg_modifiers = cfg_modifiers
	visual.on_core_setup_finished()

	# TODO: Stop hardcoding this?
	var stock_gauges: Array = AnyTomlConverter.arbitrary_toml_to_dict(
		FileAccess.get_file_as_string("res://helpers/defaults/stock_gauges.toml")
	)[&"gauges"]
	cfg_modifiers[&"clear_gauge_cfg"] = stock_gauges[3]
	cfg_modifiers[&"backup_gauge_cfg"] = stock_gauges[2]

	core.key_press.connect(
		func(lane: StringName, state: GameplayCore.InputState) -> void:
			visual.handle_input(lane, state),
	)
	core.note_judged.connect(
		func(lane: StringName, state: GameplayCore.InputState, hit_data: NoteHitData) -> void:
			visual.do_hit_feedback(lane, state, hit_data),
	)
	core.active_slam_direction_changed.connect(
		func(direction: GameplayCore.SlamDirection) -> void:
			visual.on_active_slam_direction_changed(direction),
	)
	core.chart_pth_loaded.connect(
		func(chart_pth: String) -> void:
			visual.on_chart_pth_loaded(chart_pth),
	)
	core.force_quit_request.connect(
		func() -> void:
			visual.on_force_quit_request(),
	)
	core.chart_playback_resumed.connect(
		func() -> void:
			visual.on_chart_playback_resumed(),
	)
	core.chart_playback_paused.connect(
		func() -> void:
			visual.on_chart_playback_paused(),
	)

	await get_tree().create_timer(2.0).timeout
	core.playback_resume()


func _process(delta: float) -> void:
	core.on_process(delta)
	visual.on_process(delta)
