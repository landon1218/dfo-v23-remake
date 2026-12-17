extends Control
## Server address, account name and password.

const Art = preload("res://ui/art.gd")

var main: Node
var game: DfoGame
var message := ""
var server := LineEdit.new()
var account := LineEdit.new()
var password := LineEdit.new()
var report := Art.label("", Vector2(12, 146), Art.BAD)


func _ready() -> void:
	add_child(Art.pic("interface/newwindowui/channelbase.img", 7))
	var box := Panel.new()
	box.position = Vector2(370, 235)
	box.size = Vector2(240, 188)
	add_child(box)
	var rows := [["Server", server], ["Account", account], ["Password", password]]
	for i in rows.size():
		box.add_child(Art.label(rows[i][0], Vector2(14, 18 + i * 32), Art.GOLD))
		var field: LineEdit = rows[i][1]
		field.position = Vector2(80, 14 + i * 32)
		field.size = Vector2(146, 23)
		field.text_submitted.connect(func(_text): enter(false))
		box.add_child(field)
	server.text = main.options.get("server", main.setting("server", "127.0.0.1"))
	account.text = main.setting("account", "")
	password.secret = true
	var login := Art.button("Log in", Vector2(80, 114))
	login.pressed.connect(enter.bind(false))
	box.add_child(login)
	var register := Art.button("New account", Vector2(152, 114), 75)
	register.pressed.connect(enter.bind(true))
	box.add_child(register)
	report.size = Vector2(216, 36)
	report.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	report.text = message
	box.add_child(report)
	game.refused.connect(func(reason: String): report.text = reason)
	(password if account.text else account).grab_focus()
	game.play_music("M_CHARACTER_SELECT")


func enter(new_account: bool) -> void:
	report.text = game.join(server.text)
	if report.text:
		return
	main.set_setting("server", server.text)
	main.set_setting("account", account.text)
	if new_account:
		game.register(account.text, password.text)
	else:
		game.login(account.text, password.text)
