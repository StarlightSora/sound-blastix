@tool
extends EditorScript


func _run() -> void:
	var dir := GamePathHelper.get_abs_game_directory().path_join("songs")
	var held := SongSelectDbHandle.from_dir_pth(dir)
	print(held.write_cache_from_pth("asdf/EXH.sbc", false))
