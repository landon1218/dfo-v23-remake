extends Panel
## What one can do with somebody: a small menu beside them, whose lines are pictures of
## `interface/popup.img`. The mouse, the keyboard and a controller all work it.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const POPUP = "interface/popup.img"
const WIDE = 102.0
const HIGH = 21.0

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
	person = who
	caption.text = person.name
	face.texture = person.get("tiny_face")
	for one in items:
		one.button.queue_free()
	items.clear()

	add([47, 48, 49], func(): hud.talk.chat_with(person))
	var quests := game.quests_with(person.index)
	if quests.ready or quests.offered or quests.waiting:
		add([41, 42, 43], func(): hud.talk.open(person, true))
	for i: int in person.shops:
		add([44, 45, 46], func(): hud.shop.open(i, person.name))
	if person.roles.has("upgradeitem"):
		add([190, 191, 192], func(): hud.forge.open(person, "reinforce"))
	if person.roles.has("disjointitem"):
		add([203, 204, 205], func(): hud.forge.open(person, "dismantle"))
	if game.teaches(person.index) in [game.sheet().job, 5, 6]:
		add([128, 129, 130], func(): hud.toggle(hud.skills))
	add([178, 179, 180], Callable())

	# A longer name makes the menu wider.
	var wide := maxf(WIDE, 30 + caption.get_theme_font("font").get_string_size(person.name, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x)
	caption.size.x = wide - 28
	size = Vector2(wide, 25 + items.size() * HIGH)
	top.position = Vector2(1, 1)
	top.size = Vector2(wide - 2, 23)
	selected = 0
	light()
	var beside: Vector2 = at if at.x >= 0 else person.get("screen_at", Vector2(320, 260)) + Vector2(24, -size.y * 0.75)
	position = beside.round().clamp(Vector2(4, 24), Vector2(636, 390) - size)
	game.play_sound(person.voice)
	show()
	move_to_front()


func add(frames: Array, act: Callable) -> void:
	var n := items.size()
	var button := Art.picture_button(POPUP, frames, Vector2(1, 24 + n * HIGH))
	button.mouse_entered.connect(func():
		selected = n
		light())
	button.pressed.connect(choose.bind(n))
	add_child(button)
	items.append({"button": button, "frames": frames, "act": act})


func choose(which: int) -> void:
	hide()
	if items[which].act.is_valid():
		items[which].act.call()


func light() -> void:
	for i in items.size():
		items[i].button.texture_normal = Art.tex(POPUP, items[i].frames[1 if i == selected else 0])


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
