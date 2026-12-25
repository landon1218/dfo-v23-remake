extends Panel
## The machine that reinforces gear and the one that takes it apart (the original's code at
## 008fdc40 and 008fda00): pictures, places and times are theirs.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Tip = preload("res://ui/item_tip.gd")
const Outcome = preload("res://ui/forged.gd")
const PICTURE = "interface/disjointshopwindow.img"
const CORNER = Vector2(2, 20)
## Milliseconds: the lights blink faster and faster, then a flash comes and goes.
const BLINK = 4000.0
const FLASH = 4100.0
const BRIGHT = 4400.0
const DONE = 5900.0
const APART = 2000.0
const WORDS = {
	"reinforce": ["Reinforce", "Select an item to reinforce."],
	"dismantle": ["Equipment Disassembler", "Please insert an equipment item."],
}
const RESULTS = {
	"raised": ["STRENGTHEN_SUCCESS", "It seems the machine is working pretty well today. Congratulations."],
	"fell": ["STRENGTHEN_FAIL", "Aww... I'm sorry, but the reinforcing machine doesn't seem like it's in good condition. I hope you'll have better luck next time."],
	"kept": ["STRENGTHEN_ZERO", "Oh my, the reinforcing machine must have malfunctioned! Phew, at least your equipment is still intact."],
	"broke": ["EQUIP_BROKEN", "Oh, my god! I'm so sorry! The reinforcing machine disassembled your equipment *Sweat*"],
	"dismantled": ["", "You have successfully disassembled the item."],
	"enchanted": ["STRENGTHEN_SUCCESS", ""], "card lost": ["STRENGTHEN_FAIL", ""],
}
const STATS = {
	"equipment physical attack": "Physical Attack Strength", "equipment magical attack": "Magic Attack Strength",
	"equipment physical defense": "Physical Defense", "equipment magical defense": "Magic Defense",
}

var hud: Control
var game: DfoGame
var mode := "reinforce"
## The place in the bag of what is in the machine, or -1, and for how long in milliseconds.
var place := -1
var ran := 0.0
## Which light comes first.
var swapped := false
var caption: Label
var face := TextureRect.new()
var text := Art.label("", CORNER + Vector2(112, 26), Color(0.55, 0.77, 0.87))
var machines := {"reinforce": Control.new(), "dismantle": Control.new()}
var parts := {}


func _ready() -> void:
	Art.furnish(self, "", Vector2(60, 60), Vector2(295, 274), Art.TOOLS)
	caption = Art.caption(self)
	add_child(Art.pic(PICTURE, 0, CORNER))
	face.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(face)
	text.size = Vector2(142, 72)
	text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(text)
	for machine: Control in machines.values():
		machine.position = CORNER
		machine.mouse_filter = MOUSE_FILTER_IGNORE
		add_child(machine)
	# In the order they are drawn: name, frame, place, and whether it shines.
	for part in [["left", 1, 33, 125], ["right", 3, 189, 125], ["back", 5, 99, 125], ["item", -1, 130, 152],
			["orb", 8, 112, 135, true], ["ring", 2, 99, 125], ["flash", 7, 99, 125, true], ["blue", 55, 186, 152, true],
			["red", 54, 166, 152, true], ["both", 56, 166, 152, true]]:
		add_part("reinforce", part)
	for part in [["right", 20, 231, 125], ["left", 17, 33, 125], ["belt", 34, 86, 148], ["press", 30, 60, 125],
			["lamps", 31, 82, 125, true], ["heat", 15, 71, 125, true]]:
		add_part("dismantle", part)
	visibility_changed.connect(func():
		if not visible:
			place = -1)
	game.forged.connect(show_result)


func add_part(machine: String, part: Array) -> void:
	var node: TextureRect
	if part[1] < 0:
		node = TextureRect.new()
		node.mouse_filter = MOUSE_FILTER_IGNORE
	elif part.size() > 4:
		node = Art.glow(PICTURE, part[1])
	else:
		node = Art.pic(PICTURE, part[1])
	node.position = Vector2(part[2], part[3])
	machines[machine].add_child(node)
	parts[machine + part[0]] = node


func open(person: Dictionary, what: String) -> void:
	mode = what
	caption.text = WORDS[mode][0]
	text.text = WORDS[mode][1]
	face.texture = person.small_face
	if person.small_face:
		face.position = CORNER + Vector2(28, 24)
	for machine: String in machines:
		machines[machine].visible = machine == mode
	place = -1
	show()
	hud.bag.show()
	hud.bag.move_to_front()
	move_to_front()
	game.play_sound("WINDOW_SHOW")


## Something in the bag was clicked or dragged here.
func take(cell: Control) -> void:
	if place >= 0 or hud.asking():
		return
	if cell.kind != "bag":
		return no("Equipped items cannot be %s." % ("Reinforced" if mode == "reinforce" else "disassembled"))
	var info := game.item(cell.item.index)
	if not info.has("slot"):
		return no("Only equipment items can be %s." % ("Reinforced" if mode == "reinforce" else "disassembled"))
	var question := "%s\nWould you like to disassemble this item?" % info.name
	if mode == "reinforce":
		question = cost(cell.item, info)
	if not question:
		return
	var from: int = cell.place
	Ask.about(hud, func(_n): return question, func(_n): start(from))


## What it takes and brings, as a question; nothing if it cannot be done.
func cost(item: Dictionary, info: Dictionary) -> String:
	if info.slot == "title name":
		no("Titles cannot be reinforced.")
		return ""
	var next := game.attempt(item.index, item.upgrade, item.ability > 0)
	if not next:
		no("This item cannot be reinforced any further." if item.upgrade else "This item cannot be reinforced.")
		return ""
	if game.sheet().gold < next.gold:
		no("You do not have enough Gold.")
		return ""
	if hud.shop.held(next.material) < next.count:
		no("You do not have enough materials.")
		return ""
	var lines := ["+%d %s" % [item.upgrade + 1, info.name]]
	var now := game.raise(item.index, item.upgrade, item.ability > 0)
	var then := game.raise(item.index, item.upgrade + 1, item.ability > 0)
	for stat: String in then:
		var before: int = now.get(stat, 0)
		lines.append("%s +%d (%d+%d)" % [STATS[stat], then[stat], before, then[stat] - before])
	if item.ability > 0:
		var better := item.duplicate()
		better.upgrade += 1
		lines.append("%s > %s" % [Tip.bonus(game.piece(item).ability), Tip.bonus(game.piece(better).ability)])
	lines.append("%d %s" % [next.count, game.item(next.material).name])
	lines.append("%s Gold" % Bag.commas(next.gold))
	lines.append("Are you sure you would like to Reinforce this item? It will cost you.")
	return "\n".join(lines)


func no(why: String) -> void:
	hud.chat.add(why, Art.BAD)


func start(from: int) -> void:
	if not visible or not game.sheet().bag.has(from):
		return
	place = from
	ran = 0
	swapped = randi() % 2 == 1
	if mode == "reinforce":
		parts.reinforceitem.texture = game.item(game.sheet().bag[from].index).icon
		game.play_sound("EQUIP_STRENGTHEN")


func _process(delta: float) -> void:
	if not visible:
		return
	var running := place >= 0
	if running:
		ran += delta * 1000
	var step := Time.get_ticks_msec() / (100 if running else 300)
	if mode == "reinforce":
		run_hammer(step, running)
	else:
		run_press(step, running)
	if running and ran > (DONE if mode == "reinforce" else APART):
		if mode == "reinforce":
			game.reinforce(place)
		else:
			game.dismantle(place)
		place = -1


func run_hammer(step: int, running: bool) -> void:
	var lit := running and step % 2 == 1
	parts.reinforceleft.texture = Art.tex(PICTURE, 4 if lit else 1)
	parts.reinforceright.texture = Art.tex(PICTURE, 6 if lit else 3)
	parts.reinforceorb.texture = Art.tex(PICTURE, 8 + step % 7)
	parts.reinforceitem.visible = running
	var lights := Vector2.ZERO
	var flash := 0.0
	if running and ran < BLINK:
		var quarter := int(ran / BLINK * 4)
		var period := BLINK / 4 / (1 << quarter)
		lights.x = 127 * (1 + sin(ran * TAU / period))
		lights.y = maxf(210 - 45 * quarter - lights.x, 0)
		if quarter and swapped:
			lights = Vector2(lights.y, lights.x)
	elif running and ran < FLASH:
		lights = Vector2(127, 127)
		flash = 1 - sin((ran - 3900) * TAU / 400)
	elif running and ran < BRIGHT:
		flash = 1
	elif running:
		flash = 1 - sin((ran - BRIGHT) * TAU / 6000)
	parts.reinforceblue.modulate.a = lights.x / 255
	parts.reinforcered.modulate.a = lights.y / 255
	parts.reinforceflash.modulate.a = clampf(flash, 0, 1)
	parts.reinforceboth.modulate.a = clampf(flash, 0, 1)


func run_press(step: int, running: bool) -> void:
	parts.dismantleright.texture = Art.tex(PICTURE, 20 + (step % 3 if running else 0))
	parts.dismantleleft.texture = Art.tex(PICTURE, 17 + (step % 3 if running else 0))
	parts.dismantlebelt.texture = Art.tex(PICTURE, 34 + step % 3)
	parts.dismantlelamps.texture = Art.tex(PICTURE, 31 + step % 3)
	parts.dismantlelamps.visible = running
	parts.dismantleheat.texture = Art.tex(PICTURE, 15 + step % 2)
	parts.dismantleheat.modulate.a = minf(ran, 255) / 255 if running else 0.0


func show_result(what: Dictionary) -> void:
	var result: Array = RESULTS[what.how]
	if result[0]:
		game.play_sound(result[0])
	text.text = result[1]
	var old := hud.get_node_or_null("Forged")
	if old:
		old.free()
	hud.add_child(Outcome.of(game, what))


func _can_drop_data(_at: Vector2, data: Variant) -> bool:
	return data is Control and data.get("kind") in ["bag", "worn"]


func _drop_data(_at: Vector2, data: Variant) -> void:
	take(data)
