extends Panel
## A pot or box while it opens and what came out of it, and the same for whatever is made.

const Art = preload("res://ui/art.gd")
const Cell = preload("res://ui/item_cell.gd")
const POPUP = "interface/popup.img"
const WIDE = 214.0
## Seconds until a pot is open, as long as the bar needs.
const OPENING = 1.2
## What is said over the things, by what brought them.
const WORDS = {
	"pot": "You obtained this item from the pot.", "box": "You received these items.", "craft": "You made this item.",
	"compose": "The cube turned them into this.", "other": "You received this item.",
	"reseal": "The item is sealed again.", "reroll": "The item has changed.",
	"purify": "The ability was taken away.", "emblem": "The emblem is in its place.",
}

var game: DfoGame
var from := 0
var got: Array = []
var kind := "other"
var opening := 0.0
var bar := ColorRect.new()
var inside := Control.new()
var button: Button


static func of(for_game: DfoGame, item: int, things: Array) -> Panel:
	var box: Panel = load("res://ui/opened.gd").new()
	box.name = "Opened"
	box.game = for_game
	box.from = item
	box.got = things
	return box


func _ready() -> void:
	z_index = 190
	kind = game.service(from).get("name", "other")
	opening = OPENING if kind in ["pot", "box"] else 0.0
	var rows := clampi(got.size(), 1, 6)
	Art.furnish(self, game.item(from).get("name", ""), Vector2.ZERO, Vector2(WIDE, 92 + rows * 32))
	position = ((Vector2(640, 440) - size) / 2).floor()
	(find_child("Close", true, false) as BaseButton).pressed.connect(queue_free)
	inside.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(inside)
	add_child(Art.bar(Vector2(22, size.y - 45), Vector2(WIDE - 44, 8)))
	bar.color = Color(0.95, 0.66, 0.16)
	bar.position = Vector2(24, size.y - 43)
	bar.size = Vector2(0, 4)
	bar.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(bar)
	button = Art.button("OK", Vector2(WIDE / 2 - 32, size.y - 31), 64)
	button.pressed.connect(done)
	add_child(button)
	if opening > 0:
		game.play_sound("ICON_PICK")
		closed()
	else:
		open()


## The pot in the middle, trembling, until it opens.
func closed() -> void:
	button.text = "Open"
	inside.add_child(Art.field("Opening...", Vector2(8, 26), WIDE - 16, Art.GOLD, HORIZONTAL_ALIGNMENT_CENTER))
	inside.add_child(Art.well(Vector2(12, 42), Vector2(WIDE - 24, size.y - 92)))
	var pot := TextureRect.new()
	pot.texture = game.item(from).get("icon")
	pot.name = "Pot"
	pot.mouse_filter = MOUSE_FILTER_IGNORE
	pot.pivot_offset = Vector2(14, 14)
	pot.position = Vector2(WIDE / 2 - 14, 42 + (size.y - 92) / 2 - 14)
	inside.add_child(pot)


func open() -> void:
	opening = 0.0
	button.text = "OK"
	bar.size.x = 0
	Art.empty(inside)
	if kind == "amplify":
		inside.add_child(Art.pic(POPUP, 234, Vector2(WIDE / 2 - 60, 24)))
	else:
		inside.add_child(Art.field(WORDS.get(kind, WORDS.other), Vector2(8, 26), WIDE - 16, Art.GOLD, HORIZONTAL_ALIGNMENT_CENTER))
	var list := Art.column(2)
	for item: Dictionary in got:
		var info := game.item(item.index)
		var row := Art.bar(Vector2.ZERO, Vector2(WIDE - 40, 30))
		row.mouse_filter = MOUSE_FILTER_PASS
		var cell := Cell.make(game, "look", 0, Vector2(1, 1))
		row.add_child(cell)
		cell.put(item)
		var name: String = info.get("name", "")
		if item.upgrade:
			name = "+%d %s" % [item.upgrade, name]
		if item.count > 1:
			name += " x%d" % item.count
		var words := Art.label(name, Vector2(34, 1), Art.RARITY[clampi(info.get("rarity", 0), 0, Art.RARITY.size() - 1)])
		words.size = Vector2(WIDE - 78, 28)
		words.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		words.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		row.add_child(words)
		list.add_child(row)
	inside.add_child(Art.scroller(Vector2(14, 44), Vector2(WIDE - 26, size.y - 92), list))
	var best: int = got.reduce(func(most, item): return maxi(most, game.item(item.index).get("rarity", 0)), 0)
	game.play_sound("QUEST_COMPLETE1" if best >= 2 else "GET_ITEM")


## The button opens it at once, and closes the window when it is open.
func done() -> void:
	if opening > 0:
		open()
	else:
		queue_free()


func _process(delta: float) -> void:
	if opening <= 0:
		return
	opening -= delta
	bar.size.x = (WIDE - 48) * clampf(1 - opening / OPENING, 0, 1)
	var pot := inside.get_node_or_null("Pot") as Control
	if pot:
		pot.rotation = sin(opening * 40) * 0.16
	if opening <= 0:
		open()


func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		if event.physical_keycode in [KEY_ENTER, KEY_KP_ENTER, KEY_ESCAPE, KEY_SPACE]:
			done()
			get_viewport().set_input_as_handled()
