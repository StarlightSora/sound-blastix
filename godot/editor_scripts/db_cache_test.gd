@tool
extends EditorScript


func _run() -> void:
	var dir := GamePathHelper.get_abs_game_directory().path_join("songs")
	var da := GamePathHelper.get_dir_access_of_game_directory()
	da.change_dir("songs")
	var held := SongSelectDbHandle.from_dir_pth(dir)
	var start_time := Time.get_ticks_usec()
	
	#var pths := GamePathHelper.get_charts_pth(da)
	var pths_local := held.get_all_pths_into_arr()
	#for pth in pths:
	#	held.write_cache_from_pth("/".join(GamePathHelper.localize_pth_as_packed(pth, dir)), false)
	for pth in pths_local:
		held.get_cache_from_pth_into_dict(pth)
		
	var end_time := Time.get_ticks_usec()
	print("took %d usec" % (end_time - start_time))
