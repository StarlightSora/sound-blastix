@tool
extends EditorScript


# Called when the script is executed (using File -> Run in Script Editor).
func _run() -> void:
	GamePathHelper.migrate_ksh_kson_folder(null, null).drain()
	
