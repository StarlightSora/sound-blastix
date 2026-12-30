@tool
extends EditorScript


func _run() -> void:
	var chart := GdChartData.from_cfg_path(GamePathHelper.get_abs_game_directory().path_join(
			"/songs/migrate/SOUND VOLTEX II -infinite infection-/akayoriakaiyume_ayatsugu_otowa/EXH.sbc"
		))
	print(GdChartHelper.transpose_global_beat_to_measures_beats(120.0, chart.footer.var_ts))
	print(GdChartHelper.transpose_global_beat_to_measures_beats(136.0, chart.footer.var_ts))
	print(GdChartHelper.transpose_global_beat_to_measures_beats(136.25, chart.footer.var_ts))
	print(GdChartHelper.transpose_global_beat_to_measures_beats(136.5, chart.footer.var_ts))
	print(GdChartHelper.transpose_global_beat_to_measures_beats(159.0, chart.footer.var_ts))
	print(GdChartHelper.transpose_global_beat_to_measures_beats(169.0, chart.footer.var_ts))
	print(GdChartHelper.transpose_global_beat_to_measures_beats(169.25, chart.footer.var_ts))
	print(GdChartHelper.transpose_global_beat_to_measures_beats(169.5, chart.footer.var_ts))

	print(GdChartHelper.transpose_measures_beat_to_global_beats([30.0, 0.0], chart.footer.var_ts))
	print(GdChartHelper.transpose_measures_beat_to_global_beats([34.0, 0.0], chart.footer.var_ts))
	print(GdChartHelper.transpose_measures_beat_to_global_beats([34.0, 0.25], chart.footer.var_ts))
	print(GdChartHelper.transpose_measures_beat_to_global_beats([35.0, 0.0], chart.footer.var_ts))
	print(GdChartHelper.transpose_measures_beat_to_global_beats([43.0, 0.5], chart.footer.var_ts))
	print(GdChartHelper.transpose_measures_beat_to_global_beats([46.0, 2.25], chart.footer.var_ts))
	print(GdChartHelper.transpose_measures_beat_to_global_beats([47.0, 0.0], chart.footer.var_ts))
	print(GdChartHelper.transpose_measures_beat_to_global_beats([47.0, 0.25], chart.footer.var_ts))
