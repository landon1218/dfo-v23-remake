extends Panel
## What one can do with somebody: a small menu beside them, whose lines are pictures of
## `interface/popup.img`. The mouse, the keyboard and a controller all work it.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Controls = preload("res://ui/controls.gd")
const POPUP = "interface/popup.img"
const MORE = "interface/popup02.img"
const WIDE = 102.0
const HIGH = 21.0
## What a machine for clothing takes.
const TOKENS = [202, 2700011]

var hud: Control
var game: DfoGame
var person := {}
var top := Panel.new()
var face := TextureRect.new()
var caption := Art.field("", Vector2(24, 5), 74)
## Button, its pictures and what it does.
var items: Array[Dictionary] = []
var selected := 0


func _ready() -> void:
	z_index = 200
	mouse_filter = MOUSE_FILTER_STOP
	add_theme_stylebox_override("panel", Art.flat(Color(0.06, 0.03, 0.08, 0.82), Color(0, 0, 0, 0.9)))
	top.add_theme_stylebox_override("panel", Art.flat(Color(0, 0, 0, 0.9)))
	top.mouse_filter = MOUSE_FILTER_IGNORE
	face.position = Vector2(3, 3)
	face.mouse_filter = MOUSE_FILTER_IGNORE
	for node in [top, face, caption]:
		add_child(node)
	hide()


func open(who: Dictionary, at := Vector2(-1, -1)) -> void:
	if who.is_empty():
		return
	if who.roles.has("itemstorage"):
		hide()
		return hud.safe.open()
	if who.roles.has("postbox"):
		hide()
		return hud.mail.open()
	person = who
	begin(person.name, person.get("tiny_face"))

	add([47, 48, 49], func(): hud.talk.chat_with(person))
	var quests := game.quests_with(person.index)
	if quests.ready or quests.offered or quests.waiting:
		add([41, 42, 43], func(): hud.talk.open(person, true))
	for i: int in person.shops:
		add([44, 45, 46], func(): hud.shop.open(i, person.name))
	if person.roles.has("productitem"):
		add([206, 207, 208], func(): hud.craft.open_maker(person, person.makes))
	if person.roles.has("recoverstamina"):
		add([168, 169, 170], ask_cure)
	if person.roles.has("avagacha"):
		add([44, 45, 46], draw_clothing)
	if person.roles.has("guild"):
		var guild := game.guild()
		if guild.is_empty():
			add([193, 194, 194], func(): hud.guild.open_maker(true))
		elif guild.rank == 0:
			add([195, 196, 197], func():
				hud.guild.open(1)
				hud.guild.ask_growth(guild))
	if person.town >= 0:
		add_words("Travel", ask_travel)
	if person.roles.has("upgradeitem") or person.roles.has("amplifyitem"):
		add([190, 191, 192], func(): hud.forge.open(person, "reinforce"))
	if person.roles.has("disjointitem"):
		add([203, 204, 205], func(): hud.forge.open(person, "dismantle"))
	if game.teaches(person.index) in [game.sheet().job, 5, 6]:
		add([128, 129, 130], func(): hud.toggle(hud.skills))
	add([178, 179, 180], Callable())
	var beside: Vector2 = at if at.x >= 0 else person.get("screen_at", Vector2(320, 260)) + Vector2(24, -25 - items.size() * HIGH * 0.75)
	game.greet(person.voice)
	present(beside)


## What one can do with another player, in the original's words and order.
func open_player(name: String, at: Vector2) -> void:
	begin(name, null)
	add([0, 1, 2], func(): hud.view_info.open(game.player_info(name)), MORE)
	add([27, 28, 29], func(): game.ask_trade(name))
	add([125, 126, 127], func(): game.challenge(name))
	add([33, 34, 35], func(): game.invite_party(name))
	if game.guild().get("rank", 9) <= hud.guild.OFFICER:
		add([199, 200, 201], func(): game.invite_to_guild(name))
	add([131, 132, 133], func(): hud.chat.begin("/w %s " % name))
	add([162, 163, 164], func(): game.add_friend(name))
	add([21, 22, 23], func(): hud.mail.open(name), MORE)
	add([6, 7, 8], func(): game.block_player(name), MORE)
	add([178, 179, 180], Callable())
	present(at)


func begin(name: String, picture: Variant) -> void:
	caption.text = name
	face.texture = picture
	for one in items:
		one.button.queue_free()
	items.clear()


func present(beside: Vector2) -> void:
	# A longer name makes the menu wider.
	var wide := maxf(WIDE, 30 + caption.get_theme_font("font").get_string_size(caption.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x)
	caption.size.x = wide - 28
	size = Vector2(wide, 25 + items.size() * HIGH)
	top.position = Vector2(1, 1)
	top.size = Vector2(wide - 2, 23)
	selected = 0
	light()
	position = beside.round().clamp(Vector2(4, 24), Vector2(636, 390) - size)
	show()
	move_to_front()


func ask_cure() -> void:
	var sheet := game.sheet()
	if sheet.weak <= 0:
		return hud.chat.add("You are not weak.", Art.GOLD)
	Ask.about(hud, func(_n): return "Would you like to recover from your weakness?\nThe cost is %s Gold." % Bag.commas(sheet.cure), func(_n): game.recover())


## A token gets one piece of clothing, whichever it may be.
func draw_clothing() -> void:
	var bag: Dictionary = game.sheet().bag
	for place: int in bag:
		if int(bag[place].index) in TOKENS:
			var name: String = game.item(bag[place].index).name
			return Ask.about(hud, func(_n): return "Give one %s for a random piece of clothing for your class?" % name, func(_n): game.draw_avatar(place))
	hud.chat.add("You need an %s for that." % game.item(TOKENS[0]).get("name", "Avatar Token"), Art.BAD)


func ask_travel() -> void:
	var town: int = person.town
	Ask.about(hud, func(_n): return "Would you like to go to %s?" % person.town_name, func(_n): game.travel(town))


## For what the original has no picture of: the empty one of these with words on it.
func add_words(words: String, act: Callable) -> void:
	add([103, 103, 103], act)
	var button: TextureButton = items.back().button
	button.add_child(Art.field(words, Vector2(28, 3), 70, Color8(214, 178, 140)))


func add(frames: Array, act: Callable, file := POPUP) -> void:
	var n := items.size()
	var button := Art.picture_button(file, frames, Vector2(1, 24 + n * HIGH))
	button.mouse_entered.connect(func():
		selected = n
		light())
	button.pressed.connect(choose.bind(n))
	add_child(button)
	items.append({"button": button, "frames": frames, "act": act, "file": file})


func choose(which: int) -> void:
	hide()
	if items[which].act.is_valid():
		items[which].act.call()


func light() -> void:
	for i in items.size():
		items[i].button.texture_normal = Art.tex(items[i].file, items[i].frames[1 if i == selected else 0])


func _input(event: InputEvent) -> void:
	if not visible:
		return
	if event is InputEventMouseButton and event.pressed and not get_global_rect().has_point(event.position):
		return hide()
	for way in [["up", -1], ["down", 1]]:
		if Controls.matches_nav(event, way[0]):
			selected = posmod(selected + way[1], items.size())
			light()
			Art.click()
			return get_viewport().set_input_as_handled()
	if Controls.matches_nav(event, "confirm"):
		get_viewport().set_input_as_handled()
		Art.click()
		choose(selected)
	elif Controls.matches_nav(event, "cancel"):
		get_viewport().set_input_as_handled()
		hide()
