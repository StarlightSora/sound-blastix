class_name SongSelect
extends Node

var judgement_provider: JudgementProvider


func inject_data(judgement_provider_: JudgementProvider) -> SongSelect:
	judgement_provider = judgement_provider_
	return self


## This should be call_deferred in _ready
func then_boot() -> void:
	# do work here
	pass
