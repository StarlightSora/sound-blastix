extends Node

@onready var StartButton := $MainMenu_ButtonStart
@onready var RefreshButton := $MainMenu_LevelExplorer/RefreshLevels
@onready var LevelList_GUI := $MainMenu_LevelExplorer/LevelList

func _ready() -> void:
	RefreshButton.pressed.connect(_on_refreshbutton_pressed)
	StartButton.pressed.connect(_on_startbutton_pressed)
	_on_refreshbutton_pressed()

func _on_startbutton_pressed() -> void:
	var _levelindexarray: PackedInt32Array = LevelList_GUI.get_selected_items()
	if _levelindexarray.size() > 0:
		var _levelindex: int = _levelindexarray[0] as int
		GameManager_Autoload.SetLevelPath(LevelList_GUI.get_item_text(_levelindex))
		get_tree().change_scene_to_file("res://scenes/gameplay_main.tscn")
		
func _on_refreshbutton_pressed() -> void:
	LevelList_GUI.clear()
	var LevelDir:= DirAccess.open(GamePathHelper.get_abs_game_directory().path_join("songs"))
	var LevelList := GamePathHelper.get_charts_pth(LevelDir)
	var LevelList_Meta := {} # for future metadata
	for Level in LevelList:
		LevelList_GUI.add_item(Level)
