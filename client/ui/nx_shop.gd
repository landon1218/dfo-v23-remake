extends Control
## The item shop, where NX is spent: avatars, which can be tried on, creatures, and other goods.
## What one chooses goes into a basket, and a window like the original's asks before it is paid.

const Art = preload("res://ui/art.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const Choose = preload("res://ui/choose.gd")
const Controls = preload("res://ui/controls.gd")
const CASH = "interface/cashshop/newcashshop.img"
const BUY = "interface/cashshop/cs_buywindow.img"
const CARD = Vector2(191, 77)
const CREAM = Color8(249, 233, 190)
const SAND = Color8(214, 206, 189)
## Tab to its pictures, the background, where its cards begin, how many rows, and which side of the
## bag is shown beside them, from which place on.
const PAGES = {
	"avatar": [[2, 3, 4, 5], 12, 60, 151, 4, 1, 0],
	"item": [[6, 7, 8, 9], 118, 22, 70, 5, 0, 1],
	"creature": [[10, 11, 12, 13], 218, 22, 70, 5, 2, 0],
}
## Slot, the first of its tab's three pictures.
const SLOTS = [["hat avatar", 64], ["hair avatar", 67], ["face avatar", 70], ["breast avatar", 82], ["coat avatar", 73], ["waist avatar", 85],
		["pants avatar", 76], ["shoes avatar", 79], ["skin avatar", 88]]
## The nine places beside the figure, in the order of picture 61.
const GRID = ["hair avatar", "hat avatar", "face avatar", "breast avatar", "coat avatar", "skin avatar", "waist avatar", "pants avatar", "shoes avatar"]
const MOST = 20
const LINES = 4

var hud: Control
var game: DfoGame
var sheet := {}
var category := "avatar"
var view_job := 0
var slot := "hat avatar"
var page := 0
var chosen := 0
var catalog: Array[Dictionary] = []
## The class, tab and slot that the catalog is for.
var listed := []
## Slot to what is tried on.
var tried := {}
var cart: Array[Dictionary] = []
var cart_page := 0
## The NX there was when something was bought, until the server has answered.
var before := -1

var back := TextureRect.new()
var tabs := {}
var slot_tabs := {}
var classes := OptionButton.new()
var cards := Control.new()
var pager := Control.new()
var pages := Art.field("", Vector2(18, 1), 50, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER)
var turns: Array[TextureButton] = []
var stage := Control.new()
var puppet := DfoPuppet.new()
var stage_cells := {}
var cells := Control.new()
var money := {}
var add: Button
var buy: Button

var dark := ColorRect.new()
var checkout: Panel
var lines := Control.new()
var line_turns: Array[TextureButton] = []
var line_pages := Art.field("", Vector2(122, 352), 60, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER)
var sums: Array[Label] = []
var pay: Button


func _ready() -> void:
	size = Vector2(640, 480)
	z_index = 180
	mouse_filter = MOUSE_FILTER_STOP
	back.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(back)
	for name: String in PAGES:
		var frames: Array = PAGES[name][0]
		var tab := Art.picture_button(CASH, frames, Vector2(PAGES[name][1], 6))
		tab.pressed.connect(set_category.bind(name))
		tabs[name] = tab
		add_child(tab)
	var leave := Art.picture_button(CASH, [18, 19, 20, 21], Vector2(546, 6))
	leave.pressed.connect(close_shop)
	add_child(leave)
	# The pictures of a button are not all as large: the lit ones reach further out.
	for button: TextureButton in tabs.values() + [leave]:
		button.custom_minimum_size = Vector2(92, 24)
		button.stretch_mode = TextureButton.STRETCH_KEEP_CENTERED

	classes.position = Vector2(14, 104)
	classes.size = Vector2(130, 20)
	classes.focus_mode = FOCUS_NONE
	var jobs := game.jobs()
	for job: int in jobs:
		classes.add_item(jobs[job], job)
	classes.item_selected.connect(func(i):
		view_job = classes.get_item_id(i)
		tried.clear()
		turn_to(0)
		update_puppet())
	add_child(classes)
	var x := 9.0
	for one: Array in SLOTS:
		var tab := Art.picture_button(CASH, [one[1], one[1] + 1, one[1] + 2], Vector2(x, 126))
		tab.pressed.connect(func():
			slot = one[0]
			turn_to(0))
		slot_tabs[one[0]] = tab
		add_child(tab)
		x += Art.tex(CASH, one[1]).get_width() + 1
	pager.add_child(Art.pic(CASH, 25))
	for way in [[26, 3, -1], [30, 68, 1]]:
		var turn := Art.picture_button(CASH, [way[0], way[0] + 1, way[0] + 2, way[0] + 3], Vector2(way[1], 3))
		turn.pressed.connect(func(): turn_to(page + way[2]))
		turns.append(turn)
		pager.add_child(turn)
	pager.add_child(pages)
	add_child(pager)
	add_child(cards)
	build_stage()
	add_child(cells)
	for one in [["tokens", 430, 368, 80], ["medals", 430, 391, 80], ["bonus", 534, 368, 94], ["gold", 534, 391, 94], ["nx", 0, 0, 0]]:
		money[one[0]] = Art.field("", Vector2(one[1], one[2]), one[3], CREAM, HORIZONTAL_ALIGNMENT_RIGHT)
		add_child(money[one[0]])
	add = green("Put in Basket", 92)
	add.pressed.connect(func():
		if chosen < catalog.size():
			add_to_cart(catalog[chosen]))
	add_child(add)
	buy = green("Buy All", 116)
	buy.pressed.connect(open_checkout)
	add_child(buy)
	build_checkout()
	game.sheet_changed.connect(on_sheet)
	hide()


func build_stage() -> void:
	stage.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(stage)
	# Small enough to leave the picture's own words free.
	for ring in [[63, Vector2(411, 197)], [62, Vector2(414, 199)]]:
		var picture := Art.pic(CASH, ring[0], ring[1])
		picture.scale = Vector2(0.57, 0.65)
		stage.add_child(picture)
	puppet.position = Vector2(474, 212)
	stage.add_child(puppet)
	for way in [[26, 412, true], [30, 521, false]]:
		var turn := Art.picture_button(CASH, [way[0], way[0] + 1, way[0] + 2, way[0] + 3], Vector2(way[1], 150))
		turn.pressed.connect(func(): puppet.left = way[2])
		stage.add_child(turn)
	var grid := Vector2(538, 44)
	stage.add_child(Art.pic(CASH, 61, grid))
	for i in GRID.size():
		var cell := Cell.make(game, "look", GRID[i], grid + Vector2(1 + (i % 3) * 33, 1 + (i / 3) * 34))
		# A click takes off again what was tried on.
		cell.clicked.connect(func():
			if tried.erase(GRID[i]):
				Art.click()
				update_puppet())
		stage_cells[GRID[i]] = cell
		stage.add_child(cell)


## A button of the shop's green.
static func green(words: String, wide: float) -> Button:
	var button := Art.button(words, Vector2.ZERO, wide)
	for pair in [["normal", 3], ["hover", 4], ["pressed", 5], ["disabled", 6]]:
		var box: StyleBoxTexture = Art.box_of(BUY, pair[1], 5)
		box.content_margin_top = 2
		button.add_theme_stylebox_override(pair[0], box)
	return button


func build_checkout() -> void:
	dark.size = size
	dark.color = Color(0.7, 0.8, 0.85, 0.35)
	dark.mouse_filter = MOUSE_FILTER_STOP
	dark.hide()
	add_child(dark)
	checkout = Art.window("Item Shop Checkout", Vector2(71, 58), Vector2(498, 386), Art.BAG)
	checkout.find_child("Close", true, false).pressed.connect(dark.hide)
	dark.add_child(checkout)
	checkout.add_child(Art.pic(BUY, 1, Vector2(7, 16)))
	checkout.add_child(Art.label("These will be bought:", Vector2(92, 24), SAND))
	lines.position = Vector2(12, 44)
	checkout.add_child(lines)
	checkout.add_child(Art.pic(CASH, 25, Vector2(109, 350)))
	for way in [[26, 112, -1], [30, 177, 1]]:
		var turn := Art.picture_button(CASH, [way[0], way[0] + 1, way[0] + 2, way[0] + 3], Vector2(way[1], 353))
		turn.pressed.connect(func(): turn_cart(way[2]))
		line_turns.append(turn)
		checkout.add_child(turn)
	checkout.add_child(line_pages)
	checkout.add_child(Art.label("Please look at what you\nare about to buy, and\nclick Buy to pay for it.", Vector2(308, 28)))
	checkout.add_child(Art.pic(BUY, 2, Vector2(302, 262)))
	for one in [["NX you have", 268, Color.WHITE], ["To pay", 283, Color.WHITE], ["NX left", 312, Art.GOLD]]:
		checkout.add_child(Art.label(one[0], Vector2(309, one[1]), SAND))
		var sum := Art.field("", Vector2(394, one[1]), 90, one[2], HORIZONTAL_ALIGNMENT_RIGHT)
		sums.append(sum)
		checkout.add_child(sum)
	checkout.add_child(Art.rule(Vector2(309, 303), 175))
	pay = green("Buy", 62)
	pay.position = Vector2(332, 348)
	pay.pressed.connect(confirm_purchase)
	checkout.add_child(pay)
	var no := Art.button("Cancel", Vector2(400, 348), 62)
	no.pressed.connect(dark.hide)
	checkout.add_child(no)


func open_shop() -> void:
	sheet = game.sheet()
	view_job = maxi(sheet.get("job", 0), 0)
	for i in classes.item_count:
		if classes.get_item_id(i) == view_job:
			classes.select(i)
	tried.clear()
	dark.hide()
	show()
	move_to_front()
	set_category(category)
	update_puppet()
	game.play_sound("WINDOW_SHOW")


func close_shop() -> void:
	dark.hide()
	hide()


func on_sheet(now: Dictionary) -> void:
	sheet = now
	if not visible:
		return
	if before >= 0 and sheet.get("nx", 0) < before:
		before = -1
		cart.clear()
		dark.hide()
		game.play_sound("QUEST_COMPLETE1")
	update_money()
	fill_cells()
	update_puppet()


func update_money() -> void:
	money.tokens.text = Bag.commas(sheet.get("tokens", 0))
	money.medals.text = Bag.commas(sheet.get("medals", 0))
	money.gold.text = Bag.commas(sheet.get("gold", 0))
	money.bonus.text = "0"
	money.nx.text = "%s NX" % Bag.commas(sheet.get("nx", 0))
	buy.text = "Buy All (%d)" % cart.size()
	buy.disabled = cart.is_empty()


func cart_total() -> int:
	return cart.reduce(func(sum, one): return sum + one.price, 0)


func set_category(which: String) -> void:
	category = which
	var avatars := category == "avatar"
	back.texture = Art.tex(CASH, PAGES[category][2])
	for name: String in tabs:
		tabs[name].texture_normal = Art.tex(CASH, PAGES[name][0][2 if name == category else 0])
	for node: Control in [classes, stage] + slot_tabs.values():
		node.visible = avatars
	pager.position = Vector2(312, 104) if avatars else Vector2(312, 46)
	# The first picture has a wide field for the NX, the other a small one after its name.
	money.nx.position = Vector2(418, 415) if avatars else Vector2(550, 418)
	money.nx.size.x = 210.0 if avatars else 78.0
	add.position = Vector2(540, 160) if avatars else Vector2(412, 440)
	add.custom_minimum_size.x = 92 if avatars else 70
	add.size.x = add.custom_minimum_size.x
	add.text = "Add to Cart" if avatars else "Add"
	buy.position = Vector2(516, 437) if avatars else Vector2(484, 440)
	buy.custom_minimum_size.x = 116 if avatars else 150
	buy.size.x = buy.custom_minimum_size.x
	var side: Array = Bag.SIDES[PAGES[category][5]]
	Art.empty(cells)
	var top := 265 if avatars else 205
	for i in mini(21 if avatars else 35, side[3]):
		var place: int = side[2] + PAGES[category][6] * Bag.PER_PAGE + i
		if side[2] == 0 and i >= Bag.PER_PAGE:
			break
		cells.add_child(Cell.make(game, "look", place, Vector2((411 if avatars else 416) + (i % 7) * 30, top + (i / 7) * 30)))
	fill_cells()
	turn_to(0)
	update_money()


func fill_cells() -> void:
	for cell in cells.get_children():
		cell.put(sheet.get("bag", {}).get(cell.place, {}))


func turn_to(to: int) -> void:
	for name: String in slot_tabs:
		var first: int = SLOTS.filter(func(one): return one[0] == name)[0][1]
		slot_tabs[name].texture_normal = Art.tex(CASH, first + 2 if name == slot else first)
	var wanted := [view_job, category, slot if category == "avatar" else ""]
	if wanted != listed:
		listed = wanted
		catalog.assign(game.nx_catalog(wanted[0], wanted[1], wanted[2]))
	var each: int = PAGES[category][4] * 2
	var last := maxi(ceili(catalog.size() / float(each)) - 1, 0)
	page = clampi(to, 0, last)
	chosen = page * each
	turns[0].disabled = page == 0
	turns[1].disabled = page == last
	pages.text = "%d / %d" % [page + 1, last + 1]
	Art.empty(cards)
	for i in mini(each, catalog.size() - page * each):
		cards.add_child(card(page * each + i, Vector2(13 + (i % 2) * 193, PAGES[category][3] + roundf((i / 2) * 79.4))))
	light()


func card(which: int, at: Vector2) -> Control:
	var goods := catalog[which]
	var node := Control.new()
	node.position = at
	node.size = CARD
	node.set_meta("which", which)
	var shine := Art.pic(CASH, 1)
	shine.name = "Light"
	node.add_child(shine)
	node.add_child(Art.field(goods.name, Vector2(4, 3), 183, Art.RARITY[clampi(goods.rarity, 0, Art.RARITY.size() - 1)], HORIZONTAL_ALIGNMENT_CENTER))
	node.add_child(Art.field("%s NX" % Bag.commas(goods.price), Vector2(80, 25), 104, Color.WHITE, HORIZONTAL_ALIGNMENT_RIGHT))
	if goods.get("virtual", false):
		var about := Art.words(Vector2(44, 41), Vector2(142, 34))
		about.mouse_filter = MOUSE_FILTER_IGNORE
		Art.say(about, goods.explain, Color(0.8, 0.8, 0.78))
		node.add_child(about)
	var cell := Cell.make(game, "look", goods.index, Vector2(8, 25))
	node.add_child(cell)
	cell.put({"index": goods.index, "count": goods.count, "wear": 0, "upgrade": 0, "virtual": goods.get("virtual", false),
			"name": goods.name, "price": goods.price, "icon": goods.get("icon"), "explain": goods.get("explain", "")})
	cell.clicked.connect(pick.bind(which))
	cell.used.connect(add_to_cart.bind(goods))
	node.gui_input.connect(func(event: InputEvent):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			if event.double_click:
				add_to_cart(goods)
			else:
				pick(which))
	node.mouse_entered.connect(func(): shine.show())
	node.mouse_exited.connect(func(): shine.visible = chosen == which)
	return node


func light() -> void:
	for node in cards.get_children():
		node.get_node("Light").visible = node.get_meta("which") == chosen
	add.disabled = catalog.is_empty()


## Choose one of the goods. Avatars are tried on at once.
func pick(which: int) -> void:
	chosen = which
	Art.click()
	light()
	try_on(catalog[which])


func try_on(goods: Dictionary) -> void:
	var where: String = goods.get("slot", "")
	if where.contains("avatar"):
		tried[where] = int(goods.index)
		update_puppet()


func update_puppet() -> void:
	var worn := {}
	if view_job == int(sheet.get("job", -1)):
		for name: String in sheet.get("worn", {}):
			worn[name] = int(sheet.worn[name].index)
	worn.merge(tried, true)
	var grown := int(sheet.get("grow_type", 0)) if view_job == int(sheet.get("job", -1)) else 0
	puppet.dress(game, view_job, grown, PackedInt32Array(worn.values()))
	for name: String in stage_cells:
		stage_cells[name].put({"index": worn[name], "count": 1, "wear": 0, "upgrade": 0} if worn.has(name) else {})


func add_to_cart(goods: Dictionary) -> void:
	if cart.size() >= MOST:
		return hud.chat.add("No more than %d things can be bought at once." % MOST, Art.BAD)
	if goods.get("slot", "").contains("avatar"):
		return Choose.between(self, game, goods, put_in)
	put_in(goods)


func put_in(goods: Dictionary) -> void:
	cart.append(goods)
	game.play_sound("ICON_PICK")
	update_money()


func open_checkout() -> void:
	if cart.is_empty():
		return
	cart_page = 0
	turn_cart(0)
	dark.show()
	game.play_sound("WINDOW_SHOW")


func turn_cart(by: int) -> void:
	var last := maxi(ceili(cart.size() / float(LINES)) - 1, 0)
	cart_page = clampi(cart_page + by, 0, last)
	line_turns[0].disabled = cart_page == 0
	line_turns[1].disabled = cart_page == last
	line_pages.text = "%d / %d" % [cart_page + 1, last + 1]
	Art.empty(lines)
	for i in mini(LINES, cart.size() - cart_page * LINES):
		var n := cart_page * LINES + i
		var goods := cart[n]
		var line := Art.pic(BUY, 0, Vector2(0, i * 75))
		line.add_child(Art.field(goods.name, Vector2(42, 3), 206, Art.RARITY[clampi(goods.rarity, 0, Art.RARITY.size() - 1)]))
		line.add_child(Art.field("%s NX" % Bag.commas(goods.price), Vector2(160, 48), 112, CREAM, HORIZONTAL_ALIGNMENT_RIGHT))
		var icon := TextureRect.new()
		icon.texture = goods.get("icon")
		icon.position = Vector2(8, 8)
		icon.mouse_filter = MOUSE_FILTER_IGNORE
		line.add_child(icon)
		var drop := Art.picture_button(Art.COMMON, [42, 43, 44, 45], Vector2(264, 5))
		drop.pressed.connect(func():
			cart.remove_at(n)
			update_money()
			if cart.is_empty():
				dark.hide()
			else:
				turn_cart(0))
		line.add_child(drop)
		lines.add_child(line)
	var have: int = sheet.get("nx", 0)
	var left := have - cart_total()
	sums[0].text = Bag.commas(have)
	sums[1].text = Bag.commas(cart_total())
	sums[2].text = Bag.commas(left) if left >= 0 else "-" + Bag.commas(-left)
	sums[2].add_theme_color_override("font_color", Art.BAD if left < 0 else Art.GOLD)
	pay.disabled = left < 0


func confirm_purchase() -> void:
	if cart.is_empty() or pay.disabled:
		return
	var orders: Array[Dictionary] = []
	for goods in cart:
		orders.append({"item": int(goods.index), "count": int(goods.count), "plan": goods.get("plan", 0), "option": goods.get("option", 0)})
	before = sheet.get("nx", 0)
	game.buy_nx(orders)


func _unhandled_input(event: InputEvent) -> void:
	if not visible or hud.asking():
		return
	if dark.visible:
		if Controls.matches_nav(event, "confirm"):
			confirm_purchase()
		elif Controls.matches_nav(event, "cancel"):
			dark.hide()
		else:
			return
		return get_viewport().set_input_as_handled()
	var each: int = PAGES[category][4] * 2
	for way in [["left", -1], ["right", 1], ["up", -2], ["down", 2]]:
		if Controls.matches_nav(event, way[0]):
			get_viewport().set_input_as_handled()
			var to: int = chosen + way[1]
			if to < 0 or to >= catalog.size():
				return
			if to / each != page:
				turn_to(to / each)
			return pick(to)
	if Controls.matches_nav(event, "confirm"):
		if chosen < catalog.size():
			add_to_cart(catalog[chosen])
	elif Controls.matches_nav(event, "cancel") or Controls.matches_event(event, "nx_shop"):
		close_shop()
	else:
		return
	get_viewport().set_input_as_handled()
