extends Control
## Authentic DFO V23 Login screen: Server IP (default 127.0.0.1), account name and password.

const Art = preload("res://ui/art.gd")
const CHANNEL_BASE = "interface/newwindowui/channelbase.img"
const SERVER_SLOT = "interface/newwindowui/serverslot.img"

var main: Node
var game: DfoGame
var message := ""
var server := LineEdit.new()
var account := LineEdit.new()
var password := LineEdit.new()
var report := Art.label("", Vector2(14, 192), Art.BAD)


func _ready() -> void:
	add_child(Art.pic(CHANNEL_BASE, 7))
	var box := Art.window("Account Login", Vector2(362, 200), Vector2(252, 222), Art.LOCK)
	box.find_child("Close", true, false).hide()
	add_child(box)

	# Classic DFO server plaque ("Cain") centered beneath header.
	box.add_child(Art.pic(SERVER_SLOT, 2, Vector2(45, 18)))
	box.add_child(Art.rule(Vector2(8, 58), 236))

	var rows := [
		["Server IP", server, "127.0.0.1"],
		["Account", account, "Account name"],
		["Password", password, "Password"],
	]
	for i in rows.size():
		var y := 78 + i * 28
		box.add_child(Art.label(rows[i][0], Vector2(14, y + 3), Art.GOLD))
		var field: LineEdit = rows[i][1]
		field.position = Vector2(80, y)
		field.size = Vector2(158, 21)
		field.placeholder_text = rows[i][2]
		field.text_submitted.connect(func(_text): enter(false))
		box.add_child(field)

	server.text = main.options.get("server", main.setting("server", "127.0.0.1"))
	if server.text.strip_edges().is_empty():
		server.text = "127.0.0.1"
	server.tooltip_text = "Server IP or host:port (default 127.0.0.1:7050)"
	account.text = main.setting("account", "")
	password.secret = true

	var login := Art.button("Log In", Vector2(16, 164), 72)
	login.pressed.connect(enter.bind(false))
	box.add_child(login)

	var register := Art.button("Register", Vector2(92, 164), 74)
	register.pressed.connect(enter.bind(true))
	box.add_child(register)

	var quit := Art.button("Exit", Vector2(170, 164), 66)
	quit.pressed.connect(get_tree().quit)
	box.add_child(quit)

	report.size = Vector2(224, 36)
	report.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	report.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	report.text = message
	box.add_child(report)

	var version := Art.label("DFO V23 Remake  |  Server Port: 7050", Vector2(12, 458), Color(0.75, 0.80, 0.88))
	add_child(version)

	var display_btn := Art.button("Display", Vector2(556, 451), 72)
	display_btn.pressed.connect(func(): main.open_display(self))
	add_child(display_btn)

	game.refused.connect(func(reason: String):
		report.add_theme_color_override("font_color", Art.BAD)
		report.text = reason)
	(password if account.text else account).grab_focus()
	game.play_music("M_CHARACTER_SELECT")


func enter(new_account: bool) -> void:
	var target := server.text.strip_edges()
	if target.is_empty():
		target = "127.0.0.1"
		server.text = target
	report.add_theme_color_override("font_color", Art.GOLD)
	report.text = "Connecting to %s..." % target
	var problem := game.join(target)
	if problem:
		report.add_theme_color_override("font_color", Art.BAD)
		report.text = problem
		return
	main.set_setting("server", target)
	main.set_setting("account", account.text)
	if new_account:
		game.register(account.text, password.text)
	else:
		game.login(account.text, password.text)
