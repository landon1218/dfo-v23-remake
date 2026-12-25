extends Control
## A fight between players: who meets whom, the numbers before it, the time left and how it ended.
## Pictures and the countdown are the original's; where they stand on the screen is ours.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Ink = preload("res://ui/ink.gd")
const VERSUS = "interface/pvp/pvp_versus.img"
const TIME = "interface/pvptimecount.img"
const RESULT = "interface/pvp_result.img"
const RANKS = "interface/pvp_ranksmall.img"
const MATCH = "interface/pvp_deathmatch.img"
const PVP = "interface/pvp.img"
const WATCHES = 200
const SIDES = [Color(1.0, 0.42, 0.35), Color(0.4, 0.75, 1.0), Color(0.62, 1.0, 0.35)]
const EIGHT = [Color(1.0, 0.4, 0.35), Color(1.0, 0.62, 0.25), Color(1.0, 0.92, 0.3), Color(0.6, 1.0, 0.3), Color(0.4, 0.62, 1.0), Color(0.85, 0.45, 1.0), Color.WHITE, Color(0.65, 0.65, 0.65)]
const TEAMS = ["Red", "Blue", "Green"]
const TEAM = 1
const DEATHMATCH = 3
const TEAM_DEATHMATCH = 4
## Numbers and "Fight!!" up to where it begins.
const COUNTDOWN = 3480
const LOW = 10

var hud: Control
var game: DfoGame
## When it is over, in ticks of the clock, and how long it takes.
var ends := 0
var begins := 0
var lasts := 0
var decided := false
var result: Control
## How it stands, as the server tells it, and when it did.
var state := {}
var told_at := 0
var mode := TEAM
var sides := {}
## Who is in it and how they do. Its tab takes it out of the way.
var board := Control.new()
var board_rows := Control.new()
var folded := false
var word := Art.field("", Vector2(120, 78), 400, Art.GOLD, HORIZONTAL_ALIGNMENT_CENTER)
## Stands over the line in the versus picture that is still Korean.
var note := ColorRect.new()


func _ready() -> void:
	mouse_filter = MOUSE_FILTER_IGNORE
	set_anchors_and_offsets_preset(PRESET_FULL_RECT)
	game.challenged.connect(asked)
	game.duel_over.connect(over)
	game.duel_goes.connect(goes)
	hide()
	board.position = Vector2(444, 86)
	board.size = Vector2(196, 192)
	board.mouse_filter = MOUSE_FILTER_IGNORE
	board.add_child(Art.pic(MATCH, 3))
	board.add_child(board_rows)
	var tab := Control.new()
	tab.size = Vector2(26, 32)
	tab.tooltip_text = "Show or hide this"
	tab.gui_input.connect(func(event: InputEvent):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			Art.click()
			folded = not folded
			board.position.x = 614.0 if folded else 444.0)
	board.add_child(tab)
	board.hide()
	add_child(board)
	add_child(word)
	note.color = Color8(12, 10, 16)
	note.position = Vector2(200, 426)
	note.size = Vector2(226, 17)
	note.mouse_filter = MOUSE_FILTER_IGNORE
	note.add_child(Art.field("Connecting you to your opponent...", Vector2(0, 1), 226, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))
	note.hide()
	hud.cover.add_child(note)
	hud.cover.visibility_changed.connect(func():
		if not hud.cover.visible:
			note.hide())


func asked(from: String) -> void:
	var ask: Panel = Ask.about(hud, func(_n): return "%s challenges you to a duel.\nDo you accept?" % from, func(_n): game.answer_challenge(from, true))
	ask.refuse = func(): game.answer_challenge(from, false)


## One came to a place, which may be an arena.
func placed(info: Dictionary) -> void:
	if result:
		result.queue_free()
		result = null
	visible = info.has("duel")
	word.text = ""
	board.hide()
	if not visible:
		hud.captions.sides = {}
		return
	decided = false
	state = {}
	mode = info.mode
	sides = info.duel
	colour_names()
	lasts = int(info.time)
	begins = Time.get_ticks_msec() + int(info.wait)
	ends = begins + lasts
	hud.cover_with(Art.tex(VERSUS, 0), (int(info.wait) - COUNTDOWN) / 1000.0 - 0.25)
	note.show()
	note.move_to_front()
	game.show_countdown(int(info.wait) - COUNTDOWN)


func alone() -> bool:
	return mode == 0 or mode == DEATHMATCH


func colour_of(side: int) -> Color:
	return EIGHT[side % 8] if alone() else SIDES[side % 3]


## Two who fight each other know who is who.
func colour_names() -> void:
	var all := {}
	if sides.values().filter(func(side): return side != WATCHES).size() > 2:
		for id in sides:
			all[int(id)] = colour_of(sides[id])
	hud.captions.sides = all


## Somebody fell, came back or stepped in.
func goes(now: Dictionary) -> void:
	state = now
	told_at = Time.get_ticks_msec()
	# Until it begins the clock stands still.
	if not decided and (now.left < lasts or told_at > begins):
		ends = told_at + int(now.left)
	board.visible = visible and (now.fighters.size() > 2 or now.goal > 0)
	Art.empty(board_rows)
	var all: Array = now.fighters.duplicate()
	if now.goal > 0:
		all.sort_custom(func(a, b): return a.felled > b.felled if a.felled != b.felled else a.fell < b.fell)
	elif not alone():
		all.sort_custom(func(a, b): return a.side < b.side if a.side != b.side else a.id < b.id)
	for i in mini(all.size(), 8):
		var one: Dictionary = all[i]
		var y := 12 + i * 19
		var chip := 100 + 2 * (int(one.side) % 8) if alone() else 8 + int(one.side) % 3
		board_rows.add_child(Art.sized(PVP, chip, Vector2(37, y), Vector2(14, 14)))
		var out: bool = one.how == "out"
		var colour := Art.DIM if out else (Art.GOLD if one.name == game.own_name() else Color.WHITE)
		board_rows.add_child(Art.field(one.name, Vector2(56, y), 84, colour))
		var how: String = "%d / %d" % [one.felled, one.fell] if now.goal > 0 else {"out": "out", "waits": "waits", "fights": "", "returns": ""}[one.how]
		board_rows.add_child(Art.field(how, Vector2(140, y), 50, colour, HORIZONTAL_ALIGNMENT_RIGHT))
	var last: String = "First to %d wins" % now.goal if now.goal > 0 else ["The last one standing wins", "The last side standing wins", "One of each side fights at a time"][clampi(mode, 0, 2)]
	board_rows.add_child(Art.field(last, Vector2(32, 170), 158, Art.DIM, HORIZONTAL_ALIGNMENT_CENTER))
	queue_redraw()


## What this fighter does right now, or nothing if one only watches.
func mine() -> Dictionary:
	for one: Dictionary in state.get("fighters", []):
		if one.name == game.own_name():
			return one
	return {}


func _process(_delta: float) -> void:
	if not visible:
		return
	queue_redraw()
	if decided or state.is_empty():
		return
	var me := mine()
	match me.get("how", "watches"):
		"watches":
			word.text = "You are watching"
		"waits":
			word.text = "Your turn comes next"
		"out":
			word.text = "You are out"
		"returns":
			var left := maxi(int(me.back) - (Time.get_ticks_msec() - told_at), 0)
			word.text = "You come back in %d" % ceili(left / 1000.0)
		_:
			word.text = ""


## How often each side, or oneself and the best of the others, has struck somebody down.
func tally() -> Array[int]:
	var ours := 0
	var theirs := 0
	var me := mine()
	var by := {}
	for one: Dictionary in state.fighters:
		by[one.side] = by.get(one.side, 0) + int(one.felled)
	var own: int = me.get("side", 0)
	for side in by:
		if side == own:
			ours = by[side]
		else:
			theirs = maxi(theirs, by[side])
	return [ours, theirs]


## Minutes and seconds, as the original writes them.
func _draw() -> void:
	if decided:
		return
	var left := clampi(ends - Time.get_ticks_msec(), 0, lasts)
	var seconds := ceili(left / 1000.0)
	# The last seconds blink.
	if seconds <= LOW and left / 250 % 2 == 0:
		return
	var signs: Array[int] = [seconds / 60, 10, seconds % 60 / 10, seconds % 60 % 10, 11]
	var wide := 0.0
	for sign: int in signs:
		wide += Art.tex(TIME, sign).get_width() + 1
	var x := roundf(320 - wide / 2)
	for sign: int in signs:
		var picture := Art.tex(TIME, sign)
		draw_texture(picture, Vector2(x, 26))
		x += picture.get_width() + 1
	if state.get("goal", 0) > 0:
		Art.put(self, MATCH, 0, Vector2(209, 60))
		var both := tally()
		var ink := Ink.over(self)
		var font := get_theme_default_font()
		var ours := font.get_string_size(str(both[0]), HORIZONTAL_ALIGNMENT_LEFT, -1, 13).x
		ink.write(str(both[0]), Vector2(297 - ours, 89), Color(0.45, 0.85, 1.0), 2, -1.0, 13)
		ink.write(str(both[1]), Vector2(343, 89), Color(1.0, 0.45, 0.35), 2, -1.0, 13)
	else:
		Ink.over(self)


func over(end: Dictionary) -> void:
	decided = true
	word.text = ""
	Ink.over(self)
	queue_redraw()
	if result:
		result.queue_free()
	result = Control.new()
	result.mouse_filter = MOUSE_FILTER_IGNORE
	result.position = Vector2(320, 150)
	add_child(result)
	if end.watched:
		var told := Art.label("Nobody has won." if end.draw else "%s has won!" % victor(end), Vector2(-200, -16), Art.GOLD, 22)
		told.size = Vector2(400, 32)
		told.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		result.add_child(told)
		return game.play_sound("WINDOW_SHOW")
	var verdict := Art.pic(RESULT, 106 if end.draw else 78 if end.won else 84)
	verdict.position = (-verdict.texture.get_size() / 2).round()
	verdict.pivot_offset = verdict.texture.get_size() / 2
	result.add_child(verdict)
	verdict.scale = Vector2(3, 3)
	verdict.modulate = Color.TRANSPARENT
	var tween := verdict.create_tween().set_parallel()
	tween.tween_property(verdict, "scale", Vector2.ONE, 0.2)
	tween.tween_property(verdict, "modulate", Color.WHITE, 0.2)

	var lines := Art.label("", Vector2(-160, 40), Art.GOLD)
	lines.size = Vector2(320, 34)
	lines.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	lines.text = "%s%s Duel Points     +%d Victory Points" % ["+" if end.points >= 0 else "-", Bag.commas(absi(end.points)), end.medals]
	result.add_child(lines)
	if end.rank != end.before:
		# Its sentence leaves room for the rank.
		var risen := Art.pic(RESULT, 43 if end.rank > end.before else 42)
		var size_of := risen.texture.get_size()
		risen.position = Vector2(roundf(-size_of.x / 2), 70)
		result.add_child(risen)
		var badge := Art.pic(RESULT, Art.large_rank(int(end.rank)))
		badge.position = risen.position + Vector2(size_of.x - 118 - 10, (size_of.y - badge.texture.get_height()) / 2).round()
		result.add_child(badge)
	game.play_sound("REWARD_OPEN2" if end.won else "WINDOW_SHOW")


## The side that won, or the only one on it.
func victor(end: Dictionary) -> String:
	if not alone() and state.get("fighters", []).size() > 2:
		return "The %s team" % TEAMS[clampi(end.side, 0, 2)]
	for one: Dictionary in state.get("fighters", []):
		if one.side == end.side:
			return one.name
	return "Somebody"
