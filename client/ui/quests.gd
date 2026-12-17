extends Panel
## The quests one is on, ten at most. A click opens one, and the box at the end of its
## line puts it on the screen's edge.

const Art = preload("res://ui/art.gd")
const PICTURE = "interface/quest/reformquestwindow.img"
const TAG = "interface/quest/quest_tag.img"
const CORNER = Vector2(12, 4)
const ROWS = 10
const STEP = 21
const BLINK = 400

var hud: Control
var game: DfoGame
var lines := Control.new()
## Those not shown at the edge of the screen.
var untracked := {}
## The light on quests that are done.
var lights: Array[TextureRect] = []


func _ready() -> void:
	Art.furnish(self, "My Quests (Q)", Vector2(370, 60), Vector2(254, 246))
	add_child(Art.pic(PICTURE, 6, CORNER + Vector2(-1, 17)))
	lines.position = CORNER + Vector2(5, 20)
	add_child(lines)
	game.sheet_changed.connect(func(_sheet): refresh())
	game.quests_changed.connect(refresh)
	visibility_changed.connect(refresh)


func refresh() -> void:
	if not visible:
		return
	for child in lines.get_children():
		child.queue_free()
	lights.clear()
	var list := game.active_quests()
	for i in mini(list.size(), ROWS):
		lines.add_child(line(list[i], i))
	if list.is_empty():
		lines.add_child(Art.label("You are not on any quest.", Vector2(44, 90), Art.DIM))


func line(now: Dictionary, i: int) -> Control:
	var info := game.quest(now.quest)
	var row := Control.new()
	row.position.y = i * STEP
	row.size = Vector2(213, 20)
	var chosen := Art.pic(PICTURE, 3, Vector2(-1, 2))
	chosen.hide()
	row.add_child(Art.pic(PICTURE, 2))
	row.add_child(Art.pic(TAG, 5 if now.ready else info.tag, Vector2(3, 3)))
	if now.ready:
		var light := Art.pic(TAG, 6, Vector2(3, 3))
		lights.append(light)
		row.add_child(light)
	if info.face:
		var face := TextureRect.new()
		face.texture = info.face
		face.position = Vector2(47, 2)
		face.mouse_filter = MOUSE_FILTER_IGNORE
		row.add_child(face)
	var name := Art.label(info.title, Vector2(71, 2), info.color)
	name.size = Vector2(124, 16)
	name.clip_text = true
	row.add_child(name)
	row.add_child(chosen)
	row.tooltip_text = "%s\n%s" % [info.title, info.task]
	row.mouse_entered.connect(chosen.show)
	row.mouse_exited.connect(chosen.hide)
	row.gui_input.connect(func(event):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			hud.quest.open(now.quest, "look"))
	var box := TextureButton.new()
	box.position = Vector2(198, 4)
	box.toggle_mode = true
	box.button_pressed = not untracked.has(now.quest)
	box.texture_normal = Art.tex(Art.COMMON, 0x31)
	box.texture_hover = Art.tex(Art.COMMON, 0x32)
	box.texture_pressed = Art.tex(Art.COMMON, 0x33)
	box.focus_mode = FOCUS_NONE
	box.toggled.connect(func(on):
		if on:
			untracked.erase(now.quest)
		else:
			untracked[now.quest] = true
		game.play_sound("CLICK_BUTTON1"))
	row.add_child(box)
	return row


func _process(_delta: float) -> void:
	for light in lights:
		light.visible = Time.get_ticks_msec() % (BLINK * 2) < BLINK
