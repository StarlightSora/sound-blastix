extends HomeScreen

var output_tooltip: Label
var play_button: Button
var popup: Control

var judgement_provider: JudgementProvider


func _ready() -> void:
	# Two-phase initialization sucks, but is necessary due to gdext's limitations with virtual functions
	# We cannot have a virtual factory function as it is static and we will crash
	# *.toml files are included in the non-resource file filter for export presets, so this should work even when exported
	judgement_provider = JudgementProvider.new()
	# TODO: load from config instead
	judgement_provider._write_toml_string(
		FileAccess.get_file_as_string("res://helpers/defaults/judgement_provider_default.toml")
	)

	output_tooltip = $UIMain/StatusMargin/StatusBar/OutputTooltip
	output_tooltip.text = ""
	popup = $UIMain/Popup
	popup.visible = false
	GameManagerAutoload.task_output_message.connect(_on_task_output_message)
	$UIMain/MainMargin/VBoxContainer/Header/VBoxContainer/VersionCtrl/Version \
			.text = "« Version %s »" % ProjectSettings.get_setting(
		"application/config/version",
		"UNKNOWN",
	)
	play_button = $UIMain/MainMargin/VBoxContainer/Body/MarginContainer/VBoxContainer/PlayPrompt/Button
	_on_busy_status_changed(GameManagerAutoload.is_busy)
	GameManagerAutoload.busy_status_changed.connect(_on_busy_status_changed)
	play_button.pressed.connect(_on_play_button_pressed)
	$UIMain/MainMargin/VBoxContainer/Body/MarginContainer/VBoxContainer/ImportPrompt/Button \
			.pressed \
			.connect(
		func() -> void:
			popup.visible = true,
	)
	$UIMain/Popup/PopupCenter/MarginContainer/VBoxContainer/Footer/HBoxContainer/Cancel \
			.pressed \
			.connect(
		func() -> void:
			popup.visible = false,
	)
	$UIMain/Popup/PopupCenter/MarginContainer/VBoxContainer/Footer/HBoxContainer/All \
			.pressed \
			.connect(
		func() -> void:
			if not GameManagerAutoload.is_busy:
				GameManagerAutoload.migrate_kson_charts(0) # Full
				popup.visible = false,
	)
	$UIMain/Popup/PopupCenter/MarginContainer/VBoxContainer/Footer/HBoxContainer/Selective \
			.pressed \
			.connect(
		func() -> void:
			if not GameManagerAutoload.is_busy:
				GameManagerAutoload.migrate_kson_charts(1) # ChartsOnly
				popup.visible = false,
	)


func _on_busy_status_changed(new_status: bool) -> void:
	if new_status:
		play_button.text = "Loading"
		play_button.disabled = true
		$UIMain/Popup/PopupCenter/MarginContainer/VBoxContainer/Footer/HBoxContainer/All.disabled = true
		$UIMain/Popup/PopupCenter/MarginContainer/VBoxContainer/Footer/HBoxContainer/Selective.disabled = true
	else:
		play_button.text = "Play"
		play_button.disabled = false
		$UIMain/Popup/PopupCenter/MarginContainer/VBoxContainer/Footer/HBoxContainer/All.disabled = false
		$UIMain/Popup/PopupCenter/MarginContainer/VBoxContainer/Footer/HBoxContainer/Selective.disabled = false


func _on_play_button_pressed() -> void:
	if not GameManagerAutoload.is_busy:
		var song_select_pck: PackedScene = load("uid://ett45cprl75m")
		var song_select_node: SongSelect = song_select_pck.instantiate()
		song_select_node.inject_data(judgement_provider)
		get_tree().change_scene_to_node(song_select_node)


func _on_task_output_message(
	channel_ident: StringName,
	channel_variant: GameManagerAutoload.ChannelVariant,
	message: String,
	progress_hint: float,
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
