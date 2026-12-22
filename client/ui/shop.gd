extends Panel
## A shop's shelves, with the buttons to sell and repair (the original's code at 008fc990).

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const Controls = preload("res://ui/controls.gd")
const Tip = preload("res://ui/item_tip.gd")
const COLUMNS = 7
const ROWS = 7
## Words, mode, and the original's explanation.
const BUTTONS = [
	["Sell", "sell", "Sell items,\nand receive an amount of Gold equal to the value of those items.\nHow to Sell: Click the button, and then click these items to sell."],
	["Buy", "", "Purchase items.\nHow to Purchase: Click the button, and then an item to purchase.\nTo purchase a multiple number of an item, click the item while holding down the Shift key."],
	["Fix", "fix", "Repair equipment items and restore their durability.\nEquipment items with 0 Durability are not usable.\nHow to Repair: Click the button, and then an equipment item to repair it."],
	["Fix All", "all", "Repair all equipment items that are equipped."],
]
## More than anyone needs at once.
const MOST = 1000

var hud: Control
var game: DfoGame
var shop := -1
## What a click on something in the bag does: `sell`, `fix`, or nothing.
var mode := ""
var caption: Label
var shelves := Control.new()
var shelf_scroll := ScrollContainer.new()
var shelf_cells: Array[Control] = []
var selected_shelf := -1
var sel_frame := ReferenceRect.new()
var buttons: Array[Button] = []


func _ready() -> void:
	Art.furnish(self, "Shop", Vector2(100, 60), Vector2(246, 272), Art.BAG)
	caption = Art.caption(self)
	add_child(Art.well(Vector2(6, 16), Vector2(234, 222)))
	shelf_scroll.position = Vector2(10, 21)
	shelf_scroll.size = Vector2(228, 212)
	shelf_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	shelf_scroll.add_child(shelves)
	add_child(shelf_scroll)
	sel_frame.border_color = Color(1.0, 0.85, 0.30, 0.95)
	sel_frame.border_width = 2.0
	sel_frame.editor_only = false
	sel_frame.size = Vector2(30, 30)
	sel_frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	sel_frame.hide()
	for i in BUTTONS.size():
		var button := Art.button(BUTTONS[i][0], Vector2(0, 243), 56)
		button.tooltip_text = BUTTONS[i][2]
		button.pressed.connect(choose.bind(BUTTONS[i][1]))
		buttons.append(button)
		add_child(button)
	visibility_changed.connect(func():
		if not visible:
			choose(""))


func open(index: int, name: String) -> void:
	shop = index
	caption.text = name
	if sel_frame.get_parent():
		sel_frame.get_parent().remove_child(sel_frame)
	for child in shelves.get_children():
		child.queue_free()
	shelf_cells.clear()
	selected_shelf = -1
	var info := game.shop(index)
	var shelf: PackedInt32Array = info.shelf
	shelf.resize(maxi(shelf.size(), COLUMNS * ROWS))
	for i in shelf.size():
		var at := Vector2(3 + (i % COLUMNS) * 30, (i / COLUMNS) * 30)
		if not shelf[i]:
			shelves.add_child(Art.pic(Art.COMMON, 57, at))
		else:
			var cell := Cell.make(game, "shop", i, at)
			shelves.add_child(cell)
			cell.put({"index": shelf[i], "count": 1, "wear": 0, "upgrade": 0})
			cell.more = prices
			var idx := shelf_cells.size()
			cell.mouse_entered.connect(func(): select_shelf(idx, false))
			cell.clicked.connect(func(): buy(cell))
			cell.used.connect(func(): buy(cell))
			shelf_cells.append(cell)
	shelves.add_child(sel_frame)
	shelves.custom_minimum_size = Vector2(216, ceili(shelf.size() / float(COLUMNS)) * 30)
	buttons[2].visible = info.repairs
	buttons[3].visible = info.repairs
	var shown: int = 4 if info.repairs else 2
	for i in shown:
		buttons[i].position.x = 123 - shown * 29 + i * 58 + 1
	choose("")
	if not shelf_cells.is_empty():
		select_shelf(0, false)
	show()
	hud.bag.show()
	hud.bag.move_to_front()
	move_to_front()
	game.play_sound("WINDOW_SHOW")


func select_shelf(idx: int, show_tip := true) -> void:
	if shelf_cells.is_empty():
		sel_frame.hide()
		selected_shelf = -1
		return
	selected_shelf = clampi(idx, 0, shelf_cells.size() - 1)
	var cell := shelf_cells[selected_shelf]
	sel_frame.position = cell.position - Vector2(1, 1)
	sel_frame.show()
	shelf_scroll.ensure_control_visible(cell)
	if show_tip and cell.item:
		Tip.show_for(cell, cell.item, prices(cell.item), true)


func choose(what: String) -> void:
	if what == "all":
		fix_all()
		what = ""
	mode = what
	for i in buttons.size():
		buttons[i].modulate = Color(1.3, 1.3, 1.3) if BUTTONS[i][1] == mode else Color.WHITE


func _unhandled_input(event: InputEvent) -> void:
	if not visible or hud.asking():
		return
	if shelf_cells.is_empty():
		if Controls.matches_nav(event, "cancel"):
			hide()
			get_viewport().set_input_as_handled()
		return
	if Controls.matches_nav(event, "left"):
		select_shelf(posmod(selected_shelf - 1, shelf_cells.size()), true)
		game.play_sound("CLICK_BUTTON1")
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "right"):
		select_shelf(posmod(selected_shelf + 1, shelf_cells.size()), true)
		game.play_sound("CLICK_BUTTON1")
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "up"):
		select_shelf(maxi(0, selected_shelf - COLUMNS), true)
		game.play_sound("CLICK_BUTTON1")
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "down"):
		select_shelf(mini(shelf_cells.size() - 1, selected_shelf + COLUMNS), true)
		game.play_sound("CLICK_BUTTON1")
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "confirm"):
		if selected_shelf >= 0 and selected_shelf < shelf_cells.size():
			buy(shelf_cells[selected_shelf])
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "cancel"):
		Tip.hide_all()
		hide()
		get_viewport().set_input_as_handled()


func prices(item: Dictionary) -> Array:
	var info := game.item(item.index)
	var sheet := game.sheet()
	var out := []
	if info.price > 0:
		out.append(["Price: %s Gold" % Bag.commas(info.price), Art.GOLD if sheet.gold >= info.price else Tip.RED])
	if info.medals:
		out.append(["%d Victory Points" % info.medals, Art.GOLD if sheet.medals >= info.medals else Tip.RED])
	for other: int in info.needs:
		var enough: bool = held(other) >= info.needs[other]
		out.append(["%d %s" % [info.needs[other], game.item(other).get("name", "?")], Art.GOLD if enough else Tip.RED])
	out.append(["<Left Click to Purchase>", Tip.LIME])
	if info.stack > 1:
		out.append(["<Shift + Left Click to Multi-Purchase>", Tip.LIME])
	return out


func held(index: int) -> int:
	var sum := 0
	var bag: Dictionary = game.sheet().bag
	for place: int in bag:
		# What lies in the safe cannot be spent.
		if bag[place].index == index and place < game.safe().first:
			sum += bag[place].count
	return sum


func buy(cell: Control) -> void:
	if hud.asking():
		return
	var info := game.item(cell.item.index)
	var from := shop
	var shelf: int = cell.place
	var words := func(n):
		if info.price == 0:
			return "Purchase %d %s?" % [n, info.name]
		return "%s\nThe Total cost of this item is %s Gold. Are you sure you want to purchase this item?" % [
			info.name if n == 1 else "%d %s" % [n, info.name], Bag.commas(info.price * n)]
	var most: int = mini(info.stack, MOST) if Input.is_key_pressed(KEY_SHIFT) else 1
	Ask.about(hud, words, func(n):
		game.buy(from, shelf, n)
		game.play_sound("BUY_ITEM"), most)


## Something in the bag or worn was clicked while selling or repairing.
func deal(cell: Control) -> void:
	if mode == "sell" and cell.kind == "bag":
		sell(cell)
	elif mode == "fix":
		fix(cell)


func sell(cell: Control) -> void:
	if hud.asking():
		return
	var item: Dictionary = cell.item
	var place: int = cell.place
	var name: String = game.item(item.index).name
	var each := game.offer(item.index, item.wear)
	var words := func(n):
		if item.count == 1:
			return "%s will be sold,\nand you will receive %s Gold in return. Are you sure that you want to sell this item?" % [name, Bag.commas(each)]
		return "%d %ss will be sold,\nand you will receive %s Gold in return. Are you sure that you want to sell these items?" % [n, name, Bag.commas(each * n)]
	Ask.about(hud, words, func(n):
		game.sell(place, n)
		game.play_sound("GOLD_PAY_OUT"), item.count, item.count)


func fix(cell: Control) -> void:
	if hud.asking():
		return
	var item: Dictionary = cell.item
	var info := game.item(item.index)
	if not info.get("durability", 0):
		return hud.chat.add("This item has no durability.", Art.BAD)
	if item.wear == 0:
		return hud.chat.add("This item's durability is already at the max limit.", Art.BAD)
	var cost := game.repair_cost(item.index, item.wear, item.upgrade)
	var place: Variant = cell.place
	var words := "%s will be repaired.\nThe service fee is %s Gold. Are you sure that you want to repair this item?" % [info.name, Bag.commas(cost)]
	Ask.about(hud, func(_n): return words, func(_n):
		game.repair(place)
		game.play_sound("ITEM_REPAIR"))


func fix_all() -> void:
	if hud.asking():
		return
	var count := 0
	var cost := 0
	for item: Dictionary in game.sheet().worn.values():
		if item.wear > 0:
			count += 1
			cost += game.repair_cost(item.index, item.wear, item.upgrade)
	if count == 0:
		return hud.chat.add("There are no items available for repair.", Art.BAD)
	var words := "%d items will be repaired.\nThe total service fee is %s Gold. Are you sure that you want to repair these items?" % [count, Bag.commas(cost)]
	Ask.about(hud, func(_n): return words, func(_n):
		game.repair(null)
		game.play_sound("ITEM_REPAIR"))


func _can_drop_data(_at: Vector2, data: Variant) -> bool:
	return data is Control and data.get("kind") == "bag"


func _drop_data(_at: Vector2, data: Variant) -> void:
	sell(data)
