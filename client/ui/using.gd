extends RefCounted
## What happens when something in the bag is used: most of it is simply used up, but some things open a
## window, ask for words, or have to be put on something else.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Say = preload("res://ui/say.gd")
const Tip = preload("res://ui/item_tip.gd")

const ON = {
	"reseal": "Choose an unsealed item to seal it again.", "reroll": "Choose an equipment item to put into the box.",
	"amplify": "Choose an equipment item to amplify.", "purify": "Choose an equipment item to purify.",
	"emblem": "Choose clothing with a free socket.", "enchant": "Choose an equipment item to enchant.",
}

var hud: Control
var game: DfoGame
## The place in the bag of what is about to be used on something, or -1.
var tool := -1


func use(place: int) -> void:
	var item: Dictionary = game.sheet().bag.get(place, {})
	if item.is_empty():
		return
	var info := game.item(item.index)
	if info.has("slot"):
		return wear(place, item, info)
	var service := game.service(item.index)
	match service.get("name", ""):
		"":
			game.use_item(place)
		"craft":
			hud.craft.open_own(place)
		"compose":
			hud.cube.open(place)
		"shout":
			Say.about(hud, info.name, func(text): game.shout(place, text))
		"forget":
			Ask.about(hud, func(_n): return "%s\nAll your skills will be forgotten, and you get back all SP. Are you sure?" % info.name, func(_n): game.use_item(place))
		"contract", "other":
			Ask.about(hud, func(_n): return "Would you like to use\n%s?" % info.name, func(_n): game.use_item(place))
		"card":
			hud.chat.add("An Enchanter can put this into gear with the right scroll.", Art.GOLD)
		_:
			if service.name == "enchant" and not able(service):
				return
			if service.target:
				tool = place
				hud.chat.add(ON[service.name], Art.GOLD)
			else:
				game.use_item(place)


## Putting on something sealed opens it for good, so one is asked first.
func wear(place: int, item: Dictionary, info: Dictionary) -> void:
	if game.piece(item).get("sealed", false):
		var words := "%s\nis sealed. Once you equip it, the seal breaks and it can no longer be traded. Would you like to equip it?" % info.name
		Ask.about(hud, func(_n): return words, func(_n): game.equip(place))
	else:
		game.equip(place)


## Whether one knows how to use a scroll and has what it takes.
func able(service: Dictionary) -> bool:
	var sheet := game.sheet()
	if sheet.craft == 0:
		hud.chat.add("Only an Enchantment Specialist can use this. Sharan teaches it.", Art.BAD)
		return false
	if sheet.craft_level < service.level:
		hud.chat.add("It requires Magical Enhancement Level %d or higher." % service.level, Art.BAD)
		return false
	for need: Dictionary in service.needs:
		if hud.shop.held(need.index) < need.count:
			hud.chat.add("You need %d x %s for this." % [need.count, game.item(need.index).name], Art.BAD)
			return false
	return true


## Whether a click on this was for the thing in hand.
func on(cell: Control, with := -1) -> bool:
	var from := tool if with < 0 else with
	if from < 0:
		return false
	tool = -1
	var bag: Dictionary = game.sheet().bag
	if cell.kind != "bag" or not bag.has(from) or cell.item.is_empty():
		hud.chat.add("Only things in your bag can be chosen.", Art.BAD)
		return true
	var target: Dictionary = cell.item
	var there: int = cell.place
	var name: String = game.item(target.index).name
	var what: String = game.item(bag[from].index).name
	var words := "%s\nUse %s on it?" % [name, what]
	var service := game.service(bag[from].index)
	if service.name == "enchant":
		return enchant(from, there, target, name, service)
	if service.name == "reseal":
		words = "%s\nWould you like to seal it?\nCost: %d x %s" % [name, game.piece(target).get("candles", 1), what]
	Ask.about(hud, func(_n): return words, func(_n): game.use_on(from, there))
	return true


## What it gives, how often it works, and what it costs.
func enchant(from: int, there: int, target: Dictionary, name: String, service: Dictionary) -> bool:
	if not able(service):
		return true
	var slot: String = game.item(target.index).get("slot", "")
	if not slot in service.card.slots:
		hud.chat.add("This enchantment is not for that kind of equipment.", Art.BAD)
		return true
	var lines := [name, ", ".join(service.card.lines.map(Tip.bonus))]
	if target.get("card", 0):
		lines.append("It replaces %s." % game.item(target.card).name)
	for need: Dictionary in service.needs:
		lines.append("%d x %s" % [need.count, game.item(need.index).name])
	var chance := game.enchanting_chance(game.sheet().bag[from].index, target.index)
	lines.append("Chance of success: %d%%. The materials are used up either way." % roundi(chance))
	Ask.about(hud, func(_n): return "\n".join(lines), func(_n): game.enchant(from, there))
	return true


## Dropping one thing on another works as well.
func drop(from: Control, to: Control) -> bool:
	if from.kind != "bag" or to.kind != "bag" or from.item.is_empty() or to.item.is_empty():
		return false
	return game.service(from.item.index).get("target", false) and game.item(to.item.index).has("slot") and on(to, from.place)
