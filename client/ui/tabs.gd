extends Control
## A row of the original's tabs over a golden line, which opens under the chosen one.

signal picked(which: int)

const Art = preload("res://ui/art.gd")
const PICTURE = "interface/newwindowui/commontabbutton.img"
## Tabs come in 23 widths, from 35 pixels up in steps of 3; the middle of one stretches to any other.
const FIRST = 24
const EDGE = 7.0
const LINE = Color8(99, 82, 41)

var names: PackedStringArray = []
var hints: PackedStringArray = []
var chosen := 0
## Tabs that cannot be chosen now.
var off := {}
## How wide each is, or 0 for as wide as its name.
var each := 0.0
var under := -1


static func make(on: Control, words: PackedStringArray, at: Vector2, long: float, act: Callable, wide := 0.0) -> Control:
	var node: Control = load("res://ui/tabs.gd").new()
	node.names = words
	node.each = wide
	node.position = at
	node.size = Vector2(long, 22)
	node.picked.connect(act)
	on.add_child(node)
	return node


func _ready() -> void:
	mouse_exited.connect(func():
		under = -1
		queue_redraw())


func pick(which: int) -> void:
	chosen = which
	queue_redraw()


func place(which: int) -> Rect2:
	var font := get_theme_default_font()
	var x := 3.0
	for i in names.size():
		var wide := each if each else font.get_string_size(names[i], HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x + 16
		if i == which:
			return Rect2(x, 0, wide, 21)
		x += wide + 1
	return Rect2()


func at(point: Vector2) -> int:
	for i in names.size():
		if place(i).has_point(point):
			return i
	return -1


func _get_tooltip(point: Vector2) -> String:
	var which := at(point)
	return hints[which] if which >= 0 and which < hints.size() else ""


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		var now := at(event.position)
		if now != under:
			under = now
			queue_redraw()
	elif event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		var which := at(event.position)
		if which >= 0 and not off.has(which):
			Art.click()
			accept_event()
			pick(which)
			picked.emit(which)


func _draw() -> void:
	var font := get_theme_default_font()
	line(0, 3)
	var x := 3.0
	for i in names.size():
		var box := place(i)
		var state := 3 if off.has(i) else (2 if i == chosen else (1 if i == under else 0))
		var picture := Art.tex(PICTURE, FIRST + state)
		var down := 0.0 if state == 2 else 1.0
		var high := picture.get_height()
		var inner := picture.get_width() - EDGE * 2
		draw_texture_rect_region(picture, Rect2(box.position.x, down, EDGE, high), Rect2(0, 0, EDGE, high))
		draw_texture_rect_region(picture, Rect2(box.position.x + EDGE, down, box.size.x - EDGE * 2, high), Rect2(EDGE, 0, inner, high))
		draw_texture_rect_region(picture, Rect2(box.end.x - EDGE, down, EDGE, high), Rect2(EDGE + inner, 0, EDGE, high))
		var words := font.get_string_size(names[i], HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x
		var spot := Vector2(box.position.x + roundf((box.size.x - words) / 2), 15)
		var colour := Color(0.45, 0.43, 0.4) if state == 3 else (Color(1, 0.95, 0.78) if i == chosen else Color(0.78, 0.71, 0.55))
		draw_string(font, spot + Vector2.ONE, names[i], HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color.BLACK)
		draw_string(font, spot, names[i], HORIZONTAL_ALIGNMENT_LEFT, -1, 11, colour)
		x = box.end.x
		line(x, x + 1)
	line(x + 1, size.x)


func line(from: float, to: float) -> void:
	draw_rect(Rect2(from, 18, to - from, 3), Color.BLACK)
	draw_rect(Rect2(from, 19, to - from, 1), LINE)
