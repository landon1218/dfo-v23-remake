extends Panel
## The quest book: what one could do, what one is doing and what is done, with the details of the
## one chosen beside the list.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const Controls = preload("res://ui/controls.gd")
const Tabs = preload("res://ui/tabs.gd")
const TAG = "interface/quest/quest_tag.img"
const SAND = Color8(221, 197, 141)
const DONE = Color8(255, 213, 3)
const BLINK = 400
## Rows that fit in the list; empty ones fill it up.
const ROWS = 10
const MOST = 80

var hud: Control
var game: DfoGame
## Quests hidden from the tracker at the edge of the screen.
var untracked := {}
## 0 what is offered, 1 what is under way, 2 what is done.
var tab := 1
var match_level := false
var selected_quest := -1
var visible_ids: Array[int] = []
var tabs: Control
var list := Art.column(3)
var scroll: ScrollContainer
var count := Art.label("", Vector2(12, 306), Art.GOLD)
var level_only := Control.new()
var lights: Array[TextureRect] = []

var tag := TextureRect.new()
var title := Art.field("", Vector2(302, 47), 180)
var people := Art.field("", Vector2(256, 63), 226, Color(0.75, 0.88, 1.0))
var text := Art.words(Vector2(256, 82), Vector2(230, 146))
var pay := Art.field("", Vector2(256, 240), 228, DONE)
var rewards := Control.new()
var abandon := Art.button("Abandon", Vector2(406, 304), 78)


func _ready() -> void:
	Art.furnish(self, "Quests (%s)" % Controls.short_key("quests"), Vector2(73, 60), Vector2(494, 332), Art.QUESTS)
	tabs = Tabs.make(self, ["All", "In Progress", "Completed"], Vector2(6, 16), 482, set_tab)
	add_child(Art.well(Vector2(6, 40), Vector2(240, 258)))
	scroll = Art.scroller(Vector2(10, 45), Vector2(232, 248), list)
	add_child(scroll)
	add_child(count)
	level_only.add_child(Art.checkbox(Vector2.ZERO, false, func(on):
		match_level = on
		refresh()))
	level_only.add_child(Art.label("Only quests of my level", Vector2(18, 1), Color8(214, 206, 189)))
	level_only.position = Vector2(110, 305)
	add_child(level_only)

	add_child(Art.well(Vector2(250, 40), Vector2(238, 258)))
	tag.position = Vector2(256, 46)
	tag.mouse_filter = MOUSE_FILTER_IGNORE
	for node in [tag, title, people, text, pay, rewards, abandon]:
		add_child(node)
	add_child(Art.rule(Vector2(251, 234), 236))
	rewards.position = Vector2(256, 258)
	rewards.mouse_filter = MOUSE_FILTER_IGNORE
	abandon.pressed.connect(abandon_selected)
	game.sheet_changed.connect(func(_sheet): refresh())
	game.quests_changed.connect(refresh)
	visibility_changed.connect(refresh)


func set_tab(which: int) -> void:
	tab = clampi(which, 0, 2)
	selected_quest = -1
	refresh()


func refresh() -> void:
	if not visible:
		return
	tabs.pick(tab)
	level_only.visible = tab == 0
	var under_way := {}
	for one in game.active_quests():
		under_way[one.quest] = one
	visible_ids.clear()
	match tab:
		0:
			var level: int = game.sheet().get("level", 1)
			for id: int in game.offered_quests():
				var info := game.quest(id)
				if info and visible_ids.size() < MOST and not (match_level and absi(info.level - level) > 5):
					visible_ids.append(id)
			count.text = "Available: %d" % visible_ids.size()
		1:
			visible_ids.assign(under_way.keys())
			count.text = "Quests: %d/10" % visible_ids.size()
		2:
			var done := game.completed_quests()
			count.text = "Completed: %d" % done.size()
			for i in range(done.size() - 1, maxi(done.size() - 1 - MOST, -1), -1):
				visible_ids.append(done[i])
	if selected_quest not in visible_ids:
		selected_quest = visible_ids[0] if visible_ids else -1

	lights.clear()
	Art.empty(list)
	for id in visible_ids:
		list.add_child(row(id, under_way.get(id, {})))
	for i in ROWS - visible_ids.size():
		list.add_child(Art.bar(Vector2.ZERO, Vector2(216, 21)))
	if not visible_ids:
		var none: String = ["There are no quests for you now.", "You have not accepted any quests.", "You have not completed any quests."][tab]
		list.get_child(0).add_child(Art.label(none, Vector2(8, 3), Art.DIM))
	show_detail(under_way.get(selected_quest, {}))


func row(id: int, now: Dictionary) -> Control:
	var info := game.quest(id)
	var node := Art.entry(Vector2(216, 21), id == selected_quest, func():
		selected_quest = id
		refresh())
	var ready: bool = now.get("ready", false)
	node.add_child(Art.pic(TAG, 5 if ready else info.get("tag", 1), Vector2(3, 3)))
	if ready:
		var light := Art.pic(TAG, 6, Vector2(3, 3))
		lights.append(light)
		node.add_child(light)
	var face: Variant = info.get("face") if info.get("face") else info.get("giver_face")
	if face:
		var picture := TextureRect.new()
		picture.texture = face
		picture.position = Vector2(46, 2)
		picture.mouse_filter = MOUSE_FILTER_IGNORE
		node.add_child(picture)
	node.add_child(Art.field(info.get("title", ""), Vector2(67, 3), 128 if tab == 1 else 146, info.get("color", Color.WHITE)))
	if tab == 1:
		var box := Art.checkbox(Vector2(197, 3), not untracked.has(id), func(on): track(id, on))
		box.tooltip_text = "Show on the screen"
		node.add_child(box)
	return node


func track(id: int, on: bool) -> void:
	if on:
		untracked.erase(id)
	else:
		untracked[id] = true
	hud.signs.refresh()


func show_detail(now: Dictionary) -> void:
	Art.empty(rewards)
	text.clear()
	var info := game.quest(selected_quest) if selected_quest >= 0 else {}
	for node in [tag, title, people, pay]:
		node.visible = not info.is_empty()
	var ready: bool = now.get("ready", false)
	# Some cannot be given up inside of a dungeon, nor once they are done.
	var free: bool = info.get("can_give_up", false) or hud.place.has("town") and not ready
	abandon.visible = free and not now.is_empty()
	if info.is_empty():
		return
	tag.texture = Art.tex(TAG, 5 if ready else info.tag)
	title.text = info.title
	title.add_theme_color_override("font_color", info.color)
	var giver: String = info.get("giver_name", "")
	var taker: String = info.get("taker_name", "")
	people.text = "Lv. %d   %s" % [info.level, taker if giver == taker or not giver else ("%s > %s" % [giver, taker] if taker else giver)]
	Art.say(text, info.task + "\n", SAND)
	for i in info.parts.size() if now else 0:
		var part: Dictionary = info.parts[i]
		if part.text:
			var have: int = now.progress[i]
			Art.say(text, "%s : %d/%d\n" % [part.text, have, part.count], DONE if have >= part.count else Color.WHITE)
	if ready:
		Art.say(text, "Return to %s.\n" % taker, DONE)
	text.add_text("\n")
	Art.say(text, info.thanks if tab == 2 else info.offer)
	text.scroll_to_line(0)
	var parts := ["%s EXP" % Bag.commas(info.exp)]
	if info.gold:
		parts.append("%s Gold" % Bag.commas(info.gold))
	if info.get("nx", 0) > 0:
		parts.append("%d NX" % info.nx)
	pay.text = "Rewards: " + ", ".join(parts)
	var x := 0.0
	for one: Vector2i in info.given + info.choices:
		if x < 210:
			var cell := Cell.make(game, "reward", 0, Vector2(x, 2))
			rewards.add_child(cell)
			cell.put({"index": one.x, "count": one.y, "wear": 0, "upgrade": 0})
		x += 32


func abandon_selected() -> void:
	var id := selected_quest
	if id >= 0:
		Ask.about(hud, func(_n): return "Are you sure that you want to abandon the '%s' quest?" % game.quest(id).name, func(_n):
			game.abandon_quest(id)
			game.play_sound("QUEST_ABANDON"))


func _process(_delta: float) -> void:
	for light in lights:
		light.visible = Time.get_ticks_msec() % (BLINK * 2) < BLINK


func _unhandled_input(event: InputEvent) -> void:
	if not visible:
		return
	for way in [["up", -1], ["down", 1]]:
		if Controls.matches_nav(event, way[0]) and visible_ids:
			var at := posmod(visible_ids.find(selected_quest) + way[1], visible_ids.size())
			selected_quest = visible_ids[at]
			Art.click()
			refresh()
			scroll.ensure_control_visible.call_deferred(list.get_child(at))
			return get_viewport().set_input_as_handled()
	for way in [["left", -1], ["right", 1]]:
		if Controls.matches_nav(event, way[0]):
			Art.click()
			set_tab(posmod(tab + way[1], 3))
			return get_viewport().set_input_as_handled()
	if Controls.matches_nav(event, "cancel"):
		hide()
		get_viewport().set_input_as_handled()
