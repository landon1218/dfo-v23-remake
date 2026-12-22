extends Node
## Opens the game files that setup.bat took from the player's folder, then moves between the login, character and
## game screens as the server says.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const Cursor = preload("res://ui/cursor.gd")
const Login = preload("res://ui/login.gd")
const Characters = preload("res://ui/characters.gd")
const Hud = preload("res://ui/hud.gd")
const Display = preload("res://ui/display.gd")
const Bot = preload("res://bot.gd")

const MIN_RES = Vector2i(800, 600)
const MAX_RES = Vector2i(1920, 1080)

var game: DfoGame
var layer := CanvasLayer.new()
var screen: Control
var config := ConfigFile.new()
## Options given after "--" on the command line, such as --server HOST.
var options := {}
## The character list, kept for going back to it.
var characters: Array[Dictionary] = []
## Name of the character being played.
var playing := ""
## Plays instead of the keyboard, when testing.
var bot: Node
var display_window: Control
var current_res := Vector2i(1280, 960)
var current_mode := "windowed"
var current_aspect := "keep"


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	for i in range(0, args.size() - 1, 2):
		options[args[i].trim_prefix("--")] = args[i + 1]
	if options.has("bot"):
		Controls.config_path = "user://test.cfg"
	config.load(Controls.config_path)
	Controls.ensure_loaded()
	init_display()
	get_tree().node_added.connect(smooth_text)
	get_tree().root.size_changed.connect(fit_cursor)
	game = DfoGame.new()
	Controls.apply_settings(game)
	add_child(game)
	add_child(layer)
	var problem := "The game files were not found: run setup.bat, or choose the DFO V23 folder."
	for folder in client_folders():
		if FileAccess.file_exists(folder.path_join("Script.pvf")):
			problem = game.open(folder, content_folders())
			break
	if problem:
		ask_for_client(problem)
		return
	start()


func _process(delta: float) -> void:
	Cursor.tick(delta)


## The cursor is as large as the rest of the picture.
func _exit_tree() -> void:
	Cursor.done()


func fit_cursor() -> void:
	var fits := Vector2(get_tree().root.size) / Vector2(640, 480)
	Cursor.set_scale(fits if current_aspect == "ignore" else Vector2.ONE * minf(fits.x, fits.y))


## Letters are drawn at the size of the screen, so unlike the pictures they must not be scaled by whole pixels.
func smooth_text(node: Node) -> void:
	if node is Label or node is RichTextLabel or node is LineEdit or node is TextEdit or node is Button:
		node.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR


func client_folders() -> Array[String]:
	var here := OS.get_executable_path().get_base_dir()
	var project := ProjectSettings.globalize_path("res://")
	var list: Array[String] = [options.get("client", ""), project.path_join("game"), here.path_join("game"), setting("client", "")]
	return list.filter(func(f): return f != "")


## Our own files, then mods, which can replace anything before them.
func content_folders() -> PackedStringArray:
	var here := OS.get_executable_path().get_base_dir()
	var found := PackedStringArray()
	for folder in [options.get("content", ""), here.path_join("content"), ProjectSettings.globalize_path("res://").path_join("../content")]:
		if folder and DirAccess.dir_exists_absolute(folder):
			found.append(folder)
			break
	var mods := here.path_join("mods")
	for mod in DirAccess.get_directories_at(mods) if DirAccess.dir_exists_absolute(mods) else PackedStringArray():
		found.append(mods.path_join(mod))
	return found


func setting(key: String, default: Variant) -> Variant:
	return config.get_value("client", key, default)


func set_setting(key: String, value: Variant) -> void:
	config.set_value("client", key, value)
	config.save(Controls.config_path)


func init_display() -> void:
	var w := int(setting("resolution_w", 1280))
	var h := int(setting("resolution_h", 960))
	var mode := String(setting("window_mode", "windowed"))
	var aspect := String(setting("aspect_mode", "keep"))
	var from_cli := false
	if options.has("resolution"):
		var parts := String(options.get("resolution", "")).to_lower().split("x")
		if parts.size() == 2 and parts[0].is_valid_int() and parts[1].is_valid_int():
			w = int(parts[0])
			h = int(parts[1])
			mode = "windowed"
			from_cli = true
	if options.has("aspect"):
		aspect = String(options.get("aspect", aspect))
	apply_display(w, h, mode, aspect, false, from_cli)


func display_resolution() -> Vector2i:
	return current_res


func display_mode() -> String:
	return current_mode


func display_aspect() -> String:
	return current_aspect


func apply_display(w: int, h: int, mode: String, aspect: String, save := true, keep_pos := false) -> void:
	var clamped := Vector2i(clampi(w, MIN_RES.x, MAX_RES.x), clampi(h, MIN_RES.y, MAX_RES.y))
	if mode not in ["windowed", "borderless", "fullscreen"]:
		mode = "windowed"
	if aspect not in ["keep", "ignore"]:
		aspect = "keep"
	current_res = clamped
	current_mode = mode
	current_aspect = aspect

	var root := get_tree().root
	root.content_scale_mode = Window.CONTENT_SCALE_MODE_CANVAS_ITEMS
	root.content_scale_size = Vector2i(640, 480)
	root.content_scale_aspect = Window.CONTENT_SCALE_ASPECT_KEEP if aspect == "keep" else Window.CONTENT_SCALE_ASPECT_IGNORE

	if DisplayServer.get_name() != "headless":
		var screen := DisplayServer.window_get_current_screen()
		var usable := DisplayServer.screen_get_usable_rect(screen)
		var full := DisplayServer.screen_get_size(screen)
		var origin := DisplayServer.screen_get_position(screen)
		match mode:
			"fullscreen":
				DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_BORDERLESS, false)
				DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN)
			"borderless":
				DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
				DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_BORDERLESS, true)
				DisplayServer.window_set_size(clamped)
				if not keep_pos and not options.has("bot"):
					var pos := origin + (full - clamped) / 2
					pos.x = maxi(pos.x, origin.x)
					pos.y = maxi(pos.y, origin.y)
					DisplayServer.window_set_position(pos)
			_:
				DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
				DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_BORDERLESS, false)
				DisplayServer.window_set_size(clamped)
				if not keep_pos and not options.has("bot"):
					var pos := usable.position + (usable.size - clamped) / 2
					pos.x = maxi(pos.x, usable.position.x)
					pos.y = maxi(pos.y, usable.position.y)
					DisplayServer.window_set_position(pos)

	if save:
		config.set_value("client", "resolution_w", clamped.x)
		config.set_value("client", "resolution_h", clamped.y)
		config.set_value("client", "window_mode", mode)
		config.set_value("client", "aspect_mode", aspect)
		config.save(Controls.config_path)


func open_display(parent: Control = null) -> void:
	if is_instance_valid(display_window):
		display_window.queue_free()
		display_window = null
		return
	var host := parent if parent else screen
	if not host:
		return
	var dlg := Display.new()
	dlg.main = self
	host.add_child(dlg)
	dlg.move_to_front()
	display_window = dlg


func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		Cursor.set_pressed(event.pressed)


func _unhandled_key_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		if event.alt_pressed and event.physical_keycode in [KEY_ENTER, KEY_KP_ENTER]:
			var next_mode := "windowed" if current_mode == "fullscreen" else "fullscreen"
			apply_display(current_res.x, current_res.y, next_mode, current_aspect, true)
			if is_instance_valid(display_window):
				display_window.refresh()
			get_viewport().set_input_as_handled()


func ask_for_client(problem: String) -> void:
	var dialog := FileDialog.new()
	dialog.title = problem
	dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	dialog.use_native_dialog = true
	dialog.dir_selected.connect(func(folder: String):
		set_setting("client", folder)
		get_tree().reload_current_scene())
	dialog.canceled.connect(get_tree().quit)
	add_child(dialog)
	dialog.popup_centered()


func start() -> void:
	Art.game = game
	Cursor.init()
	fit_cursor()
	Controls.apply_settings(game)
	game.characters.connect(func(list: Array[Dictionary]):
		characters = list
		show_screen(Characters.new()))
	game.placed.connect(func(info: Dictionary):
		if not screen is Hud:
			show_screen(Hud.new())
			screen.placed(info))
	game.disconnected.connect(func(): show_login("The connection to the server was lost."))
	show_login()
	if options.has("bot"):
		bot = Bot.new()
		bot.main = self
		add_child(bot)


func show_login(message := "") -> void:
	var login := Login.new()
	login.message = message
	show_screen(login)


func show_screen(next: Control) -> void:
	if screen:
		screen.queue_free()
	screen = next
	screen.set("main", self)
	screen.set("game", game)
	# Themes do not pass through a CanvasLayer, so each screen gets its own.
	screen.theme = Art.theme()
	screen.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	layer.add_child(screen)
