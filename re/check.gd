extends SceneTree
## Compile every script of the client: godot --headless --path client -s ../re/check.gd

func _init() -> void:
	var bad := 0
	for folder in ["res://", "res://ui/"]:
		for file in DirAccess.get_files_at(folder):
			if file.ends_with(".gd") and not (load(folder + file) as GDScript).can_instantiate():
				printerr("does not compile: ", folder, file)
				bad += 1
	print("scripts that do not compile: ", bad)
	quit(1 if bad else 0)
