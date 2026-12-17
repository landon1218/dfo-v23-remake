extends Control
## The world map. Each dungeon is a sign; arrows on it choose the difficulty.

const Art = preload("res://ui/art.gd")
const SELECT = "interface/selectdungeon.img"
const ARROWS = "interface/selectdungeon_.img"

var hud: Control
var game: DfoGame
var list: Array[Dictionary] = []
var infos: Array[Dictionary] = []
var chosen := 0
var difficulty := 0
var background := TextureRect.new()
var signs := Control.new()
var text := Art.label("", Vector2(24, 404), Color(0.2, 0.1, 0.02))


func _ready() -> void:
	add_child(background)
	add_child(Art.pic(ARROWS, 8, Vector2(250, 28)))
	signs.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	signs.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(signs)
	text.size = Vector2(590, 46)
	text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(text)
	var enter_button := Art.picture_button(SELECT, [17, 18, 18], Vector2(250, 452))
	enter_button.pressed.connect(enter)
	add_child(enter_button)
	var back := Art.picture_button(SELECT, [20, 21, 21], Vector2(500, 452))
	back.pressed.connect(close)
	add_child(back)
	for i in list.size():
		infos.append(game.dungeon(list[i].index))
		if list[i].difficulty >= 0:
			chosen = i
	choose(chosen)


func close() -> void:
	hud.dungeon_select = null
	queue_free()


func enter() -> void:
	if list[chosen].difficulty >= 0:
		game.enter_dungeon(list[chosen].index, difficulty)


func choose(i: int) -> void:
	chosen = i
	difficulty = clampi(difficulty, 0, maxi(0, list[i].difficulty))
	background.texture = infos[i].map
	for child in signs.get_children():
		child.queue_free()
	# The chosen sign is larger and goes on top of its neighbours.
	for other in list.size():
		if other != i and infos[other].region == infos[i].region:
			add_sign(other)
	add_sign(i)
	var open: bool = list[i].difficulty >= 0
	text.text = infos[i].text if open else "Level %d is needed to enter." % list[i].level


func add_sign(i: int) -> void:
	var file: String = infos[i].sign
	var open: bool = list[i].difficulty >= 0
	var frame := 4 if not open else (0 if i == chosen else 2)
	var node := Art.pic(file, frame, game.texture_offset(file, frame))
	node.mouse_filter = Control.MOUSE_FILTER_STOP
	node.gui_input.connect(func(event):
		if event is InputEventMouseButton and event.pressed:
			if event.double_click:
				enter()
			elif i != chosen:
				game.play_sound("MAP_SELECT")
				choose(i))
	signs.add_child(node)
	if frame != 0:
		return
	var corner: Vector2 = infos[i].corner
	if difficulty > 0:
		signs.add_child(Art.pic(file, 4 + difficulty, corner))
	for turn in [[-1, 2, 62], [1, 4, 88]]:
		var to: int = difficulty + turn[0]
		if to < 0 or to > list[i].difficulty:
			continue
		var arrow := Art.picture_button(ARROWS, [turn[1], turn[1] + 1, turn[1] + 1], corner + Vector2(turn[2], 65))
		arrow.pressed.connect(turn_difficulty.bind(turn[0]))
		signs.add_child(arrow)


func turn_difficulty(step: int) -> void:
	difficulty += step
	choose(chosen)


func _unhandled_key_input(event: InputEvent) -> void:
	if not event.pressed or event.echo:
		return
	match event.physical_keycode:
		KEY_UP: choose(posmod(chosen - 1, list.size()))
		KEY_DOWN: choose(posmod(chosen + 1, list.size()))
		KEY_LEFT: turn_difficulty(-1)
		KEY_RIGHT: turn_difficulty(1)
		KEY_SPACE, KEY_ENTER, KEY_X: enter()
		_: return
	get_viewport().set_input_as_handled()
