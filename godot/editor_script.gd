@tool
extends EditorScript


# Called when the script is executed (using File -> Run in Script Editor).
func _run() -> void:
	#var pth := ProjectSettings.globalize_path("res://..")
	#print(pth)
	#var dir := DirAccess.open(pth)
	#print(dir.get_current_dir(true))
	#print(dir.get_files())
	
	#var charts := GamePathHelper.get_charts_pth()
	#print(charts)
	
	var fa := FileAccess.open(GamePathHelper.get_abs_game_directory().path_join("songs/foreign/EXH.ksh"), FileAccess.READ)
	var chart := KshKsonTranslator.interpret_file_to_gdchart(fa)
	#print(chart.body.notes)
	#print(chart.header.audio_path)
	print(chart.to_cfg_path(GamePathHelper.get_abs_game_directory().path_join("songs/foreign/EXH.sbc")))
