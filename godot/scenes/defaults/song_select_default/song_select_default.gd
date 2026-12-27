extends SongSelect

const SONGS_FOLDER = "songs"

var current_look_pth_slice: PackedStringArray = PackedStringArray()
var chart_data: GdChartData
var chart_pth: String
var chart_pth_rel: String
var search_box: LineEdit
## RecursiveSelf: Dictionary<{
##    &"data": Dictionary<StringName, Variant>,
##    &"children": Dictionary<StringName, Dictionary<String, TreeItem or RecursiveSelf>>,
## }>
var tree_view: Dictionary[StringName, Variant] = { }

var file_folder_button_template: PackedScene = load("uid://doy6mio7uqwet")


func get_or_make_tree_node(slice: PackedStringArray, idx: int, focus: Dictionary) -> Dictionary:
	var slice_size := slice.size()
	if idx >= slice_size:
		return focus
	var next_ident: StringName = slice[idx]
	if not focus[&"children"].has(next_ident):
		var data_dict: Dictionary[StringName, Variant] = { &"is_chart": false } #&"is_dir": idx-1 < slice_size
		focus[&"children"].set(next_ident, { &"data": data_dict, &"children": { } })
	return get_or_make_tree_node(slice, idx + 1, focus[&"children"][next_ident])


## return value can be an empty dictionary if not found;
## check with Dictionary.is_empty()
func get_tree_view_entry(slice: PackedStringArray, idx: int, focus: Dictionary) -> Dictionary:
	if idx >= slice.size():
		return focus
	var next_ident: StringName = slice[idx]
	if focus[&"children"].has(next_ident):
		return get_tree_view_entry(slice, idx + 1, focus[&"children"][next_ident])
	else:
		return { }


func rescan() -> void:
	var charts_pth := GamePathHelper.get_abs_game_directory().path_join(SONGS_FOLDER)
	#var charts_dir := DirAccess.open(charts_pth)
	#var ref_pth := charts_dir.get_current_dir()
	var db_handle := SongSelectDbHandle.from_dir_pth(charts_pth)
	var charts_list := db_handle.get_all_pths_into_arr() #GamePathHelper.get_charts_pth(charts_dir)
	# FIXME: This causes a slight lag spike. maybe because we convert it to a vdict before receiving?
	#var charts_data_dict := db_handle.get_all_cache_into_dict()
	tree_view.clear()
	tree_view.set(&"data", { &"is_chart": false })
	tree_view.set(&"children", { })
	var first := false
	for chart_entry_local in charts_list: #charts_data_dict:
		#var v := charts_data_dict[chart_entry_local]
		var localized_slice := chart_entry_local.split("/")
		var chart_entry_global := charts_pth.path_join(chart_entry_local)
		var tree_view_entry: Dictionary = get_or_make_tree_node(localized_slice, 0, tree_view)
		tree_view_entry[&"data"].set(&"abs_pth", chart_entry_global)
		tree_view_entry[&"data"].set(&"is_chart", true)
		#tree_view_entry[&"data"][&"item"].set_text(0, "%s [%.2f*]" % [v["audio_title_original"], v["star_difficulty"]])
		if not first:
			first = true
			chart_data = GdChartData.from_cfg_path(chart_entry_global)
			chart_pth = chart_entry_global
			chart_pth_rel = chart_entry_local
			if chart_data:
				display_chart_info()
			else:
				push_warning("GdChartData.from_cfg_path failed")
	reload_right_view()


func reload_right_view() -> void:
	for child in %DirFileFolderList.get_children():
		child.queue_free()
	var tree_node := get_tree_view_entry(current_look_pth_slice, 0, tree_view)
	if tree_node.is_empty():
		push_warning("tree_node was empty")
		return
	if not current_look_pth_slice.is_empty():
		var to_parent: Button = file_folder_button_template.instantiate().bootstrap()
		to_parent.set_display_name("↑ Parent Directory ↑")
		to_parent.pressed.connect(
			func() -> void:
				current_look_pth_slice = current_look_pth_slice.slice(0, -2)
				reload_right_view(),
		)
		%DirFileFolderList.add_child(to_parent)
	for key: String in tree_node[&"children"]:
		var value: Dictionary = tree_node[&"children"][key]
		var node_button: Button = file_folder_button_template.instantiate().bootstrap()
		node_button.set_display_name(key)
		if value[&"data"][&"is_chart"]:
			pass
		else:
			node_button.pressed.connect(
				func() -> void:
					current_look_pth_slice.push_back(key)
					reload_right_view(),
			)
		%DirFileFolderList.add_child(node_button)


func display_chart_info() -> void:
	var star_difficulty := JudgementProvider.get_star_difficulty_from_kson_difficulty(
		chart_data.header.difficulty_rating
	)
	var min_bpm: float = INF
	var max_bpm: float = 0.0
	for entry in chart_data.footer.var_bpm:
		var local_bpm := entry.bpm
		if local_bpm < min_bpm:
			min_bpm = local_bpm
		if local_bpm > max_bpm:
			max_bpm = local_bpm
	$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/DifficultyPanel/DifficultyText.text \
			= "[b]%.2f[/b] [img=22]uid://dkiv6vagb02ls[/img]" % star_difficulty
	$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/SongNamePanel/SongNameText.text \
			= "[color=ffaaff][b]%s[/b][/color]" % chart_data.header.audio_title_original # TODO: use _locale
	$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/SongArtistPanel/SongArtistText.text \
			= "[color=ffaaff][b]Artist[/b][/color] %s" % chart_data.header.audio_artist
	$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/ChartAuthorPanel/ChartAuthorText.text \
			= "[color=ffaaff][b]Effected By[/b][/color] %s" % chart_data.header.effect_author
	$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/ChartPathPanel/ChartPathText.text \
			= chart_pth_rel
	$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/SongBpmPanel/SongBpmText.text \
			= "[color=ffaaff][b]BPM[/b][/color] %s" % \
			(
				str(min_bpm as int)
				if min_bpm == max_bpm
				else (str(min_bpm as int) + "~" + str(max_bpm as int))
			)
	var jacket_filename := chart_data.header.jacket_path
	var jacket_pth := chart_pth.get_base_dir().path_join(jacket_filename)
	if FileAccess.file_exists(jacket_pth):
		var image_jacket := Image.load_from_file(jacket_pth)
		var img_tex := ImageTexture.create_from_image(image_jacket)
		$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/JacketIcon/Panel/TextureRect.texture = img_tex
	else:
		$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/JacketIcon/Panel/TextureRect.texture = PlaceholderTexture2D.new()


func _on_search_box_text_changed(_changed_to: String) -> void:
	# TODO: This UI needs a refactor to be a shallow list or something instead
	pass


func _ready() -> void:
	search_box = $UiMain/HBoxContainer/ChartListSide/VBoxContainer/SearchBar/VBoxContainer/HBoxContainer/Top/SearchMain
	call_deferred(&"rescan")
	search_box.text_changed.connect(_on_search_box_text_changed)


func _input(event: InputEvent) -> void:
	if event is InputEventKey:
		if event.is_action_pressed(&"menu_ok"):
			# TODO: Should be switch to change_scene_to_node?
			if chart_data and chart_pth:
				GameManagerAutoload.set_level_path(chart_pth)
				print("switching to GameplayMain...")
				get_tree().change_scene_to_file("uid://eeo52ar1xcsx")
		elif event.is_action_pressed(&"menu_back"):
			print("Switching to HomeScreen...")
			get_tree().change_scene_to_file("uid://bf3o1gyikxv21")
