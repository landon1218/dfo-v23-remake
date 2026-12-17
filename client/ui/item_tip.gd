extends RefCounted
## The card that says what an item is, laid out and worded as in the original (its code at 00940ab0).

const Art = preload("res://ui/art.gd")
const WIDE = 216.0
const RED = Color(1.0, 0.2, 0.2)
const GREEN = Color(0.2, 1.0, 0.2)
const LIME = Color(0.41, 0.93, 0.63)
const BLUE = Color(0.37, 0.71, 0.98)

const SLOTS = {
	"weapon": "Weapon", "title name": "Title", "coat": "Top", "shoulder": "Head/Shoulder", "pants": "Bottom",
	"shoes": "Shoes", "waist": "Belt", "amulet": "Necklace", "wrist": "Bracelet", "ring": "Ring",
	"hat avatar": "Hat Avatar", "hair avatar": "Hair Avatar", "face avatar": "Face Avatar", "coat avatar": "Top Avatar",
	"pants avatar": "Bottom Avatar", "shoes avatar": "Shoes Avatar", "breast avatar": "Torso Avatar",
	"waist avatar": "Waist Avatar", "skin avatar": "Skin Avatar", "creature": "Creature",
	"artifact red": "Red Artifact", "artifact blue": "Blue Artifact", "artifact green": "Green Artifact",
}
## By class, then the weapon's number in its file.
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
## Stat, words, and what to divide the number in the file by.
const STATS = [
	["equipment physical attack", "Physical Attack Strength %s", 1], ["equipment magical attack", "Magic Attack Strength %s", 1],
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
## The first of them are what the piece itself is good for.
const OWN = 4


## `item` has an index, count, wear and upgrade. `more` are lines to end with, each a text and a colour.
static func card(item: Dictionary, more := []) -> Control:
	var info := Art.game.item(item.index)
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 1)
	box.custom_minimum_size.x = WIDE
	if info.is_empty():
		row(box, "Item %d" % item.index)
		return box
	var upgrade: int = item.get("upgrade", 0)
	var title: String = "+%d %s" % [upgrade, info.name] if upgrade else info.name
	row(box, title, "%.2fkg" % (info.weight / 1000.0), Art.RARITY[mini(info.rarity, 5)], Color.WHITE)
	if info.has("slot"):
		equipment(box, info, item)
	else:
		stackable(box, info)
	if info.level > 1:
		row(box, "Level Limit: %d" % info.level, "", GREEN if Art.game.sheet().level >= info.level else RED)
	if not info.all:
		for job in info.jobs:
			row(box, "%s Only" % job, "", Color.WHITE if info.suits else RED)
	if info.has("stats"):
		gap(box)
		stats(box, info.stats, Art.game.raise(item.index, upgrade))
		if info.element:
			row(box, "%s Elemental Attack" % info.element, "", LIME)
		for line in info.gives:
			words(box, line, LIME)
	if info.get("does", []):
		gap(box)
		row(box, "< Effect >", "", BLUE)
		for line in info.does:
			words(box, line)
	for text in [[info.explain, BLUE], [info.flavor, Art.DIM]]:
		if text[0]:
			gap(box)
			words(box, text[0], text[1])
	if info.get("sets", []):
		sets(box, info)
	if more:
		gap(box)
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
		row(box, kind, slot)
	else:
		row(box, slot)
	if info.slot == "weapon":
		row(box, "Attack Speed: %s" % pace(info.stats.get("attack speed", 0.0)))
	var bound: String = {"trade": "Untradeable", "trade delete": "Cannot be Deleted", "sealing": "Sealed"}.get(info.attach, "")
	if info.durability:
		var left: int = maxi(info.durability - item.get("wear", 0), 0)
		row(box, "Durability: %d/%d" % [left, info.durability], bound, RED if left == 0 else Color.WHITE)
	elif bound:
		row(box, "", bound)


static func stackable(box: Control, info: Dictionary) -> void:
	var cool := "Cooldown: %ssec" % String.num(info.cooldown, 1) if info.cooldown > 0 else ""
	row(box, KINDS.get(info.kind, "Consumable"), cool)
	var bound: String = {"trade": "Untradeable", "trade delete": "Cannot be Deleted"}.get(info.attach, "")
	if bound:
		row(box, "", bound)


## What wearing several things of a set gives. Steps that are not reached yet are dim.
static func sets(box: Control, info: Dictionary) -> void:
	gap(box)
	if info.set_name:
		row(box, info.set_name, "", Art.GOLD)
	for step in info.sets:
		var reached: bool = step.have >= step.need
		row(box, "%d-Piece Set" % step.need, "%d/%d" % [mini(step.have, step.need), step.need], LIME if reached else Art.DIM)
		stats(box, step.stats, {}, LIME if reached else Art.DIM)
		for line in step.gives:
			words(box, line, LIME if reached else Art.DIM)
		if step.explain:
			words(box, step.explain, BLUE if reached else Art.DIM)


## The original's words for how fast a weapon is.
static func pace(speed: float) -> String:
	if speed >= 100:
		return "Very Fast"
	if speed >= 30:
		return "Fast"
	if speed > -30:
		return "Average"
	return "Slow" if speed > -100 else "Very Slow"


## `raised` is what reinforcing added.
static func stats(box: Control, values: Dictionary, raised := {}, colour := LIME) -> void:
	for i in STATS.size():
		var stat: Array = STATS[i]
		var more: int = raised.get(stat[0], 0)
		if not values.has(stat[0]) and not more:
			continue
		var value: Variant = values.get(stat[0], 0.0)
		value += Vector2(more, more) if value is Vector2 else float(more)
		var text := ""
		if value is Vector2 and value.x != value.y:
			text = "+%s - %s" % [plain(value.x), plain(value.y)]
		else:
			var number: float = (value.x if value is Vector2 else value) / stat[2]
			text = ("+" if number >= 0 else "") + plain(number)
		row(box, stat[1] % text, "(+%d)" % more if more else "", Color.WHITE if i < OWN and colour == LIME else colour, Art.GOLD)


static func plain(number: float) -> String:
	return String.num(number, 1).trim_suffix(".0")


static func gap(box: Control) -> void:
	var space := Control.new()
	space.custom_minimum_size.y = 5
	box.add_child(space)


static func row(box: Control, left: String, right := "", colour := Color.WHITE, other := Color.WHITE) -> void:
	var line := HBoxContainer.new()
	var name := Art.label(left, Vector2.ZERO, colour)
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	line.add_child(name)
	if right:
		line.add_child(Art.label(right, Vector2.ZERO, other))
	box.add_child(line)


static func words(box: Control, text: String, colour := Color.WHITE) -> void:
	var label := Art.label(text, Vector2.ZERO, colour)
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.custom_minimum_size.x = WIDE
	box.add_child(label)
