extends Panel
## How to buy a piece of clothing: for how long, with or without sockets, and with which ability.

const Art = preload("res://ui/art.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const Tip = preload("res://ui/item_tip.gd")
const Controls = preload("res://ui/controls.gd")
const WIDE = 250.0

var game: DfoGame
var goods := {}
var act := Callable()
var plans: Array = []
var choices: Array = []
var plan := 0
var option := 0
var rows: Array[Array] = [[], []]


## `then` gets the goods with the way to buy them, once it is chosen.
static func between(on: Node, for_game: DfoGame, what: Dictionary, then: Callable) -> void:
	var clothing := for_game.clothing(what.index)
	if clothing.is_empty() or (clothing.plans.size() < 2 and clothing.choices.size() < 2):
		return then.call(what)
	var box: Panel = load("res://ui/choose.gd").new()
	box.game = for_game
	box.goods = what
	box.act = then
	box.plans = clothing.plans
	box.choices = clothing.choices
	on.add_child(box)


func _ready() -> void:
	add_to_group("questions")
	z_index = 200
	# For good is what most want.
	for i in plans.size():
		if plans[i].days == 0:
			plan = i
			break
	var high := 100 + plans.size() * 22 + (20 + mini(choices.size(), 7) * 22 if choices else 0)
	Art.furnish(self, "Purchase", Vector2(195, maxf(roundf((470 - high) / 2.0), 4)), Vector2(WIDE, high))
	var cell := Cell.make(game, "look", 0, Vector2(12, 24))
	add_child(cell)
	cell.put({"index": goods.index, "count": 1, "wear": 0, "upgrade": 0})
	var name := Art.label(goods.name, Vector2(46, 24), Art.RARITY[clampi(goods.rarity, 0, 5)])
	name.size = Vector2(WIDE - 58, 28)
	name.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(name)
	var y := 58.0
	for i in plans.size():
		var one: Dictionary = plans[i]
		var words := "Permanent" if one.days == 0 else "%d days" % one.days
		if one.sockets:
			words += "  (%d emblem sockets)" % one.sockets.size()
		y = row(0, i, words, "%s NX" % Bag.commas(one.price), y)
	if choices:
		add_child(Art.label("Ability", Vector2(12, y + 3), Art.GOLD))
		y += 20
		var list := Art.column(0)
		for i in choices.size():
			var line := entry(1, i, Tip.bonus(choices[i]), "")
			list.add_child(line)
		add_child(Art.scroller(Vector2(10, y), Vector2(WIDE - 18, mini(choices.size(), 7) * 22), list))
	for button in [["OK", 58, done], ["Cancel", 128, queue_free]]:
		var node := Art.button(button[0], Vector2(button[1], high - 32), 64)
		node.pressed.connect(button[2])
		add_child(node)
	(find_child("Close", true, false) as BaseButton).pressed.connect(queue_free)
	light()


func entry(which: int, i: int, words: String, right: String) -> Panel:
	var line := Art.entry(Vector2(WIDE - 32 if which else WIDE - 20, 21), false, func():
		if which:
			option = i
		else:
			plan = i
		light())
	line.add_child(Art.field(words, Vector2(8, 3), 150 if right else 200))
	if right:
		line.add_child(Art.field(right, Vector2(150, 3), WIDE - 178, Art.GOLD, HORIZONTAL_ALIGNMENT_RIGHT))
	rows[which].append(line)
	return line


func row(which: int, i: int, words: String, right: String, y: float) -> float:
	var line := entry(which, i, words, right)
	line.position = Vector2(10, y)
	add_child(line)
	return y + 22


func light() -> void:
	for which in 2:
		var chosen: int = option if which else plan
		for i in rows[which].size():
			rows[which][i].add_theme_stylebox_override("panel", Art.box_of(Art.COMMON, 47 if i == chosen else 46))


func done() -> void:
	var bought := goods.duplicate()
	bought.plan = plan + 1 if plans else 0
	bought.option = option + 1 if choices else 0
	if plans:
		bought.price = plans[plan].price
	queue_free()
	act.call(bought)


func _input(event: InputEvent) -> void:
	if Controls.matches_nav(event, "cancel"):
		queue_free()
	elif Controls.matches_nav(event, "confirm"):
		done()
	else:
		return
	get_viewport().set_input_as_handled()
