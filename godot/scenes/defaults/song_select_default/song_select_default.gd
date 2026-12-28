extends SongSelect

const SONGS_FOLDER = "songs"
const TARGET_PROCESSING_TIME_USEC_PER_FRAME: int = 50000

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
var charts_data_dict: Dictionary

var dir_file_folder_scroll: ScrollContainer
var dir_file_folder_list: VBoxContainer
var file_folder_button_template: PackedScene = load("uid://doy6mio7uqwet")
var diff_view_template: PackedScene = load("uid://qubyv50kbvg")

var last_focused_file_folder_button: Button
var cur_diff_view: MarginContainer


func get_display_difficulty_text(display_difficulty_text: String) -> String:
	if not display_difficulty_text:
		return "Unknown"
	return display_difficulty_text


func get_or_make_tree_node(slice: PackedStringArray, idx: int, focus: Dictionary) -> Dictionary:
	var slice_size := slice.size()
	if idx >= slice_size:
		return focus
	var next_ident: StringName = slice[idx]
	if not focus[&"children"].has(next_ident):
		var data_dict: Dictionary[StringName, Variant] = { &"is_chart": false }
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
	charts_data_dict = db_handle.get_all_cache_into_dict()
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


var reload_right_view_job_id := 0


# async
var rrv_busy: bool = false


func reload_right_view() -> void:
	reload_right_view_job_id += 1
	rrv_busy = true
	await get_tree().process_frame
	last_focused_file_folder_button = null
	#var db_handle := SongSelectDbHandle.from_dir_pth(
	#	GamePathHelper.get_abs_game_directory().path_join(SONGS_FOLDER)
	#)
	var rld_jid_cache := reload_right_view_job_id
	clear_cur_diff_view()
	for child in dir_file_folder_list.get_children():
		child.queue_free()
	var tree_node := get_tree_view_entry(current_look_pth_slice, 0, tree_view)
	if tree_node.is_empty():
		push_warning("tree_node was empty")
		return
	if not current_look_pth_slice.is_empty():
		var dir_name := current_look_pth_slice.get(current_look_pth_slice.size() - 1)
		var to_parent: Button = file_folder_button_template.instantiate().bootstrap(dir_name)
		to_parent.set_display_name("↖ " + dir_name)
		to_parent.pressed.connect(
			func() -> void:
				clear_cur_diff_view()
				if rrv_busy:
					return
				current_look_pth_slice = current_look_pth_slice.slice(0, -1)
				reload_right_view(),
		)
		to_parent.mouse_entered.connect(
			func() -> void:
				clear_cur_diff_view()
				pop_open_change(to_parent),
		)
		dir_file_folder_list.add_child(to_parent)
	else:
		var to_parent: Button = file_folder_button_template.instantiate().bootstrap("root")
		to_parent.set_display_name("※ Root Directory")
		to_parent.mouse_entered.connect(
			func() -> void:
				clear_cur_diff_view()
				pop_open_change(to_parent),
		)
		dir_file_folder_list.add_child(to_parent)
	var acu_time := 0
	for key: String in tree_node[&"children"]:
		var t0 := Time.get_ticks_usec()
		var value: Dictionary = tree_node[&"children"][key]
		var is_non_recursive: bool = true
		var first_entry_ekey: String = ""
		for ekey: String in tree_node[&"children"][key][&"children"]:
			if not tree_node[&"children"][key][&"children"][ekey][&"data"][&"is_chart"]:
				is_non_recursive = false
				break
			elif not first_entry_ekey:
				first_entry_ekey = ekey
		var node_button: Button = file_folder_button_template.instantiate().bootstrap(key)
		if value[&"data"][&"is_chart"]:
			var asdf := current_look_pth_slice.duplicate()
			asdf.append(key)
			var pth_asdf := "/".join(asdf)
			var child_star_diff: float = charts_data_dict[pth_asdf][&"star_difficulty"]
			var child_sd_color := judgement_provider._get_star_difficulty_color(child_star_diff)
			node_button.set_display_name(
				get_display_difficulty_text(charts_data_dict[pth_asdf][&"difficulty_text"])
			)
			node_button.set_star_difficulty_text(child_star_diff)
			node_button.set_star_difficulty_color(child_sd_color)
			node_button.mouse_entered.connect(
				func() -> void:
					clear_cur_diff_view()
					chart_data = GdChartData.from_cfg_path(value[&"data"][&"abs_pth"])
					chart_pth = value[&"data"][&"abs_pth"]
					chart_pth_rel = pth_asdf
					display_chart_info(),
			)
		elif is_non_recursive and first_entry_ekey:
			var asdf := current_look_pth_slice.duplicate()
			asdf.append(key)
			#asdf.append(first_entry_ekey)
			var pth_asdf := "/".join(asdf)
			node_button.set_display_name(
				charts_data_dict[pth_asdf.path_join(first_entry_ekey)][&"audio_title_original"]
			)
			node_button.mouse_entered.connect(
				func() -> void:
					var diffs: Array[Dictionary] = []
					for child_key: String in value[&"children"]:
						var child_pth := pth_asdf.path_join(child_key)
						var child_display_diff := get_display_difficulty_text(
							charts_data_dict[child_pth][&"difficulty_text"]
						)
						var child_star_diff: float = charts_data_dict[child_pth][&"star_difficulty"]
						var child_sd_color := judgement_provider._get_star_difficulty_color(
							child_star_diff
						)
						diffs.push_back(
							{
								&"text": "%s %.2f [img=14]uid://dkiv6vagb02ls[/img]"
								% [child_display_diff, child_star_diff],
								&"color": child_sd_color,
								&"diff": child_star_diff,
								&"file": child_key,
							}
						)
					diffs.sort_custom(
						func(a: Dictionary, b: Dictionary) -> bool:
							if a[&"diff"] < b[&"diff"]:
								return true
							return false,
					)
					var cdv_main_buts: Array = get_cur_diff_view(diffs, node_button)
					var cdv_main: MarginContainer = cdv_main_buts[0]
					if not cdv_main.get_parent():
						dir_file_folder_list.add_child(cdv_main)
					var this_idx := node_button.get_index()
					if cdv_main.get_index() > this_idx:
						this_idx += 1
					dir_file_folder_list.move_child(cdv_main, this_idx)
					var cdv_buts: Array[Button] = cdv_main_buts[1]
					for idx in range(diffs.size()):
						var but := cdv_buts[idx]
						but.mouse_entered.connect(
							func() -> void:
								chart_data = GdChartData.from_cfg_path(
									value[&"children"][diffs[idx][&"file"]][&"data"][&"abs_pth"]
								)
								chart_pth = value[&"children"][diffs[idx][&"file"]][&"data"][
									&"abs_pth"
								]
								chart_pth_rel = pth_asdf.path_join(diffs[idx][&"file"])
								display_chart_info(),
						)
				#chart_data = GdChartData.from_cfg_path(
				#	value[&"children"][first_entry_ekey][&"data"][&"abs_pth"]
				#)
				#chart_pth = value[&"children"][first_entry_ekey][&"data"][&"abs_pth"]
				#chart_pth_rel = pth_asdf
				#display_chart_info(),
			)
		else:
			node_button.set_display_name("→ " + key)
			node_button.mouse_entered.connect(
				func() -> void:
					clear_cur_diff_view(),
			)
		node_button.mouse_entered.connect(
			func() -> void:
				pop_open_change(node_button),
		)
		if not value[&"data"][&"is_chart"]:
			node_button.pressed.connect(
				func() -> void:
					if rrv_busy:
						return
					current_look_pth_slice.push_back(key)
					reload_right_view(),
			)
		dir_file_folder_list.add_child(node_button)
		var t1 := Time.get_ticks_usec()
		acu_time += (t1 - t0)
		if rld_jid_cache != reload_right_view_job_id:
			break
		if acu_time > TARGET_PROCESSING_TIME_USEC_PER_FRAME:
			acu_time -= TARGET_PROCESSING_TIME_USEC_PER_FRAME
			await get_tree().process_frame
	rrv_busy = false


func pop_open_change(to: Button) -> void:
	if last_focused_file_folder_button:
		last_focused_file_folder_button.pop_close()
	to.pop_open()
	#var this_idx := to.get_index()
	#if this_idx > last_focused_file_folder_idx:
	#	if cur_diff_view:
	#		dir_file_folder_scroll.scroll_vertical -= cur_diff_view.size.y as int
	last_focused_file_folder_button = to


func clear_cur_diff_view() -> void:
	if cur_diff_view:
		cur_diff_view.queue_free()
		cur_diff_view = null


func get_cur_diff_view(with_difficulties: Array[Dictionary], from_node_button: Button) -> Array:
	if not cur_diff_view:
		cur_diff_view = diff_view_template.instantiate()
	var buts: Array[Button] = cur_diff_view.reinit(
		with_difficulties,
		last_focused_file_folder_button == from_node_button,
	)
	return [cur_diff_view, buts]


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
			= "%s [b]%.2f[/b] [img=22]uid://dkiv6vagb02ls[/img]" % [
		get_display_difficulty_text(chart_data.header.difficulty_text),
		star_difficulty,
	]
	$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/DifficultyPanel/DifficultyText.modulate \
			= judgement_provider._get_star_difficulty_color(star_difficulty)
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


func then_boot() -> void:
	rescan()


func _on_search_box_text_changed(changed_to: String) -> void:
	clear_cur_diff_view()
	if changed_to.begins_with("lit:"):
		var slice := changed_to.trim_prefix("lit:")
		var regex := RegEx.create_from_string(slice)
		for child: Control in dir_file_folder_list.get_children():
			if child.get_meta(&"searchable", false):
				var searched := regex.search(child.get_meta(&"lit_name", ""))
				if searched:
					child.visible = true
				else:
					child.visible = false
	else:
		var regex := RegEx.create_from_string(changed_to)
		for child: Control in dir_file_folder_list.get_children():
			if child.get_meta(&"searchable", false):
				var searched := regex.search(child.get_meta(&"display_name", ""))
				if searched:
					child.visible = true
				else:
					child.visible = false


func _ready() -> void:
	judgement_provider = JudgementProvider.new()
	judgement_provider._write_toml_string(
		FileAccess.get_file_as_string("res://helpers/defaults/judgement_provider_default.toml")
	)
	dir_file_folder_scroll = $UiMain/HBoxContainer/ChartListSide/VBoxContainer/ScrollContainer
	dir_file_folder_list = $UiMain/HBoxContainer/ChartListSide/VBoxContainer/ScrollContainer/DirFileFolderList
	search_box = $UiMain/HBoxContainer/ChartListSide/VBoxContainer/SearchBar/VBoxContainer/HBoxContainer/Top/SearchMain
	call_deferred(&"then_boot")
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
