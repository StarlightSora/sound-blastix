class_name GameplayVisual
extends Node

var core: GameplayCore ## Must be set externally ASAP!
var cfg_modifiers: Dictionary[StringName, Variant]


func on_core_setup_finished() -> void:
	pass


@warning_ignore("unused_parameter")
## (float) -> void
func update_render(delta: float) -> void:
	pass


@warning_ignore("unused_parameter")
## (StringName, GameplayCore.InputState) -> void
func handle_input(lane: StringName, state: GameplayCore.InputState) -> void:
	pass


@warning_ignore("unused_parameter")
## (StringName, GameplayCore.InputState, NoteHitData) -> void
func do_hit_feedback(
	lane: StringName,
	state: GameplayCore.InputState,
	hit_data: NoteHitData,
) -> void:
	pass


@warning_ignore("unused_parameter")
## (GameplayCore.SlamDirection) -> void
func on_active_slam_direction_changed(direction: GameplayCore.SlamDirection) -> void:
	pass


@warning_ignore("unused_parameter")
## (String) -> void
func on_chart_pth_loaded(chart_pth: String) -> void:
	pass


## () -> void
func on_chart_playback_resumed() -> void:
	pass


## () -> void
func on_chart_playback_paused() -> void:
	pass


## () -> void:
func on_force_quit_request() -> void:
	pass


@warning_ignore("unused_parameter")
## (float) -> void
func on_process(delta: float) -> void:
	pass
