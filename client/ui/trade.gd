extends Panel
## Two people at a table: what the other one offers is above, one's own below.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const PICTURE = "interface/tradewindow.img"
const CORNER = Vector2(6, 24)
const COLUMNS = 6
const PLACES = 12
## Upper half and lower half.
const HALVES = [Vector2(0, 0), Vector2(0, 144)]

var hud: Control
var game: DfoGame
var table := {}
var caption: Label
var cells := [[], []]
var names := [Art.field("", CORNER + Vector2(8, 7), 104, Art.GOLD), Art.field("", CORNER + Vector2(8, 151), 104, Art.GOLD)]
var sums := [Art.field("", CORNER + Vector2(140, 7), 96, Color.WHITE, HORIZONTAL_ALIGNMENT_RIGHT),
		Art.field("", CORNER + Vector2(140, 151), 96, Color.WHITE, HORIZONTAL_ALIGNMENT_RIGHT)]
var lights: Array[TextureRect] = []
var ready_signs: Array[TextureRect] = []
var purse: TextureButton
var lock: Button
var agree: Button


func _ready() -> void:
	Art.furnish(self, "Trade", Vector2(100, 52), Vector2(256, 326), Art.BAG)
	caption = Art.caption(self)
	add_child(Art.pic(PICTURE, 0, CORNER))
	for half in 2:
		for i in PLACES:
			var at: Vector2 = CORNER + HALVES[half] + Vector2(32 + (i % COLUMNS) * 30, 38 + (i / COLUMNS) * 32)
			add_child(Art.pic(Art.COMMON, 57, at))
			var cell := Cell.make(game, "look", i, at)
			if half == 1:
				cell.clicked.connect(func(): give_back(i))
				cell.used.connect(func(): give_back(i))
				cell.dropped.connect(take)
			cells[half].append(cell)
			add_child(cell)
		add_child(names[half])
		add_child(sums[half])
	for sign in [[1, Vector2(1, 1)], [2, Vector2(1, 122)]]:
		var light := Art.pic(PICTURE, sign[0], CORNER + sign[1])
		light.hide()
		lights.append(light)
		add_child(light)
	for sign in [[3, Vector2(72, 118)], [4, Vector2(116, 123)]]:
		var done := Art.pic(PICTURE, sign[0], CORNER + sign[1])
		done.hide()
		ready_signs.append(done)
		add_child(done)
	purse = Art.picture_button(PICTURE, [6, 7, 8, 5], CORNER + Vector2(117, 146))
	purse.tooltip_text = "Offer Gold"
	purse.pressed.connect(ask_gold)
	add_child(purse)
	lock = Art.button("Confirm", Vector2(24, 296), 66)
	lock.tooltip_text = "Nothing more to add.\nOnce both of you have confirmed, you can trade."
	lock.pressed.connect(func(): game.lock_trade())
	agree = Art.button("Trade", Vector2(95, 296), 66)
	agree.pressed.connect(func(): game.agree_trade())
	var no := Art.button("Cancel", Vector2(166, 296), 66)
	no.pressed.connect(game.cancel_trade)
	for button in [lock, agree, no]:
		add_child(button)
	(find_child("Close", true, false) as BaseButton).pressed.connect(game.cancel_trade)
	game.trading.connect(show_table)
	game.trade_asked.connect(asked)


func asked(from: String) -> void:
	var ask: Panel = Ask.about(hud, func(_n): return "%s would like to trade with you.\nDo you accept?" % from, func(_n): game.answer_trade(from, true))
	ask.refuse = func(): game.answer_trade(from, false)


func show_table(now: Dictionary) -> void:
	if now.is_empty():
		table = {}
		return hide()
	if table.is_empty():
		show()
		hud.bag.show()
		hud.bag.move_to_front()
		move_to_front()
		game.play_sound("WINDOW_SHOW")
	table = now
	names[0].text = table.with
	names[1].text = "Your offer"
	for half in 2:
		var side: Dictionary = [table.theirs, table.mine][half]
		sums[half].text = Bag.commas(side.gold)
		lights[half].visible = side.locked
		ready_signs[half].visible = side.agreed
		for i in PLACES:
			cells[half][i].put(side.items[i] if i < side.items.size() else {})
	lock.disabled = table.mine.locked
	purse.disabled = table.mine.locked
	agree.disabled = not (table.mine.locked and table.theirs.locked) or table.mine.agreed


## What is on one's side now, by the place in the bag it comes from.
func offered() -> Dictionary:
	var out := {}
	for item: Dictionary in table.mine.items:
		out[int(item.place)] = int(item.count)
	return out


func offer(items: Dictionary, gold: int) -> void:
	game.offer_trade(items, gold)


## Something in the bag was clicked or dragged here.
func take(cell: Control) -> void:
	if table.is_empty() or table.mine.locked:
		return
	if cell.kind != "bag":
		return hud.chat.add("Take it off first.", Art.BAD)
	var from: int = cell.place
	var many: int = cell.item.count
	var add := func(n: int):
		var items := offered()
		items[from] = n
		offer(items, table.mine.gold)
	if many > 1:
		var name: String = game.item(cell.item.index).name
		Ask.about(hud, func(n): return "Offer %d %s?" % [n, name], add, many, many)
	else:
		add.call(1)


func give_back(which: int) -> void:
	if table.mine.locked or which >= table.mine.items.size():
		return
	var items := offered()
	items.erase(int(table.mine.items[which].place))
	offer(items, table.mine.gold)


func ask_gold() -> void:
	var most: int = game.sheet().gold
	if most > 0:
		Ask.about(hud, func(n): return "Offer %s Gold?" % Bag.commas(n), func(n): offer(offered(), n), most, maxi(table.mine.gold, 1))


func _can_drop_data(_at: Vector2, data: Variant) -> bool:
	return data is Control and data.get("kind") == "bag"


func _drop_data(_at: Vector2, data: Variant) -> void:
	take(data)
