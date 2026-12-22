extends Control
## The title plate over a window: dark stone with a round medallion at its left end, and a blue
## light around it while the window is the foremost one. Dragging it moves the window.
## Small dialogs have a plain plate without a medallion.

const Art = preload("res://ui/art.gd")
const COMMON = "interface/windowcommon.img"
const ICONS = "interface/newwindowui/titleaccessory.img"
## Where the plate begins, seen from the corner of the window.
const AT = Vector2(-6, -21)
const SMALL_AT = Vector2(-3, -15)
## How far it reaches beyond the window on both sides together.
const MORE = 11.0
const SMALL_MORE = 6.0

var window: Control
## Which medallion, or -1 for the plate of a dialog.
var icon := -1
var foremost := false


func _ready() -> void:
	add_to_group("plates")
	mouse_filter = MOUSE_FILTER_STOP
	fit()
	window.resized.connect(fit)
	gui_input.connect(func(event: InputEvent): drag(window, event))


func fit() -> void:
	position = AT if icon >= 0 else SMALL_AT
	size = Vector2(window.size.x + MORE, 34) if icon >= 0 else Vector2(window.size.x + SMALL_MORE, 26)
	queue_redraw()


static func drag(window: Control, event: InputEvent) -> void:
	if event is InputEventMouseMotion and event.button_mask & MOUSE_BUTTON_MASK_LEFT:
		var room := window.get_viewport_rect().size - window.size
		window.position = (window.position + event.relative).clamp(Vector2(0, 18), Vector2(room.x, maxf(room.y, 18)))


## Whether nothing with a plate lies over the window.
func is_foremost() -> bool:
	var around := window.get_parent()
	if not around:
		return false
	for i in range(around.get_child_count() - 1, -1, -1):
		var other := around.get_child(i) as Control
		if other == window:
			return true
		if other and other.visible and other.has_meta("plate"):
			return false
	return false


## A click anywhere on a window brings it to the front, also one on its buttons.
func _input(event: InputEvent) -> void:
	if not (event is InputEventMouseButton and event.pressed and window.is_visible_in_tree()) or foremost:
		return
	var around := window.get_parent()
	for i in range(around.get_child_count() - 1, window.get_index(), -1):
		var other := around.get_child(i) as Control
		if other and other.is_visible_in_tree() and other.mouse_filter == MOUSE_FILTER_STOP and other.get_global_rect().has_point(event.position):
			return
	if window.get_global_rect().merge(get_global_rect()).has_point(event.position):
		window.move_to_front()


func _process(_delta: float) -> void:
	if window.is_visible_in_tree() and foremost != is_foremost():
		foremost = not foremost
		queue_redraw()


func _draw() -> void:
	if icon < 0:
		var wide := size.x
		stretch(95, 24, wide - 24, 0)
		draw_texture(Art.tex(COMMON, 94), Vector2.ZERO)
		draw_texture(Art.tex(COMMON, 96), Vector2(wide - 24, 0))
		return
	var end := size.x - 68
	stretch(10, 103, end, 4)
	Art.put(self, COMMON, 9, Vector2.ZERO)
	Art.put(self, COMMON, 11, Vector2(end, 0))
	draw_texture(Art.tex(COMMON, 48), Vector2(-5, -2))
	Art.put(self, ICONS, icon, Vector2(-5, -5))
	if foremost:
		stretch(114, 103, size.x - 60, 10)
		Art.put(self, COMMON, 109, Vector2.ZERO)
		Art.put(self, COMMON, 115, Vector2(size.x - 60, 0))


## Fill from one place to another with a picture that repeats.
func stretch(frame: int, from: float, to: float, down: float) -> void:
	var picture := Art.tex(COMMON, frame)
	var x := from
	while x < to:
		var wide := minf(picture.get_width(), to - x)
		draw_texture_rect_region(picture, Rect2(x, down, wide, picture.get_height()), Rect2(0, 0, wide, picture.get_height()))
		x += wide
