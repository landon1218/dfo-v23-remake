extends Control
## One quest. Whoever gives it or takes it says what it is about in the box they talk in, and then
## comes what to do and what it brings. Anywhere else it is a window to look at.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const Controls = preload("res://ui/controls.gd")
const Talk = preload("res://ui/talk.gd")
const PICTURE = "interface/quest/reformquestwindow.img"
const TAG = "interface/quest/quest_tag.img"
const PICK = "interface/itemselect.img"
const SPEECH = "interface/npc_dialog_ui.img"
const SAND = Color8(221, 197, 141)
const DONE = Color8(255, 213, 3)
const BLINK = 800
## Lines of a speech shown at a time.
const LINES = 5
const LEFT = Talk.LEFT

var hud: Control
var game: DfoGame
var quest := -1
## `offer` and `finish` with the person concerned, `look` anywhere else.
var mode := "look"
## Who opened it, to go back to.
var return_npc := -1
## Place of the reward picked, if there is a choice.
var choice := -1
var choice_count := 0
## Waiting for the server to agree to this.
var asked := ""

var paper: Panel
var paper_tag := TextureRect.new()
var paper_picture := TextureRect.new()
var paper_text := Art.words(Vector2(16, 24), Vector2(220, 150))
var paper_act: Button

var portrait := TextureRect.new()
var box: TextureRect
var caption := Art.label("", Vector2(LEFT, 10), Talk.SAND)
var speech := Art.label("", Vector2(LEFT, 34), Talk.SAND)
var task := Art.words(Vector2(LEFT, 33), Vector2(410, 44))
var last_page := Control.new()
var next := Control.new()
var light := Art.glow(SPEECH, 11, Vector2(473, 120))
var yes: TextureButton
var page := 0
## Who says what, and which of it is being said.
var said := []
var line := 0
var rewards := Control.new()


func _ready() -> void:
	size = Vector2(640, 480)
	z_index = 60
	mouse_filter = MOUSE_FILTER_IGNORE
	make_paper()
	make_speech()
	rewards.mouse_filter = MOUSE_FILTER_IGNORE
	game.sheet_changed.connect(changed)


func make_paper() -> void:
	paper = Art.window("", Vector2(193, 80), Vector2(252, 262), Art.QUESTS)
	add_child(paper)
	paper.find_child("Close", true, false).pressed.connect(hide)
	paper_tag.position = Vector2(12, 17)
	paper_picture.position = Vector2(11, 20)
	for node in [paper_picture, paper_tag]:
		node.mouse_filter = MOUSE_FILTER_IGNORE
	for node in [paper_picture, paper_text]:
		paper.add_child(node)
	paper_act = Art.button("Abandon", Vector2(62, 236), 62)
	paper_act.pressed.connect(go_on)
	paper.add_child(paper_act)
	var close := Art.button("Close", Vector2(128, 236), 62)
	close.pressed.connect(hide)
	paper.add_child(close)


func make_speech() -> void:
	box = Art.pic(SPEECH, 0, Talk.BOX)
	box.mouse_filter = MOUSE_FILTER_STOP
	box.gui_input.connect(func(event: InputEvent):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT and next.visible:
			turn_page())
	add_child(box)
	portrait.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(portrait)
	box.add_child(caption)
	box.add_child(Art.pic(SPEECH, 4, Vector2(LEFT, 28)))
	speech.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	speech.add_theme_constant_override("line_spacing", 4)
	speech.size = Vector2(410, 100)
	box.add_child(speech)
	next.position = Vector2(548, 134)
	next.add_child(Art.pic(SPEECH, 16))
	next.add_child(Art.label("Next", Vector2(24, 4), Talk.SAND))
	next.mouse_filter = MOUSE_FILTER_IGNORE
	box.add_child(next)
	last_page.mouse_filter = MOUSE_FILTER_IGNORE
	box.add_child(last_page)
	last_page.add_child(task)
	last_page.add_child(Art.pic(SPEECH, 3, Vector2(LEFT - 1, 81)))
	last_page.add_child(light)
	yes = Art.picture_button(SPEECH, [5, 6, 7], Vector2(486, 132))
	yes.pressed.connect(go_on)
	last_page.add_child(yes)
	var no := Art.picture_button(SPEECH, [8, 9, 10], Vector2(546, 132))
	no.pressed.connect(close_back)
	last_page.add_child(no)


func open(number: int, how: String, from_npc := -1) -> void:
	quest = number
	mode = how
	return_npc = from_npc
	asked = ""
	choice = -1
	page = 0
	show_quest()
	show()
	move_to_front()
	game.play_sound("WINDOW_SHOW")


func close_back() -> void:
	var back := return_npc
	return_npc = -1
	hide()
	if back >= 0:
		var person := game.person_by_index(back)
		if person:
			hud.talk.open(person, false)


func state() -> Dictionary:
	for one in game.active_quests():
		if one.quest == quest:
			return one
	return {}


func show_quest() -> void:
	var info := game.quest(quest)
	if info.is_empty():
		return hide()
	paper.visible = mode == "look"
	box.visible = mode != "look"
	portrait.visible = mode != "look"
	choice_count = info.choices.size()
	if choice_count and mode == "finish" and choice < 0:
		choice = 0
	Art.empty(rewards)
	if rewards.get_parent():
		rewards.get_parent().remove_child(rewards)
	if mode == "look":
		show_paper(info, state())
	else:
		show_speech(info, state())


func show_paper(info: Dictionary, now: Dictionary) -> void:
	Art.caption(paper).text = info.title
	Art.caption(paper).add_theme_color_override("font_color", info.color)
	var both: bool = info.given and info.choices
	paper_picture.texture = Art.tex(PICTURE, 8 if both else 7)
	paper_text.custom_minimum_size.y = 96 if both else 152
	paper_text.size.y = paper_text.custom_minimum_size.y
	paper.add_child(rewards)
	rewards.position = Vector2(12, 3)
	if both or not info.choices:
		row("You will receive the following reward:", info.given, Vector2(6, 127 if both else 182))
	if info.choices:
		row("Select 1 reward:", info.choices, Vector2(6, 182), true)
	elif not info.given:
		rewards.add_child(Art.label(pay(info), Vector2(6, 202), DONE))
	paper_act.visible = not now.is_empty() and info.can_give_up
	write(info, now)


func write(info: Dictionary, now: Dictionary) -> void:
	paper_text.clear()
	goals(paper_text, info, now)
	paper_text.add_text("\n")
	Art.say(paper_text, info.offer + "\n")
	if info.given or info.choices:
		Art.say(paper_text, "\n" + pay(info), DONE)
	paper_text.scroll_to_line(0)


func goals(on: RichTextLabel, info: Dictionary, now: Dictionary) -> void:
	Art.say(on, info.task + "\n", SAND)
	for i in info.parts.size() if now else 0:
		var part: Dictionary = info.parts[i]
		if part.text:
			var have: int = now.progress[i]
			Art.say(on, "%s : %d/%d\n" % [part.text, have, part.count], DONE if have >= part.count else Color.WHITE)


func show_speech(info: Dictionary, now: Dictionary) -> void:
	var person := game.person_by_index(return_npc) if return_npc >= 0 else {}
	var who: String = info.get("giver_name" if mode == "offer" else "taker_name", "")
	said = info.thanks_lines if mode == "finish" else info.offer_lines
	line = 0
	if said.is_empty():
		said = [{"name": who, "portrait": person.get("portrait", []), "text": ""}]
	last_page.add_child(rewards)
	rewards.position = Vector2(LEFT + 40, 80)
	task.clear()
	if mode == "offer":
		goals(task, info, now)
	else:
		Art.say(task, info.task, SAND)
	rewards.add_child(Art.label(pay(info), Vector2(0, 2), DONE))
	var x := 0.0
	if info.given:
		row("", info.given, Vector2(x, 16))
		x += 34.0 * info.given.size() + 10
	if info.choices:
		row("Select 1 reward" if mode == "finish" else "Select 1", info.choices, Vector2(x, 16), true)
	yes.texture_normal = Art.tex(SPEECH, 5 if mode == "offer" else 12)
	yes.texture_hover = Art.tex(SPEECH, 6 if mode == "offer" else 13)
	yes.texture_pressed = Art.tex(SPEECH, 7 if mode == "offer" else 14)
	show_page()


func pages() -> int:
	return ceili(speech.get_line_count() / float(LINES)) if speech.text.strip_edges() else 0


func show_page() -> void:
	var now: Dictionary = said[line]
	var title: String = game.quest(quest).title
	Talk.show_portrait(portrait, now.portrait)
	caption.text = "%s   -   %s" % [now.name, title] if now.name else title
	speech.text = now.text
	if page >= pages() and line + 1 < said.size():
		page = 0
		line += 1
		return show_page()
	var talking := page < pages()
	speech.visible = talking
	speech.lines_skipped = page * LINES
	speech.max_lines_visible = LINES
	next.visible = talking
	last_page.visible = not talking


func turn_page() -> void:
	Art.click()
	page += 1
	show_page()


func pay(info: Dictionary) -> String:
	var parts: Array[String] = ["%s EXP" % Bag.commas(info.exp)]
	if info.gold:
		parts.append("%s Gold" % Bag.commas(info.gold))
	if info.get("nx", 0) > 0:
		parts.append("%d NX" % info.nx)
	return ", ".join(parts)


func row(words: String, items: Array[Vector2i], at: Vector2, choose := false) -> void:
	if words and mode == "look":
		rewards.add_child(Art.label(words, at + Vector2(0, -1), SAND))
		at.y += 16
	elif words:
		rewards.add_child(Art.label(words, at + Vector2(0, 32), SAND))
	for i in items.size():
		var cell := Cell.make(game, "reward", i, at + Vector2(2 + 34 * i, 0))
		rewards.add_child(cell)
		cell.put({"index": items[i].x, "count": items[i].y, "wear": 0, "upgrade": 0})
		if choose and mode == "finish":
			for mark in [Art.glow(PICK, 0, Vector2(-3, -3)), Art.pic(PICK, 1, Vector2(4, 4))]:
				mark.visible = choice == i
				mark.set_meta("choice", i)
				cell.add_child(mark)
			cell.clicked.connect(pick.bind(i))


func pick(which: int) -> void:
	if choice_count <= 0:
		return
	choice = clampi(which, 0, choice_count - 1)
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
		var what := asked
		game.play_sound({"accept": "QUEST_ACCEPT", "finish": "QUEST_COMPLETE1", "abandon": "QUEST_ABANDON"}[what])
		asked = ""
		var back := return_npc
		return_npc = -1
		hide()
		# Whatever follows from it is offered at once.
		if back >= 0 and what in ["accept", "finish"]:
			more_from.call_deferred(back)
	elif mode == "look":
		if on:
			write(game.quest(quest), state())
		else:
			hide()


func more_from(who: int) -> void:
	var quests := game.quests_with(who)
	if quests.ready or quests.offered:
		var person := game.person_by_index(who)
		if person:
			hud.talk.open(person, false)


func _process(_delta: float) -> void:
	light.visible = Time.get_ticks_msec() % (BLINK * 2) < BLINK


func _unhandled_input(event: InputEvent) -> void:
	if not visible:
		return
	for way in [["left", -1], ["right", 1]]:
		if Controls.matches_nav(event, way[0]) and mode == "finish" and choice_count > 1 and last_page.visible:
			pick(posmod(choice + way[1], choice_count))
			return get_viewport().set_input_as_handled()
	if Controls.matches_nav(event, "confirm") and mode != "look":
		get_viewport().set_input_as_handled()
		if next.visible:
			turn_page()
		else:
			go_on()
	elif Controls.matches_nav(event, "cancel"):
		get_viewport().set_input_as_handled()
		close_back()
