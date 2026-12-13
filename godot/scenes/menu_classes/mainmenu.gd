extends Node

@onready var start_button := $MainMenu_ButtonStart
@onready var refresh_button := $MainMenu_LevelExplorer/RefreshLevels
@onready var level_list_gui := $MainMenu_LevelExplorer/LevelList

func _ready() -> void:
	refresh_button.pressed.connect(_on_refresh_button_pressed)
	start_button.pressed.connect(_on_start_button_pressed)
	_on_refresh_button_pressed()

func _on_start_button_pressed() -> void:
	var _level_index_array: PackedInt32Array = level_list_gui.get_selected_items()
	if _level_index_array.size() > 0:
		var _level_index: int = _level_index_array[0] as int
		GameManager_Autoload.set_level_path(level_list_gui.get_item_text(_level_index))
		get_tree().change_scene_to_file("res://scenes/gameplay_main.tscn")
		
func _on_refresh_button_pressed() -> void:
	level_list_gui.clear()
	var level_dir:= DirAccess.open(GamePathHelper.get_abs_game_directory().path_join("songs"))
	var level_list := GamePathHelper.get_charts_pth(level_dir)
	var level_list_metadata := {} # for future metadata
	for level in level_list:
		level_list_gui.add_item(level)
