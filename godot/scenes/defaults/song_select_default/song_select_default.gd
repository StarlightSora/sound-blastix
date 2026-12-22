extends SongSelect

const SONGS_FOLDER = "songs"

var chart_data: GdChartData
var chart_pth: String
var tree_node: Tree
## RecursiveSelf: Dictionary<{
##    &"data": Dictionary<StringName, Variant>,
##    &"children": Dictionary<StringName, Dictionary<String, TreeItem or RecursiveSelf>>,
## }>
var tree_view: Dictionary[StringName, Variant] = {}

# TODO: move to Rust so others can benefit from this?
# FIXME: localize_pth_as_packed is added to GamePathHelper
func localize_pth_as_slice(glb_pth: String, ref_pth: String) -> PackedStringArray:
	var final_slice: PackedStringArray = []
	var glb_slice := glb_pth.split("/")
	var ref_slice := ref_pth.split("/")
	var common_depth := -1
	for i in ref_slice.size():
		if glb_slice[i] == ref_slice[i]:
			common_depth = i
			continue
		else:
			break
	for i in range(common_depth + 1, ref_slice.size()):
		final_slice.push_back("..")
	for i in range(common_depth + 1, glb_slice.size()):
		final_slice.push_back(glb_slice[i])
	return final_slice

func localize_pth_as_string(glb_pth: String, ref_pth: String) -> String:
	return "/".join(localize_pth_as_slice(glb_pth, ref_pth))

func get_or_make_tree_node(slice: PackedStringArray, idx: int, focus: Dictionary) -> Dictionary:
	if idx >= slice.size():
		return focus
	var next_ident: StringName = slice[idx]
	if not focus[&"children"].has(next_ident):
		var new_tree_item: TreeItem = focus[&"data"][&"item"].create_child()
		new_tree_item.set_text(0, next_ident)
		new_tree_item.set_meta(&"view_slice", slice.slice(0, idx + 1))
		focus[&"children"].set(next_ident, {
			&"data": {
				&"item": new_tree_item,
			},
			&"children": { }
		})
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
	var old_root := tree_node.get_root()
	if old_root:
		old_root.free()
	var root := tree_node.create_item()
	var charts_dir := DirAccess.open(GamePathHelper.get_abs_game_directory().path_join(SONGS_FOLDER))
	var ref_pth := charts_dir.get_current_dir()
	var charts_list := GamePathHelper.get_charts_pth(charts_dir)
	tree_view.clear()
	tree_view.set(&"data", {
		&"item": root,
		&"abs_pth": ref_pth,
	})
	root.set_meta(&"view_slice", PackedStringArray())
	tree_view.set(&"children", { })
	var first := false
	for chart_entry in charts_list:
		var localized_slice := localize_pth_as_slice(chart_entry, ref_pth)
		var tree_view_entry: Dictionary = get_or_make_tree_node(localized_slice, 0, tree_view)
		tree_view_entry[&"data"].set(&"abs_pth", chart_entry)
		if not first:
			first = true
			chart_data = GdChartData.from_cfg_path(chart_entry)
			chart_pth = chart_entry
			if chart_data:
				display_chart_info()
			else:
				push_warning("GdChartData.from_cfg_path failed")

func display_chart_info() -> void:
	var star_difficulty := JudgementProvider.get_star_difficulty_from_kson_difficulty(chart_data.header.difficulty_rating)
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
	$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/SongBpmPanel/SongBpmText.text \
		= "[color=ffaaff][b]BPM[/b][/color] %s" % \
		(str(min_bpm as int) if min_bpm == max_bpm else (str(min_bpm as int) + "~" + str(max_bpm as int)))
	var jacket_filename := chart_data.header.jacket_path
	var jacket_pth := chart_pth.get_base_dir().path_join(jacket_filename)
	if FileAccess.file_exists(jacket_pth):
		var image_jacket := Image.load_from_file(jacket_pth)
		var img_tex := ImageTexture.create_from_image(image_jacket)
		$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/JacketIcon/Panel/TextureRect.texture = img_tex
	else:
		$UiMain/HBoxContainer/ChartInfoSide/MarginContainer/HBoxContainer/JacketPanel/JacketIcon/Panel/TextureRect.texture = PlaceholderTexture2D.new()

func _on_cell_selected() -> void:
	var item := tree_node.get_selected()
	var tree_view_entry := get_tree_view_entry(item.get_meta(&"view_slice"), 0, tree_view)
	#print(tree_view_entry)
	if tree_view_entry[&"data"].has(&"abs_pth"):
		chart_data = GdChartData.from_cfg_path(tree_view_entry[&"data"][&"abs_pth"])
		chart_pth = tree_view_entry[&"data"][&"abs_pth"]
		if chart_data:
			display_chart_info()
		else:
			push_warning("GdChartData.from_cfg_path failed")

func _ready() -> void:
	tree_node = $UiMain/HBoxContainer/ChartListside/ChartTree
	call_deferred(&"rescan")
	tree_node.cell_selected.connect(_on_cell_selected)

func _input(event: InputEvent) -> void:
	if event is InputEventKey:
		if event.is_action_pressed(&"menu_ok"):
			# TODO: Should be switch to change_scene_to_node?
			if chart_data and chart_pth:
				GameManagerAutoload.set_level_path(chart_pth)
				print("working...")
				get_tree().change_scene_to_file("uid://eeo52ar1xcsx")
