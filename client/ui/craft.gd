extends Panel
## What a recipe takes and makes. It is one's own, or one of those that somebody works from.

const Art = preload("res://ui/art.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const PICTURE = "interface/production.img"
const WIDE = 246.0
## Recipes on one page of the list, in two columns.
const EACH = 8
const TILE = Vector2(107, 40)

var hud: Control
var game: DfoGame
## Recipes of whoever makes things; nothing if it is one's own at `place`.
var recipes: Array[int] = []
var chosen := 0
var page := 0
var place := -1
var caption: Label
var list := Control.new()
var detail := Control.new()
var pages := Art.field("", Vector2(93, 208), 60, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER)
var turns: Array[TextureButton] = []
var number := Art.input(Vector2.ZERO, 38, "", 3)
var make: Button
var only: CheckBox


func _ready() -> void:
	Art.furnish(self, "Production", Vector2(110, 40), Vector2(WIDE, 366), Art.TOOLS)
	caption = Art.caption(self)
	add_child(list)
	add_child(detail)
	add_child(pages)
	for way in [[-1, 34, 74], [1, 38, 158]]:
		var frame: int = way[1]
		var turn := Art.picture_button(Art.COMMON, [frame, frame + 1, frame + 2, frame + 3], Vector2(way[2], 210))
		turn.pressed.connect(func(): turn_to(page + way[0]))
		turns.append(turn)
		add_child(turn)
	number.alignment = HORIZONTAL_ALIGNMENT_RIGHT
	number.text = "1"
	number.text_changed.connect(func(_text): show_recipe())
	add_child(number)
	make = Art.button("Produce", Vector2.ZERO, 74)
	make.pressed.connect(produce)
	add_child(make)
	game.sheet_changed.connect(func(_sheet):
		if visible:
			refresh())


## The recipe that lies here in the bag.
func open_own(at: int) -> void:
	place = at
	recipes.clear()
	chosen = int(game.sheet().bag[at].index)
	number.text = "1"
	present(game.item(chosen).name)


func open_maker(person: Dictionary, shops: Array) -> void:
	place = -1
	recipes.clear()
	for shop: int in shops:
		for index: int in game.shop(shop).get("shelf", []):
			if index and game.service(index).get("name", "") == "craft":
				recipes.append(index)
	if recipes.is_empty():
		return hud.chat.add("There is nothing to make here.", Art.BAD)
	chosen = recipes[0]
	page = 0
	number.text = "1"
	present(person.name)


func present(title: String) -> void:
	caption.text = title
	var own := recipes.is_empty()
	for node: Control in [list, pages] + turns:
		node.visible = not own
	detail.position.y = 26.0 if own else 230.0
	custom_minimum_size.y = 172.0 if own else 372.0
	size.y = custom_minimum_size.y
	number.position = Vector2(66, size.y - 30)
	make.position = Vector2(112, size.y - 32)
	refresh()
	show()
	move_to_front()
	game.play_sound("WINDOW_SHOW")


func refresh() -> void:
	if place >= 0 and int(game.sheet().bag.get(place, {}).get("index", 0)) != chosen:
		# The last one was used up.
		return hide()
	if not recipes.is_empty():
		turn_to(page)
	show_recipe()


func turn_to(to: int) -> void:
	var last := maxi(ceili(recipes.size() / float(EACH)) - 1, 0)
	page = clampi(to, 0, last)
	turns[0].disabled = page == 0
	turns[1].disabled = page == last
	pages.text = "%d / %d" % [page + 1, last + 1]
	Art.empty(list)
	for i in mini(EACH, recipes.size() - page * EACH):
		var recipe := recipes[page * EACH + i]
		var makes: int = game.service(recipe).makes
		var info := game.item(makes)
		var at := Vector2(14 + (i % 2) * (TILE.x + 4), 30 + (i / 2) * (TILE.y + 4))
		var tile := Art.pic(PICTURE, 0, at)
		tile.mouse_filter = MOUSE_FILTER_STOP
		var light := Art.pic(PICTURE, 1)
		light.visible = recipe == chosen
		tile.add_child(light)
		var icon := Cell.make(game, "look", 0, Vector2(6, 6))
		tile.add_child(icon)
		icon.put({"index": makes, "count": 1, "wear": 0, "upgrade": 0})
		var name := Art.label(info.get("name", ""), Vector2(38, 4), Art.RARITY[clampi(info.get("rarity", 0), 0, 5)] if able(recipe, 1) else Art.DIM)
		name.ready.connect(func(): name.size = Vector2(66, 32))
		name.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		name.clip_text = true
		name.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		tile.add_child(name)
		var pick := func():
			chosen = recipe
			Art.click()
			refresh()
		icon.clicked.connect(pick)
		tile.gui_input.connect(func(event: InputEvent):
			if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
				pick.call())
		list.add_child(tile)


func many() -> int:
	return clampi(number.text.to_int(), 1, 100)


func have(index: int) -> int:
	return game.sheet().gold if index == 0 else hud.shop.held(index)


func able(recipe: int, times: int) -> bool:
	return game.service(recipe).get("needs", []).all(func(need): return have(need.index) >= need.count * times)


func show_recipe() -> void:
	Art.empty(detail)
	var recipe := game.service(chosen)
	if recipe.is_empty():
		return
	var info := game.item(recipe.makes)
	detail.add_child(Art.well(Vector2(8, 0), Vector2(WIDE - 16, 108)))
	var result := Cell.make(game, "look", 0, Vector2(16, 6))
	detail.add_child(result)
	result.put({"index": recipe.makes, "count": recipe.count * many(), "wear": 0, "upgrade": 0})
	detail.add_child(Art.field(info.get("name", ""), Vector2(50, 6), WIDE - 66, Art.RARITY[clampi(info.get("rarity", 0), 0, 5)]))
	detail.add_child(Art.field("Makes %d" % (recipe.count * many()), Vector2(50, 20), WIDE - 66, Art.DIM))
	detail.add_child(Art.rule(Vector2(14, 37), WIDE - 28))
	var i := 0
	for need: Dictionary in recipe.needs:
		var there := have(need.index)
		var wanted: int = need.count * many()
		var colour := Color.WHITE if there >= wanted else Art.BAD
		if need.index == 0:
			detail.add_child(Art.field("%s Gold" % Bag.commas(wanted), Vector2(16, 91), WIDE - 32, colour, HORIZONTAL_ALIGNMENT_RIGHT))
			continue
		var cell := Cell.make(game, "look", 0, Vector2(16 + i * 37, 43))
		detail.add_child(cell)
		cell.put({"index": need.index, "count": 1, "wear": 0, "upgrade": 0})
		detail.add_child(Art.field("%d/%d" % [mini(there, 999), wanted], Vector2(11 + i * 37, 72), 38, colour, HORIZONTAL_ALIGNMENT_CENTER))
		i += 1
	make.disabled = not able(chosen, many())
	number.visible = info.get("stack", 1) > 1 or place < 0


func produce() -> void:
	if place >= 0:
		game.craft(place, mini(many(), int(game.sheet().bag[place].count)))
	else:
		game.produce(chosen, many())
