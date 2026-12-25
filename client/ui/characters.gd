extends Control
## Choosing, making and deleting characters, using exact original DFO V23 coordinates
## from NewSelectCharacter.img and NewCreateCharacter.img.

const Art = preload("res://ui/art.gd")
const Lessons = preload("res://ui/lessons.gd")
const SELECT = "interface/newselectcharacter.img"
const CREATE = "interface/newcreatecharacter.img"
const PER_PAGE = 8
## Classes in the order of the original's pictures: Slayer, Fighter, M.Gunner, Mage, Priest, F.Gunner.
const ORDER = [0, 1, 2, 3, 4, 5]
const SLOT_NAME_COLOR = Color8(148, 185, 209)
const CLASS_SUMMARY = {
	0: ["Slayer", "Melee / Swordsmanship  |  Difficulty: Easy"],
	1: ["Fighter", "Close Combat / Martial Arts  |  Difficulty: Normal"],
	2: ["Gunner (M)", "Ranged / Firearms & Robotics  |  Difficulty: Normal"],
	3: ["Mage", "Elemental Magic / Summoning  |  Difficulty: Hard"],
	4: ["Priest", "Heavy Weapons / Holy Magic  |  Difficulty: Normal"],
	5: ["Gunner (F)", "Agile Ranged / Firearms  |  Difficulty: Normal"],
}

var main: Node
var game: DfoGame
var chosen := 0
var page := 0
var job := 0
var select_page := Control.new()
var create_page := Control.new()
var slots: Array[Control] = []
var slot_circles: Array[TextureRect] = []
var slot_frames: Array[TextureRect] = []
var slot_hovers: Array[TextureRect] = []
var delete_button: Button
var start_button: TextureButton
var portrait_buttons: Array[TextureButton] = []
var portrait_borders: Array[ColorRect] = []
var illustration := Art.pic(CREATE, 1)
var logo := Art.glow(CREATE, 7)
var figure: DfoPuppet
var preview_circle: TextureRect
var name_field := LineEdit.new()
var report := Art.label("", Vector2(0, 460), Art.BAD)
var job_text := Art.label("", Vector2(8, 6))
var class_meta := Art.label("", Vector2(14, 162), Art.GOLD, 10)
var slide_tween: Tween


func _ready() -> void:
	for child in [select_page, create_page]:
		child.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		add_child(child)
	build_select()
	build_create()
	report.size = Vector2(640, 16)
	report.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(report)
	game.refused.connect(func(reason: String): report.text = reason)
	show_create(main.characters.is_empty())
	game.play_music("M_CHARACTER_SELECT")


func build_select() -> void:
	select_page.add_child(Art.pic(SELECT, 0))
	# Translucent DFO glass backing behind the 8 character slots (matches code 00aa9610).
	var glass := Panel.new()
	glass.position = Vector2(45, 42)
	glass.size = Vector2(550, 386)
	glass.modulate = Color(1, 1, 1, 0.72)
	glass.mouse_filter = Control.MOUSE_FILTER_IGNORE
	select_page.add_child(glass)

	select_page.add_child(Art.pic(SELECT, 1, game.texture_offset(SELECT, 1)))
	select_page.add_child(Art.glow(SELECT, 2, game.texture_offset(SELECT, 2)))

	# Top-right server/channel plaque with clear breathing room beside the title.
	var plaque := Art.pic(SELECT, 6, Vector2(424, 2))
	select_page.add_child(plaque)
	var srv: String = main.options.get("server", main.setting("server", "127.0.0.1"))
	var ch_label := Art.label("Server: %s" % srv, Vector2(436, 13), SLOT_NAME_COLOR)
	ch_label.size = Vector2(180, 16)
	ch_label.clip_text = true
	select_page.add_child(ch_label)

	# 8 Character slots in exact 4x2 grid (code 00aa9d40 / 00aab0c1: x = 56 + col*129, y = 53 + row*184).
	for i in PER_PAGE:
		var slot := Button.new()
		slot.flat = true
		slot.focus_mode = Control.FOCUS_NONE
		slot.position = Vector2(56 + (i % 4) * 129, 53 + (i / 4) * 184)
		slot.size = Vector2(125, 180)
		slot.pressed.connect(choose.bind(i))
		slot.gui_input.connect(func(event: InputEvent):
			if event is InputEventMouseButton and event.double_click:
				var at := page * PER_PAGE + i
				if at < main.characters.size():
					play()
				else:
					show_create(true))
		slot.mouse_entered.connect(func():
			if i < slot_hovers.size() and (page * PER_PAGE + i) < main.characters.size() and (page * PER_PAGE + i) != chosen:
				slot_hovers[i].visible = true)
		slot.mouse_exited.connect(func():
			if i < slot_hovers.size():
				slot_hovers[i].visible = false)
		slots.append(slot)
		select_page.add_child(slot)

	# Bottom buttons matching exact DFO V23 disassembly (00aad31d..00aad60a), plus Display Settings.
	var create := Art.button("Create", Vector2(46, 438), 66)
	create.pressed.connect(show_create.bind(true))
	select_page.add_child(create)

	delete_button = Art.button("Delete", Vector2(116, 438), 66)
	delete_button.pressed.connect(ask_to_delete)
	select_page.add_child(delete_button)

	var display_btn := Art.button("Display", Vector2(186, 438), 68)
	display_btn.pressed.connect(func(): main.open_display(self))
	select_page.add_child(display_btn)

	start_button = Art.picture_button(SELECT, [7, 8, 9, 10], Vector2(263, 428))
	start_button.pressed.connect(play)
	select_page.add_child(start_button)

	var change_server := Art.button("Server", Vector2(429, 438), 74)
	change_server.pressed.connect(back_to_login)
	select_page.add_child(change_server)

	var quit := Art.button("Exit", Vector2(507, 438), 74)
	quit.pressed.connect(get_tree().quit)
	select_page.add_child(quit)

	for step in [[-1, 34, 20], [1, 38, 604]]:
		var turn := Art.picture_button(Art.COMMON, [step[1], step[1] + 1, step[1] + 2, step[1] + 3], Vector2(step[2], 226))
		turn.pressed.connect(turn_page.bind(step[0]))
		turn.visible = main.characters.size() > PER_PAGE
		select_page.add_child(turn)
	turn_page(0)


func back_to_login() -> void:
	game.close()
	main.show_login()


func turn_page(step: int) -> void:
	page = clampi(page + step, 0, maxi(0, (main.characters.size() - 1) / PER_PAGE))
	slot_circles.clear()
	slot_frames.clear()
	slot_hovers.clear()
	for i in PER_PAGE:
		for child in slots[i].get_children():
			child.queue_free()
		var at := page * PER_PAGE + i
		var occupied: bool = at < main.characters.size()

		# Soft additive selection frame and hover frame (code 00aaa966: blend mode ADD).
		var frame := Art.glow(SELECT, 3)
		frame.visible = false
		slots[i].add_child(frame)
		slot_frames.append(frame)

		var hover := Art.glow(SELECT, 3)
		hover.modulate = Color(1, 1, 1, 0.5)
		hover.visible = false
		slots[i].add_child(hover)
		slot_hovers.append(hover)

		# Magic circle under every slot (frame 11 bright cyan when selected, frame 12 dim otherwise).
		var circle := Art.glow(SELECT, 12, Vector2(3, 109))
		slots[i].add_child(circle)
		slot_circles.append(circle)

		if not occupied:
			var empty_lbl := Art.label("Empty Slot", Vector2(3, 154), Color(0.45, 0.55, 0.65, 0.7))
			empty_lbl.size = Vector2(119, 14)
			empty_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
			slots[i].add_child(empty_lbl)
			continue

		var card: Dictionary = main.characters[at]
		var puppet := DfoPuppet.new()
		puppet.position = Vector2(62, 132)
		slots[i].add_child(puppet)
		puppet.dress(game, card.job, card.grow_type, card.worn)

		# Authentic DFO V23 text placement: BOTH Name and Lv/Class cleanly BELOW feet!
		var name_lbl := Art.label(card.name, Vector2(3, 148), SLOT_NAME_COLOR)
		name_lbl.size = Vector2(119, 14)
		name_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		name_lbl.clip_text = true
		slots[i].add_child(name_lbl)

		var job_name: String = game.job_name(int(card.job), int(card.get("grow_type", 0)))
		var info_lbl := Art.label("Lv.%d %s" % [card.level, job_name], Vector2(3, 162), Art.GOLD)
		info_lbl.size = Vector2(119, 14)
		info_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		info_lbl.clip_text = true
		slots[i].add_child(info_lbl)
	choose(0)


func choose(i: int) -> void:
	var at := page * PER_PAGE + i
	if at >= main.characters.size():
		if main.characters.is_empty():
			chosen = 0
		else:
			return
	else:
		chosen = at
	var has_char: bool = chosen < main.characters.size()
	delete_button.disabled = not has_char
	start_button.disabled = not has_char
	for idx in PER_PAGE:
		var is_selected: bool = has_char and (page * PER_PAGE + idx) == chosen
		if idx < slot_frames.size():
			slot_frames[idx].visible = is_selected
		if idx < slot_hovers.size() and is_selected:
			slot_hovers[idx].visible = false
		if idx < slot_circles.size():
			slot_circles[idx].texture = Art.tex(SELECT, 11 if is_selected else 12)


func play() -> void:
	if chosen < main.characters.size():
		main.playing = main.characters[chosen].name
		game.play(main.characters[chosen].id)


func ask_to_delete() -> void:
	if chosen >= main.characters.size():
		return
	var card: Dictionary = main.characters[chosen]
	var ask := Art.window("Delete Character", Vector2(190, 180), Vector2(260, 114))
	ask.add_child(Art.field("Delete %s (Lv.%d)?" % [card.name, card.level], Vector2(12, 38), 236, Color.WHITE,
			HORIZONTAL_ALIGNMENT_CENTER))
	var yes := Art.button("Delete", Vector2(55, 76))
	yes.pressed.connect(func():
		game.delete_character(card.id)
		ask.queue_free())
	ask.add_child(yes)
	var no := Art.button("Cancel", Vector2(135, 76))
	no.pressed.connect(ask.queue_free)
	ask.add_child(no)
	add_child(ask)


func build_create() -> void:
	create_page.add_child(Art.pic(CREATE, 0))
	create_page.add_child(illustration)
	create_page.add_child(logo)

	# Large, prominent live sprite preview standing on a glowing cyan magic circle on the left-center.
	preview_circle = Art.glow(SELECT, 11, Vector2(142, 314))
	preview_circle.scale = Vector2(1.3, 1.3)
	create_page.add_child(preview_circle)

	figure = DfoPuppet.new()
	figure.position = Vector2(220, 344)
	figure.scale = Vector2(1.5, 1.5)
	create_page.add_child(figure)

	# Right-side authentic DFO 9-patch panel (code 00aa9aa0: 289, 97, size 310x269).
	var panel := Panel.new()
	panel.position = Vector2(292, 98)
	panel.size = Vector2(316, 276)
	create_page.add_child(panel)

	var info := Art.pic(CREATE, 43, Vector2(13, 12))
	info.mouse_filter = Control.MOUSE_FILTER_STOP
	panel.add_child(info)

	var scroll := ScrollContainer.new()
	scroll.position = Vector2(8, 6)
	scroll.size = Vector2(274, 132)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	job_text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	job_text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	scroll.add_child(job_text)
	info.add_child(scroll)

	class_meta.size = Vector2(288, 18)
	panel.add_child(class_meta)

	var sep := ColorRect.new()
	sep.color = Color(0.28, 0.36, 0.48, 0.65)
	sep.position = Vector2(14, 184)
	sep.size = Vector2(288, 1)
	panel.add_child(sep)

	panel.add_child(Art.label("Character Name", Vector2(16, 198), Art.GOLD))
	name_field.position = Vector2(114, 195)
	name_field.size = Vector2(186, 21)
	name_field.max_length = 16
	name_field.placeholder_text = "2-16 letters or numbers"
	name_field.text_submitted.connect(func(_text): create())
	panel.add_child(name_field)

	var make := Art.button("Create", Vector2(64, 232), 88)
	make.pressed.connect(create)
	panel.add_child(make)

	var back := Art.button("Back", Vector2(166, 232), 88)
	back.pressed.connect(func():
		if main.characters.is_empty():
			back_to_login()
		else:
			show_create(false))
	panel.add_child(back)

	# Authentic DFO V23 bottom row of 6 class portraits (code 00aad85a: y = 390, x = 33 + i * 96).
	portrait_buttons.clear()
	portrait_borders.clear()
	for i in ORDER.size():
		var first := 13 + i * 4
		var at := Vector2(33 + i * 96, 390)
		var border := ColorRect.new()
		border.color = Color(0.32, 0.85, 1.0, 0.9)
		border.position = at - Vector2(2, 2)
		border.size = Vector2(99, 62)
		border.mouse_filter = Control.MOUSE_FILTER_IGNORE
		border.visible = false
		create_page.add_child(border)
		portrait_borders.append(border)

		var pick := Art.picture_button(CREATE, [first, first + 1, first + 2, first + 3], at)
		pick.pressed.connect(show_job.bind(i))
		create_page.add_child(pick)
		portrait_buttons.append(pick)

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
	var target_pos := game.texture_offset(CREATE, i + 1)
	if slide_tween and slide_tween.is_valid():
		slide_tween.kill()
	if is_inside_tree() and create_page.visible:
		illustration.position = target_pos - Vector2(40, 0)
		illustration.modulate = Color(1, 1, 1, 0.35)
		slide_tween = create_tween().set_parallel(true)
		slide_tween.tween_property(illustration, "position", target_pos, 0.22).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
		slide_tween.tween_property(illustration, "modulate", Color.WHITE, 0.22)
	else:
		illustration.position = target_pos
		illustration.modulate = Color.WHITE

	logo.texture = Art.tex(CREATE, i + 7)
	logo.position = game.texture_offset(CREATE, i + 7)
	job_text.text = game.job_text(job)
	var meta: Array = CLASS_SUMMARY.get(job, ["Adventurer", ""])
	class_meta.text = "%s  -  %s" % [meta[0], meta[1]]
	figure.dress(game, job, 0, PackedInt32Array())

	for idx in ORDER.size():
		var first := 13 + idx * 4
		if idx < portrait_buttons.size():
			portrait_buttons[idx].texture_normal = Art.tex(CREATE, first + 1 if idx == i else first)
		if idx < portrait_borders.size():
			portrait_borders[idx].visible = (idx == i)


func create() -> void:
	report.text = ""
	Lessons.forget(name_field.text)
	game.create_character(name_field.text, job)
