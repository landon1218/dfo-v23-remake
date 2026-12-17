extends Control
## A conversation with someone in town.

const Art = preload("res://ui/art.gd")
const PICTURE = "interface/npc_dialog_ui.img"

var hud: Control
var game: DfoGame
var face := TextureRect.new()
var caption := Art.label("", Vector2(28, 12), Art.GOLD, 13)
var text := Art.label("", Vector2(28, 36), Color.WHITE, 12)
var topics := VBoxContainer.new()
var npc := -1
## What else they could say, and which of it comes next time.
var dialogs := []
var next_dialog := {}
## Goes on with a conversation.
var on := Art.button("Next", Vector2(370, 118), 60)


func _ready() -> void:
	size = Vector2(640, 480)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	face.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(face)
	var box := Art.pic(PICTURE, 0, Vector2(11, 310))
	box.mouse_filter = Control.MOUSE_FILTER_STOP
	add_child(box)
	box.add_child(caption)
	text.size = Vector2(400, 110)
	text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	box.add_child(text)
	box.add_child(on)
	var scroll := ScrollContainer.new()
	scroll.position = Vector2(440, 14)
	scroll.size = Vector2(165, 136)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.add_child(topics)
	box.add_child(scroll)


func open(person: Dictionary) -> void:
	npc = person.index
	var quests := game.quests_with(npc)
	game.talk_to(npc)
	speaker(person.name, person.face)
	dialogs = person.dialogs
	on.hide()
	for child in topics.get_children():
		child.queue_free()
	var speeches: Array = person.speeches
	text.text = person.greeting if person.greeting else (speeches[0].text if speeches else "...")
	for quest: int in quests.ready:
		add_quest(quest, "finish", 5)
	for quest: int in quests.offered:
		add_quest(quest, "offer")
	for quest: int in quests.waiting:
		add_quest(quest, "look")
	for speech: Dictionary in speeches:
		if speech.title:
			add_topic(speech.title, func(): text.text = speech.text)
	for i: int in person.shops:
		var kind := "Weapon Shop" if game.shop(i).repairs else "Item Shop"
		add_topic(kind, func():
			hide()
			hud.shop.open(i, person.name))
	for role in [["upgradeitem", "Reinforce", "reinforce"], ["disjointitem", "Disassemble Equipment", "dismantle"]]:
		if person.roles.has(role[0]):
			add_topic(role[1], func():
				hide()
				hud.forge.open(person, role[2]))
	if dialogs:
		add_topic("Talk", chat)
	add_topic("Goodbye", hide)
	game.play_sound(person.voice)
	move_to_front()
	show()
	# What is done is told at once.
	if quests.ready:
		show_quest(quests.ready[0], "finish")


func speaker(name: String, picture: Texture2D) -> void:
	caption.text = name
	face.texture = picture
	if picture:
		face.position = Vector2(20, 318 - picture.get_height())


## The next of the things they talk about.
func chat() -> void:
	var which: int = next_dialog.get(npc, 0) % dialogs.size()
	next_dialog[npc] = which + 1
	say(dialogs[which], 0)


## Line by line, as several people may take part.
func say(lines: Array, i: int) -> void:
	speaker(lines[i].name, lines[i].face)
	text.text = lines[i].text
	for old in on.pressed.get_connections():
		if old.callable != Art.click:
			on.pressed.disconnect(old.callable)
	on.visible = i + 1 < lines.size()
	if on.visible:
		on.pressed.connect(say.bind(lines, i + 1))


func add_quest(quest: int, how: String, tag := -1) -> void:
	var info := game.quest(quest)
	var button := add_topic(info.title, show_quest.bind(quest, how))
	button.icon = Art.tex("interface/quest/quest_tag.img", info.tag if tag < 0 else tag)
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.tooltip_text = info.title
	for state in ["font_color", "font_hover_color", "font_pressed_color"]:
		button.add_theme_color_override(state, info.color)


func show_quest(quest: int, how: String) -> void:
	hide()
	hud.quest.open(quest, how)


func add_topic(title: String, act: Callable) -> Button:
	var button := Art.button(title)
	button.custom_minimum_size = Vector2(150, 22)
	button.clip_text = true
	button.pressed.connect(act)
	topics.add_child(button)
	return button


func _unhandled_key_input(event: InputEvent) -> void:
	if visible and event.pressed and not event.echo and event.physical_keycode == KEY_SPACE:
		hide()
		get_viewport().set_input_as_handled()
