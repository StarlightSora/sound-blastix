extends HomeScreen

var output_tooltip: Label
var play_button: Button

func _ready() -> void:
	output_tooltip = $UIMain/StatusMargin/StatusBar/OutputTooltip
	output_tooltip.text = ""
	GameManagerAutoload.task_output_message.connect(_on_task_output_message)
	$UIMain/MainMargin/VBoxContainer/Header/VBoxContainer/VersionCtrl/Version \
		.text = "« Version %s »" % ProjectSettings.get_setting("application/config/version", "UNKNOWN")
	play_button = $UIMain/MainMargin/VBoxContainer/Body/MarginContainer/VBoxContainer/PlayPrompt/Button
	_on_busy_status_changed(GameManagerAutoload.is_busy)
	GameManagerAutoload.busy_status_changed.connect(_on_busy_status_changed)
	play_button.pressed.connect(_on_play_button_pressed)
	$UIMain/MainMargin/VBoxContainer/Body/MarginContainer/VBoxContainer/ImportPrompt/Button.pressed.connect(_on_import_button_pressed)

func _on_busy_status_changed(new_status: bool) -> void:
	if new_status:
		play_button.text = "Loading"
	else:
		play_button.text = "Play"

func _on_play_button_pressed() -> void:
	if not GameManagerAutoload.is_busy:
		# TODO: Do we need to do some staging logic when we go to the song selector?
		get_tree().change_scene_to_file("uid://ett45cprl75m")

func _on_import_button_pressed() -> void:
	if not GameManagerAutoload.is_busy:
		GameManagerAutoload.migrate_kson_charts()

func _on_task_output_message(
	channel_ident: StringName,
	channel_variant: GameManagerAutoload.ChannelVariant,
	message: String,
	progress_hint: float
) -> void:
	match channel_variant:
		GameManagerAutoload.ChannelVariant.VRB:
			return
		GameManagerAutoload.ChannelVariant.OUT:
			output_tooltip.label_settings.font_color = Color(1.0, 1.0, 1.0)
		GameManagerAutoload.ChannelVariant.WRN:
			output_tooltip.label_settings.font_color = Color(1.0, 1.0, 0.5)
		GameManagerAutoload.ChannelVariant.ERR:
			output_tooltip.label_settings.font_color = Color(1.0, 0.5, 0.5)
	if progress_hint == 1.0:
		output_tooltip.text = ""
		return
	match channel_ident:
		&"ready", &"rescan_for_charts", &"migrate_kson_charts":
			output_tooltip.text = "Working, please wait... " + message
