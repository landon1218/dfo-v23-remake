extends Control
## Talking to somebody: their large portrait beside a dark box with what they say, and what one can
## ask about at its right. A quest is offered and handed in here too, with its rewards below.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const PICTURE = "interface/npc_dialog_ui.img"
const TAG = "interface/quest/quest_tag.img"
const BOX = Vector2(11, 306)
## Where the words begin, right of the portrait.
const LEFT = 190.0
const SAND = Color8(230, 200, 155)
## Lines of a speech shown at a time.
const LINES = 5

var hud: Control
var game: DfoGame
var portrait := TextureRect.new()
var caption := Art.label("", Vector2(LEFT, 10), SAND)
var text := Art.label("", Vector2(LEFT, 34), SAND)
var scroll: ScrollContainer
var topics := Art.column(1)
var next: Control
var npc := -1
var person_cache := {}
## What else they could say, and which of it comes next time.
var dialogs := []
var next_dialog := {}
## The rest of what is being said, or empty.
var lines := []
var line := 0
## Which part of it, if it is longer than the box.
var page := 0
## Said in passing, in a dungeon: one can go on fighting meanwhile.
var in_passing := false
var entries: Array[Dictionary] = []
var selected := 0


func _ready() -> void:
	size = Vector2(640, 480)
	z_index = 60
	mouse_filter = MOUSE_FILTER_IGNORE
	var box := Art.pic(PICTURE, 0, BOX)
	box.mouse_filter = MOUSE_FILTER_STOP
	box.gui_input.connect(func(event: InputEvent):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT and next.visible:
			go_on())
	add_child(box)
	portrait.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(portrait)
	box.add_child(caption)
	box.add_child(Art.pic(PICTURE, 4, Vector2(LEFT, 28)))
	text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	text.add_theme_constant_override("line_spacing", 4)
	box.add_child(text)
	scroll = Art.scroller(Vector2(438, 34), Vector2(168, 100), topics)
	box.add_child(scroll)
	next = Control.new()
	next.position = Vector2(548, 134)
	next.add_child(Art.pic(PICTURE, 16, Vector2.ZERO))
	next.add_child(Art.label("Next", Vector2(24, 4), SAND))
	next.mouse_filter = MOUSE_FILTER_IGNORE
	box.add_child(next)


func speaker(name: String, picture: Array) -> void:
	caption.text = name
	show_portrait(portrait, picture)


## A portrait stands on the lower edge of the box, whatever its size.
static func show_portrait(on: TextureRect, picture: Array) -> void:
	on.visible = not picture.is_empty()
	if picture:
		on.texture = Art.tex(picture[0], picture[1])
		on.position = Vector2(14, BOX.y + 160 - 248) + Art.offset(picture[0], picture[1])
		on.size = on.texture.get_size()


## Meet somebody: they greet, and one chooses what to talk about.
func open(person: Dictionary, auto_quest := true) -> void:
	if person.is_empty():
		return
	meet(person)
	var quests := game.quests_with(npc)
	for quest: int in quests.ready:
		add_quest(quest, "finish", 5)
	for quest: int in quests.offered:
		add_quest(quest, "offer")
	for quest: int in quests.waiting:
		add_quest(quest, "look")
	for speech: Dictionary in person.speeches:
		if speech.title:
			add_topic(speech.title, func(): put(speech.text))
	if dialogs:
		add_topic("Talk", chat)
	add_topic("Goodbye", hide)
	selected = 0
	light()
	var greeting: String = person.greeting
	if not greeting:
		greeting = person.speeches[0].text if person.speeches else "..."
	put(greeting)
	show()
	# Whoever comes to hand in a quest does so at once.
	if auto_quest and quests.ready:
		show_quest(quests.ready[0], "finish")


## Only a chat, without anything to choose.
func chat_with(person: Dictionary) -> void:
	meet(person)
	if dialogs:
		chat()
	else:
		say([{"name": person.name, "portrait": person.portrait, "text": person.greeting if person.greeting else "..."}], 0)
	show()


func overhear(all: Array) -> void:
	if all.is_empty():
		return
	entries.clear()
	Art.empty(topics)
	in_passing = true
	move_to_front()
	say(all, 0)
	show()


func meet(person: Dictionary) -> void:
	in_passing = false
	person_cache = person
	npc = person.index
	game.talk_to(npc)
	speaker(person.name, person.portrait)
	dialogs = person.dialogs
	lines = []
	entries.clear()
	Art.empty(topics)
	move_to_front()


func put(words: String) -> void:
	scroll.visible = lines.is_empty() and not entries.is_empty()
	text.size = Vector2(240 if scroll.visible else 410, 100)
	text.text = words
	text.max_lines_visible = LINES
	show_page(0)


func show_page(which: int) -> void:
	page = which
	text.lines_skipped = page * LINES
	next.visible = more() or not lines.is_empty()


## Whether what is being said goes on beyond the box.
func more() -> bool:
	return text.get_line_count() > (page + 1) * LINES


func chat() -> void:
	if dialogs.is_empty():
		return
	var which: int = next_dialog.get(npc, 0) % dialogs.size()
	next_dialog[npc] = which + 1
	say(dialogs[which], 0)


func say(all: Array, i: int) -> void:
	lines = all
	line = i
	speaker(lines[i].name, lines[i].portrait)
	put(lines[i].text)


## The next thing they say, or back to what one can ask about.
func go_on() -> void:
	Art.click()
	if more():
		return show_page(page + 1)
	if line + 1 < lines.size():
		return say(lines, line + 1)
	lines = []
	if entries.is_empty():
		return hide()
	speaker(person_cache.name, person_cache.portrait)
	put(text.text)
	# Its end stays while one chooses what comes next.
	show_page((text.get_line_count() - 1) / LINES)


func add_quest(quest: int, how: String, tag := -1) -> void:
	var info := game.quest(quest)
	add_topic(info.title, show_quest.bind(quest, how), info.tag if tag < 0 else tag, info.color)


func show_quest(quest: int, how: String) -> void:
	hide()
	hud.quest.open(quest, how, npc)


func add_topic(title: String, act: Callable, tag := -1, color := Color8(214, 206, 189)) -> void:
	var n := entries.size()
	var node := Art.bar(Vector2.ZERO, Vector2(154, 21))
	node.mouse_filter = MOUSE_FILTER_PASS
	node.tooltip_text = title
	var shine := Art.boxed(Art.box_of(Art.COMMON, 47, 5), Vector2.ZERO, node.size)
	node.add_child(shine)
	if tag >= 0:
		node.add_child(Art.pic(TAG, tag, Vector2(3, 3)))
	node.add_child(Art.field(title, Vector2(48 if tag >= 0 else 8, 3), 102 if tag >= 0 else 142, color))
	node.mouse_entered.connect(func():
		selected = n
		light())
	node.gui_input.connect(func(event: InputEvent):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			node.accept_event()
			Art.click()
			act.call())
	topics.add_child(node)
	entries.append({"node": node, "shine": shine, "act": act})


func light() -> void:
	for i in entries.size():
		entries[i].shine.visible = i == selected


func _unhandled_input(event: InputEvent) -> void:
	if not visible:
		return
	for way in [["up", -1], ["down", 1]] if not in_passing else []:
		if Controls.matches_nav(event, way[0]):
			if scroll.visible:
				selected = posmod(selected + way[1], entries.size())
				light()
				scroll.ensure_control_visible(entries[selected].node)
				Art.click()
			return get_viewport().set_input_as_handled()
	if in_passing and not event.is_action("ui_accept") and Controls.matches_nav(event, "confirm"):
		return
	if Controls.matches_nav(event, "confirm"):
		get_viewport().set_input_as_handled()
		if next.visible:
			go_on()
		elif entries:
			Art.click()
			entries[selected].act.call()
	elif Controls.matches_nav(event, "cancel"):
		get_viewport().set_input_as_handled()
		hide()
