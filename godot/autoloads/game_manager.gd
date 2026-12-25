
extends Node

signal busy_status_changed(is_busy: bool)
signal task_output_message(channel_ident: StringName, channel_variant: ChannelVariant, message: String, progress_hint: float)

enum ChannelVariant {
	VRB,
	OUT,
	WRN,
	ERR,
}

# var settings := Dictionary({})
const PROGRESS_IRRELEVANT = -1.0
const TARGET_PROCESSING_TIME_USEC = 66667
const SLIDING_WINDOW_MAX_SIZE = 15
const SONGS_FOLDER = "songs"
const TEST_LEVEL = "songs/test_pack/calibration/calibration.sbc"
var chart_pths: PackedStringArray

var is_busy: bool = true:
	set(a):
		is_busy = a
		busy_status_changed.emit(a)

var _selected_level: String
var _migration_iterator: KshKsonMigrationIterator
var _recent_processing_usecs: PackedInt64Array = PackedInt64Array()
var _recent_processing_batches: PackedInt32Array = PackedInt32Array()

func _ready() -> void:
	task_output_message.emit(
		&"ready", 
		ChannelVariant.OUT,
		"Initializing",
		0.0
	)
	print("Loading Game Manager")
	# load the test level
	# set_level_path(GamePathHelper.get_abs_game_directory().path_join(TEST_LEVEL))
	var ss_db_handle := acquire_ss_db_handle()
	if ss_db_handle:
		task_output_message.emit(
			&"ready", 
			ChannelVariant.OUT,
			"Invoke rescan_for_charts",
			0.5
		)
		await rescan_for_charts(ss_db_handle)
	else:
		push_warning("Failed to acquire SongSelectDbHandle")
		task_output_message.emit(
			&"ready", 
			ChannelVariant.ERR,
			"Failed to acquire SongSelectDbHandle",
			PROGRESS_IRRELEVANT
		)
	task_output_message.emit(
		&"ready", 
		ChannelVariant.OUT,
		"Ready!",
		1.0
	)
	is_busy = false

# TODO: maybe level path validation before loading?
func set_level_path(level_path: String) -> void:
	_selected_level = level_path

func get_level_path() -> String:
	return _selected_level


func clear_recent_processing_history() -> void:
	_recent_processing_usecs.clear()
	_recent_processing_batches.clear()

func get_next_batch_size_hint(this_dt_usec: int, this_batch_size: int) -> int:
	_recent_processing_usecs.push_back(this_dt_usec)
	_recent_processing_batches.push_back(this_batch_size)
	var processing_history_size := _recent_processing_usecs.size()
	var sliced_usecs := _recent_processing_usecs.slice(maxi(0, processing_history_size - SLIDING_WINDOW_MAX_SIZE))
	var sliced_batches := _recent_processing_batches.slice(maxi(0, processing_history_size - SLIDING_WINDOW_MAX_SIZE))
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
func migrate_kson_charts(migration_mode: int) -> bool:
	if _migration_iterator:
		return false
	is_busy = true
	clear_recent_processing_history()
	_migration_iterator = GamePathHelper.migrate_ksh_kson_folder(null, null, migration_mode)
	var batch_size := 2
	var max_size := _migration_iterator.get_starting_size()
	while not _migration_iterator.is_empty():
		var t0 := Time.get_ticks_usec()
		for _i in range(batch_size):
			var result := _migration_iterator.advance()
			match result:
				0:
					pass
				1:
					break
				2:
					push_warning("KshKsonMigrationIterator.advance failed")
					task_output_message.emit(
						&"migrate_kson_charts", 
						ChannelVariant.ERR,
						"KshKsonMigrationIterator.advance failed",
						PROGRESS_IRRELEVANT
					)
		var t1 := Time.get_ticks_usec()
		var dt := t1 - t0
		batch_size = get_next_batch_size_hint(dt, batch_size)
		task_output_message.emit(
			&"rescan_for_charts",
			ChannelVariant.OUT,
			"Migrating file " + str(max_size - _migration_iterator.get_size()) + "/" + str(max_size),
			_migration_iterator.progress()
		)
		if not _migration_iterator.is_empty():
			await get_tree().process_frame
	task_output_message.emit(
			&"rescan_for_charts",
			ChannelVariant.OUT,
			"Migration complete",
			1.0
		)
	_migration_iterator = null
	clear_recent_processing_history()
	rescan_for_charts(acquire_ss_db_handle())
	is_busy = false
	return true

## async
func rescan_for_charts(ss_db_handle: SongSelectDbHandle) -> bool:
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
			task_output_message.emit(
				&"rescan_for_charts", 
				ChannelVariant.ERR,
				"bulk_write_cache_from_pth_array failed",
				PROGRESS_IRRELEVANT
			)
		var t1 := Time.get_ticks_usec()
		var dt := t1 - t0
		var next_batch_size := get_next_batch_size_hint(dt, batch_size)
		task_output_message.emit(
			&"rescan_for_charts",
			ChannelVariant.OUT,
			"Updating cache " + str(slice_end) + "/" + str(max_size),
			slice_end as float / max_size as float
		)
		slice_start = slice_end
		slice_end = mini(slice_end + next_batch_size, max_size)
		if slice_start < max_size:
			await get_tree().process_frame
		else:
			break
	# TODO: Clear stale entries
	clear_recent_processing_history()
	task_output_message.emit(
		&"rescan_for_charts", 
		ChannelVariant.OUT,
		"Complete",
		1.0
	)
	return true

## Nullable (fallible
func acquire_ss_db_handle() -> SongSelectDbHandle:
	return SongSelectDbHandle.from_dir_pth(GamePathHelper.get_abs_game_directory().path_join(SONGS_FOLDER))
