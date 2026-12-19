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

## `acc_ratio` of 1 means 100% accuracy.
## TODO: This should be moved to Rust.
func _get_bforce_from_star_difficulty_and_accuracy(star_diff: float, acc_ratio: float) -> float:
	return star_diff * acc_ratio * acc_ratio


## TODO: This is a hack conversion for KSH/KSON difficulty format to our
## Stars format. This should be derived via an algorithm from the chart data itself
## when the time comes.
static func get_star_difficulty_from_kson_difficulty(kson_difficulty: int) -> float:
	return (kson_difficulty as float) * 0.3
