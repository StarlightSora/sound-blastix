class_name SongSelect
extends Node

const SONGS_FOLDER = "songs"

var tree_node: Tree
## RecursiveSelf {
##    &"data": Dictionary<StringName, TreeItem or Variant>,
##    &"children": Dictionary<StringName, Dictionary<String, TreeItem or RecursiveSelf>>,
## }
var tree_view: Dictionary[StringName, Variant] = {}

# TODO: move to Rust so others can benefit from this?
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

func get_or_make_tree_node(slice: PackedStringArray, idx: int, focus: Dictionary) -> Dictionary[StringName, Variant]:
	if idx >= slice.size():
		return focus
	var next_ident: StringName = slice[idx]
	if not focus[&"children"].has(next_ident):
		var new_tree_item: TreeItem = focus[&"data"][&"item"].create_child()
		new_tree_item.set_text(0, next_ident)
		focus[&"children"].set(next_ident, {
			&"data": {
				&"item": new_tree_item
			},
			&"children": { }
		})
	return get_or_make_tree_node(slice, idx + 1, focus[&"children"][next_ident])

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
	tree_view.set(&"children", { })
	for chart_entry in charts_list:
		var localized_slice := localize_pth_as_slice(chart_entry, ref_pth)
		var tree_view_entry: Dictionary = get_or_make_tree_node(localized_slice, 0, tree_view)
		tree_view_entry[&"data"].set(&"abs_pth", chart_entry)
	

func _ready() -> void:
	tree_node = $UiMain/HBoxContainer/ChartListside/ChartTree
	rescan()
