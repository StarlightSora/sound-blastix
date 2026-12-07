class_name GameplayVisual
extends Node

var core: GameplayCore  ## Must be set externally ASAP!

@warning_ignore("unused_parameter")
func update_render(delta: float) -> void:
	pass


@warning_ignore("unused_parameter")
func handle_input(lane: StringName, state: GameplayCore.InputState) -> void:
	pass


@warning_ignore("unused_parameter")
func do_hit_feedback(
	lane: StringName, state: GameplayCore.InputState, hit_data: NoteHitData
) -> void:
	pass


@warning_ignore("unused_parameter")
func on_active_slam_direction_changed(direction: GameplayCore.SlamDirection) -> void:
	pass


@warning_ignore("unused_parameter")
func on_chart_pth_loaded(chart_pth: String) -> void:
	pass


func chart_playback_started() -> void:
	pass


func chart_playback_stopped() -> void:
	pass
