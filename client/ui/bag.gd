extends Panel
## What one wears and carries. The places are the original's (`docs/PARITY.md`, "The bag").

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Say = preload("res://ui/say.gd")
const Cell = preload("res://ui/item_cell.gd")
const Tabs = preload("res://ui/tabs.gd")
const Tip = preload("res://ui/item_tip.gd")
const PICTURE = "interface/newiteminventory.img"
const CREATURES = "interface/creature.img"
## Where the original's numbers start.
const CORNER = Vector2(11, 0)
const COLUMNS = 8
const PER_PAGE = 32
## The upper tabs: name, picture, first place in the bag and how many there are, and the slots worn.
const SIDES = [
	["Inventory", 0, 9, 32, {
		"weapon": Vector2(175, 78), "title name": Vector2(207, 78), "coat": Vector2(37, 46), "shoulder": Vector2(5, 46),
		"pants": Vector2(69, 46), "shoes": Vector2(5, 78), "waist": Vector2(37, 78), "amulet": Vector2(175, 46),
		"wrist": Vector2(143, 46), "ring": Vector2(207, 46),
	}],
	["Avatar", 11, 1000, 105, {
		"hair avatar": Vector2(137, 67), "hat avatar": Vector2(170, 67), "face avatar": Vector2(203, 67),
		"breast avatar": Vector2(137, 101), "coat avatar": Vector2(170, 101), "skin avatar": Vector2(203, 101),
		"waist avatar": Vector2(137, 135), "pants avatar": Vector2(170, 135), "shoes avatar": Vector2(203, 135),
	}],
	["Creature", 12, 2000, 238, {
		"creature": Vector2(6, 48), "artifact red": Vector2(204, 48), "artifact blue": Vector2(204, 94),
		"artifact green": Vector2(204, 141),
	}],
]
const TABS = ["Equipment", "Consumable", "Material", "Quest"]
const TAB_HINTS = [
	"An Inventory tab\nthat only displays equipment items.", "An Inventory tab\nthat only displays consumable items.",
	"An Inventory tab\nthat only displays crafting items.", "An Inventory tab\nthat only displays quest items.",
]
## The dark stone behind the character, which hides what sticks out of it.
const STAGE = Rect2(0, 40, 240, 95)

var hud: Control
var game: DfoGame
var sheet := {}
var side := 0
var tab := 0
var page := 0
var picture := TextureRect.new()
var figure: DfoPuppet
var pet: DfoPuppet
var stage := Control.new()
## The creature's name and how it is.
var raising := Control.new()
var pet_name := Art.label("", CORNER + Vector2(6, 142), Color(0.45, 0.85, 1.0))
var pet_level := Art.label("", CORNER + Vector2(6, 157))
var pet_bars: Array[Control] = []
var side_tabs: Control
var tabs: Control
var cells: Array[Control] = []
var worn := {}
var sort: Button
## The lower part with weight and money, which only the first page has room for.
var purse := Control.new()
var weight := Art.label("", CORNER + Vector2(37, 292))
var weight_bar := Control.new()
var waiting := Art.label("", CORNER + Vector2(-2, 303), Art.GOLD)
var pages := Art.label("", CORNER + Vector2(103, 347), Color(0.85, 0.82, 0.72))
var turns: Array[TextureButton] = []
var tokens := money(Vector2(28, 320), 66, "Current Tokens:\nTokens enable you to resume the game\nupon death while in a dungeon.")
var nx_lbl := money(Vector2(28, 344), 66, "Current NX:\nSpend NX in the Item Shop (U).\nEarn NX by clearing dungeons at your level,\ncompleting quests, and leveling up.")
var medals := money(Vector2(138, 320), 98, "Current Victory Points:\nYou can gain these points\nby winning matches in PvP Arena.")
var gold := money(Vector2(138, 344), 98, "Current Gold:\nYou can obtain Gold by picking it up in dungeons\nor by selling items.")


static func money(at: Vector2, wide: float, hint: String) -> Label:
	var label := Art.label("", CORNER + at, Color(0.975, 0.914, 0.745))
	label.size = Vector2(wide, 14)
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	label.mouse_filter = Control.MOUSE_FILTER_STOP
	label.tooltip_text = hint
	return label


func _ready() -> void:
	Art.furnish(self, "Inventory (I)", Vector2(372, 22), Vector2(262, 370), Art.BAG)
	picture.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(picture)
	stage.position = CORNER + STAGE.position
	stage.size = STAGE.size
	stage.clip_contents = true
	stage.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(stage)
	figure = DfoPuppet.new()
	stage.add_child(figure)
	pet = DfoPuppet.new()
	pet.position = Vector2(98, 122)
	stage.add_child(pet)
	raising.mouse_filter = MOUSE_FILTER_IGNORE
	raising.add_child(pet_name)
	raising.add_child(pet_level)
	raising.add_child(Art.label("Hunger", CORNER + Vector2(6, 171)))
	for one in [[14, 159, "Experience until the next level"], [15, 173, "A well fed creature is at 100.\nIt gets hungry while it is with you and recovers while it rests in your Inventory.\nA starving creature does nothing."]]:
		var back := Art.pic(CREATURES, 13, CORNER + Vector2(48, one[1]))
		back.mouse_filter = MOUSE_FILTER_STOP
		back.tooltip_text = one[2]
		raising.add_child(back)
		var bar := Control.new()
		bar.position = back.position + Vector2(3, 3)
		bar.size = Vector2(0, 6)
		bar.clip_contents = true
		bar.mouse_filter = MOUSE_FILTER_IGNORE
		bar.add_child(Art.pic(CREATURES, one[0]))
		pet_bars.append(bar)
		raising.add_child(bar)
	var rename := Art.button("Rename", CORNER + Vector2(140, 169), 56)
	rename.pressed.connect(func(): Say.about(hud, "Name your creature (\"No Name\" for its own)", game.name_creature, 12, game.creature().get("name", "")))
	raising.add_child(rename)
	add_child(raising)
	purse.mouse_filter = MOUSE_FILTER_IGNORE
	purse.add_child(Art.pic(PICTURE, 13, CORNER + Vector2(-3, 315)))
	add_child(purse)
	side_tabs = Tabs.make(self, PackedStringArray(SIDES.map(func(one): return one[0])), CORNER + Vector2(-4, 18), 248, func(i): turn(i, 0, 0), 70)
	tabs = Tabs.make(self, PackedStringArray(TABS), CORNER + Vector2(-4, 138), 248, func(i): turn(0, i, 0))
	tabs.hints = PackedStringArray(TAB_HINTS)
	for i in PER_PAGE:
		var cell := Cell.make(game, "bag", 0, Vector2.ZERO)
		cell.clicked.connect(func(): clicked(cell))
		cell.used.connect(func(): use(cell))
		cell.dropped.connect(func(from): drop(from, cell))
		cell.more = hints
		cells.append(cell)
		add_child(cell)
	for one: Array in SIDES:
		for slot: String in one[4]:
			var cell := Cell.make(game, "worn", slot, CORNER + one[4][slot])
			cell.used.connect(func(): use(cell))
			cell.clicked.connect(func(): clicked(cell))
			cell.dropped.connect(func(from): drop(from, cell))
			cell.more = worn_hints
			worn[slot] = cell
			add_child(cell)
	purse.add_child(Art.label("Weight", CORNER + Vector2(-2, 292)))
	purse.add_child(Art.pic(PICTURE, 2, CORNER + Vector2(37, 294)))
	weight_bar.position = CORNER + Vector2(38, 295)
	weight_bar.size = Vector2(0, 8)
	weight_bar.clip_contents = true
	weight_bar.mouse_filter = MOUSE_FILTER_IGNORE
	weight_bar.add_child(Art.pic(PICTURE, 1))
	purse.add_child(weight_bar)
	sort = Art.button("Sort", CORNER + Vector2(191, 287), 50)
	sort.tooltip_text = "Sort items under each Inventory tab\nin ascending order,\nleaving no space in between."
	sort.pressed.connect(func(): game.sort_bag(first()))
	# The lower fields have buttons before them: to the shop where NX is spent, and gold.
	var to_shop := Art.picture_button(PICTURE, [3, 4, 5, 6], CORNER + Vector2(-1, 339))
	to_shop.tooltip_text = "Item Shop"
	to_shop.pressed.connect(func(): hud.nx_shop.open_shop())
	purse.add_child(to_shop)
	purse.add_child(Art.pic(PICTURE, 7, CORNER + Vector2(104, 339)))
	for node in [weight, waiting, tokens, nx_lbl, medals, gold]:
		purse.add_child(node)
	add_child(pages)
	add_child(sort)
	weight.mouse_filter = MOUSE_FILTER_STOP
	weight.size = Vector2(150, 14)
	for way in [[-1, 34, 84], [1, 38, 136]]:
		var frame: int = way[1]
		var button := Art.picture_button(Art.COMMON, [frame, frame + 1, frame + 2, frame + 3], CORNER + Vector2(way[2], 349))
		button.pressed.connect(func(): turn(side, tab, page + way[0]))
		turns.append(button)
		add_child(button)
	turn(0, 0, 0)


## The first place of the bag that this tab shows.
func first() -> int:
	return SIDES[side][2] + tab * PER_PAGE if side == 0 else SIDES[side][2]


func page_count() -> int:
	return ceili(SIDES[side][3] / float(PER_PAGE))


func turn(to_side: int, to_tab: int, to_page: int) -> void:
	side = to_side
	tab = to_tab
	page = clampi(to_page, 0, page_count() - 1)
	side_tabs.pick(side)
	tabs.visible = side == 0
	tabs.pick(tab)
	var frame: int = SIDES[side][1]
	picture.texture = Art.tex(PICTURE, frame)
	picture.position = CORNER + Vector2(-3, 39)
	stage.size.y = STAGE.size.y if side == 0 else 152.0
	figure.position = Vector2(118, 114) if side == 0 else Vector2(70, 128)
	pet.visible = side == 2
	figure.visible = side < 2
	for slot: String in worn:
		worn[slot].visible = SIDES[side][4].has(slot)
	purse.visible = side == 0
	sort.position.y = 287 if side == 0 else 345
	for button in turns:
		button.visible = page_count() > 1
	pages.visible = page_count() > 1
	pages.text = "%d / %d" % [page + 1, page_count()]
	# The avatars' and creatures' pictures have their grids further down.
	var top := 166 if side == 0 else (223 if side == 1 else 203)
	for i in PER_PAGE:
		cells[i].position = CORNER + Vector2((i % COLUMNS) * 30, top + (i / COLUMNS) * 30)
		cells[i].place = first() + page * PER_PAGE + i
		cells[i].visible = page * PER_PAGE + i < SIDES[side][3]
	fill()


func show_sheet(now: Dictionary) -> void:
	sheet = now
	if is_node_ready():
		fill()


func fill() -> void:
	if not sheet:
		return
	for cell in cells:
		cell.put(sheet.bag.get(cell.place, {}))
	for slot: String in worn:
		worn[slot].put(sheet.worn.get(slot, {}))
	var most := maxf(sheet.weight.y, 1.0)
	weight_bar.size.x = 149.0 * clampf(sheet.weight.x / most, 0, 1)
	weight.tooltip_text = "The maximum weight of items that can be carried.\n%.3f / %.3f kg" % [sheet.weight.x / 1000.0, most / 1000.0]
	waiting.text = "%d more wait for room" % sheet.waiting if sheet.waiting else ""
	tokens.text = commas(sheet.tokens)
	nx_lbl.text = commas(sheet.get("nx", 0))
	medals.text = commas(sheet.medals)
	gold.text = commas(sheet.gold)
	if sheet.job >= 0:
		figure.dress(game, sheet.job, sheet.grow_type, sheet.outfit)
	pet.show_creature(game, sheet.worn.get("creature", {}).get("index", -1))
	var now := game.creature()
	raising.visible = side == 2 and not now.is_empty()
	if now:
		pet_name.text = now.name
		pet_level.text = "Lv. %d" % now.level
		pet_bars[0].size.x = 82.0 * now.exp
		pet_bars[1].size.x = 82.0 * now.food / 100.0


## What the cards of things in the bag end with.
## The same for what one wears, which comes off.
func worn_hints(item: Dictionary) -> Array:
	var out := hints(item)
	if not out.is_empty() and not hud.safe.visible:
		out[-1] = ["<Right Click to Remove>", Tip.LIME]
	return out


func hints(item: Dictionary) -> Array:
	if item.is_empty() or not item.has("index"):
		return []
	var info := game.item(item.index)
	var out := []
	if hud.shop.visible and info.value > 0:
		out.append(["Sells for %s Gold" % commas(game.offer(item.index, item.wear) * item.count), Art.GOLD])
		if item.wear > 0:
			out.append(["Repair: %s Gold" % commas(game.repair_cost(item.index, item.wear, item.upgrade)), Art.GOLD])
	if hud.safe.visible:
		out.append(["<Right Click to Store>", Tip.LIME])
	elif info.has("slot") or info.usable:
		out.append(["<Right Click to %s>" % ("Equip" if game.item(item.index).has("slot") else "Use"), Tip.LIME])
	return out


func use(cell: Control) -> void:
	if hud.shop.visible and hud.shop.mode:
		return
	if cell.kind == "worn":
		game.unequip(cell.place)
	elif hud.safe.visible:
		game.stow(cell.place)
	elif hud.forge.visible:
		hud.forge.take(cell)
	else:
		for window: Control in [hud.trade, hud.cube, hud.mail]:
			if window.visible:
				return window.take(cell)
		hud.using.use(cell.place)


func clicked(cell: Control) -> void:
	if hud.using.on(cell):
		return
	if hud.shop.visible:
		hud.shop.deal(cell)
	elif hud.forge.visible:
		hud.forge.take(cell)


func drop(from: Control, to: Control) -> void:
	game.play_sound("ICON_DROP")
	if from.kind == "shop":
		hud.shop.buy(from)
	elif from.kind == "worn":
		if to.kind != "worn":
			game.unequip(from.place)
	elif to.kind == "worn":
		hud.using.wear(from.place, from.item, game.item(from.item.index))
	elif not hud.using.drop(from, to):
		move(from, to)


## To another place in the bag; with Shift only some of them.
func move(from: Control, to: Control) -> void:
	var many: int = from.item.count
	if many > 1 and Input.is_key_pressed(KEY_SHIFT):
		var there: int = to.place
		var here: int = from.place
		Ask.about(hud, func(n): return "Move %d of %d?" % [n, many], func(n): game.move_item(here, there, n), many)
	else:
		game.move_item(from.place, to.place, many)


## Dragged out of every window: throw it away.
func throw_away(from: Control) -> void:
	var here: int = from.place
	var many: int = from.item.count
	var name: String = game.item(from.item.index).name
	var words := func(n):
		if many == 1:
			return "%s will be discarded.\nAre you sure that you want to discard this item? The discarded item will disappear." % name
		return "%d %ss will be discarded.\nAre you sure that you want to discard these items?" % [n, name]
	Ask.about(hud, words, func(n): game.discard(here, n), many, many)


static func commas(number: int) -> String:
	var text := str(number)
	for i in range(text.length() - 3, 0, -3):
		text = text.insert(i, ",")
	return text
