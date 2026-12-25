extends Panel
## What came out of the machine (the original's code at 0094e9c0).

const Art = preload("res://ui/art.gd")
const PICTURE = "interface/popup.img"
## The picture that says it, and how far in it begins.
const TITLES = {"raised": [211, 32], "kept": [212, 38], "fell": [212, 38], "broke": [213, 38]}
const WORDS = {
	"dismantled": "You have successfully disassembled the item.", "enchanted": "The enchantment has succeeded!",
	"card lost": "The enchantment has failed. The card is gone.",
}

var game: DfoGame
var what := {}


static func of(for_game: DfoGame, forged: Dictionary) -> Panel:
	var box: Panel = load("res://ui/forged.gd").new()
	box.name = "Forged"
	box.game = for_game
	box.what = forged
	return box


func _ready() -> void:
	var lines: Array = what.parts
	if what.how != "dismantled" and what.how != "broke":
		lines = [{"index": what.index, "upgrade": what.upgrade}]
	size = Vector2(214 if TITLES.has(what.how) else 290, 66 + 34 * lines.size())
	position = ((Vector2(640, 480) - size) / 2).floor()
	if TITLES.has(what.how):
		var title: Array = TITLES[what.how]
		add_child(Art.pic(PICTURE, title[0], Vector2(title[1], 10)))
	else:
		add_child(Art.field(WORDS[what.how], Vector2(4, 10), size.x - 8, Art.BAD if what.how == "card lost" else Art.GOLD,
				HORIZONTAL_ALIGNMENT_CENTER))
	for i in lines.size():
		var info := game.item(lines[i].index)
		var at := Vector2(12, 34 + i * 34)
		add_child(Art.pic(Art.COMMON, 57, at))
		var icon := TextureRect.new()
		icon.texture = info.icon
		icon.position = at
		add_child(icon)
		var name: String = info.name
		if lines[i].has("count"):
			name = "%d %s" % [lines[i].count, name]
		elif lines[i].upgrade:
			name = "+%d %s" % [lines[i].upgrade, name]
		var label := Art.label(name, at + Vector2(34, 0), Art.RARITY[mini(info.rarity, 5)])
		label.size = Vector2(size.x - 54, 28)
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		add_child(label)
	var ok := Art.button("OK", Vector2(size.x / 2 - 32, size.y - 28), 64)
	ok.pressed.connect(queue_free)
	add_child(ok)


func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		if event.physical_keycode in [KEY_ENTER, KEY_KP_ENTER, KEY_ESCAPE, KEY_SPACE]:
			queue_free()
			get_viewport().set_input_as_handled()
