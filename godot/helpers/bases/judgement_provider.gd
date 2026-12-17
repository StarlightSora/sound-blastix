class_name JudgementProvider
extends Resource

const INVALID_TIMING_WINDOW: float = 16777216.0

## (float) -> StringName
##
## StringName identifiers supported by the standard:
## &"S", &"A", &"B", &"C", &"D", &"E", &"F"
##
## Note that not *all* of the possible identifiers have to be returned.
##
## The standard identifiers *roughly* map out to these osu!mania equivalents:
##
## &"S": Perfect, &"A": Great, &"B": Good, &"C": Ok,
## &"D": Meh, &"E": Miss (too early), &"F": Miss (too late)
##
## Or these osu! equivalents:
## 
## &"S", &"A": Perfect, &"B", &"C": Ok, &"D": Meh,
## &"E": Miss (too early), &"F": Miss (too late)
##
## Or these SDVX equivalents:
##
## &"S", &"A": Critical, &"B", &"C", &"D": Near,
## &"E": Miss (too early), &"F": Miss (too late)
@warning_ignore("unused_parameter")
func diff_ms_to_hit_grade(diff_ms: float) -> StringName:
	return &"F"

## (StringName) -> Dictionary<String, Variant>
##
## Dictionary must have the following contents
## (extras are allowed, but not part of the standard):
##
## "ident": String
##
## "col": Color
##
## "score_percent": float # Typically 0.0 to 100.0, but can be higher
##
## "should_keep_chain": bool
##
## StringName identifiers supported by the standard:
## &"S", &"A", &"B", &"C", &"D", &"E", &"F"
##
## Note that for all standard identifiers, they all *must* return syntatically valid
## dictionaries, even if `diff_ms_to_hit_grade` never returns a certain standard identifier.
## It is allowed for the returned dictionary to be a meaningless placeholder.
@warning_ignore("unused_parameter")
func get_data_of_hit_grade(hit_grade: StringName) -> Dictionary[String, Variant]:
	return {
		"ident": "Unknown",
		"col": Color(1.0, 1.0 ,1.0),
		"score_percent": 0.0,
		"should_keep_chain": false,
	}

## () -> float
##
## Should be a negative number
func get_timing_for_bad_ms() -> float:
	return -351.0

## () -> float
##
## Should be a positive number
func get_timing_for_miss_ms() -> float:
	return 201.0

## final (float) -> bool
func is_invalid_offset(diff_ms: float) -> bool:
	if abs(diff_ms) >= (INVALID_TIMING_WINDOW - 0.01):
		return true
	return false
