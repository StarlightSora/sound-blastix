
extends Node

# var settings := Dictionary({})

const TARGET_PROCESSING_TIME_USEC = 66667
const SLIDING_WINDOW_MAX_SIZE = 15
const SONGS_FOLDER = "songs"
const TEST_LEVEL = "songs/test_pack/calibration/calibration.sbc"
var _selected_level: String

var recent_processing_usecs: PackedInt64Array = PackedInt64Array()
var recent_processing_batches: PackedInt32Array = PackedInt32Array()
var chart_pths: PackedStringArray

func _ready() -> void:
	print("Loaded Game Manager")
	# load the test level
	# set_level_path(GamePathHelper.get_abs_game_directory().path_join(TEST_LEVEL))
	var ss_db_handle := acquire_ss_db_handle()
	if ss_db_handle:
		await rescan_for_songs(ss_db_handle)
	else:
		push_warning("Failed to acquire SongSelectDbHandle")

# TODO: maybe level path validation before loading?
func set_level_path(level_path: String) -> void:
	_selected_level = level_path

func get_level_path() -> String:
	return _selected_level


func clear_recent_processing_history() -> void:
	recent_processing_usecs.clear()
	recent_processing_batches.clear()

func get_next_batch_size_hint(this_dt_usec: int, this_batch_size: int) -> int:
	recent_processing_usecs.push_back(this_dt_usec)
	recent_processing_batches.push_back(this_batch_size)
	var processing_history_size := recent_processing_usecs.size()
	var sliced_usecs := recent_processing_usecs.slice(maxi(0, processing_history_size - SLIDING_WINDOW_MAX_SIZE))
	var sliced_batches := recent_processing_batches.slice(maxi(0, processing_history_size - SLIDING_WINDOW_MAX_SIZE))
	sliced_usecs.sort()
	sliced_batches.sort()
	var sliced_usecs_accum := 0
	var sliced_batches_accum := 0
	for i in sliced_usecs.size():
		sliced_usecs_accum += sliced_usecs[i]
		sliced_batches_accum += sliced_batches[i]
	var usec_calc := (sliced_usecs[-1] as float)*0.5 + (sliced_usecs_accum as float)/processing_history_size*0.5
	var batch_calc := (sliced_batches[0] as float)*0.5 + (sliced_batches_accum as float)/processing_history_size*0.5
	return ceili(TARGET_PROCESSING_TIME_USEC as float / (usec_calc / batch_calc))

## async
func rescan_for_songs(ss_db_handle: SongSelectDbHandle) -> bool:
	var songs_folder_da := GamePathHelper.get_dir_access_of_game_directory()
	songs_folder_da.change_dir(SONGS_FOLDER)
	chart_pths = GamePathHelper.localize_pths_as_packed(
		GamePathHelper.get_charts_pth(songs_folder_da),
		GamePathHelper.get_abs_game_directory().path_join(SONGS_FOLDER)
	)
	var max_size := chart_pths.size()
	var slice_start := 0 ## inclusive
	var slice_end := mini(max_size , 5) ## exclusive
	clear_recent_processing_history()
	while true:
		var batch_size := slice_end - slice_start
		var t0 := Time.get_ticks_usec()
		var sliced := chart_pths.slice(slice_start, slice_end)
		if ss_db_handle.bulk_write_cache_from_pth_array(sliced, false) == 2:
			push_warning("bulk_write_cache_from_pth_array failed")
		var t1 := Time.get_ticks_usec()
		var dt := t1 - t0
		var next_batch_size := get_next_batch_size_hint(dt, batch_size)
		print("Updating song select cache " + str(slice_end) + "/" + str(max_size) + " (batch size " + str(slice_end - slice_start) + ", took " + str(dt) + "us)")
		slice_start = slice_end
		slice_end = mini(slice_end + next_batch_size, max_size)
		if slice_start < max_size:
			await get_tree().process_frame
		else:
			break
	# TODO: Clear stale entries
	clear_recent_processing_history()
	print("Song select cache updated")
	return true

## Nullable (fallible
func acquire_ss_db_handle() -> SongSelectDbHandle:
	return SongSelectDbHandle.from_dir_pth(GamePathHelper.get_abs_game_directory().path_join(SONGS_FOLDER))
