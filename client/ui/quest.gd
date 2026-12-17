extends Panel
## One quest: what it is about and what it brings, with the buttons to accept, finish or
## abandon it (the original's code at 00905d00, 00906430 and 00906880).

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const PICTURE = "interface/quest/reformquestwindow.img"
const TAG = "interface/quest/quest_tag.img"
const PICK = "interface/itemselect.img"
const CORNER = Vector2(12, 4)
const SAND = Color8(221, 197, 141)
const DONE = Color8(255, 213, 3)
## How long the light around the button stays on, and off, in milliseconds.
const BLINK = 800

var hud: Control
var game: DfoGame
var quest := -1
## `offer` and `finish` with the person concerned, `look` anywhere else.
var mode := "look"
## Place of the reward picked, if there is a choice.
var choice := -1
## Waiting for the server to agree to this.
var asked := ""
var caption: Label
var panel := TextureRect.new()
var tag := TextureRect.new()
var text := RichTextLabel.new()
var rewards := Control.new()
var light := Art.glow(Art.COMMON, 58, CORNER + Vector2(51, 232))
var act: Button


func _ready() -> void:
	Art.furnish(self, "", Vector2(193, 70), Vector2(254, 272))
	caption = get_child(0)
	caption.position = Vector2(60, 4)
	caption.size.x = 172
	caption.clip_text = true
	caption.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	tag.position = Vector2(14, 4)
	panel.position = CORNER + Vector2(-1, 17)
	text.position = CORNER + Vector2(5, 21)
	text.size.x = 219
	text.add_theme_font_size_override("normal_font_size", 11)
	text.add_theme_constant_override("line_separation", 2)
	rewards.position = CORNER
	for node in [tag, panel, text, rewards, light]:
		add_child(node)
	for node in [tag, panel, rewards]:
		node.mouse_filter = MOUSE_FILTER_IGNORE
	act = Art.button("", CORNER + Vector2(57, 238), 55)
	act.pressed.connect(go_on)
	add_child(act)
	var close := Art.button("Close", CORNER + Vector2(113, 238), 55)
	close.pressed.connect(hide)
	add_child(close)
	game.sheet_changed.connect(changed)


func open(number: int, how: String) -> void:
	quest = number
	mode = how
	asked = ""
	choice = -1
	show_quest()
	show()
	move_to_front()
	game.play_sound("WINDOW_SHOW")


func state() -> Dictionary:
	for one in game.active_quests():
		if one.quest == quest:
			return one
	return {}


func show_quest() -> void:
	var info := game.quest(quest)
	if info.is_empty():
		return hide()
	var now := state()
	caption.text = info.title
	caption.add_theme_color_override("font_color", info.color)
	tag.texture = Art.tex(TAG, 5 if now.get("ready", false) else info.tag)
	var both: bool = info.given and info.choices
	panel.texture = Art.tex(PICTURE, 8 if both else 7)
	text.size.y = 96 if both else 152
	write(info, now)
	for child in rewards.get_children():
		child.queue_free()
	if both or not info.choices:
		row("You will receive the following reward:", info.given, 129 if both else 184)
	if info.choices:
		row("You can select 1 reward item.", info.choices, 184, true)
	elif not info.given:
		rewards.add_child(Art.label(pay(info), Vector2(6, 202)))
	act.visible = mode != "look" or (not now.is_empty() and info.can_give_up)
	act.text = {"offer": "Accept", "finish": "Complete", "look": "Abandon"}[mode]


func write(info: Dictionary, now: Dictionary) -> void:
	text.clear()
	line(info.task, SAND)
	for i in info.parts.size():
		var part: Dictionary = info.parts[i]
		if part.text and now:
			var have: int = now.progress[i]
			line("%s : %d/%d" % [part.text, have, part.count], DONE if have >= part.count else Color.WHITE)
	text.add_text("\n")
	line(info.thanks if mode == "finish" else info.offer, Color.WHITE)
	if info.given or info.choices:
		text.add_text("\n")
		line(pay(info), SAND)
	text.scroll_to_line(0)


func pay(info: Dictionary) -> String:
	var gold := ", %s Gold" % Bag.commas(info.gold) if info.gold else ""
	return "%s EXP%s" % [Bag.commas(info.exp), gold]


func line(words: String, color: Color) -> void:
	text.push_color(color)
	text.add_text(words + "\n")
	text.pop()


func row(words: String, items: Array[Vector2i], down: float, choose := false) -> void:
	rewards.add_child(Art.label(words, Vector2(6, down - 2), SAND))
	for i in items.size():
		var cell := Cell.make(game, "reward", i, Vector2(8 + 35 * i, down + 14))
		rewards.add_child(cell)
		cell.put({"index": items[i].x, "count": items[i].y, "wear": 0, "upgrade": 0})
		if choose and mode == "finish":
			var glow := Art.glow(PICK, 0, Vector2(-3, -3))
			var tick := Art.pic(PICK, 1, Vector2(4, 4))
			for mark in [glow, tick]:
				mark.visible = choice == i
				mark.set_meta("choice", i)
				cell.add_child(mark)
			cell.clicked.connect(pick.bind(i))


func pick(which: int) -> void:
	choice = which
	game.play_sound("ICON_PICK")
	for mark in rewards.find_children("*", "TextureRect", true, false):
		if mark.has_meta("choice"):
			mark.visible = mark.get_meta("choice") == choice


func go_on() -> void:
	match mode:
		"offer":
			asked = "accept"
			game.accept_quest(quest)
		"finish":
			if choice < 0 and game.quest(quest).choices:
				return hud.chat.add("Please select a reward item.", Art.BAD)
			asked = "finish"
			game.finish_quest(quest, maxi(choice, 0))
		"look":
			var number := quest
			Ask.about(hud, func(_n): return "Are you sure that you want to abandon the '%s' quest?" % game.quest(number).name, func(_n):
				asked = "abandon"
				game.abandon_quest(number))


## The server has answered, or something moved on by itself.
func changed(_sheet: Dictionary) -> void:
	if not visible:
		return
	var on := not state().is_empty()
	if asked and on == (asked == "accept"):
		game.play_sound({"accept": "QUEST_ACCEPT", "finish": "QUEST_COMPLETE1", "abandon": "QUEST_ABANDON"}[asked])
		asked = ""
		hide()
	elif mode == "look" and not on:
		hide()
	else:
		write(game.quest(quest), state())


func _process(_delta: float) -> void:
	light.visible = mode != "look" and Time.get_ticks_msec() % (BLINK * 2) < BLINK


func _unhandled_key_input(event: InputEvent) -> void:
	if not visible or mode == "look" or not event.pressed or event.echo:
		return
	if event.physical_keycode == KEY_SPACE:
		go_on()
	elif event.physical_keycode == KEY_ESCAPE:
		hide()
	else:
		return
	get_viewport().set_input_as_handled()
