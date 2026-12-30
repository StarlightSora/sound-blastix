extends Node3D

var core: GameplayCore
var visual: GameplayVisual

var cfg_modifiers: Dictionary[StringName, Variant] = {
	&"hi_speed_cfg": { &"multiplier": 5.0 },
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

	await get_tree().create_timer(2.0).timeout
	# TODO: Move this to a damn method
	core.is_playing = true
	core.timing_offset_inst.hardware_offset_ms = AudioServer.get_output_latency() * 1000.0
	core.timing_offset_inst.mix_offset_ms = AudioServer.get_time_to_next_mix() * 1000.0
	visual.chart_playback_started()


func _process(delta: float) -> void:
	core.on_process(delta)
	visual.on_process(delta)
