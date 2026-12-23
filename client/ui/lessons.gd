extends Control
## What the original teaches beginners: the clearing where goblins have caught Seria, and advice when
## something happens for the first time. The words are the original's; when each piece comes is a guess
## where they do not say so themselves.

const Art = preload("res://ui/art.gd")
const Comic = preload("res://ui/comic.gd")
const KEYS = "interface/tutorial02/tutorialimage.img"
const ARROWS = "interface/tutorial.img"
const FILE = "user://lessons.cfg"
const CLEARING = 10000
const SERIA = 2
const LINUS = 1
const ROTHON = 13
const MIRKWOOD = "Mirkwood"
## Advice is for those who have not come far yet.
const MOST_LEVEL = 18
const BOX = Vector2(420, 96)
## Steps of the clearing in turn, and what one has to do before the next: nothing, or how often what.
const COURSE = [
	[0], [1], [2], [3], [4],
	[5, "move", 1], [33, "dash", 1], [6, "attack", 3], [7, "jump", 1], [8, "skill", 1],
	[9], [10, "beat", 1], [11],
]

var hud: Control
var game: DfoGame
var box := Panel.new()
var face := TextureRect.new()
var title := Art.label("", Vector2(94, 7), Art.GOLD)
var words := Art.label("", Vector2(94, 26))
var keys := Control.new()
var arrow := Control.new()
var leave := Art.button("Skip the tutorial", Vector2.ZERO, 110)
## Lessons waiting: number, and what has to be done.
var queue: Array[Array] = []
var lines := []
var line := 0
## Seconds until the next words come by themselves.
var left := 0.0
var needed := ""
var times := 0
var clock := 0.0
var rooms := 0
var begun := false
## Whether one's things have changed since the last look at them.
var fresh := false
var taught := {}
var tip := Panel.new()
var tip_words := Art.label("", Vector2(8, 5))
var tip_left := 0.0


## A new character of this name knows nothing.
static func forget(who: String) -> void:
	var file := ConfigFile.new()
	if file.load(FILE) == OK and file.has_section(who):
		file.erase_section(who)
		file.save(FILE)


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = MOUSE_FILTER_IGNORE
	z_index = 55
	box.size = BOX
	box.add_theme_stylebox_override("panel", Art.flat(Color(0.03, 0.04, 0.07, 0.86), Color(0.55, 0.45, 0.28)))
	box.gui_input.connect(func(event: InputEvent):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			box.accept_event()
			if not needed:
				go_on())
	face.position = Vector2(6, 6)
	face.size = Vector2(80, 84)
	face.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	face.mouse_filter = MOUSE_FILTER_IGNORE
	box.add_child(face)
	box.add_child(title)
	words.size = Vector2(BOX.x - 102, 66)
	words.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	box.add_child(words)
	add_child(box)
	keys.mouse_filter = MOUSE_FILTER_IGNORE
	keys.draw.connect(draw_keys)
	add_child(keys)
	arrow.mouse_filter = MOUSE_FILTER_IGNORE
	arrow.draw.connect(draw_arrow)
	add_child(arrow)
	leave.pressed.connect(func(): game.leave_dungeon())
	add_child(leave)
	tip.add_theme_stylebox_override("panel", Art.flat(Color(0, 0, 0, 0.7), Color(0.55, 0.45, 0.28)))
	tip.mouse_filter = MOUSE_FILTER_IGNORE
	tip.add_child(tip_words)
	add_child(tip)
	for node: Control in [box, keys, arrow, leave, tip]:
		node.hide()
	game.doors_opened.connect(doors)
	game.cleared.connect(func(_ending: Dictionary):
		if MIRKWOOD in String(game.dungeon(hud.place.get("dungeon", -1)).get("name", "")):
			advise(25))


## The bot has its own things to do.
func wanted() -> bool:
	return not hud.main.bot or hud.main.options.has("tutorial")


func who() -> String:
	return game.own_name()


func knows(step: int) -> bool:
	if not who():
		return true
	if not taught.has(who()):
		var file := ConfigFile.new()
		file.load(FILE)
		taught[who()] = file.get_value(who(), "steps", [])
	return step in taught[who()]


func learn(step: int) -> void:
	if knows(step):
		return
	taught[who()].append(step)
	var file := ConfigFile.new()
	file.load(FILE)
	file.set_value(who(), "steps", taught[who()])
	file.save(FILE)


func in_clearing() -> bool:
	return hud.place.get("dungeon", -1) == CLEARING


## Whoever has just been made begins with the story of their class.
func seen(sheet: Dictionary) -> void:
	if not wanted() or not who() or not hud.place.has("town"):
		return
	if sheet.level == 1 and sheet.exp == 0 and not begun and not knows(0):
		begun = true
		learn(0)
		begin(sheet.job)
	if sheet.level > MOST_LEVEL:
		return
	if sheet.weak > 0:
		advise(23)
	if sheet.fatigue.x == 0:
		advise(24)
	for item: Dictionary in sheet.bag:
		if String(game.item(item.index).get("kind", "")) == "recipe":
			advise(27)


## The comic, and then the clearing. From the menu one can come here again at any time.
func begin(job: int) -> void:
	var comic := Comic.new()
	comic.name = "Comic"
	comic.job = job
	comic.finished.connect(func(): game.tutorial())
	hud.add_child(comic)


func placed(info: Dictionary) -> void:
	stop()
	if not wanted():
		return
	leave.visible = in_clearing()
	arrow.queue_redraw()
	if in_clearing():
		rooms = 0
		for step in COURSE:
			queue.append(step)
		left = 1.6
		return
	if info.has("dungeon"):
		var one := game.dungeon_tip(randi() & 0xffff) if rooms == 0 else {}
		if one:
			tip_words.text = one.text
			tip.size = tip_words.get_minimum_size() + Vector2(16, 10)
			tip.position = Vector2(roundf((640 - tip.size.x) / 2), 66)
			tip_left = one.ms / 1000.0 + 1.5
	else:
		if rooms and knows(14):
			advise(16)
		rooms = 0
		if knows(11) and game.people().any(func(p: Dictionary) -> bool: return p.index == SERIA):
			var hers := game.quests_with(SERIA)
			if hers.offered or hers.ready:
				advise(12)


func stop() -> void:
	queue.clear()
	lines = []
	needed = ""
	tip_left = 0.0
	for node: Control in [box, keys, arrow, leave, tip]:
		node.hide()


## A piece of advice, once in a character's life.
func advise(step: int) -> void:
	if not wanted() or knows(step) or in_clearing() or game.sheet().get("level", 99) > MOST_LEVEL:
		return
	learn(step)
	queue.append([step])


func doors() -> void:
	did("beat")
	if in_clearing() or not hud.place.has("dungeon"):
		return
	rooms += 1
	if rooms <= 2:
		advise(13 + rooms)


## Something a lesson may have been waiting for.
func did(what: String) -> void:
	if not needed or what != needed:
		return
	times -= 1
	if times <= 0:
		needed = ""
		left = 0.7


func go_on() -> void:
	line += 1
	if line < lines.size():
		return say()
	lines = []
	box.hide()
	keys.hide()
	if queue.is_empty():
		if in_clearing():
			game.leave_dungeon()
		return
	var next: Array = queue.pop_front()
	var lesson := game.lesson(next[0])
	if lesson.is_empty():
		return
	if next[0] == 10:
		game.wake()
	learn(next[0])
	title.text = lesson.title
	needed = next[1] if next.size() > 1 else ""
	times = next[2] if next.size() > 2 else 0
	box.position = Vector2((640 - BOX.x) / 2, 284 if lesson.low else 34)
	leave.position = Vector2(box.position.x + BOX.x - 110, box.position.y + BOX.y + 3)
	lines = lesson.lines
	line = 0
	say()
	box.show()
	keys.visible = needed in ["move", "dash", "attack", "jump", "skill"]
	keys.position = Vector2(268, box.position.y + BOX.y + 8)


func say() -> void:
	var now: Dictionary = lines[line]
	words.text = "%s: %s" % [now.name, now.text] if now.name else now.text
	left = 2.2 + String(now.text).length() * 0.045
	face.visible = not now.portrait.is_empty()
	if face.visible:
		var whole := Art.tex(now.portrait[0], now.portrait[1])
		var cut := AtlasTexture.new()
		cut.atlas = whole
		cut.region = Rect2(maxf(whole.get_width() / 2.0 - 60, 0), 0, 120, 126)
		face.texture = cut
	words.position.x = 94 if face.visible else 10
	title.position.x = words.position.x
	words.size.x = BOX.x - words.position.x - 8
	box.size.y = maxf(BOX.y, words.position.y + words.get_minimum_size().y + 8)


func _process(delta: float) -> void:
	clock += delta
	if fresh and who() and hud.place.has("town"):
		fresh = false
		seen(game.sheet())
	tip_left = maxf(tip_left - delta, 0.0)
	# After the picture that hides the change of place.
	tip.visible = tip_left > 0.0 and not hud.cover.visible
	if keys.visible:
		keys.queue_redraw()
	var way: bool = hud.place.has("town") and wanted() and knows(13) and not knows(14) and game.active_quests().size() > 0
	arrow.visible = way and not hud.busy()
	if arrow.visible:
		arrow.queue_redraw()
	if hud.place.has("town") and knows(12) and not knows(13) and game.active_quests().size() > 0:
		advise(13)
	if hud.place.has("dungeon") and not in_clearing() and game.drops().size() > 0:
		advise(32)
	if hud.talk.visible and hud.talk.npc == ROTHON:
		advise(26)
	if hud.skills.visible and hud.place.has("town"):
		advise(17)
	if hud.cover.visible or lines.is_empty() and queue.is_empty() and not in_clearing():
		return
	if needed == "move" and game.pace() > 0:
		did("move")
	elif needed == "dash" and game.pace() == 2:
		did("dash")
	if needed:
		# What is asked for in the fight must not hide it.
		if needed == "beat":
			left -= delta
			if left <= 0.0:
				box.hide()
		return
	left -= delta
	if left <= 0.0:
		go_on()


func _unhandled_key_input(event: InputEvent) -> void:
	if box.visible and not needed and event.pressed and not event.echo and event.physical_keycode in [KEY_ENTER, KEY_KP_ENTER] and not hud.busy():
		get_viewport().set_input_as_handled()
		go_on()


## The keys to press, of which the wanted ones shine now and then.
func draw_keys() -> void:
	var lit := fmod(clock, 0.8) < 0.4
	if needed in ["move", "dash"]:
		Art.put(keys, KEYS, 7, Vector2.ZERO)
		for i in 4:
			if needed == "move" or i in [1, 3]:
				var frame := (12 if lit else 8) + i
				Art.put(keys, KEYS, frame, Vector2.ZERO)
		return
	Art.put(keys, KEYS, 0, Vector2.ZERO)
	var which := ["skill", "attack", "jump"].find(needed)
	Art.put(keys, KEYS, (4 if lit else 1) + which, Vector2(4 + 33 * which, 4))


## Where the first dungeon is.
func draw_arrow() -> void:
	Art.put(arrow, ARROWS, 34, Vector2(404 + (6 if fmod(clock, 0.8) < 0.4 else 0), 120))
