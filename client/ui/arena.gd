extends Control
## Duel rooms, sparring partners and the tournament. The pictures and where things stand in the room and in the
## training menu are the original's, which had this at the right edge of its duelling channel. The list of rooms and
## how the tournament is drawn are ours.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Controls = preload("res://ui/controls.gd")
const Say = preload("res://ui/say.gd")
const PVP = "interface/pvp.img"
const LIST = "interface/pvp/newpvproomlist.img"
const TRAINING = "interface/pvp/pvp_practice.img"
const PARTNERS = "interface/pvp/pvp_practice_apc.img"
const BRACKET = "interface/pvp_tournament02.img"
const RANKS = "interface/pvp_ranksmall.img"
const FACES = "character/defaultfaces.img"
const ICONS = "interface/guild/usa_guildicon.img"
const SIZE = Vector2(274, 443)
const INK = Color8(58, 38, 18)
const RED_INK = Color8(150, 28, 12)
const WATCHES = 200
const SEATS = 8
const LOOK_AGAIN = 2.0
## The names on the pictures of the battlefields.
const FIELDS = {
	50036: "Tavern", 50019: "Mt. Thunderime", 50037: "Faceoff", 50038: "Swamp", 50039: "Poison Swamp", 50040: "Motopan",
}
## Off, at rest, under the mouse and down: Brawl, Team, Elimination, Deathmatch and Team Deathmatch.
const MODES = [[20, 21, 22, 23], [24, 25, 26, 27], [118, 119, 120, 121], [125, 126, 127, 128], [132, 129, 130, 131]]
const MODE_WORDS = [
	"Brawl: everyone for themselves. Whoever stands last wins.", "Team: up to three sides fight each other.",
	"Elimination: two sides, one fighter of each at a time. The next steps in for whoever falls.",
	"Deathmatch: everyone for themselves, and the fallen come back. Whoever strikes down the most wins.",
	"Team Deathmatch: two sides, and the fallen come back.",
]
## The colours of the sides: red, blue and green, and the eight of a brawl.
const SIDES = [8, 9, 10]
const EIGHT = 100
const EYE = 11
const RANDOM_LARGE = 94
const RANDOM_SMALL = 88

var hud: Control
var game: DfoGame
## "list", "training", "cup" or "room".
var view := "list"
var room := {}
var rooms: Array[Dictionary] = []
var cup := {}
var body := Control.new()
## Something that opens beside it: battlefields, whom to invite, or a new room.
var beside: Control
var beside_kind := ""
var chosen := 0
var page := 0
## Which of the ways to fight stand in the three places for them.
var modes_from := 0
var again := 0.0
var players: Array = []
var trainer := 0
var fights_back := true
var training_map := 0
## One who trains needs no room afterwards.
var trains := false
var speech := Art.input(Vector2(10, 421), 176, "Say something in this room", 120)


func _ready() -> void:
	position = Vector2(366, 37)
	size = SIZE
	mouse_filter = MOUSE_FILTER_STOP
	var back := ColorRect.new()
	back.color = Color8(17, 30, 48)
	back.position = Vector2(3, 0)
	back.size = SIZE - back.position
	back.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(back)
	add_child(body)
	speech.hide()
	speech.text_submitted.connect(func(text: String):
		if text.strip_edges():
			game.say_in_room(text)
		speech.clear()
		speech.release_focus())
	add_child(speech)
	game.arenas.connect(func(list: Array[Dictionary], how: Dictionary):
		var same: bool = rooms == list and view == "list"
		rooms = list
		cup = how
		if visible and view in ["list", "cup"] and not same:
			fill())
	game.refused.connect(func(_why):
		if trains and not room.get("fighting", false):
			game.leave_room())
	game.room_changed.connect(changed)
	game.room_said.connect(func(from, text): hud.chat.add("[Room] %s: %s" % [from, text], Color(1.0, 0.72, 0.45)))
	game.room_invite.connect(asked)
	game.online_players.connect(func(info: Dictionary):
		players = info.players
		if beside_kind == "invite":
			show_beside("invite"))
	visibility_changed.connect(func():
		if not visible:
			close_beside()
			speech.release_focus())


func asked(from: String, id: int, title: String) -> void:
	if Controls.reject_invites:
		return
	Ask.about(hud, func(_n): return "%s invites you to the duel room\n\"%s\".\nWill you go in?" % [from, title], func(_n):
		game.join_room(id, "")
		open("room"))


func toggle() -> void:
	if visible:
		hide()
	else:
		open()


func open(to := "") -> void:
	if hud.place.has("dungeon") or hud.place.has("duel"):
		return hud.chat.add("You can only do that in town.", Art.BAD)
	view = to if to else ("room" if room and not trains else view)
	if view == "room" and not room:
		view = "list"
	show()
	move_to_front()
	game.look_at_arenas()
	game.play_sound("WINDOW_SHOW")
	fill()


func turn(to: String) -> void:
	view = to
	page = 0
	close_beside()
	game.look_at_arenas()
	fill()


func changed(now: Dictionary) -> void:
	var before := room
	room = now
	if room.is_empty():
		trains = false
		if view == "room":
			view = "list"
			close_beside()
	elif before.is_empty():
		if not trains:
			view = "room"
			close_beside()
		modes_from = 2 if room.mode > 2 else 0
	elif before.fighting and not room.fighting and trains:
		return game.leave_room()
	elif before.mode != room.mode:
		modes_from = 2 if room.mode > 2 else 0
	if visible:
		fill()
		if beside_kind in ["map", "invite"]:
			show_beside(beside_kind)


## One came to another place. After a duel one is back where one was before it.
func placed(info: Dictionary, before: Dictionary) -> void:
	if not info.has("town"):
		hide()
	elif before.has("duel") and (cup.get("mine", false) or room or view == "training"):
		open("cup" if cup.get("mine", false) else ("training" if view == "training" else "room"))


func _process(delta: float) -> void:
	if not visible:
		return
	again += delta
	if again > LOOK_AGAIN and view in ["list", "cup"]:
		again = 0
		game.look_at_arenas()


func master() -> bool:
	return room.size() > 0 and room.you == 0


# ---- what it looks like ----

func fill() -> void:
	if not visible:
		return
	Art.empty(body)
	speech.visible = view == "room"
	match view:
		"room":
			show_room()
		"training":
			show_training()
		"cup":
			show_cup()
		_:
			show_list()


## Dark words on parchment have no shadow.
static func ink(text: String, at: Vector2, wide: float, colour := INK, side := HORIZONTAL_ALIGNMENT_LEFT) -> Label:
	var node := Art.field(text, at, wide, colour, side)
	node.add_theme_color_override("font_shadow_color", Color.TRANSPARENT)
	return node


## The frame of the lists: a title, room for rows, and four places for buttons.
func frame(title: String) -> void:
	body.add_child(Art.pic(LIST, 0))
	for i in 23:
		body.add_child(Art.pic(LIST, 1, Vector2(0, 38 + i * 15)))
	body.add_child(Art.pic(LIST, 2, Vector2(0, 381)))
	body.add_child(Art.field(title, Vector2(26, 13), 222, Art.GOLD, HORIZONTAL_ALIGNMENT_CENTER))


## Four buttons at the bottom: words, whether they can be pressed, and what they do.
func buttons(all: Array) -> void:
	for i in all.size():
		var at := Vector2(78 + i % 2 * 57, 387 + i / 2 * 25)
		var button := Art.button(all[i][0], at, 56)
		button.disabled = not all[i][1]
		button.pressed.connect(all[i][2])
		body.add_child(button)
	closer(Vector2(15, 398), "Close", hide)


func closer(at: Vector2, hint: String, act: Callable) -> void:
	var close := Art.picture_button(PVP, [1, 2, 3], at)
	close.tooltip_text = hint
	close.pressed.connect(act)
	body.add_child(close)


func show_list() -> void:
	frame("Duel Rooms")
	var rows := Art.column(3)
	body.add_child(Art.scroller(Vector2(8, 42), Vector2(262, 296), rows))
	for one in rooms:
		rows.add_child(row(one))
	if rooms.is_empty():
		var words := Art.label("There is no duel room yet.\n\nCreate one and invite others,\nor train with a sparring partner.", Vector2(20, 150), Color(0.8, 0.8, 0.8))
		words.size = Vector2(238, 70)
		words.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		body.add_child(words)
	var sheet := game.sheet()
	body.add_child(Art.well(Vector2(8, 341), Vector2(262, 38)))
	body.add_child(Art.pic(RANKS, Art.small_rank(sheet.rank), Vector2(15, 345)))
	body.add_child(Art.field("%d Won  %d Lost" % [sheet.duels_won, sheet.duels_lost], Vector2(52, 345), 120))
	body.add_child(Art.field("%s Victory Points" % Bag.commas(sheet.medals), Vector2(140, 345), 124, Art.GOLD, HORIZONTAL_ALIGNMENT_RIGHT))
	var next := maxi(sheet.duel_to - sheet.duel_from, 0)
	body.add_child(Art.field("%s / %s Duel Points to the next rank" % [Bag.commas(sheet.duel_points - sheet.duel_from), Bag.commas(next)] if next else "The highest rank", Vector2(14, 361), 250, Art.DIM))
	var there := rooms.filter(func(one): return one.id == chosen)
	buttons([
		["Create", true, func(): show_beside("new")],
		["Join", not there.is_empty(), func(): join(there[0])],
		["Training", true, func(): turn("training")],
		["Tourney", true, func(): turn("cup")],
	])


func row(one: Dictionary) -> Control:
	var node := Art.entry(Vector2(252, 38), one.id == chosen, func():
		chosen = one.id
		fill.call_deferred(), func(): join(one))
	var view_of := picture_of(one.map, one.mode, "small")
	var cut := AtlasTexture.new()
	cut.atlas = Art.tex(PVP, view_of)
	cut.region = Rect2(0, 0, 106, 30)
	var place := TextureRect.new()
	place.texture = cut
	place.position = Vector2(4, 4)
	place.mouse_filter = MOUSE_FILTER_IGNORE
	node.add_child(place)
	node.add_child(Art.field(one.name, Vector2(114, 4), 134, Art.BAD if one.war else Color.WHITE))
	node.add_child(Art.pic(PVP, MODES[one.mode][1], Vector2(114, 19)))
	node.add_child(Art.field("%d / %d" % [one.seats, SEATS], Vector2(168, 20), 34, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))
	node.add_child(Art.field("Fighting" if one.fighting else ("Locked" if one.locked else "Open"), Vector2(204, 20), 44, Art.BAD if one.fighting else Art.DIM, HORIZONTAL_ALIGNMENT_RIGHT))
	node.tooltip_text = "%s\nRoom Master: %s" % [one.name, one.master]
	if one.war:
		node.tooltip_text += "\nGuild War: %s vs %s" % [one.war[0].guild, one.war[1].guild]
	return node


func join(one: Dictionary) -> void:
	if one.locked:
		Say.about(hud, "Password", func(word): game.join_room(one.id, word), 12)
	else:
		game.join_room(one.id, "")


## The picture of a battlefield. Without one it is left to chance.
func picture_of(map: int, mode: int, which: String) -> int:
	for one: Dictionary in game.battlefields(mode):
		if one.map == map:
			return one[which]
	return RANDOM_LARGE if which == "large" else RANDOM_SMALL


func show_room() -> void:
	body.add_child(Art.pic(PVP, picture_of(room.map, room.mode, "large"), Vector2(19, 57)))
	body.add_child(Art.pic(PVP, 0))
	var is_master := master()
	body.add_child(ink(room.name, Vector2(44, 26), 186, INK, HORIZONTAL_ALIGNMENT_CENTER))
	if room.war:
		for i in 2:
			body.add_child(Art.pic(ICONS, room.war[i].mark, Vector2(24 + i * 200, 78)))
		body.add_child(Art.field("%s  vs  %s" % [room.war[0].guild, room.war[1].guild], Vector2(30, 106), 214, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))
	elif is_master and not room.fighting:
		var change := Art.picture_button(PVP, [68, 69, 69, 70], Vector2(162, 100))
		change.pressed.connect(func(): show_beside("" if beside_kind == "map" else "map"))
		body.add_child(change)
	for i in room.seats.size():
		show_seat(i, room.seats[i])
	var invite := Art.picture_button(PVP, [46, 47, 48], Vector2(113, 321))
	invite.disabled = room.seats.size() >= SEATS or room.fighting
	invite.pressed.connect(func():
		game.list_players()
		show_beside("" if beside_kind == "invite" else "invite"))
	body.add_child(invite)
	show_modes(is_master)
	show_start(is_master)
	closer(Vector2(15, 389), "Leave the room", game.leave_room)


## Who it is, on which side, and whether they are ready.
func show_seat(which: int, seat: Dictionary) -> void:
	var y := 141.0 + which * 22
	var own: bool = which == room.you
	var is_partner: bool = seat.partner >= 0
	var face := [PARTNERS, seat.partner] if is_partner else [FACES, seat.job]
	body.add_child(Art.sized(face[0], face[1], Vector2(17, y), Vector2(16, 16)))
	body.add_child(ink(seat.name, Vector2(37, y + 1), 98, RED_INK if own else INK))
	if is_partner:
		body.add_child(ink("Lv.%d" % seat.level, Vector2(136, y + 1), 34, INK, HORIZONTAL_ALIGNMENT_RIGHT))
	else:
		body.add_child(Art.pic(RANKS, Art.small_rank(seat.rank), Vector2(138, y + 1)))
	var chip: int = EYE if seat.side == WATCHES else (EIGHT + 2 * which if room.alone else SIDES[mini(seat.side, 2)])
	body.add_child(Art.pic(PVP, chip, Vector2(175, y + 2)))
	var may: bool = not room.fighting and (own or (master() and (not room.war or is_partner)))
	if may:
		var arrow := Art.picture_button(PVP, [4, 5, 6], Vector2(198, y + 1))
		arrow.tooltip_text = "Choose a side"
		arrow.pressed.connect(func(): choose_side(which, seat))
		body.add_child(arrow)
	if which == 0:
		body.add_child(Art.pic(PVP, 38, Vector2(213, y - 1)))
	elif seat.side != WATCHES and not is_partner:
		body.add_child(Art.pic(PVP, 16 if seat.ready else 18, Vector2(214, y + 1)))
	if which > 0 and master() and not room.fighting:
		var out := Art.picture_button(PVP, [122, 122, 122], Vector2(256, y + 3))
		out.tooltip_text = "Send %s away" % seat.name
		out.pressed.connect(func(): game.dismiss(which))
		body.add_child(out)
	var hint := Control.new()
	hint.position = Vector2(16, y)
	hint.size = Vector2(154, 17)
	hint.tooltip_text = "Lv.%d %s\n%s%s" % [seat.level, seat.name, game.job_name(seat.job, seat.grow_type), "\nSparring Partner" if is_partner else ""]
	body.add_child(hint)


## The sides one can take, as a small list below the arrow.
func choose_side(which: int, seat: Dictionary) -> void:
	var choices := []
	if room.alone or room.war:
		choices.append([mini(seat.side, 7) if seat.side != WATCHES else 0, EIGHT + 2 * which if room.alone else 12])
	else:
		for side in room.sides:
			choices.append([side, SIDES[side]])
	if seat.partner < 0:
		choices.append([WATCHES, EYE])
	var list := PanelContainer.new()
	list.add_theme_stylebox_override("panel", Art.flat(Color(0.05, 0.04, 0.03, 0.97), INK))
	list.position = Vector2(170, 158 + which * 22)
	var rows := Art.column(2)
	list.add_child(rows)
	for choice: Array in choices:
		var button := Art.picture_button(PVP, [choice[1], choice[1], choice[1]])
		button.tooltip_text = "Watch" if choice[0] == WATCHES else "Fight"
		button.pressed.connect(func(): game.take_side(which, choice[0]))
		rows.add_child(button)
	var old := body.get_node_or_null("Sides")
	if old:
		body.remove_child(old)
		old.queue_free()
		if old.get_meta("of") == which:
			return
	list.name = "Sides"
	list.set_meta("of", which)
	body.add_child(list)


## Three of the five ways to fight at a time, as many as there are places.
func show_modes(is_master: bool) -> void:
	for i in 3:
		var mode := modes_from + i
		var frames: Array = MODES[mode]
		var now: bool = room.mode == mode
		var button := Art.picture_button(PVP, [frames[2] if now else frames[0], frames[2], frames[3], frames[2] if now else frames[0]], Vector2(58 + i * 54, 364))
		button.disabled = not is_master or room.fighting
		button.tooltip_text = MODE_WORDS[mode]
		button.pressed.connect(func(): game.set_room_mode(mode))
		body.add_child(button)
	for way in [[0, [62, 63, 64], 42], [2, [65, 66, 67], 218]]:
		var arrow := Art.picture_button(PVP, way[1], Vector2(way[2], 366))
		arrow.visible = modes_from != way[0]
		arrow.pressed.connect(func():
			modes_from = way[0]
			fill())
		body.add_child(arrow)


func everyone_ready() -> bool:
	return room.seats.all(func(s): return s.ready or s.side == WATCHES)


func show_start(is_master: bool) -> void:
	var mine: Dictionary = room.seats[room.you]
	var button: TextureButton
	if is_master:
		button = Art.picture_button(PVP, [35, 36, 37, 28], Vector2(76, 387))
		button.disabled = not everyone_ready() or room.fighting or room.seats.size() < 2
		button.tooltip_text = "Begin the duel" if not button.disabled else "Everyone has to be ready"
		button.pressed.connect(game.start_room)
	else:
		button = Art.picture_button(PVP, [28, 29, 30, 28] if mine.ready else [32, 33, 34, 28], Vector2(76, 387))
		button.disabled = room.fighting or mine.side == WATCHES
		button.tooltip_text = "Not ready after all" if mine.ready else "Ready to fight"
		button.pressed.connect(func(): game.set_ready(not mine.ready))
	body.add_child(button)


# ---- beside the room ----

func close_beside() -> void:
	if beside:
		beside.queue_free()
		beside = null
	beside_kind = ""


func show_beside(what: String) -> void:
	var again_there := beside_kind == what
	close_beside()
	if not what:
		return
	if not again_there:
		page = 0
	beside_kind = what
	match what:
		"map":
			show_battlefields()
		"invite":
			show_invite()
		"new":
			show_new()
	beside.mouse_filter = MOUSE_FILTER_STOP
	add_child(beside)


## Four pictures at a time.
func show_battlefields() -> void:
	beside = Art.pic(PVP, 72, Vector2(-246, 57))
	var training := view == "training"
	var mode: int = 1 if training else room.mode
	var now: int = training_map if training else room.map
	var all := [{"map": 0, "small": RANDOM_SMALL, "least": 2, "most": SEATS}]
	all.append_array(game.battlefields(mode))
	if training:
		all = all.filter(func(one): return one.least <= 2)
	var last := (all.size() - 1) / 4
	page = clampi(page, 0, last)
	for i in mini(4, all.size() - page * 4):
		var one: Dictionary = all[page * 4 + i]
		var at := Vector2(6 + i % 2 * 118, 20 + i / 2 * 78)
		var cell := Art.picture_button(PVP, [73 if one.map != now else 74, 74, 74], at)
		cell.tooltip_text = "Wherever it may be" if one.map == 0 else "For %d to %d fighters" % [one.least, one.most]
		cell.add_child(Art.pic(PVP, one.small, Vector2(3, 4)))
		cell.pressed.connect(func():
			if training:
				training_map = one.map
				fill()
				show_beside.call_deferred("map")
			else:
				game.set_room_map(one.map))
		beside.add_child(cell)
	for way in [[-1, [62, 63, 64], 91], [1, [65, 66, 67], 137]]:
		var arrow := Art.picture_button(PVP, way[1], Vector2(way[2], 180))
		arrow.disabled = last == 0
		arrow.pressed.connect(func():
			page = posmod(page + way[0], last + 1)
			show_beside("map"))
		beside.add_child(arrow)
	var done := Art.picture_button(PVP, [49, 50, 51], Vector2(179, 186))
	done.pressed.connect(close_beside)
	beside.add_child(done)


## Who is in the game, and the sparring partners.
func show_invite() -> void:
	beside = Art.pic(PVP, 81, Vector2(-263, 57))
	# Its picture is made for ten lines and a bar beside them.
	beside.add_child(Art.boxed(Art.flat(Color8(16, 17, 22)), Vector2(4, 30), Vector2(252, 178)))
	var rows := Art.column(1)
	beside.add_child(Art.scroller(Vector2(6, 30), Vector2(250, 78 if master() and not room.war else 160), rows))
	var others := players.filter(func(one): return one.name != game.own_name())
	for one: Dictionary in others:
		var line := Control.new()
		line.custom_minimum_size = Vector2(238, 19)
		line.add_child(Art.field("Lv.%d" % one.level, Vector2(2, 2), 34, Art.DIM))
		line.add_child(Art.field(one.name, Vector2(38, 2), 92))
		line.add_child(Art.field("in a dungeon" if one.in_dungeon else one.place, Vector2(130, 2), 68, Art.DIM))
		var ask := Art.picture_button(PVP, [141, 140, 142, 143], Vector2(202, 0))
		ask.pressed.connect(func():
			game.invite_to_room(one.name)
			ask.disabled = true)
		line.add_child(ask)
		rows.add_child(line)
	if others.is_empty():
		rows.add_child(Art.field("Nobody else is in the game right now.", Vector2.ZERO, 238, Art.DIM, HORIZONTAL_ALIGNMENT_CENTER))
	if master() and not room.war:
		beside.add_child(Art.field("Sparring Partners", Vector2(6, 112), 248, Art.GOLD, HORIZONTAL_ALIGNMENT_CENTER))
		var all := game.sparring_partners()
		for i in all.size():
			var button := partner_button(all[i], Vector2(8 + i * 31, 130), 30)
			button.pressed.connect(func(): game.take_partner(i, 255))
			beside.add_child(button)
		beside.add_child(Art.checkbox(Vector2(8, 168), room.spar, func(on): game.set_sparring(on)))
		beside.add_child(Art.label("They fight back", Vector2(28, 168)))
	var done := Art.picture_button(PVP, [52, 53, 54], Vector2(102, 218))
	done.pressed.connect(close_beside)
	beside.add_child(done)


static func partner_button(one: Dictionary, at: Vector2, wide: float) -> TextureButton:
	var button := Art.picture_button(PARTNERS, [one.picture, one.picture, one.picture], at)
	button.ignore_texture_size = true
	button.stretch_mode = TextureButton.STRETCH_SCALE
	button.ready.connect(func(): button.size = Vector2(wide, wide))
	button.tooltip_text = "Lv.%d %s\n%s" % [one.level, one.name, game_of().job_name(one.job, one.grow_type)]
	return button


static func game_of() -> DfoGame:
	return Art.game


## What a new room is called, how one fights in it, and who may come in.
func show_new() -> void:
	beside = Panel.new()
	Art.furnish(beside as Panel, "Create a Duel Room", Vector2(-272, 150), Vector2(262, 158))
	(beside.find_child("Close", true, false) as BaseButton).pressed.connect(close_beside)
	var name_box := Art.input(Vector2(72, 26), 178, "%s's Room" % game.own_name(), 24)
	var word_box := Art.input(Vector2(72, 50), 178, "Anybody can come in", 12)
	beside.add_child(Art.label("Name", Vector2(12, 28), Color(0.8, 0.8, 0.8)))
	beside.add_child(Art.label("Password", Vector2(12, 52), Color(0.8, 0.8, 0.8)))
	beside.add_child(name_box)
	beside.add_child(word_box)
	var chips: Array[TextureButton] = []
	var mode := [1]
	var light := func():
		for i in chips.size():
			chips[i].texture_normal = Art.tex(PVP, MODES[i][2 if i == mode[0] else 0])
	for i in MODES.size():
		var chip := Art.picture_button(PVP, [MODES[i][0], MODES[i][2], MODES[i][3]], Vector2(12 + i % 3 * 80 + (40 if i > 2 else 0), 78 + i / 3 * 22))
		chip.tooltip_text = MODE_WORDS[i]
		chip.pressed.connect(func():
			mode[0] = i
			light.call())
		chips.append(chip)
		beside.add_child(chip)
	light.call()
	var go := func(_text := ""):
		game.open_room(name_box.text, mode[0], word_box.text)
		close_beside()
	name_box.text_submitted.connect(go)
	word_box.text_submitted.connect(go)
	var button := Art.button("Create", Vector2(96, 126), 70)
	button.pressed.connect(go)
	beside.add_child(button)


# ---- training ----

func show_training() -> void:
	body.add_child(Art.pic(PVP, picture_of(training_map, 1, "large"), Vector2(19, 57)))
	var all := game.sparring_partners()
	for i in mini(8, all.size()):
		var at := Vector2(20 + i % 4 * 60, 166 + i / 4 * 60)
		var button := partner_button(all[i], at, 54)
		button.pressed.connect(func():
			trainer = i
			fill.call_deferred())
		body.add_child(button)
	body.add_child(Art.pic(TRAINING, 0))
	if trainer < all.size():
		body.add_child(Art.pic(TRAINING, 15, Vector2(20 + trainer % 4 * 60, 166 + trainer / 4 * 60)))
	var change := Art.picture_button(PVP, [68, 69, 69, 70], Vector2(162, 100))
	change.pressed.connect(func(): show_beside("" if beside_kind == "map" else "map"))
	body.add_child(change)
	for way in [[false, 24.0], [true, 158.0]]:
		if fights_back == way[0]:
			body.add_child(Art.pic(TRAINING, 1, Vector2(way[1] + 4, 315)))
		var spot := Control.new()
		spot.position = Vector2(way[1], 310)
		spot.size = Vector2(88, 22)
		spot.gui_input.connect(func(event):
			if event is InputEventMouseButton and event.pressed:
				Art.click()
				fights_back = way[0]
				fill.call_deferred())
		body.add_child(spot)
	var begin := Art.picture_button(TRAINING, [2, 3, 4, 9], Vector2(50, 357))
	begin.disabled = not room.is_empty() and not trains
	begin.tooltip_text = "Leave your duel room first" if begin.disabled else ""
	begin.pressed.connect(train)
	body.add_child(begin)
	var end := Art.picture_button(TRAINING, [5, 6, 7], Vector2(143, 357))
	end.pressed.connect(func(): turn("list"))
	body.add_child(end)


## A room that nobody else can come into, one sparring partner, and off it goes.
func train() -> void:
	trains = true
	game.open_room("Training", 1, str(randi()))
	game.take_partner(trainer, 1)
	game.set_sparring(fights_back)
	game.set_room_map(training_map)
	game.start_room()


# ---- the tournament ----

func show_cup() -> void:
	frame("Tournament")
	var entrants: Array = cup.get("entrants", [])
	var rounds: Array = cup.get("rounds", [])
	if rounds.is_empty():
		show_entrants(entrants)
	else:
		show_bracket(entrants, rounds)
	var over: bool = not rounds.is_empty() and not cup.going
	var words := "Four or eight take part, sparring partners among them. Whoever entered first begins it."
	if cup.get("going", false):
		words = "The next round begins in %d seconds. Stay in town." % ceili(cup.next / 1000.0) if cup.next > 0 else "This round is being fought."
	elif over:
		words = "%s has won the tournament!" % entrants[rounds.back()[0]].name
	body.add_child(Art.well(Vector2(8, 341), Vector2(262, 38)))
	var told := Art.label(words, Vector2(14, 343), Art.GOLD if over else Color(0.8, 0.8, 0.8))
	told.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	told.ready.connect(func(): told.size = Vector2(250, 34))
	told.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	body.add_child(told)
	var mine: bool = cup.get("mine", false)
	var before: bool = rounds.is_empty()
	buttons([
		["Withdraw" if mine and before else "Enter", before and (mine or entrants.size() < 8) or over, func(): game.enter_cup(over or not mine)],
		["Begin", before and cup.get("master", false), game.start_cup],
		["Rooms", true, func(): turn("list")],
		["Training", true, func(): turn("training")],
	])


func show_entrants(entrants: Array) -> void:
	for i in SEATS:
		var at := Vector2(20 + i % 2 * 122, 60 + i / 2 * 58)
		var node := plate(entrants[i] if i < entrants.size() else {}, i % 2, false)
		node.position = at
		body.add_child(node)
	body.add_child(Art.field("%d of 8 have entered" % entrants.size(), Vector2(8, 300), 262, Color(0.8, 0.8, 0.8), HORIZONTAL_ALIGNMENT_CENTER))


## Each round is a column. The lines go from two fighters to the place of the one who came through.
func show_bracket(entrants: Array, rounds: Array) -> void:
	var first: int = rounds[0].size()
	var columns := 3
	var step := 288.0 / first
	var lines := Control.new()
	lines.mouse_filter = MOUSE_FILTER_IGNORE
	body.add_child(lines)
	var spot := func(column: int, i: int) -> Vector2:
		var gap: float = step * (1 << column)
		return Vector2(6 + column * 87, 44 + gap * (i + 0.5) - 11).round()
	lines.draw.connect(func():
		for column in range(1, columns):
			for i in first >> column:
				var to: Vector2 = spot.call(column, i) + Vector2(0, 11)
				for half in 2:
					var from: Vector2 = spot.call(column - 1, i * 2 + half) + Vector2(44, 11)
					lines.draw_line(from, Vector2(from.x, to.y), Color(0.75, 0.62, 0.3), 1)
					lines.draw_line(Vector2(from.x, to.y), to, Color(0.75, 0.62, 0.3), 1))
	for column in columns:
		for i in first >> column:
			var there: bool = column < rounds.size() and i < rounds[column].size()
			var which: int = rounds[column][i] if there else -1
			# Whoever did not come through this round is out.
			var out: bool = there and column + 1 < rounds.size() and not rounds[column + 1].has(which)
			var node := plate(entrants[which] if there else {}, i % 2, out)
			node.position = spot.call(column, i)
			body.add_child(node)


func plate(one: Dictionary, side: int, out: bool) -> Control:
	var node := Art.pic(BRACKET, 24 if side == 0 else 26)
	if one.is_empty():
		node.modulate = Color(0.5, 0.5, 0.5)
		return node
	var face := [PARTNERS, one.partner] if one.partner >= 0 else [FACES, one.job]
	node.add_child(Art.sized(face[0], face[1], Vector2(2, 3), Vector2(17, 16)))
	node.add_child(Art.field(one.name, Vector2(22, 4), 64, Art.GOLD if one.name == game.own_name() else Color.WHITE))
	node.mouse_filter = MOUSE_FILTER_PASS
	node.tooltip_text = "Lv.%d %s" % [one.level, one.name]
	if out:
		node.modulate = Color(0.55, 0.55, 0.55)
		node.add_child(Art.pic(BRACKET, 28, Vector2(-2, -1)))
	return node


func typing() -> bool:
	return speech.has_focus()


func _input(event: InputEvent) -> void:
	if visible and typing() and event is InputEventKey and event.pressed and event.physical_keycode == KEY_ESCAPE:
		speech.release_focus()
		get_viewport().set_input_as_handled()
