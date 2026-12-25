extends Panel
## One's guild: who is in it, what it has learned, and founding one. All pictures are those of the original's
## guild windows; how they are put together is ours.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Controls = preload("res://ui/controls.gd")
const Tabs = preload("res://ui/tabs.gd")
const PICTURE = "interface/guild/usa_guildcommunitywindow.img"
const ICONS = "interface/guild/usa_guildicon.img"
const MEDALS = "interface/guild_rank.img"
const MARKS = "interface/guild/guildmarkselectwindow.img"
const DISBAND = "interface/guild/usa_guildbuttonclose.img"
const CREATE = "interface/guild/usa_guildbuttoncreate.img"
## The original only speaks of recruits; the rest are ours.
const RANKS = ["Guild Master", "Vice Master", "Officer", "Veteran", "Member", "Recruit"]
const VICE = 1
const OFFICER = 2
const RECRUIT = 5
const WIDE = 262.0
const LEFT = 9.0
const ROWS = 8
const ROW = Vector2(244, 18)
## Three views of the members. Each column: what it sorts by, its picture at rest, under the mouse and when sorted
## by, how wide it is.
const VIEWS = [
	[["level", 1, 2, 4, 57], ["name", 5, 6, 8, 79], ["job", 9, 10, 12, 72], ["online", 13, 14, 16, 38]],
	[["name", 17, 18, 20, 90], ["rank", 21, 22, 23, 80], ["seen", 24, 25, 27, 75]],
	[["name", 17, 18, 20, 90], ["memo", 42, 43, 45, 154]],
]
const PER_PAGE = 40

var hud: Control
var game: DfoGame
var tab := 0
var view := 0
var sorted_by := "rank"
var page := 0
var chosen := ""
var only_online := false
var tabs: Control
var body := Control.new()
## Founding one, or choosing another mark.
var maker: Panel
var mark := 1
var mark_page := 0
var name_box: LineEdit


func _ready() -> void:
	Art.furnish(self, "Guild (%s)" % Controls.short_key("guild"), Vector2(188, 34), Vector2(WIDE, 352), Art.GUILD)
	tabs = Tabs.make(self, PackedStringArray(["Members", "Skills"]), Vector2(6, 16), WIDE - 12, turn, 84)
	add_child(body)
	game.guild_changed.connect(func():
		if maker and not game.guild().is_empty() and maker.get_meta("founds"):
			close_maker()
		fill())
	game.guild_invited.connect(asked)
	game.war_declared.connect(challenged)
	visibility_changed.connect(func():
		if not visible:
			close_maker())


func asked(from: String, guild: String) -> void:
	if Controls.reject_invites:
		return game.answer_guild(false)
	var ask: Panel = Ask.about(hud, func(_n): return "%s invites you to the guild\n\"%s\".\nWill you join?" % [from, guild], func(_n): game.answer_guild(true))
	ask.refuse = func(): game.answer_guild(false)


## Another guild wants to fight. Whoever may invite may also answer for the guild.
func challenged(from: String, guild: String) -> void:
	if Controls.reject_invites:
		return game.answer_war(false)
	var ask: Panel = Ask.about(hud, func(_n): return "%s of the guild\n\"%s\" declares war on your guild.\nWill you fight?" % [from, guild], func(_n): game.answer_war(true))
	ask.refuse = func(): game.answer_war(false)


func open(to := 0) -> void:
	show()
	move_to_front()
	turn(to)
	game.look_at_guild()
	game.play_sound("WINDOW_SHOW")


func toggle() -> void:
	if visible:
		hide()
	else:
		open()


func turn(to: int) -> void:
	tab = to
	page = 0
	tabs.pick(to)
	fill()


func fill() -> void:
	if not visible:
		return
	Art.empty(body)
	var guild := game.guild()
	tabs.visible = not guild.is_empty()
	if guild.is_empty():
		body.add_child(Art.well(Vector2(LEFT, 42), Vector2(244, 300)))
		var words := Art.label("You are not in a guild.\n\nAny officer can invite you to theirs.\nTo create one of your own, talk to\nBucken in Hendon Myre.", Vector2(LEFT + 6, 130), Color(0.8, 0.8, 0.8))
		words.size = Vector2(232, 90)
		words.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		return body.add_child(words)
	head(guild)
	if tab == 0:
		members(guild)
	else:
		lessons(guild)


## Its mark and name, how far it has come, and what its master has to say.
func head(guild: Dictionary) -> void:
	body.add_child(Art.pic(ICONS, guild.mark, Vector2(LEFT + 1, 42)))
	body.add_child(Art.field(guild.name, Vector2(LEFT + 36, 42), 120, Art.GOLD))
	body.add_child(Art.field(RANKS[guild.rank], Vector2(LEFT + 50, 57), 110))
	body.add_child(Art.pic(MEDALS, guild.rank, Vector2(LEFT + 36, 57)))
	body.add_child(Art.field("%d / %d" % [guild.members.size(), guild.fits], Vector2(LEFT + 160, 42), 82, Color.WHITE, HORIZONTAL_ALIGNMENT_RIGHT))
	if guild.rank == 0:
		pencil(Vector2(LEFT + 18, 58), "Choose another mark", func(): open_maker(false))
	var plate := Art.pic(PICTURE, 30, Vector2(LEFT, 74))
	body.add_child(plate)
	plate.add_child(Art.field("Lv.%d" % guild.level, Vector2(2, 2), 34, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))
	var full: bool = guild.need > 0 and guild.exp >= guild.need
	var part := 1.0 if guild.need == 0 else clampf(float(guild.exp) / guild.need, 0, 1)
	var bar := Control.new()
	bar.position = Vector2(39, 6)
	bar.size = Vector2(roundf(140 * part), 6)
	bar.clip_contents = true
	bar.add_child(Art.pic(PICTURE, 41 if full else 29))
	plate.add_child(bar)
	if full:
		plate.add_child(Art.pic(PICTURE, 40, Vector2(52, 3)))
	var hint := Control.new()
	hint.position = Vector2(37, 2)
	hint.size = Vector2(146, 14)
	hint.tooltip_text = "%s / %s" % [Bag.commas(guild.exp), Bag.commas(guild.need)] if guild.need else "The highest level"
	plate.mouse_filter = MOUSE_FILTER_PASS
	plate.add_child(hint)
	plate.add_child(Art.field(str(guild.points), Vector2(213, 2), 26, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))
	plate.add_child(Art.field(guild.notice if guild.notice else "There is no announcement.", Vector2(5, 20), 218, Color.WHITE if guild.notice else Art.DIM))
	if guild.rank <= VICE:
		pencil(Vector2(LEFT + 227, 95), "Write an announcement", func(): write("Announcement", guild.notice, 80, game.set_guild_notice))


func pencil(at: Vector2, hint: String, act: Callable) -> void:
	var button := Art.picture_button(PICTURE, [36, 37, 38, 39], at)
	button.tooltip_text = hint
	button.pressed.connect(act)
	body.add_child(button)


## A line to write, in a small window of its own.
func write(what: String, before: String, most: int, act: Callable) -> void:
	var box: Panel = Ask.about(hud, func(_n): return "", func(_n): pass)
	Art.caption(box).text = what
	var line := Art.input(Vector2(12, 40), 228, "", most)
	line.text = before
	box.add_child(line)
	box.act = func(_n): act.call(line.text)
	line.text_submitted.connect(func(_text): box.yes())
	line.grab_focus.call_deferred()


func shown(guild: Dictionary) -> Array:
	var all: Array = guild.members.filter(func(one): return one.online or not only_online)
	var low := sorted_by in ["name", "rank", "job", "memo"]
	all.sort_custom(func(a, b):
		if a[sorted_by] != b[sorted_by] and sorted_by != "online":
			return (a[sorted_by] < b[sorted_by]) == low
		if a.online != b.online:
			return a.online
		return a.name.naturalnocasecmp_to(b.name) < 0)
	return all


func members(guild: Dictionary) -> void:
	var x := LEFT
	for column: Array in VIEWS[view]:
		var by: String = column[0]
		var rest: int = column[3] if sorted_by == by else column[1]
		var button := Art.picture_button(PICTURE, [rest, column[2], column[2]], Vector2(x, 114))
		button.pressed.connect(func():
			sorted_by = by
			fill())
		if by == "memo":
			# Its picture is still Korean.
			var cover := Art.boxed(Art.flat(Color8(33, 38, 49)), Vector2(20, 2), Vector2(114, 11))
			cover.mouse_filter = MOUSE_FILTER_IGNORE
			button.add_child(cover)
			button.add_child(Art.field("Memo", Vector2(0, 0), 154, Color8(222, 216, 206), HORIZONTAL_ALIGNMENT_CENTER))
		body.add_child(button)
		x += column[4]
	body.add_child(Art.pic(PICTURE, 0, Vector2(LEFT, 130)))
	var all := shown(guild)
	var last := maxi(ceili(all.size() / float(ROWS)) - 1, 0)
	page = clampi(page, 0, last)
	for i in mini(ROWS, all.size() - page * ROWS):
		body.add_child(row(all[page * ROWS + i], Vector2(LEFT, 133 + i * 19)))
	# The bar below the list: other views, pages, and whether to show those who are away.
	for way in [[-1, 13, LEFT + 88], [1, 17, LEFT + 150]]:
		var arrow := Art.picture_button(MARKS, [way[1], way[1] + 1, way[1] + 2, way[1] + 3], Vector2(way[2], 290))
		arrow.disabled = last == 0
		arrow.pressed.connect(func():
			page = posmod(page + way[0], last + 1)
			fill())
		body.add_child(arrow)
	body.add_child(Art.field("%d / %d" % [page + 1, last + 1], Vector2(LEFT + 104, 288), 46, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))
	var tick := Art.picture_button(PICTURE, [33, 33, 33], Vector2(LEFT + 4, 289))
	if only_online:
		tick.add_child(Art.pic(PICTURE, 34, Vector2(0, -1)))
	tick.pressed.connect(func():
		only_online = not only_online
		fill())
	body.add_child(tick)
	body.add_child(Art.label("Online only", Vector2(LEFT + 20, 288), Color(0.8, 0.8, 0.8)))
	if guild.rank <= OFFICER:
		# The original keeps its buttons for a war in the guild's own hall, which this version does not have.
		var war := Art.button("Guild War", Vector2(LEFT + 158, 55), 84)
		war.tooltip_text = "Won %d, lost %d. Challenge another guild to a duel." % [guild.won, guild.lost]
		war.pressed.connect(func(): write("Declare war on which guild?", "", 16, game.declare_war))
		body.add_child(war)
	var more := Art.button("Next List", Vector2(LEFT + 180, 285), 62)
	more.pressed.connect(func():
		view = (view + 1) % VIEWS.size()
		fill())
	body.add_child(more)
	below(guild)


func row(one: Dictionary, at: Vector2) -> Control:
	var node := Control.new()
	node.position = at
	node.size = ROW
	var back := Art.pic(PICTURE, 32 if one.name == chosen else 31)
	node.add_child(back)
	node.gui_input.connect(func(event):
		if event is InputEventMouseButton and event.pressed:
			chosen = one.name
			fill.call_deferred()
			if event.button_index == MOUSE_BUTTON_RIGHT and one.online and not hud.party.is_me(one.name):
				hud.npc_menu.open_player(one.name, get_global_mouse_position()))
	var color := Color.WHITE if one.online else Art.DIM
	var texts := {
		"level": str(one.level), "name": one.name, "job": game.job_name(one.job, one.grow_type),
		"online": "On" if one.online else "Off", "rank": RANKS[one.rank].trim_prefix("Guild "), "memo": one.memo,
		"seen": "Online" if one.online else hud.mail.day(one.seen),
	}
	var x := 0.0
	for column: Array in VIEWS[view]:
		var pad := 14 if column[0] == "rank" else 0
		node.add_child(Art.field(texts[column[0]], Vector2(x + 3 + pad, 2), column[4] - 6 - pad, color, HORIZONTAL_ALIGNMENT_LEFT if column[0] in ["memo", "rank"] else HORIZONTAL_ALIGNMENT_CENTER))
		if pad:
			node.add_child(Art.pic(MEDALS, one.rank, Vector2(x + 3, 2)))
		x += column[4]
	node.tooltip_text = "%s, %s" % [RANKS[one.rank], one.place if one.online else "last seen %s" % hud.mail.day(one.seen)]
	return node


func below(guild: Dictionary) -> void:
	var them := {}
	for one: Dictionary in guild.members:
		if one.name == chosen:
			them = one
	var mine: int = guild.rank
	var above: bool = not them.is_empty() and mine <= VICE and them.rank > mine
	var deeds := [
		["Invite", mine <= OFFICER, func(): write("Invite to the guild", "", 24, game.invite_to_guild)],
		["Raise", above and (them.rank - 1 > mine or mine == 0), func(): raise(them)],
		["Lower", above and them.rank < RECRUIT, func(): game.rank_in_guild(them.name, them.rank + 1)],
		["Expel", above, func(): Ask.about(hud, func(_n): return "Expel %s from the guild?" % them.name, func(_n): game.expel_from_guild(them.name))],
		["Memo", true, func(): write("Memo", mine_of(guild).get("memo", ""), 30, game.set_guild_memo)],
		["Leave", true, func(): Ask.about(hud, func(_n): return "Do you want to leave the guild?", func(_n): game.leave_guild())],
	]
	for i in deeds.size():
		var button := Art.button(deeds[i][0], Vector2(LEFT - 1 + i * 41, 316), 41)
		button.disabled = not deeds[i][1]
		button.pressed.connect(deeds[i][2])
		body.add_child(button)


func mine_of(guild: Dictionary) -> Dictionary:
	for one: Dictionary in guild.members:
		if hud.party.is_me(one.name):
			return one
	return {}


func raise(them: Dictionary) -> void:
	if them.rank > 1:
		return game.rank_in_guild(them.name, them.rank - 1)
	Ask.about(hud, func(_n): return "Make %s the Guild Master?\nYou will be a Vice Master." % them.name, func(_n): game.rank_in_guild(them.name, 0))


func lessons(guild: Dictionary) -> void:
	var y := 114.0
	for one: Dictionary in guild.lessons:
		var node := Art.well(Vector2(LEFT, y), Vector2(244, 88))
		var icon := Art.pic(one.file, one.frame, Vector2(7, 7))
		node.add_child(icon)
		node.add_child(Art.field(one.name, Vector2(42, 6), 130, Art.GOLD))
		node.add_child(Art.field("Lv.%d / %d" % [one.level, one.most], Vector2(42, 20), 130))
		var words := Art.label(told(one), Vector2(7, 38), Color(0.8, 0.8, 0.8))
		words.size = Vector2(232, 46)
		words.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		node.add_child(words)
		node.mouse_filter = MOUSE_FILTER_PASS
		node.tooltip_text = one.explain
		if guild.rank == 0 and one.level < one.most:
			var learn := Art.button("Learn", Vector2(182, 6), 56)
			learn.disabled = guild.points < one.points or guild.level < one.required
			learn.pressed.connect(func(): Ask.about(hud, func(_n): return "Learn %s Lv.%d\nfor %d GSP and %s Gold?" % [one.name, one.level + 1, one.points, Bag.commas(one.gold)], func(_n): game.teach_guild(one.skill)))
			node.add_child(learn)
		body.add_child(node)
		y += 92
	if guild.rank != 0:
		return
	if guild.need > 0:
		var grow := Art.button("Level Up  (%s Gold)" % Bag.commas(guild.price), Vector2(LEFT, 316), 140)
		grow.disabled = guild.exp < guild.need
		grow.pressed.connect(func(): ask_growth(guild))
		body.add_child(grow)
	var end := Art.picture_button(DISBAND, [0, 1, 2], Vector2(LEFT + 143, 317))
	end.pressed.connect(func(): Ask.about(hud, func(_n): return "Disband the guild %s?\nThis cannot be undone." % guild.name, func(_n): game.disband_guild()))
	body.add_child(end)


func ask_growth(guild: Dictionary) -> void:
	if guild.need == 0:
		return hud.chat.add("Your guild has reached the highest level.", Art.GOLD)
	if guild.exp < guild.need:
		return hud.chat.add("Your guild does not have enough experience yet.", Art.BAD)
	Ask.about(hud, func(_n): return "Raise your guild to level %d\nfor %s Gold?" % [guild.level + 1, Bag.commas(guild.price)], func(_n): game.grow_guild())


## What a skill gives now, and what it would give next.
func told(one: Dictionary) -> String:
	var line := func(gives: PackedFloat32Array) -> String:
		if gives.size() == 4:
			return "Str +%d, Vit +%d, Int +%d, Spr +%d" % [gives[0], gives[1], gives[2], gives[3]]
		return "EXP +%d%%" % gives[0] if gives else "Nothing yet"
	var text: String = line.call(one.now)
	if one.level < one.most:
		text += "\nNext: %s\nGuild Lv.%d, %d GSP, %s Gold" % [line.call(one.then), one.required, one.points, Bag.commas(one.gold)]
	return text


# ---- founding one, and its mark ----

func open_maker(founds: bool) -> void:
	close_maker()
	if founds:
		hide()
	mark = 1 if founds else maxi(game.guild().get("mark", 1), 1)
	mark_page = (mark - 1) / PER_PAGE
	maker = Panel.new()
	Art.furnish(maker, "Create Guild" if founds else "Guild Mark", Vector2(188, 34), Vector2(WIDE, 322), Art.GUILD)
	maker.set_meta("founds", founds)
	hud.add_child(maker)
	(maker.find_child("Close", true, false) as BaseButton).pressed.connect(close_maker)
	name_box = Art.input(Vector2(LEFT + 42, 80), 160, "Guild name", 16)
	name_box.alignment = HORIZONTAL_ALIGNMENT_CENTER
	show_marks()


func close_maker() -> void:
	if maker:
		if not name_box.is_inside_tree():
			name_box.queue_free()
		maker.queue_free()
		maker = null


func show_marks() -> void:
	var founds: bool = maker.get_meta("founds")
	if name_box.get_parent():
		name_box.get_parent().remove_child(name_box)
	var old := maker.get_node_or_null("Marks")
	if old:
		maker.remove_child(old)
		old.queue_free()
	var node := Control.new()
	node.name = "Marks"
	maker.add_child(node)
	var corner := Vector2(LEFT - 1, 20)
	node.add_child(Art.pic(MARKS, 34, corner))
	node.add_child(Art.pic(ICONS, mark, corner + Vector2(109, 14)))
	if founds:
		node.add_child(name_box)
	else:
		node.add_child(Art.field(game.guild().get("name", ""), corner + Vector2(0, 61), 246, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))
	var last := (100 - 1) / PER_PAGE
	for i in PER_PAGE:
		var which := 1 + mark_page * PER_PAGE + i
		if which > 100:
			break
		var at := corner + Vector2(7 + i % 8 * 29, 101 + i / 8 * 29)
		var button := Art.picture_button(ICONS, [which, which, which], at)
		button.pressed.connect(func():
			mark = which
			show_marks())
		node.add_child(button)
		if which == mark:
			node.add_child(Art.glow(MARKS, 39, at + Vector2(1, 1)))
	node.add_child(Art.pic(MARKS, 12, corner + Vector2(80, 252)))
	for way in [[-1, 13, 84], [1, 17, 147]]:
		var arrow := Art.picture_button(MARKS, [way[1], way[1] + 1, way[1] + 2, way[1] + 3], corner + Vector2(way[2], 255))
		arrow.pressed.connect(func():
			mark_page = posmod(mark_page + way[0], last + 1)
			show_marks())
		node.add_child(arrow)
	node.add_child(Art.field("%d / %d" % [mark_page + 1, last + 1], corner + Vector2(101, 254), 44, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))
	if founds:
		var go := Art.picture_button(CREATE, [0, 1, 2], corner + Vector2(142, 272))
		go.pressed.connect(found)
		node.add_child(go)
		node.add_child(Art.field("%s Gold" % Bag.commas(game.guild_price()), corner + Vector2(6, 275), 130, Art.GOLD))
	else:
		var go := Art.button("OK", corner + Vector2(88, 271), 70)
		go.pressed.connect(func():
			game.set_guild_mark(mark)
			close_maker())
		node.add_child(go)


func found() -> void:
	var title := name_box.text.strip_edges()
	if title.length() < 2:
		return hud.chat.add("What is your guild to be called?", Art.BAD)
	Ask.about(hud, func(_n): return "Create the guild \"%s\"\nfor %s Gold?" % [title, Bag.commas(game.guild_price())], func(_n): game.found_guild(title, mark))


func typing() -> bool:
	return maker != null and name_box.has_focus()


func _unhandled_input(event: InputEvent) -> void:
	if not visible and not maker:
		return
	if Controls.matches_nav(event, "cancel"):
		if maker:
			close_maker()
		else:
			hide()
		get_viewport().set_input_as_handled()
