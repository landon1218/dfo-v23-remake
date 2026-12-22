extends Panel
## Parties to join and one's own, and the people one knows: friends, everyone about, and those
## one does not want to hear from.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const Tabs = preload("res://ui/tabs.gd")
const ROWS = 8
const ROW = Vector2(330, 21)
const PARTY_TABS = ["Find Party", "My Party"]
const PEOPLE_TABS = ["Friends", "Online", "Blocked"]
const LIME = Color8(120, 222, 57)

var hud: Control
var game: DfoGame
var party := {}
var online := {"players": [], "parties": []}
var friends_data := {"friends": [], "blocked": []}
## 0 for parties, 1 for people.
var mode := 0
var tab := [0, 0]
var page := 0
var chosen := ""
var tabs: Array[Control] = []
var list := Art.column(3)
var pager := Control.new()
var pages := Art.field("", Vector2(26, 3), 44, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER)
var which := OptionButton.new()
var which_words := Art.label("Show", Vector2(14, 43), Color8(214, 206, 189))
var words := Art.input(Vector2(10, 264), 118)
var buttons: Array[Button] = []


func _ready() -> void:
	Art.furnish(self, "Party (P)", Vector2(145, 62), Vector2(350, 292), Art.PARTY)
	tabs.append(Tabs.make(self, PARTY_TABS, Vector2(6, 16), 338, set_tab, 84))
	tabs.append(Tabs.make(self, PEOPLE_TABS, Vector2(6, 16), 338, set_tab, 84))
	add_child(which_words)
	which.position = Vector2(50, 40)
	which.size = Vector2(180, 20)
	which.focus_mode = FOCUS_NONE
	for name in ["All parties", "Parties with room", "Parties in town"]:
		which.add_item(name)
	which.item_selected.connect(func(_i): turn_to(0))
	add_child(which)
	add_child(Art.well(Vector2(6, 62), Vector2(338, 196)))
	list.position = Vector2(10, 65)
	add_child(list)

	pager.add_child(Art.pic(Art.COMMON, 33))
	for way in [[34, 3, -1], [38, 68, 1]]:
		var arrow := Art.picture_button(Art.COMMON, [way[0], way[0] + 1, way[0] + 2, way[0] + 3], Vector2(way[1], 3))
		arrow.pressed.connect(func(): turn_to(page + way[2]))
		pager.add_child(arrow)
	pager.add_child(pages)
	pager.position = Vector2(134, 265)
	add_child(pager)
	words.text_submitted.connect(func(_text): press(0))
	add_child(words)
	for i in 3:
		var button := Art.button("", Vector2.ZERO, 58)
		button.pressed.connect(press.bind(i))
		add_child(button)
		buttons.append(button)

	game.party_changed.connect(func(info: Dictionary):
		party = info
		fill()
		if visible:
			game.list_players())
	game.online_players.connect(func(info: Dictionary):
		online = info
		fill())
	game.friends_changed.connect(func(info: Dictionary):
		friends_data = info
		fill())


func open_mode(what: String) -> void:
	var to := 0 if what == "party" else 1
	var first: int = 2 if what == "block" else (1 if what == "party" and game.party() else 0)
	if visible and mode == to and what != "block":
		return hide()
	mode = to
	tab[mode] = first
	party = game.party()
	friends_data = game.friends()
	show()
	move_to_front()
	set_tab(first)
	refresh_network()
	game.play_sound("WINDOW_SHOW")


func set_tab(to: int) -> void:
	tab[mode] = to
	chosen = ""
	page = 0
	words.clear()
	fill()


func refresh_network() -> void:
	game.list_players()
	game.list_friends()


func turn_to(to: int) -> void:
	page = to
	fill()


func is_me(name: String) -> bool:
	return hud.main != null and name == String(hud.main.playing)


## What is listed: name to act on, columns of text, and whether it is bright.
func entries() -> Array:
	var out := []
	if mode == 0 and tab[0] == 0:
		for one: Dictionary in online.parties:
			var full: bool = one.members >= one.max_members
			if which.selected == 1 and (one.in_dungeon or full) or which.selected == 2 and one.in_dungeon:
				continue
			var state := "In dungeon" if one.in_dungeon else "%d/%d" % [one.members, one.max_members]
			out.append([str(one.id), [[one.title, 6, 150], [one.leader, 160, 90], [state, 252, 72]], not one.in_dungeon and not full])
	elif mode == 0:
		for one: Dictionary in party.get("members", []):
			var job := game.job_name(int(one.job), int(one.get("grow_type", 0)))
			out.append([str(one.id) if not one.mine else "", [[one.name, 6, 110], ["Lv.%d %s" % [one.level, job], 120, 130], ["Leader" if one.leader else "", 252, 72]], true])
	elif tab[1] == 0:
		for one: Dictionary in friends_data.friends:
			var about := "Lv.%d %s" % [one.level, game.job_name(int(one.job), int(one.get("grow_type", 0)))] if one.online else "Offline"
			out.append([one.name, [[one.name, 6, 100], [about, 110, 110], [one.place if one.online else "", 222, 102]], one.online])
	elif tab[1] == 1:
		for one: Dictionary in online.players:
			var about := "Lv.%d %s" % [one.level, game.job_name(int(one.job), int(one.get("grow_type", 0)))]
			out.append([one.name, [[one.name, 6, 100], [about, 110, 110], ["In dungeon" if one.in_dungeon else one.place, 222, 102]], true])
	else:
		for name in friends_data.blocked:
			out.append([name, [[name, 6, 300]], true])
	return out


func fill() -> void:
	if not visible:
		return
	for i in 2:
		tabs[i].visible = i == mode
	tabs[mode].pick(tab[mode])
	Art.caption(self).text = ("Party (%s)" % Controls.key_label("party")) if mode == 0 else ("Friends (%s)" % Controls.key_label("friends"))
	var finding: bool = mode == 0 and tab[0] == 0
	which.visible = finding
	which_words.text = "Show" if finding else ""
	if mode == 0 and tab[0] == 1:
		which_words.text = "%s   (%d/4)" % [party.title, party.members.size()] if party else "You are not in a party."
	elif mode == 1:
		which_words.text = ["Friends: %d" % friends_data.friends.size(), "Players online: %d" % online.players.size(), "Blocked: %d" % friends_data.blocked.size()][tab[1]]

	var all := entries()
	var last := maxi(ceili(all.size() / float(ROWS)) - 1, 0)
	page = clampi(page, 0, last)
	pages.text = "%d / %d" % [page + 1, last + 1]
	Art.empty(list)
	for i in ROWS:
		var n := page * ROWS + i
		if n >= all.size():
			list.add_child(Art.bar(Vector2.ZERO, ROW))
			continue
		var one: Array = all[n]
		var node := Art.entry(ROW, chosen != "" and chosen == one[0], func():
			chosen = one[0]
			fill(), press.bind(0))
		for column: Array in one[1]:
			node.add_child(Art.field(column[0], Vector2(column[1], 3), column[2], Color.WHITE if one[2] else Art.DIM))
		list.add_child(node)
	if all.is_empty():
		var none: String = "Create a party to go to dungeons together." if mode == 0 and tab[0] == 1 else (["There are no parties.", ""][tab[0]] if mode == 0 else ["You have no friends on your list.", "Nobody else is online.", "You have not blocked anybody."][tab[1]])
		list.get_child(0).add_child(Art.label(none, Vector2(8, 3), Art.DIM))
	set_buttons()


func set_buttons() -> void:
	var leads: bool = party.get("is_leader", false)
	var names := []
	var typed := ""
	if mode == 0 and tab[0] == 0:
		names = ["Join", "Refresh"]
	elif mode == 0:
		names = (["Invite", "Kick", "Leave"] if leads else ["", "", "Leave"]) if party else ["Create"]
		typed = ("Name to invite" if leads else "") if party else "Party title"
	else:
		names = [["Add", "Delete", "Invite"], ["Add", "Block", "Invite"], ["Block", "Unblock"]][tab[1]]
		typed = "Name"
	words.visible = typed != ""
	words.placeholder_text = typed
	pager.visible = mode == 0 and tab[0] == 0
	for i in 3:
		buttons[i].visible = i < names.size() and names[i] != ""
		if buttons[i].visible:
			buttons[i].text = names[i]
			buttons[i].position = Vector2(344 - (names.size() - i) * 60, 262)
	if pager.visible:
		buttons[0].position.x = 10
	var need_name: bool = mode == 1 or (party and leads and tab[0] == 1)
	buttons[0].disabled = mode == 0 and tab[0] == 0 and (chosen == "" or not party.is_empty())
	buttons[1].disabled = need_name and chosen == "" and words.text == ""


## The buttons below the list, from the left.
func press(button: int) -> void:
	var typed := words.text.strip_edges()
	var name := typed if typed else chosen
	if mode == 0 and tab[0] == 0:
		if button == 1:
			refresh_network()
		elif chosen and party.is_empty():
			game.join_party(int(chosen))
		return
	if mode == 0:
		if party.is_empty():
			game.create_party(typed)
		elif button == 0 and typed:
			game.invite_party(typed)
		elif button == 1 and chosen:
			game.kick_party(int(chosen))
		elif button == 2:
			game.leave_party()
	elif name:
		var what: String = buttons[button].text
		if is_me(name):
			return hud.chat.add("That is you.", Art.BAD)
		match what:
			"Add": game.add_friend(name)
			"Delete": game.remove_friend(name)
			"Block": game.block_player(name)
			"Unblock": game.unblock_player(name)
			"Invite": game.invite_party(name)
	else:
		return hud.chat.add("Choose somebody from the list, or enter a name.", Art.BAD)
	words.clear()


func _unhandled_input(event: InputEvent) -> void:
	if not visible:
		return
	var all := entries()
	for way in [["up", -1], ["down", 1]]:
		if Controls.matches_nav(event, way[0]) and all and Input.is_key_pressed(KEY_CTRL):
			var names := all.map(func(one): return one[0])
			chosen = names[posmod(names.find(chosen) + way[1], names.size())]
			page = names.find(chosen) / ROWS
			fill()
			return get_viewport().set_input_as_handled()
	if Controls.matches_nav(event, "cancel"):
		hide()
		get_viewport().set_input_as_handled()
