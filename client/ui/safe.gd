extends Control
## The safe, where things are kept that one does not want to carry (the original's code at 00991f00).

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const Tip = preload("res://ui/item_tip.gd")
const PICTURE = "interface/storage2.img"
const COLUMNS = 8
## More rows than this scroll.
const ROWS = 7
## For each safe: its name, and the pictures of its top, rows and bottom.
const SAFES = [
	["Old Iron Safe", 18, 19, 20], ["Rusty Copper Safe", 8, 11, 14], ["Silver Safe", 45, 12, 15],
	["Elegant Silver Safe", 9, 12, 15], ["Golden Safe", 46, 13, 16], ["Radiant Golden Safe", 47, 13, 16],
	["Lavish Gold Safe", 10, 13, 16], ["Diamond Safe", 21, 22, 23],
]
const GOLDEN = 4
const DIAMOND = 7

var hud: Control
var game: DfoGame
## Which safe is drawn now.
var shown := -1
var frame := Control.new()
var cells: Array[Control] = []
var first_row := 0
var rows := 1
var weight := Art.label("", Vector2.ZERO, Color.WHITE, 10)
var bar := Control.new()
## How many places are taken, in the original's digits; only the golden safes have room for it.
var count := Control.new()


func _ready() -> void:
	mouse_filter = MOUSE_FILTER_STOP
	position = Vector2(58, 40)
	add_child(frame)
	frame.mouse_filter = MOUSE_FILTER_IGNORE
	bar.clip_contents = true
	bar.add_child(Art.pic(PICTURE, 6))
	count.mouse_filter = MOUSE_FILTER_IGNORE
	count.draw.connect(draw_count)
	visibility_changed.connect(func(): game.play_sound(sound()))


func sound() -> String:
	return "SAFE_%s%s" % ["DIA_" if shown == DIAMOND else "", "OPEN" if visible else "CLOSE"]


func open() -> void:
	shown = -1
	first_row = 0
	fill()
	show()
	hud.bag.show()
	hud.bag.move_to_front()
	move_to_front()


func show_sheet() -> void:
	if visible:
		fill()


## Put the window together anew for another safe.
func build(which: int, places: int, next: int) -> void:
	shown = which
	for child in frame.get_children():
		frame.remove_child(child)
		if child not in [bar, weight, count]:
			child.queue_free()
	cells.clear()
	var safe: Array = SAFES[which]
	rows = places / COLUMNS
	var seen := mini(rows, ROWS)
	var golden := which >= GOLDEN
	var top := 48 if golden else 44
	frame.add_child(Art.pic(PICTURE, safe[1]))
	for row in seen:
		frame.add_child(Art.pic(PICTURE, safe[2], Vector2(0, top + row * 32)))
		for column in COLUMNS:
			var cell := Cell.make(game, "safe", 0, Vector2(13 + column * 32, top + 2 + row * 32))
			cell.used.connect(func(): game.stow(cell.place))
			cell.clicked.connect(func(): hud.bag.clicked(cell))
			cell.dropped.connect(func(from): drop(from, cell))
			cell.more = func(_item): return [["<Right Click to Take Out>", Tip.LIME]]
			cells.append(cell)
			frame.add_child(cell)
	var foot := top + seen * 32
	frame.add_child(Art.pic(PICTURE, safe[3], Vector2(0, foot)))
	size = Vector2(297 if golden else 282, foot + (68 if golden else 46))
	var close := Art.picture_button(PICTURE, [0, 1, 2], Vector2(264 if golden else 250, 18))
	close.pressed.connect(hide)
	frame.add_child(close)
	var tidy := Art.picture_button(PICTURE, [3, 4, 5], Vector2(236 if golden else 220, foot + 9))
	tidy.tooltip_text = "Sort items in ascending order,\nleaving no space in between."
	tidy.pressed.connect(func(): game.sort_bag(game.safe().first))
	frame.add_child(tidy)
	if next:
		var grow := Art.picture_button(PICTURE, [24, 25, 26], Vector2(17, foot + 9))
		grow.tooltip_text = "%s: %d places" % [SAFES[which + 1][0], next]
		grow.pressed.connect(grow_safe)
		frame.add_child(grow)
	if which == 0:
		bar.position = Vector2(127, foot + 13)
		bar.size.y = 10
		frame.add_child(bar)
		weight.position = Vector2(126, foot + 22)
		weight.size = Vector2(90, 12)
		weight.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		frame.add_child(weight)
	if golden:
		count.position = Vector2(0, foot + 34)
		frame.add_child(count)
	if rows > ROWS:
		var slide := VScrollBar.new()
		slide.position = Vector2(271, top)
		slide.size = Vector2(11, seen * 32)
		slide.max_value = rows
		slide.page = ROWS
		slide.step = 1
		slide.value = first_row
		slide.value_changed.connect(func(value):
			first_row = int(value)
			fill())
		frame.add_child(slide)


func fill() -> void:
	var safe := game.safe()
	if safe.which != shown:
		build(safe.which, safe.places, safe.next)
	var bag: Dictionary = game.sheet().bag
	for i in cells.size():
		cells[i].place = safe.first + first_row * COLUMNS + i
		cells[i].put(bag.get(cells[i].place, {}))
	count.queue_redraw()
	if safe.most:
		bar.size.x = 88 * clampf(safe.weight / safe.most, 0, 1)
		weight.text = "%.3f / %.3f kg" % [safe.weight / 1000.0, safe.most / 1000.0]


func draw_count() -> void:
	var safe := game.safe()
	var taken: int = game.sheet().bag.keys().filter(func(p): return p >= safe.first).size()
	var text := "%d/%d" % [taken, safe.places]
	var x := 166.0
	for i in range(text.length() - 1, -1, -1):
		var digit := Art.tex(PICTURE, 44 if text[i] == "/" else 34 + text[i].to_int())
		x -= digit.get_width()
		count.draw_texture(digit, Vector2(x, 0))


func drop(from: Control, to: Control) -> void:
	game.play_sound("ICON_DROP")
	if from.kind in ["bag", "quick", "safe"]:
		hud.bag.move(from, to)
	elif from.kind == "worn":
		hud.chat.add("Equipped items cannot be stored in safes.", Art.BAD)


func grow_safe() -> void:
	if hud.asking():
		return
	var safe := game.safe()
	if game.sheet().gold < safe.price:
		return hud.chat.add("You need %s Gold for the %s." % [Bag.commas(safe.price), SAFES[shown + 1][0]], Art.BAD)
	var words := "%s\nYour safe will have %d places. The cost is %s Gold. Are you sure that you want to upgrade it?" % [
		SAFES[shown + 1][0], safe.next, Bag.commas(safe.price)]
	Ask.about(hud, func(_n): return words, func(_n): game.grow_safe())


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion and event.button_mask & MOUSE_BUTTON_MASK_LEFT:
		position = (position + event.relative).clamp(Vector2.ZERO, get_viewport_rect().size - size)
	elif event is InputEventMouseButton and event.pressed and rows > ROWS:
		var turn := int(event.button_index == MOUSE_BUTTON_WHEEL_DOWN) - int(event.button_index == MOUSE_BUTTON_WHEEL_UP)
		if turn:
			first_row = clampi(first_row + turn, 0, rows - ROWS)
			fill()
