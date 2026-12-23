extends Control
## How the story of one's class begins: pages to leaf through, or to skip.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const PAGES = "interface/tutorial02/comiccut%s.img"
const BUTTONS = "interface/tutorial02/openningcontroller.img"
const CLASSES = ["swordman", "fighter", "gunner", "mage", "priest", "femalegunner"]

signal finished

var job := 0
var page := 0
var pages := 0
var file := ""
var picture := TextureRect.new()
var back: TextureButton


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	z_index = 300
	mouse_filter = MOUSE_FILTER_STOP
	var dark := ColorRect.new()
	dark.color = Color.BLACK
	dark.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	dark.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(dark)
	picture.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	picture.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(picture)
	file = PAGES % CLASSES[clampi(job, 0, CLASSES.size() - 1)]
	while pages < 60 and Art.tex(file, pages):
		pages += 1
	var bar := Art.pic(BUTTONS, 0, Vector2(192, 446))
	add_child(bar)
	back = Art.picture_button(BUTTONS, [1, 2, 4], Vector2(206, 456))
	back.pressed.connect(turn.bind(-1))
	add_child(back)
	var next := Art.picture_button(BUTTONS, [6, 7, 9], Vector2(296, 456))
	next.pressed.connect(turn.bind(1))
	add_child(next)
	var skip := Art.picture_button(BUTTONS, [11, 12, 14], Vector2(386, 456))
	skip.pressed.connect(close)
	add_child(skip)
	if pages == 0:
		close.call_deferred()
	else:
		turn(0)


func turn(step: int) -> void:
	page = maxi(page + step, 0)
	if page >= pages:
		return close()
	picture.texture = Art.tex(file, page)
	back.modulate = Color.WHITE if page else Color(0.5, 0.5, 0.5)


func close() -> void:
	finished.emit()
	queue_free()


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		accept_event()
		turn(1)


func _input(event: InputEvent) -> void:
	if not (event is InputEventKey or event is InputEventJoypadButton):
		return
	get_viewport().set_input_as_handled()
	if Controls.matches_nav(event, "cancel"):
		close()
	elif Controls.matches_nav(event, "confirm") or Controls.matches_nav(event, "right"):
		turn(1)
	elif Controls.matches_nav(event, "left"):
		turn(-1)
