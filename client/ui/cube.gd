extends Panel
## The Binding Cube: two pieces of clothing of one type go in, and another one comes out.

const Art = preload("res://ui/art.gd")
const Cell = preload("res://ui/item_cell.gd")
const PICTURE = "interface/newwindowui/bindcube.img"
const CORNER = Vector2(6, 24)

var hud: Control
var game: DfoGame
var place := -1
var pair: Array[Control] = []
var figure := DfoPuppet.new()
var words := Art.label("", CORNER + Vector2(104, 44), Color(0.8, 0.8, 0.78))
var go: Button


func _ready() -> void:
	Art.furnish(self, "Binding Cube", Vector2(104, 60), Vector2(254, 276), Art.TOOLS)
	add_child(Art.pic(PICTURE, 0, CORNER))
	figure.position = CORNER + Vector2(48, 168)
	add_child(figure)
	for i in 2:
		var cell := Cell.make(game, "reward", i, CORNER + Vector2(134 + i * 42, 12))
		cell.clicked.connect(func(): cell.put({}))
		cell.dropped.connect(func(from): put(from, cell))
		pair.append(cell)
		add_child(cell)
	words.size = Vector2(130, 44)
	words.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	words.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(words)
	add_child(Art.glow(PICTURE, 1, CORNER + Vector2(122, 130)))
	add_child(Art.pic(PICTURE, 2, CORNER + Vector2(155, 180)))
	go = Art.button("Compose", Vector2(88, 247), 78)
	go.pressed.connect(compose)
	add_child(go)
	game.sheet_changed.connect(func(_sheet):
		if visible:
			refresh())


func open(at: int) -> void:
	place = at
	for cell in pair:
		cell.put({})
		cell.set_meta("from", -1)
	show()
	hud.bag.show()
	hud.bag.turn(1, 0, 0)
	move_to_front()
	refresh()
	game.play_sound("WINDOW_SHOW")


## Something in the bag was clicked or dragged here.
func take(cell: Control) -> void:
	for own in pair:
		if own.item.is_empty():
			return put(cell, own)


func put(from: Control, into: Control) -> void:
	var info := game.item(from.item.get("index", 0))
	if from.kind != "bag" or not String(info.get("slot", "")).ends_with("avatar"):
		return hud.chat.add("Only clothing goes into the cube, and none that is worn.", Art.BAD)
	if pair.any(func(own): return own.item and own.get_meta("from") == from.place):
		return
	into.put(from.item)
	into.set_meta("from", from.place)
	refresh()


func refresh() -> void:
	var sheet := game.sheet()
	if int(sheet.bag.get(place, {}).get("index", 0)) == 0 or game.service(sheet.bag[place].index).get("name", "") != "compose":
		return hide()
	for cell in pair:
		if cell.item and int(sheet.bag.get(cell.get_meta("from"), {}).get("index", 0)) != cell.item.index:
			cell.put({})
	figure.dress(game, sheet.job, sheet.grow_type, sheet.outfit)
	var there := pair.filter(func(cell): return not cell.item.is_empty())
	var kinds := there.map(func(cell): return game.item(cell.item.index).slot)
	go.disabled = there.size() < 2 or kinds[0] != kinds[1]
	words.text = "Put in two pieces of clothing of the same type." if go.disabled else "They will become another %s." % String(kinds[0]).capitalize()


func compose() -> void:
	game.compose(place, pair[0].get_meta("from"), pair[1].get_meta("from"), 0)


func _can_drop_data(_at: Vector2, data: Variant) -> bool:
	return data is Control and data.get("kind") == "bag"


func _drop_data(_at: Vector2, data: Variant) -> void:
	take(data)
