extends RefCounted
## DFO item tooltip card + instant HUD-hosted side-by-side Equipped comparison overlay.

const Art = preload("res://ui/art.gd")
const WIDE = 192.0
const RED = Color(1.0, 0.25, 0.25)
const GREEN = Color(0.28, 1.0, 0.35)
const LIME = Color(0.41, 0.93, 0.63)
const BLUE = Color(0.40, 0.76, 1.0)
const CYAN = Color(0.32, 0.92, 1.0)

const SLOTS = {
	"weapon": "Weapon", "title name": "Title", "coat": "Top", "shoulder": "Head/Shoulder", "pants": "Bottom",
	"shoes": "Shoes", "waist": "Belt", "amulet": "Necklace", "wrist": "Bracelet", "ring": "Ring",
	"hat avatar": "Hat Avatar", "hair avatar": "Hair Avatar", "face avatar": "Face Avatar", "coat avatar": "Top Avatar",
	"pants avatar": "Bottom Avatar", "shoes avatar": "Shoes Avatar", "breast avatar": "Torso Avatar",
	"waist avatar": "Waist Avatar", "skin avatar": "Skin Avatar", "creature": "Creature",
	"artifact red": "Red Artifact", "artifact blue": "Blue Artifact", "artifact green": "Green Artifact",
}
const WEAPONS = {
	"swordman": ["Short Sword", "Katana", "Bludgeon", "Zanbato", "Sword", "Lightsabre"],
	"fighter": ["Knuckle", "Gauntlets", "Claw", "Boxing Gloves", "Bludgeon", "Tonfa"],
	"gunner": ["Revolver", "Auto Gun", "Musket", "Hand Cannon", "Bowgun"],
	"mage": ["Spear", "Pole", "Rod", "Staff", "Broomstick"],
	"priest": ["Cross", "Rosary", "Totem", "Scythe", "Battle Axe"],
}
const ARMOUR = ["Cloth", "Leather", "Light Armor", "Heavy Armor", "Plate Armor"]
const ARMOUR_SLOTS = ["coat", "shoulder", "pants", "shoes", "waist"]
const KINDS = {
	"waste": "Consumable", "unlimited waste": "Consumable", "throw": "Throwing Weapon", "set": "Installation Item",
	"material": "Material", "recipe": "Recipe", "quest": "Quest", "quest receive": "Quest",
}
const STATS = [
	["equipment physical attack", "Physical Attack %s", 1], ["equipment magical attack", "Magic Attack %s", 1],
	["equipment physical defense", "Physical Defense %s", 1], ["equipment magical defense", "Magic Defense %s", 1],
	["physical attack", "Strength %s", 1], ["magical attack", "Intelligence %s", 1],
	["physical defense", "Vitality %s", 1], ["magical defense", "Spirit %s", 1],
	["hp max", "Max HP %s", 1], ["mp max", "Max MP %s", 1],
	["hp regen speed", "%s HP per Min", 1], ["mp regen speed", "%s MP per Min", 1], ["mp regen speed rate", "MP Recovery %s%%", 1],
	["attack speed", "Attack Speed %s%%", 10], ["move speed", "Movement Speed %s%%", 10], ["cast speed", "Casting Speed %s%%", 10],
	["physical critical hit", "Physical Critical Hit %s%%", 1], ["magical critical hit", "Magic Critical Hit %s%%", 1],
	["stuck", "Hit Rate %s%%", -1], ["stuck resistance", "Evasion Rate %s%%", 10],
	["hit recovery", "Hit Recovery %s", 1], ["jump power", "Jump Strength %s", 1],
	["inventory limit", "Max Inventory Weight %skg", 1000], ["anti evil", "Anti-Evil %s", 1],
	["fire resistance", "Fire Resistance %s", 1], ["water resistance", "Water Resistance %s", 1],
	["light resistance", "Light Resistance %s", 1], ["dark resistance", "Shadow Resistance %s", 1],
	["all elemental resistance", "All Elemental Resistances %s", 1],
	["all activestatus resistance", "All Abnormal Status Tolerances %s", 1],
	["piercing resistance", "Piercing Tolerance %s", 1], ["poison resistance", "Poison Tolerance %s", 1],
	["bleeding resistance", "Bleeding Tolerance %s", 1], ["stun resistance", "Stun Tolerance %s", 1],
	["freeze resistance", "Freeze Tolerance %s", 1], ["burn resistance", "Burn Tolerance %s", 1],
	["blind resistance", "Blind Tolerance %s", 1], ["curse resistance", "Curse Tolerance %s", 1],
	["slow resistance", "Slow Tolerance %s", 1], ["sleep resistance", "Sleep Tolerance %s", 1],
	["stone resistance", "Stone Tolerance %s", 1], ["lightning resistance", "Electrocute Tolerance %s", 1],
	["confuse resistance", "Confuse Tolerance %s", 1], ["hold resistance", "Hold Tolerance %s", 1],
]
const OWN = 4

static var layer: Control
static var row_box: HBoxContainer
static var active_source: Control
static var tip_style: StyleBoxFlat
static var eq_style: StyleBoxFlat


## Mount the instant tooltip overlay near the top of the HUD / viewport.
static func mount(parent: Node) -> void:
	if layer and is_instance_valid(layer):
		layer.queue_free()
	layer = Control.new()
	layer.name = "ItemTipLayer"
	layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	layer.z_index = 900
	layer.set_anchors_preset(Control.PRESET_FULL_RECT)
	layer.hide()
	row_box = HBoxContainer.new()
	row_box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row_box.add_theme_constant_override("separation", 4)
	row_box.alignment = BoxContainer.ALIGNMENT_BEGIN
	layer.add_child(row_box)
	parent.add_child(layer)


static func box_style(equipped := false) -> StyleBoxFlat:
	if equipped:
		if not eq_style:
			eq_style = Art.flat(Color(0, 0, 0, 0.88), Color(0.3, 0.3, 0.32, 0.9))
			eq_style.set_content_margin_all(6)
		return eq_style
	if not tip_style:
		tip_style = Art.flat(Color(0, 0, 0, 0.88), Color(0.3, 0.3, 0.32, 0.9))
		tip_style.set_content_margin_all(6)
	return tip_style


static func show_for(source: Control, item: Dictionary, more := [], compare := true) -> void:
	if not layer or not is_instance_valid(layer) or item.is_empty():
		hide_all()
		return
	active_source = source
	for child in row_box.get_children():
		child.queue_free()
	var main_wrap := PanelContainer.new()
	main_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	main_wrap.add_theme_stylebox_override("panel", box_style(false))
	main_wrap.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	main_wrap.add_child(card(item, more))
	row_box.add_child(main_wrap)

	if compare and not item.get("virtual", false) and Art.game:
		var info := Art.game.item(item.index)
		if info.has("slot"):
			var worn: Dictionary = Art.game.sheet().get("worn", {})
			if worn.has(info.slot):
				var eq_wrap := PanelContainer.new()
				eq_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
				eq_wrap.add_theme_stylebox_override("panel", box_style(true))
				eq_wrap.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
				var eq_col := VBoxContainer.new()
				eq_col.mouse_filter = Control.MOUSE_FILTER_IGNORE
				eq_col.add_theme_constant_override("separation", 3)
				var hdr_panel := PanelContainer.new()
				hdr_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
				var hdr_style := Art.flat(Color(0, 0, 0, 0), Color(0, 0, 0, 0))
				hdr_style.content_margin_top = 2
				hdr_style.content_margin_bottom = 2
				hdr_panel.add_theme_stylebox_override("panel", hdr_style)
				var hdr := Art.label("Equipped Item", Vector2.ZERO, Art.GOLD)
				hdr.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
				hdr.mouse_filter = Control.MOUSE_FILTER_IGNORE
				hdr_panel.add_child(hdr)
				eq_col.add_child(hdr_panel)
				eq_col.add_child(card(worn[info.slot], []))
				eq_wrap.add_child(eq_col)
				row_box.add_child(eq_wrap)

	layer.show()
	row_box.reset_size()
	position_near(source)


static func position_near(source: Control) -> void:
	if not layer or not is_instance_valid(layer) or not is_instance_valid(source):
		return
	var sz := row_box.get_combined_minimum_size()
	var rect := source.get_global_rect()
	var x := rect.end.x + 6.0
	if x + sz.x > 636.0:
		x = rect.position.x - sz.x - 6.0
	x = clampf(x, 4.0, maxf(4.0, 636.0 - sz.x))
	var y := rect.position.y - 4.0
	if y + sz.y > 476.0:
		y = 476.0 - sz.y
	y = clampf(y, 4.0, maxf(4.0, 476.0 - sz.y))
	row_box.position = Vector2(roundf(x), roundf(y))


static func hide_for(source: Control) -> void:
	if active_source == source:
		hide_all()


static func hide_all() -> void:
	active_source = null
	if layer and is_instance_valid(layer):
		layer.hide()


## `item` has an index, count, wear and upgrade (or virtual NX fields). `more` are lines of [text, color].
static func card(item: Dictionary, more := []) -> Control:
	var box := VBoxContainer.new()
	box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	box.add_theme_constant_override("separation", 1)
	box.custom_minimum_size.x = WIDE
	if item.get("virtual", false):
		row(box, item.get("name", "NX Item"), "%d NX" % item.get("price", 0), Art.RARITY[3], Art.GOLD)
		divider(box)
		words(box, item.get("explain", ""), BLUE)
		for line in more:
			words(box, line[0], line[1])
		return box
	var info := Art.game.item(item.index)
	if info.is_empty():
		row(box, "Item %d" % item.index)
		return box
	var upgrade: int = item.get("upgrade", 0)
	var title: String = "+%d %s" % [upgrade, info.name] if upgrade else info.name
	var rarity_col: Color = Art.RARITY[clampi(int(info.rarity), 0, Art.RARITY.size() - 1)]
	row(box, title, "%.2fkg" % (info.weight / 1000.0), rarity_col, Color(0.85, 0.85, 0.88))
	if info.has("slot"):
		equipment(box, info, item)
	else:
		stackable(box, info)
	if info.level > 1:
		var ok: bool = Art.game.sheet().get("level", 1) >= info.level
		row(box, "Level Limit: %d" % info.level, "", GREEN if ok else RED)
	if not info.all and info.jobs.size() > 0:
		row(box, "%s Only" % ", ".join(info.jobs), "", Color.WHITE if info.suits else RED)
	if info.value > 0:
		row(box, "Sell Value:", "%d Gold" % Art.game.offer(item.index, item.get("wear", 0)), Art.DIM, Art.GOLD)
	var piece := Art.game.piece(item) if info.has("slot") else {}
	if info.has("stats") and (not info.stats.is_empty() or upgrade > 0 or info.element or not info.gives.is_empty()):
		divider(box)
		stats(box, piece.get("stats", info.stats), Art.game.raise(item.index, upgrade, item.get("ability", 0) > 0))
		if info.element:
			row(box, "%s Elemental Attack" % info.element, "", LIME)
		for line in info.gives:
			words(box, line, LIME)
	if piece.get("ability"):
		row(box, bonus(piece.ability), "", Art.RARITY[3])
	for line in piece.get("lines", []):
		words(box, bonus(line), LIME)
	if piece.get("card"):
		row(box, "Enchanted: %s" % piece.card.name, "", CYAN)
		for line in piece.card.lines:
			words(box, bonus(line), CYAN)
	for socket: Dictionary in piece.get("sockets", []):
		row(box, socket.name if socket.index else "Empty Emblem Socket", "", Art.RARITY[2] if socket.index else Art.DIM)
	if info.has("species"):
		creature(box, info, item)
	if not info.has("slot"):
		enchantment(box, item.index)
	if info.get("does", []):
		divider(box)
		row(box, "< Effect >", "", BLUE)
		for line in info.does:
			words(box, line)
	for text in [[info.explain, BLUE], [info.flavor, Art.DIM]]:
		if text[0]:
			divider(box)
			words(box, text[0], text[1])
	if info.get("sets", []):
		sets(box, info)
	var until: int = item.get("until", 0)
	if until or info.get("days", 0):
		divider(box)
		var left := until - int(Time.get_unix_time_from_system())
		if until:
			row(box, "Expires in %s" % Art.span(maxi(left, 0)), "", Art.BAD if left < 86400 else Art.GOLD)
		else:
			row(box, "Lasts %d days" % info.days, "", Art.GOLD)
	if more:
		divider(box)
		for line in more:
			words(box, line[0], line[1])
	return box


static func equipment(box: Control, info: Dictionary, item: Dictionary) -> void:
	var slot: String = SLOTS.get(info.slot, String(info.slot).capitalize())
	var kind := ""
	if info.slot == "weapon":
		for job in WEAPONS:
			if String(info["class"]).contains(job) and info.sub_type < WEAPONS[job].size():
				kind = WEAPONS[job][info.sub_type]
	elif info.slot in ARMOUR_SLOTS and info.sub_type < ARMOUR.size():
		kind = ARMOUR[info.sub_type]
	if kind:
		row(box, kind, slot, Color(0.92, 0.92, 0.96), Art.GOLD)
	else:
		row(box, slot, "", Art.GOLD)
	if info.slot == "weapon":
		row(box, "Attack Speed: %s" % pace(info.stats.get("attack speed", 0.0)))
	var piece := Art.game.piece(item)
	var bound: String = {"trade": "Untradeable", "trade delete": "Cannot be Deleted"}.get(info.attach, "")
	if piece.get("seals", false):
		bound = "Sealed" if piece.sealed else "Untradeable"
	var grade_txt: String = piece.get("grade", "")
	if info.durability:
		var left: int = maxi(info.durability - item.get("wear", 0), 0)
		row(box, "Durability: %d/%d" % [left, info.durability], bound if bound else grade_txt, RED if left == 0 else Color.WHITE, RED if bound else Art.GOLD)
		if bound and grade_txt:
			row(box, "", grade_txt, Color.WHITE, Art.GOLD)
	elif bound or grade_txt:
		row(box, "", bound if bound else grade_txt, Color.WHITE, RED if bound else Art.GOLD)
	if piece.get("seals", false) and not piece.sealed:
		row(box, "Resealing: %d x %s" % [piece.candles, Art.game.item(14).name], "", Art.DIM)


## What kind of creature it is and will be.
static func creature(box: Control, info: Dictionary, item: Dictionary) -> void:
	var skills := Art.game.creature_skills(item)
	divider(box)
	if info.egg:
		row(box, "It hatches when you equip it.", "", Art.GOLD)
	elif skills:
		row(box, "Creature Level: %d" % skills[0].level, "Hunger: %d/100" % item.get("food", 100), Color.WHITE, RED if item.get("food", 100) == 0 else Color.WHITE)
	for skill: Dictionary in skills:
		var kind := "Passive" if skill.passive else "Cooldown: %ss" % String.num(skill.rest, 1)
		row(box, skill.name, kind if skill.knows else "From level %d" % skill.from, Art.GOLD if skill.knows else Art.DIM, Art.DIM)
		words(box, skill.text, BLUE if skill.knows else Art.DIM)


## What a monster card or a scroll with one puts into gear.
static func enchantment(box: Control, index: int) -> void:
	var service := Art.game.service(index)
	var card: Dictionary = service.get("card", {})
	if card.is_empty():
		return
	divider(box)
	row(box, "< Enchantment >", "", BLUE)
	for line in card.lines:
		words(box, bonus(line), CYAN)
	words(box, "For: %s" % ", ".join(Array(card.slots).map(func(slot): return SLOTS.get(slot, slot))))
	if service.name != "enchant":
		return
	var sheet := Art.game.sheet()
	words(box, "Magical Enhancement Level %d or higher" % service.level, GREEN if sheet.craft_level >= service.level else RED)
	for need: Dictionary in service.needs:
		words(box, "%d x %s" % [need.count, Art.game.item(need.index).name], Color(0.85, 0.85, 0.88))


static func stackable(box: Control, info: Dictionary) -> void:
	var cool := "Cooldown: %ss" % String.num(info.cooldown, 1) if info.cooldown > 0 else ""
	row(box, KINDS.get(info.kind, "Consumable"), cool, Art.GOLD, Color(0.85, 0.9, 1.0))
	var bound: String = {"trade": "Untradeable", "trade delete": "Cannot be Deleted"}.get(info.attach, "")
	if bound:
		row(box, "", bound, Color.WHITE, Art.DIM)


static func sets(box: Control, info: Dictionary) -> void:
	divider(box)
	if info.set_name:
		row(box, info.set_name, "", Art.GOLD)
	for step in info.sets:
		var reached: bool = step.have >= step.need
		row(box, "%d-Piece Set" % step.need, "%d/%d" % [mini(step.have, step.need), step.need], LIME if reached else Art.DIM, LIME if reached else Art.DIM)
		stats(box, step.stats, {}, LIME if reached else Art.DIM)
		for line in step.gives:
			words(box, line, LIME if reached else Art.DIM)
		if step.explain:
			words(box, step.explain, BLUE if reached else Art.DIM)


static func pace(speed: float) -> String:
	if speed >= 100:
		return "Very Fast"
	if speed >= 30:
		return "Fast"
	if speed > -30:
		return "Average"
	return "Slow" if speed > -100 else "Very Slow"


static func stats(box: Control, values: Dictionary, raised := {}, colour := LIME) -> void:
	for i in STATS.size():
		var stat: Array = STATS[i]
		var more: int = raised.get(stat[0], 0)
		if not values.has(stat[0]) and not more:
			continue
		var value: Variant = values.get(stat[0], 0.0)
		var text := ""
		if value is Vector2 and value.x != value.y:
			text = "+%s ~ %s" % [plain(value.x), plain(value.y)]
		else:
			var number: float = (value.x if value is Vector2 else float(value)) / stat[2]
			text = ("+" if number >= 0 else "") + plain(number)
		row(box, stat[1] % text, "", Color.WHITE if i < OWN and colour == LIME else colour)
		# Authentic DFO cyan reinforcement bonus line right underneath (`compare_ui.png`)!
		if more != 0:
			var pier_name: String = "Piercing " + (String(stat[1]) % ("+%d" % more))
			row(box, pier_name, "", CYAN)


## A line in words, or a stat and what is added to it.
static func bonus(line: Variant) -> String:
	if line is String:
		return line
	for stat: Array in STATS:
		if stat[0] == line[0]:
			var number: float = line[1] / stat[2]
			return stat[1] % (("+" if number >= 0 else "") + plain(number))
	return "%s %+d" % [String(line[0]).capitalize(), line[1]]


static func plain(number: float) -> String:
	return String.num(number, 1).trim_suffix(".0")


static func divider(box: Control) -> void:
	var sep := ColorRect.new()
	sep.mouse_filter = Control.MOUSE_FILTER_IGNORE
	sep.color = Color(0.45, 0.39, 0.30, 0.55)
	sep.custom_minimum_size = Vector2(WIDE, 1)
	var pad := MarginContainer.new()
	pad.mouse_filter = Control.MOUSE_FILTER_IGNORE
	pad.add_theme_constant_override("margin_top", 3)
	pad.add_theme_constant_override("margin_bottom", 3)
	pad.add_child(sep)
	box.add_child(pad)


static func row(box: Control, left: String, right := "", colour := Color.WHITE, other := Color.WHITE) -> void:
	var line := HBoxContainer.new()
	line.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var name := Art.label(left, Vector2.ZERO, colour, 10)
	name.mouse_filter = Control.MOUSE_FILTER_IGNORE
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	line.add_child(name)
	if right:
		var r := Art.label(right, Vector2.ZERO, other, 10)
		r.mouse_filter = Control.MOUSE_FILTER_IGNORE
		line.add_child(r)
	box.add_child(line)


static func words(box: Control, text: String, colour := Color.WHITE) -> void:
	var label := Art.label(text, Vector2.ZERO, colour, 10)
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.custom_minimum_size.x = WIDE
	box.add_child(label)
