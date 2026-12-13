
extends Node

# var settings := Dictionary({})

const TEST_LEVEL = "songs/test_pack/calibration/calibration.sbc"
var _selected_level: String

func _ready() -> void:
	print("Loaded Game Manager")
	# load the test level
	# set_level_path(GamePathHelper.get_abs_game_directory().path_join(TEST_LEVEL))

# TODO: maybe level path validation before loading?
func set_level_path(level_path: String) -> void:
	_selected_level = level_path

func get_level_path() -> String:
	return _selected_level
