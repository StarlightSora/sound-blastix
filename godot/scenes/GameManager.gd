
extends Node

# var Settings := Dictionary({})

const TEST_LEVEL = "songs/test_pack/calibration/calibration.sbc"
var _selectedLevel: String

func _ready() -> void:
	print("Loaded Game Manager")
	# load the test level
	# SetLevelPath(GamePathHelper.get_abs_game_directory().path_join(TEST_LEVEL))

func SetLevelPath(LevelPath: String) -> void:
	_selectedLevel = LevelPath

func GetLevelPath() -> String:
	return _selectedLevel
