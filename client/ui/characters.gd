extends Control
## Choosing, making and deleting characters.

const Art = preload("res://ui/art.gd")
const SELECT = "interface/newselectcharacter.img"
const CREATE = "interface/newcreatecharacter.img"
const PER_PAGE = 8
## Classes in the order of the original's pictures.
const ORDER = [0, 1, 2, 3, 4, 5]

var main: Node
var game: DfoGame
var chosen := 0
var page := 0
var job := 0
var select_page := Control.new()
var create_page := Control.new()
var slots: Array[Control] = []
var illustration := Art.pic(CREATE, 1)
var logo := Art.glow(CREATE, 7)
var figure: DfoPuppet
var name_field := LineEdit.new()
var report := Art.label("", Vector2(0, 458), Art.BAD)
var job_text := Art.label("", Vector2(10, 8))


func _ready() -> void:
	for child in [select_page, create_page]:
		child.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		add_child(child)
	build_select()
	build_create()
	report.size = Vector2(640, 18)
	report.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(report)
	game.refused.connect(func(reason: String): report.text = reason)
	show_create(main.characters.is_empty())
	game.play_music("M_CHARACTER_SELECT")


func build_select() -> void:
	select_page.add_child(Art.pic(SELECT, 0))
	select_page.add_child(Art.pic(SELECT, 1, Vector2(245, 16)))
	for i in PER_PAGE:
		var slot := Button.new()
		slot.flat = true
		slot.focus_mode = Control.FOCUS_NONE
		slot.position = Vector2(52 + (i % 4) * 137, 42 + (i / 4) * 188)
		slot.size = Vector2(125, 180)
		slot.pressed.connect(choose.bind(i))
		slot.gui_input.connect(func(event: InputEvent):
			if event is InputEventMouseButton and event.double_click:
				play())
		slots.append(slot)
		select_page.add_child(slot)
	var start := Art.picture_button(SELECT, [7, 8, 9, 10], Vector2(262, 420))
	start.pressed.connect(play)
	select_page.add_child(start)
	var create := Art.button("Create", Vector2(150, 430), 90)
	create.pressed.connect(show_create.bind(true))
	select_page.add_child(create)
	var remove := Art.button("Delete", Vector2(400, 430), 90)
	remove.pressed.connect(ask_to_delete)
	select_page.add_child(remove)
	for step in [[-1, 34, 14], [1, 38, 611]]:
		var turn := Art.picture_button(Art.COMMON, [step[1], step[1] + 1, step[1] + 2, step[1] + 3], Vector2(step[2], 225))
		turn.pressed.connect(turn_page.bind(step[0]))
		turn.visible = main.characters.size() > PER_PAGE
		select_page.add_child(turn)
	turn_page(0)


func turn_page(step: int) -> void:
	page = clampi(page + step, 0, maxi(0, (main.characters.size() - 1) / PER_PAGE))
	for i in PER_PAGE:
		for child in slots[i].get_children():
			child.queue_free()
		var at := page * PER_PAGE + i
		slots[i].disabled = at >= main.characters.size()
		if slots[i].disabled:
			continue
		var card: Dictionary = main.characters[at]
		slots[i].add_child(Art.glow(SELECT, 12, Vector2(2, 112)))
		var puppet := DfoPuppet.new()
		puppet.position = Vector2(62, 138)
		slots[i].add_child(puppet)
		puppet.dress(game, card.job, card.worn)
		for line in [[card.name, 158, Color.WHITE], ["Lv. %d %s" % [card.level, game.jobs().get(card.job, "")], 10, Art.GOLD]]:
			var text := Art.label(line[0], Vector2(0, line[1]), line[2])
			text.size.x = 125
			text.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
			slots[i].add_child(text)
	choose(0)


func choose(i: int) -> void:
	chosen = page * PER_PAGE + i
	for slot in slots:
		var frame := slot.get_node_or_null("Frame")
		if frame:
			frame.free()
	if chosen < main.characters.size():
		var frame := Art.pic(SELECT, 3)
		frame.name = "Frame"
		slots[i].add_child(frame)


func play() -> void:
	if chosen < main.characters.size():
		main.playing = main.characters[chosen].name
		game.play(main.characters[chosen].id)


func ask_to_delete() -> void:
	if chosen >= main.characters.size():
		return
	var card: Dictionary = main.characters[chosen]
	var ask := Art.window("Delete character", Vector2(190, 180), Vector2(260, 110))
	ask.add_child(Art.label("Delete %s, level %d?" % [card.name, card.level], Vector2(20, 36)))
	var yes := Art.button("Delete", Vector2(55, 72))
	yes.pressed.connect(func():
		game.delete_character(card.id)
		ask.queue_free())
	ask.add_child(yes)
	var no := Art.button("Cancel", Vector2(135, 72))
	no.pressed.connect(ask.queue_free)
	ask.add_child(no)
	add_child(ask)


func build_create() -> void:
	create_page.add_child(Art.pic(CREATE, 0))
	create_page.add_child(illustration)
	create_page.add_child(logo)
	var info := Art.pic(CREATE, 43, Vector2(340, 240))
	create_page.add_child(info)
	info.mouse_filter = Control.MOUSE_FILTER_STOP
	var scroll := ScrollContainer.new()
	scroll.position = Vector2(8, 6)
	scroll.size = Vector2(278, 132)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	job_text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	job_text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	scroll.add_child(job_text)
	info.add_child(scroll)
	figure = DfoPuppet.new()
	figure.position = Vector2(300, 440)
	create_page.add_child(figure)
	for i in ORDER.size():
		var first := 13 + i * 4
		var pick := Art.picture_button(CREATE, [first, first + 1, first + 2, first + 3], Vector2(340 + (i % 3) * 98, 114 + (i / 3) * 60))
		pick.pressed.connect(show_job.bind(i))
		create_page.add_child(pick)
	create_page.add_child(Art.label("Name", Vector2(346, 394), Art.GOLD))
	name_field.position = Vector2(390, 390)
	name_field.size = Vector2(160, 23)
	name_field.max_length = 16
	name_field.text_submitted.connect(func(_text): create())
	create_page.add_child(name_field)
	var make := Art.button("Create", Vector2(390, 422))
	make.pressed.connect(create)
	create_page.add_child(make)
	var back := Art.button("Back", Vector2(480, 422))
	back.pressed.connect(show_create.bind(false))
	create_page.add_child(back)
	show_job(0)


func show_create(on: bool) -> void:
	create_page.visible = on
	select_page.visible = not on
	report.text = ""
	if on:
		name_field.grab_focus()


func show_job(i: int) -> void:
	job = ORDER[i]
	illustration.texture = Art.tex(CREATE, i + 1)
	illustration.position = game.texture_offset(CREATE, i + 1)
	logo.texture = Art.tex(CREATE, i + 7)
	logo.position = game.texture_offset(CREATE, i + 7)
	job_text.text = game.job_text(job)
	figure.dress(game, job, PackedInt32Array())


func create() -> void:
	report.text = ""
	game.create_character(name_field.text, job)
