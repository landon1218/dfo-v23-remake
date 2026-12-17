extends Node
## Opens the game files that setup.bat took from the player's folder, then moves between the login, character and
## game screens as the server says.

const Art = preload("res://ui/art.gd")
const Login = preload("res://ui/login.gd")
const Characters = preload("res://ui/characters.gd")
const Hud = preload("res://ui/hud.gd")
const Bot = preload("res://bot.gd")

const CONFIG = "user://client.cfg"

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


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	for i in range(0, args.size() - 1, 2):
		options[args[i].trim_prefix("--")] = args[i + 1]
	config.load(CONFIG)
	game = DfoGame.new()
	game.show_damage = setting("show_damage", true)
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
	config.save(CONFIG)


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
