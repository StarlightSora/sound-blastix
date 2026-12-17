class_name JudgementProvider
extends Resource
# TODO: Move this damn thing to Rust and STOP TREATING DATACLASSES LIKE TRAITS

const INVALID_TIMING_WINDOW: float = 16777216.0

## (float) -> StringName
##
## StringName identifiers supported by the standard:
## &"S", &"A", &"B", &"C", &"D", &"E", &"F"
##
## Other identifiers are allowed, but not part of the standard.
##
## &"E" is reserved for "way too early", and &"F" is reserved for "way too late".
##
## Note that not *all* of the possible identifiers have to be returned
## (that is, some identifiers can be left unused).
##
## The standard identifiers *roughly* map out to these osu mania equivalents:
##
## &"S": Perfect, &"A": Great, &"B": Good, &"C": Ok,
## &"D": Meh, &"E": Miss (too early), &"F": Miss (too late)
##
## Or these osu standard equivalents:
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

## () -> Array<Array<Variant>>
##
## Each inner array must have the following:
## 
## Entry 0: float # Timing window (ms)
## 
## Entry 1: StringName # Judgement identifier
##
## The outer array must be sorted in ascending order
## according to the 0th entry of each inner array.
func get_hit_grade_timing_windows() -> Array[Array]:
	return [
		[INF, &"F"],
	]

## (StringName) -> Dictionary<String, Variant>
##
## Dictionary must have the following fields
## (extra fields are allowed, but not part of the standard):
##
## "ident": String # Frontend identifier of the judgement grade (i.e. "Perfect")
##
## "col": Color # Frontend color code of the judgement grade
##
## "accuracy_percent": float # Typically 0.0 to 100.0, but allowed to be bigger than 100.0
##
## "should_keep_chain": bool # False if this judgement grade should break a chain (combo)
##
## "gradient_cpy": Texture2D? # Nullable. Frontend texture overlay of the judgement grade, if any.
## Techinically this can be any Texture2D, but in practice it's recommended for this to be a GradientTexture2D.
##
## For StringName identifiers supported by the standard, see `diff_ms_to_hit_grade`
##
## Note that for all standard identifiers, they all *must* return syntatically valid
## dictionaries, even if `diff_ms_to_hit_grade` never returns a certain standard identifier.
## It is allowed for the returned dictionary to be a meaningless placeholder
## as long as it has all the required fields.
@warning_ignore("unused_parameter")
func get_data_of_hit_grade(hit_grade: StringName) -> Dictionary[String, Variant]:
	return {
		"ident": "Unknown",
		"col": Color(1.0, 1.0 ,1.0),
		"accuracy_percent": 0.0,
		"should_keep_chain": false,
		#"gradient_cpy": null,
	}

## (StringName) -> Dictionary<StringName, Dictionary<String, Variant>>
func get_all_hit_grade_data() -> Dictionary[StringName, Dictionary]:
	return {
		&"F": {
			"ident": "Unknown",
			"col": Color(1.0, 1.0 ,1.0),
			"accuracy_percent": 0.0,
			"should_keep_chain": false,
			#"gradient_cpy": null,
		}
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
