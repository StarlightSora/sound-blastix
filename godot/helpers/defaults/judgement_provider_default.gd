extends JudgementProvider

static var judgement_timings_ms: Array[Array] = [
	[34.0, &"A"],  # S-CRIT 101%
	[64.0, &"B"],  # CRIT 100%
	[117.0, &"C"],  # NEAR 66%
	[201.0, &"D"],  # FAR 33%
	[351.0, &"E"],  # ERROR (BAD) 0%
	[INF, &"F"],  # ERROR (MISS) 0%
]
static var timing_for_bad_ms: float = -351.0
static var timing_for_miss_ms: float = 201.0


func diff_ms_to_hit_grade(diff_ms: float) -> StringName:
	if diff_ms > timing_for_miss_ms:
		return judgement_timings_ms[judgement_timings_ms.size() - 1][1]
	var abs_diff_ms := absf(diff_ms)
	for entry in judgement_timings_ms:
		if abs_diff_ms <= entry[0]:
			return entry[1]
	return judgement_timings_ms[judgement_timings_ms.size() - 1][1]

func get_timing_for_bad_ms() -> float:
	return timing_for_bad_ms

func get_timing_for_miss_ms() -> float:
	return timing_for_miss_ms
