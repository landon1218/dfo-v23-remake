extends Control
## Everything on screen while playing: bars, slots, minimap, windows and keys.

const Art = preload("res://ui/art.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const Forge = preload("res://ui/forge.gd")
const Safe = preload("res://ui/safe.gd")
const Shop = preload("res://ui/shop.gd")
const Skills = preload("res://ui/skills.gd")
const DungeonSelect = preload("res://ui/dungeon_select.gd")
const Talk = preload("res://ui/talk.gd")
const Quest = preload("res://ui/quest.gd")
const Quests = preload("res://ui/quests.gd")
const Signs = preload("res://ui/signs.gd")
const Chat = preload("res://ui/chat.gd")
const Minimap = preload("res://ui/minimap.gd")
const Foe = preload("res://ui/foe.gd")
const Captions = preload("res://ui/captions.gd")
const Score = preload("res://ui/score.gd")
const Result = preload("res://ui/result.gd")
const Cards = preload("res://ui/cards.gd")
const GoOn = preload("res://ui/go_on.gd")
const TestBench = preload("res://ui/test_bench.gd")
const HUD = "interface/mainhud.img"
const EPLP = "interface/eplp.img"
const TOP = 392.0
const SKILL_KEYS = [KEY_A, KEY_S, KEY_D, KEY_F, KEY_G, KEY_H]
const ITEM_KEYS = [KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6]
## The first of the bag's places that are on these keys.
const FIRST_QUICK = 3
## How long one stands over a beaten boss before the score comes.
const AFTER_BOSS = 3.0
## Two presses of a direction this close together start a run, in milliseconds.
const RUN_PRESS = 300

var main: Node
var game: DfoGame
var place := {}
var hp := Art.pic(HUD, 1)
var mp := Art.pic(HUD, 2)
var exp_bar := Art.pic(HUD, 4)
var level := Art.label("", Vector2(20, TOP + 73))
var points := Art.label("", Vector2(588, TOP + 73))
var quick: Array[Control] = []
var slots: Array[TextureRect] = []
var shades: Array[ColorRect] = []
## Skill in each of the six slots, 0 for none.
var slotted := [0, 0, 0, 0, 0, 0]
var foe := Foe.new()
var captions := Captions.new()
var score := Score.new()
var bag := Bag.new()
var shop := Shop.new()
var forge := Forge.new()
var safe := Safe.new()
var skills := Skills.new()
var bench := TestBench.new()
var talk := Talk.new()
var quest := Quest.new()
var quests := Quests.new()
var signs := Signs.new()
var chat := Chat.new()
var minimap := Minimap.new()
var dungeon_select: Control
var revive: Control
## The score, the cards, or the question where to go: one after the other.
var result: Control
## The present dungeon is done.
var over := false
var menu: Control
var hint := Art.label("", Vector2(0, 370), Art.GOLD)
var cover := TextureRect.new()
var running := false
var last_tap := {}


func _ready() -> void:
	signs.hud = self
	for layer in [captions, signs, foe, score]:
		layer.game = game
		layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(layer)
	build_bottom()
	minimap.position = Vector2(640, 0)
	add_child(minimap)
	hint.size.x = 640
	hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(hint)
	chat.position = Vector2(4, 290)
	for window in [chat, bag, shop, forge, safe, skills, quests, talk, quest, bench]:
		window.hud = self
		window.game = game
		add_child(window)
	for window in [bag, shop, forge, safe, skills, quests, talk, quest, bench]:
		window.hide()
	if main and main.options.has("test-bench"):
		bench.show()
	cover.mouse_filter = Control.MOUSE_FILTER_IGNORE
	cover.hide()
	add_child(cover)
	game.placed.connect(placed)
	game.sheet_changed.connect(show_sheet)
	game.gate.connect(choose_dungeon)
	game.cleared.connect(show_result)
	game.notice.connect(func(text): chat.add(text, Art.GOLD))
	game.refused.connect(func(text): chat.add(text, Art.BAD))
	game.said.connect(func(from, text): chat.add("%s: %s" % [from, text]))
	show_sheet(game.sheet())


## A picture of which only a part shows, for bars.
func clipped(picture: TextureRect, at: Vector2) -> Control:
	var box := Control.new()
	box.position = at
	box.size = picture.texture.get_size()
	box.clip_contents = true
	box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	picture.position = Vector2.ZERO
	box.add_child(picture)
	return box


func build_bottom() -> void:
	var frame := Art.pic(HUD, 0, Vector2(0, TOP))
	frame.mouse_filter = Control.MOUSE_FILTER_STOP
	add_child(frame)
	add_child(clipped(hp, Vector2(11, TOP + 14)))
	add_child(clipped(mp, Vector2(571, TOP + 14)))
	add_child(clipped(exp_bar, Vector2(71, TOP + 81)))
	for text in [[level, 38.0], [points, 32.0]]:
		text[0].size = Vector2(text[1], 14)
		text[0].horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		add_child(text[0])
	for i in 6:
		var cell := Cell.make(game, "quick", FIRST_QUICK + i, Vector2(88 + i * 30, TOP + 49))
		cell.used.connect(func(): game.use_item(cell.place))
		cell.dropped.connect(func(from):
			if from.kind in ["bag", "quick"]:
				bag.move(from, cell)
				game.play_sound("ICON_DROP_TO_QUICKSLOT"))
		cell.more = bag.hints
		quick.append(cell)
		add_child(cell)
	for i in 6:
		var at := Vector2(379 + i * 30, TOP + 49)
		var slot := TextureRect.new()
		slot.position = at
		slot.size = Vector2(28, 28)
		slot.gui_input.connect(func(event):
			if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
				put_skill(i, 0))
		slots.append(slot)
		add_child(slot)
		var shade := ColorRect.new()
		shade.color = Color(0, 0, 0, 0.65)
		shade.position = at
		shade.size = Vector2(28, 0)
		shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
		shades.append(shade)
		add_child(shade)
	# The names of the keys; this picture knows its own place on the screen.
	add_child(Art.pic(HUD, 63, game.texture_offset(HUD, 63)))
	var buttons := [[11, "Skills (K)", toggle.bind(skills)], [14, "Inventory (I)", toggle.bind(bag)], [20, "Quests (Q)", toggle.bind(quests)], [17, "Menu (Esc)", open_menu]]
	for i in buttons.size():
		var first: int = buttons[i][0]
		var button := Art.picture_button(HUD, [first, first + 1, first + 2], Vector2(280 + i * 17, TOP + 57))
		button.tooltip_text = buttons[i][1]
		button.pressed.connect(buttons[i][2])
		add_child(button)


func placed(info: Dictionary) -> void:
	var entering: bool = info.has("dungeon") and (over or not place.has("dungeon"))
	over = false
	place = info
	for window in [dungeon_select, result, menu]:
		if window:
			window.queue_free()
	dungeon_select = null
	result = null
	menu = null
	talk.hide()
	quest.hide()
	shop.hide()
	forge.hide()
	safe.hide()
	minimap.placed(game, info)
	if entering or not info.has("dungeon"):
		score.reset()
	if entering:
		cover_with(game.dungeon(info.dungeon).get("cutscene"), 1.2)
		game.show_title(info.dungeon, 1300.0)
	else:
		cover_with(Art.tex(Art.COMMON, 129), 0.1)


## Hide the change of place behind a picture that fades away.
func cover_with(texture: Variant, seconds: float) -> void:
	if not texture is Texture2D:
		return
	cover.texture = texture
	cover.modulate = Color.WHITE
	cover.show()
	cover.move_to_front()
	var fade := create_tween()
	fade.tween_interval(seconds)
	fade.tween_property(cover, "modulate", Color.TRANSPARENT, 0.2)
	fade.tween_callback(cover.hide)


func show_sheet(sheet: Dictionary) -> void:
	level.text = "%d" % sheet.level
	points.text = "%d" % sheet.skill_points
	var part := 0.0
	if sheet.exp_to > sheet.exp_from:
		part = float(sheet.exp - sheet.exp_from) / float(sheet.exp_to - sheet.exp_from)
	(exp_bar.get_parent() as Control).size.x = 497 * clampf(part, 0, 1)
	if sheet.job >= 0:
		if slotted.max() == 0:
			load_slots(sheet)
		else:
			draw_slots()
	bag.show_sheet(sheet)
	safe.show_sheet()
	for cell in quick:
		cell.put(sheet.bag.get(cell.place, {}))
	skills.show_sheet(sheet)


func slot_setting() -> String:
	return "skills_%s" % main.playing


## What was on the keys last time, or else whatever is known.
func load_slots(sheet: Dictionary) -> void:
	var saved: Array = main.setting(slot_setting(), [])
	for i in mini(saved.size(), 6):
		if sheet.skills.has(saved[i]):
			slotted[i] = saved[i]
	for skill: int in sheet.skills if saved.is_empty() else {}:
		var info := game.skill(sheet.job, skill)
		if slotted.has(0) and info.get("active", false) and info.get("works", false):
			slotted[slotted.find(0)] = skill
	draw_slots()


func put_skill(slot: int, skill: int) -> void:
	var old := slotted.find(skill)
	if skill and old >= 0:
		slotted[old] = slotted[slot]
	slotted[slot] = skill
	main.set_setting(slot_setting(), slotted)
	draw_slots()


func draw_slots() -> void:
	var job: int = game.sheet().job
	for i in 6:
		var info := game.skill(job, slotted[i]) if slotted[i] else {}
		slots[i].texture = info.get("icon")
		slots[i].tooltip_text = info.get("name", "")


func _process(_delta: float) -> void:
	var now := game.vitals()
	if now.is_empty():
		return
	fill_orb(hp, now.hp / maxf(now.hp_max, 1.0))
	fill_orb(mp, now.mp / maxf(now.mp_max, 1.0))
	for i in 6:
		shades[i].size.y = 28.0 * game.cooldown(slotted[i]) if slotted[i] else 0.0
	if now.dead and not revive:
		ask_revive()
	elif not now.dead and revive:
		revive.queue_free()
		revive = null
	var person := someone()
	hint.text = "" if person.is_empty() or talk.visible else "%s  [Space]" % person.label
	steer()


## Orbs empty from the top.
func fill_orb(orb: TextureRect, part: float) -> void:
	var empty := roundf(56.0 * (1.0 - clampf(part, 0, 1)))
	var box := orb.get_parent() as Control
	box.position.y = TOP + 14 + empty
	box.size.y = 56 - empty
	orb.position.y = -empty


## Whoever one could talk to now. In a dungeon there must be no more enemies about.
func someone() -> Dictionary:
	return game.person_nearby() if place.has("town") or over or game.doors_are_open() else {}


## A question waits for its answer.
func asking() -> bool:
	return get_tree().get_first_node_in_group("questions") != null


func _can_drop_data(_at: Vector2, data: Variant) -> bool:
	return data is Control and data.get("kind") in ["bag", "quick"]


func _drop_data(_at: Vector2, data: Variant) -> void:
	bag.throw_away(data)


func busy() -> bool:
	return chat.typing() or asking() or talk.visible or questing() or dungeon_select != null or result is Result or result is Cards


## Someone waits for an answer about a quest.
func questing() -> bool:
	return quest.visible and quest.mode != "look"


func steer() -> void:
	if busy() or main.bot:
		if not main.bot:
			game.steer(0, 0, false)
		return
	var x := int(Input.is_physical_key_pressed(KEY_RIGHT)) - int(Input.is_physical_key_pressed(KEY_LEFT))
	var y := int(Input.is_physical_key_pressed(KEY_DOWN)) - int(Input.is_physical_key_pressed(KEY_UP))
	if x == 0 and y == 0:
		running = false
	var down := PackedInt32Array()
	for i in SKILL_KEYS.size():
		if slotted[i] and Input.is_physical_key_pressed(SKILL_KEYS[i]):
			down.append(slotted[i])
	game.hold(Input.is_physical_key_pressed(KEY_X), Input.is_physical_key_pressed(KEY_C), down)
	game.steer(x, y, running)


func _unhandled_key_input(event: InputEvent) -> void:
	if not event.pressed or event.echo or chat.typing():
		return
	var key: Key = event.physical_keycode
	if key == KEY_ESCAPE:
		escape()
	elif talk.visible or dungeon_select or busy():
		return
	elif key in [KEY_LEFT, KEY_RIGHT]:
		var now := Time.get_ticks_msec()
		running = running or now - last_tap.get(key, -RUN_PRESS) < RUN_PRESS
		last_tap[key] = now
	elif key == KEY_X:
		game.attack()
	elif key == KEY_C:
		game.jump()
	elif key in SKILL_KEYS:
		var skill: int = slotted[SKILL_KEYS.find(key)]
		if skill:
			game.use_skill(skill)
	elif key in ITEM_KEYS:
		var cell := quick[ITEM_KEYS.find(key)]
		if cell.item:
			game.use_item(cell.place)
	elif key == KEY_I:
		toggle(bag)
	elif key == KEY_K:
		toggle(skills)
	elif key == KEY_Q:
		toggle(quests)
	elif key == KEY_F10:
		toggle(bench)
	elif key == KEY_SPACE:
		var person := someone()
		if not person.is_empty():
			if person.roles.has("itemstorage"):
				safe.open()
			else:
				talk.open(person)
	elif key in [KEY_ENTER, KEY_KP_ENTER]:
		chat.begin()
	else:
		return
	get_viewport().set_input_as_handled()


func toggle(window: Control) -> void:
	window.visible = not window.visible
	if window.visible:
		window.move_to_front()
	game.play_sound("WINDOW_SHOW" if window.visible else "WINDOW_CLOSE")


func escape() -> void:
	if dungeon_select:
		dungeon_select.close()
		return
	for window in [talk, quest, shop, forge, safe, bag, quests, skills]:
		if window.visible:
			window.hide()
			return
	open_menu()


func open_menu() -> void:
	if menu:
		menu.queue_free()
		menu = null
		return
	var numbers := "Hide damage" if game.show_damage else "Show damage"
	var entries := [[numbers, switch_damage], ["Character list", game.leave], ["Quit game", get_tree().quit]]
	if place.has("dungeon"):
		entries.push_front(["Back to town", game.leave_dungeon])
	menu = Art.window("Menu", Vector2(250, 130), Vector2(140, 44 + entries.size() * 30))
	for i in entries.size():
		var button := Art.button(entries[i][0], Vector2(20, 32 + i * 30), 100)
		button.pressed.connect(open_menu)
		button.pressed.connect(entries[i][1])
		menu.add_child(button)
	add_child(menu)


## Damage numbers are an addition: the original of this age had none.
func switch_damage() -> void:
	game.show_damage = not game.show_damage
	main.set_setting("show_damage", game.show_damage)


func choose_dungeon(list: Array[Dictionary]) -> void:
	if dungeon_select or list.is_empty():
		return
	dungeon_select = DungeonSelect.new()
	dungeon_select.game = game
	dungeon_select.hud = self
	dungeon_select.list = list
	dungeon_select.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(dungeon_select)


## The original's panel for a fallen player.
func ask_revive() -> void:
	revive = Art.pic(EPLP, 0, Vector2(185, 140))
	var again := Art.picture_button(EPLP, [1, 2, 3, 4], Vector2(116, 66))
	again.pressed.connect(game.revive)
	revive.add_child(again)
	revive.add_child(Art.label("Tokens: %d" % game.sheet().tokens, Vector2(12, 12), Art.GOLD))
	var town := Art.picture_button(EPLP, [9, 10, 11, 12], Vector2(85, 104))
	town.pressed.connect(game.leave_dungeon)
	revive.add_child(town)
	add_child(revive)


func show_result(ending: Dictionary) -> void:
	over = true
	var here := place
	await get_tree().create_timer(AFTER_BOSS).timeout
	if place == here:
		score.reset()
		show_after(Result.new(), ending, func():
			show_after(Cards.new(), ending, func():
				game.camp()
				result = GoOn.new()
				result.game = game
				add_child(result)))


func show_after(screen: Control, ending: Dictionary, then: Callable) -> void:
	for window in [bag, shop, forge, safe, skills, quests, talk, quest]:
		window.hide()
	result = screen
	screen.game = game
	screen.ending = ending
	screen.finished.connect(then)
	add_child(screen)
