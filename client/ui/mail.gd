extends Panel
## The mailbox: letters one got, and one to write.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const Tabs = preload("res://ui/tabs.gd")
const PICTURE = "interface/newwindowui/mailwindow.img"
const ENVELOPE = "interface/community_mailboxbtn.img"
const WIDE = 246.0
const ROWS = 6
const CORNER = Vector2(8, 46)
## Sending costs so much, and more with something in it.
const STAMP = 100
const PARCEL = 500

var hud: Control
var game: DfoGame
var tab := 0
var page := 0
## The letter being read, or 0.
var reading := 0
var tabs: Control
var body := Control.new()
var to: LineEdit
var text := TextEdit.new()
var gold: LineEdit
var parcel: Control
var parcel_place := -1


func _ready() -> void:
	Art.furnish(self, "Mailbox", Vector2(108, 44), Vector2(WIDE, 300), Art.MAIL)
	tabs = Tabs.make(self, PackedStringArray(["Inbox", "Compose"]), Vector2(6, 22), WIDE - 12, turn)
	add_child(body)
	to = Art.input(Vector2.ZERO, 150, "", 24)
	gold = Art.input(Vector2.ZERO, 90, "0", 10)
	text.placeholder_text = "Message"
	text.wrap_mode = TextEdit.LINE_WRAPPING_BOUNDARY
	for box in ["normal", "focus"]:
		text.add_theme_stylebox_override(box, Art.flat(Color.TRANSPARENT))
	text.add_theme_font_size_override("font_size", 11)
	text.text_changed.connect(func():
		if text.text.length() > 400:
			text.text = text.text.left(400)
			text.set_caret_column(400))
	parcel = Cell.make(game, "reward", 0, Vector2.ZERO)
	parcel.clicked.connect(func(): attach({}, -1))
	parcel.dropped.connect(take)
	game.mail_changed.connect(func():
		if visible and tab == 0:
			turn(0))
	visibility_changed.connect(func():
		if not visible:
			attach({}, -1))


func open(recipient := "") -> void:
	reading = 0
	page = 0
	show()
	hud.bag.show()
	hud.bag.move_to_front()
	move_to_front()
	if recipient:
		to.text = recipient
	turn(1 if recipient else 0)
	game.read_mail()
	game.play_sound("WINDOW_SHOW")


func turn(which: int) -> void:
	tab = which
	tabs.pick(which)
	for kept: Control in [to, gold, text, parcel]:
		if kept.get_parent():
			kept.get_parent().remove_child(kept)
	Art.empty(body)
	if tab == 1:
		return write()
	for letter in game.letters():
		if letter.id == reading:
			return read(letter)
	list()


func list() -> void:
	reading = 0
	var letters := game.letters()
	var last := maxi(ceili(letters.size() / float(ROWS)) - 1, 0)
	page = clampi(page, 0, last)
	if letters.is_empty():
		body.add_child(Art.field("There are no letters for you.", Vector2(8, 130), WIDE - 16, Art.DIM, HORIZONTAL_ALIGNMENT_CENTER))
	for i in mini(ROWS, letters.size() - page * ROWS):
		var letter: Dictionary = letters[page * ROWS + i]
		var row := Art.entry(Vector2(WIDE - 16, 32), false, func():
			reading = letter.id
			turn(0))
		row.position = CORNER + Vector2(0, i * 34)
		var full: bool = letter.item or letter.gold
		if letter.item:
			var cell := Cell.make(game, "look", 0, Vector2(2, 2))
			row.add_child(cell)
			cell.put(letter.item)
		elif letter.gold:
			row.add_child(Art.pic("interface/mailwindow2.img", 15, Vector2(7, 10)))
		row.add_child(Art.field(letter.from, Vector2(36, 2), 120, Art.GOLD))
		row.add_child(Art.field(String(letter.text).replace("\n", " "), Vector2(36, 16), 160, Color(0.8, 0.8, 0.8)))
		row.add_child(Art.field(day(letter.sent), Vector2(136, 2), 66, Art.DIM, HORIZONTAL_ALIGNMENT_RIGHT))
		row.add_child(Art.pic(ENVELOPE, 0 if full else 3, Vector2(206, 8)))
		body.add_child(row)
	for way in [[-1, 34, 84], [1, 38, 148]]:
		var frame: int = way[1]
		var button := Art.picture_button(Art.COMMON, [frame, frame + 1, frame + 2, frame + 3], Vector2(way[2], 262))
		button.pressed.connect(func():
			page += way[0]
			turn(0))
		body.add_child(button)
	body.add_child(Art.field("%d / %d" % [page + 1, last + 1], Vector2(98, 260), 50, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))


static func day(sent: int) -> String:
	var date := Time.get_datetime_dict_from_unix_time(sent + int(Time.get_time_zone_from_system().bias) * 60)
	return "%02d/%02d %02d:%02d" % [date.month, date.day, date.hour, date.minute]


func read(letter: Dictionary) -> void:
	body.add_child(Art.pic(PICTURE, 0, CORNER))
	body.add_child(Art.field("From: %s" % letter.from, CORNER + Vector2(8, 5), 140, Art.GOLD))
	body.add_child(Art.field(day(letter.sent), CORNER + Vector2(150, 5), 72, Art.DIM, HORIZONTAL_ALIGNMENT_RIGHT))
	var words := Art.words(CORNER + Vector2(8, 24), Vector2(214, 80))
	Art.say(words, letter.text)
	body.add_child(words)
	body.add_child(Art.field("%s Gold" % Bag.commas(letter.gold) if letter.gold else "", CORNER + Vector2(8, 139), 180, Color.WHITE))
	if letter.item:
		var cell := Cell.make(game, "look", 0, CORNER + Vector2(195, 132))
		body.add_child(cell)
		cell.put(letter.item)
	var full: bool = letter.item or letter.gold
	var take := Art.button("Take", Vector2(18, 262), 64)
	take.disabled = not full
	take.pressed.connect(func(): game.take_mail(letter.id))
	var burn := Art.button("Delete", Vector2(90, 262), 64)
	burn.disabled = full
	burn.pressed.connect(func():
		game.burn_mail(letter.id)
		reading = 0)
	var back := Art.button("Back", Vector2(162, 262), 64)
	back.pressed.connect(func():
		reading = 0
		turn(0))
	for button in [take, burn, back]:
		body.add_child(button)


func write() -> void:
	body.add_child(Art.pic(PICTURE, 1, CORNER))
	body.add_child(Art.label("To:", CORNER + Vector2(6, 3), Art.GOLD))
	to.position = CORNER + Vector2(30, 0)
	text.position = CORNER + Vector2(3, 24)
	text.size = Vector2(222, 94)
	body.add_child(Art.label("Gold:", CORNER + Vector2(6, 136), Art.GOLD))
	gold.position = CORNER + Vector2(40, 133)
	parcel.position = CORNER + Vector2(194, 130)
	for kept: Control in [to, text, gold, parcel]:
		body.add_child(kept)
	body.add_child(Art.field("Costs %d Gold, and %d more with an item." % [STAMP, PARCEL], Vector2(8, 218), WIDE - 16, Art.DIM, HORIZONTAL_ALIGNMENT_CENTER))
	var guild := game.guild()
	if guild.get("rank", 9) <= hud.guild.VICE:
		var all := Art.button("To the guild", Vector2(WIDE - 100, 262), 88)
		all.tooltip_text = "The text alone, to every member, for %s Gold" % Bag.commas(guild.letter)
		all.pressed.connect(func(): Ask.about(hud, func(_n): return "Send this letter to your whole guild\nfor %s Gold?" % Bag.commas(guild.letter), func(_n): game.write_to_guild(text.text)))
		body.add_child(all)
	var go := Art.button("Send", Vector2(WIDE / 2 - 36, 262), 72)
	go.pressed.connect(post)
	body.add_child(go)


## Something in the bag was clicked or dragged here.
func take(cell: Control) -> void:
	if tab != 1:
		return
	if cell.kind != "bag":
		return hud.chat.add("Take it off first.", Art.BAD)
	attach(cell.item, cell.place)


func attach(item: Dictionary, place: int) -> void:
	parcel_place = place
	parcel.put(item)


func post() -> void:
	if not to.text.strip_edges():
		return hud.chat.add("Whom is the letter for?", Art.BAD)
	game.send_mail(to.text, text.text, gold.text.replace(",", "").to_int(), maxi(parcel_place, 0), parcel.item.get("count", 0))
	attach({}, -1)
	text.text = ""
	gold.text = ""


func typing() -> bool:
	return text.has_focus()


func _can_drop_data(_at: Vector2, data: Variant) -> bool:
	return data is Control and data.get("kind") == "bag"


func _drop_data(_at: Vector2, data: Variant) -> void:
	take(data)
