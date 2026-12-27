class_name JudgementProvider
extends JudgementProviderFromRs

# NOTE: Virtual functions from Rust need to be bound with a
# leading underscore or it will not work properly


## This MUST be called right after the instance is created with `.new()`
## or you will end up with an instance with placeholder/failsafe judgements!!
func _write_toml_string(toml_string: String) -> bool:
	return self.write_toml_string_default(toml_string)


func _diff_ms_to_hit_grade(diff_ms: float) -> StringName:
	return self.diff_ms_to_hit_grade_default(diff_ms)


func _get_hit_grade_timing_windows() -> Array[Array]:
	return self.get_hit_grade_timing_windows_default()


func _get_data_of_hit_grade(hit_grade: StringName) -> Dictionary[String, Variant]:
	return self.get_data_of_hit_grade_default(hit_grade)


func _get_all_hit_grade_data() -> Dictionary[StringName, Dictionary]:
	return self.get_all_hit_grade_data_default()


func _get_timing_for_input_acceptance_ms() -> float:
	return self.get_timing_for_input_acceptance_ms_default()


func _get_timing_for_auto_miss_ms() -> float:
	return self.get_timing_for_auto_miss_ms_default()


func _get_timing_for_close_enough_to_center_ms() -> float:
	return self.get_timing_for_close_enough_to_center_ms_default()


func _get_accuracy_grade_letter_list() -> Array[Dictionary]:
	return self.get_accuracy_grade_letter_list_default()


func _get_accuracy_grade_entry_from_accuracy(accuracy: float) -> Dictionary[String, Variant]:
	return self.get_accuracy_grade_entry_from_accuracy_default(accuracy)


func _get_bforce_from_star_difficulty_and_accuracy(
	star_difficulty: float,
	accuracy_ration: float,
) -> float:
	return self.get_bforce_from_star_difficulty_and_accuracy_default(
		star_difficulty,
		accuracy_ration,
	)


const STAR_DIFFICULTY_COLOR_MAP: PackedColorArray = [
	Color(1.0, 1.0, 1.0),
	Color(0.5, 0.75, 1.0),
	Color(0.5, 1.0, 0.85),
	Color(0.5, 1.0, 0.5),
	Color(1.0, 1.0, 0.5),
	Color(1.0, 0.75, 0.5),
	Color(1.0, 0.5, 0.5),
	Color(1.0, 0.5, 0.75),
	Color(1.0, 0.5, 1.0),
	Color(0.75, 0.5, 1.0),
	Color(0.5, 0.5, 1.0),
	Color(0.25, 0.25, 0.5),
	Color(0.0, 0.0, 0.0),
]
const STAR_DIFFICULTY_POS_MAP: PackedFloat32Array = [
	0.0,
	1.0,
	2.0,
	2.5,
	3.5,
	4.0,
	4.5,
	5.25,
	6.0,
	6.5,
	7.0,
	8.0,
	10.0,
]


## TODO: This should be moved to Rust.
func _get_star_difficulty_color(star_difficulty: float) -> Color:
	return DbAccessHelper.interpolate_color(
		STAR_DIFFICULTY_COLOR_MAP,
		STAR_DIFFICULTY_POS_MAP,
		star_difficulty,
	)


## TODO: This should be moved to Rust.
func _calculate_score_data(notes_hit_history: Array[Dictionary]) -> Array[float]:
	if notes_hit_history.size() == 0:
		return [0.0, 0.0, 0.0]
	var max_score := notes_hit_history.size() * 100.0
	var cur_score := 0.0
	var hit_grade_all_data := self._get_all_hit_grade_data()
	for entry in notes_hit_history:
		var hit_grade := self._diff_ms_to_hit_grade(entry.diff)
		cur_score += hit_grade_all_data[hit_grade].accuracy_percent
	var accuracy_avg := cur_score / max_score

	var timing_asc: Array[Dictionary] = notes_hit_history.duplicate()
	var invalid_timing_window := JudgementProvider.get_invalid_timing_window()
	var invalid_count: Array[int] = [0] # force GDScript to pass by reference so the closure below can capture it
	timing_asc.map(
		func(a: Dictionary) -> Dictionary:
			if JudgementProvider.is_invalid_timing_window(a.diff):
				invalid_count[0] += 1
				a.diff = invalid_timing_window
				return a
			else:
				return a,
	)
	timing_asc.sort_custom(
		func(a: Dictionary, b: Dictionary) -> bool:
			return a.diff < b.diff,
	)
	var acu_av := 0.0
	var valid_size := timing_asc.size() - invalid_count[0]
	var start_idx := floorf(valid_size * 0.15)
	var end_idx := ceilf(valid_size * 0.85)
	for i in range(start_idx, end_idx):
		acu_av += timing_asc[i].diff
	var hit_diff_avg := acu_av / maxf(end_idx - start_idx, 1.0)

	var acu_sd := 0.0
	for i in range(start_idx, end_idx):
		acu_sd += (timing_asc[i].diff - hit_diff_avg) * (timing_asc[i].diff - hit_diff_avg)
	var hit_diff_stdev := sqrt(acu_sd / maxf(end_idx - start_idx, 1.0))

	return [accuracy_avg, hit_diff_avg, hit_diff_stdev]


## TODO: This is a hack conversion for KSH/KSON difficulty format to our
## Stars format. This should be derived via an algorithm from the chart data itself
## instead when the time comes.
static func get_star_difficulty_from_kson_difficulty(kson_difficulty: int) -> float:
	return (kson_difficulty as float) * 0.3
