extends RefCounted
## What happens when something in the bag is used: most of it is simply used up, but some things open a
## window, ask for words, or have to be put on something else.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Say = preload("res://ui/say.gd")

const ON = {
	"reseal": "Choose an unsealed item to seal it again.", "reroll": "Choose an equipment item to put into the box.",
	"amplify": "Choose an equipment item to amplify.", "purify": "Choose an equipment item to purify.",
	"emblem": "Choose clothing with a free socket.",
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
		_:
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
	if game.service(bag[from].index).name == "reseal":
		words = "%s\nWould you like to seal it?\nCost: %d x %s" % [name, game.piece(target).get("candles", 1), what]
	Ask.about(hud, func(_n): return words, func(_n): game.use_on(from, there))
	return true


## Dropping one thing on another works as well.
func drop(from: Control, to: Control) -> bool:
	if from.kind != "bag" or to.kind != "bag" or from.item.is_empty() or to.item.is_empty():
		return false
	return game.service(from.item.index).get("target", false) and game.item(to.item.index).has("slot") and on(to, from.place)
