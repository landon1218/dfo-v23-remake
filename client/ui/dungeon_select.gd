extends Control
## The world map at a town's gate. Each dungeon has a file of its own with its sign: chosen, its
## glow, normal, its glow, locked, and what the harder ways lay over the chosen one.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const SELECT = "interface/selectdungeon.img"
const ARROWS = "interface/selectdungeon_.img"
const DIFF_NAMES = ["Normal", "Expert's Road", "Master's Road", "King's Road"]
## What opens each of them, by the original's tips.
const UNLOCK = ["", "Expert's Road: clear Normal first", "Master's Road: clear Expert, Rank B+", "King's Road: clear Master, Rank S+"]
const DIFF_COLORS = [
	Color(0.96, 0.96, 0.96),
	Color(0.32, 0.82, 1.0),
	Color(0.76, 0.42, 1.0),
	Color(1.0, 0.34, 0.28),
]

var hud: Control
var game: DfoGame
var list: Array[Dictionary] = []
var infos: Array[Dictionary] = []
var chosen := 0
var difficulty := 0
var background := TextureRect.new()
var signs := Control.new()

## What the dungeon is about, beside its sign.
var info_card := Panel.new()
var card_title := Art.label("", Vector2(8, 6), Color.WHITE, 14)
var card_meta := Art.label("", Vector2(8, 32))
var card_desc := Art.words(Vector2(8, 50), Vector2(204, 90))
var card_unlock := Art.field("", Vector2(8, 142), 204, Art.GOLD)

## What will be entered, over the buttons at the lower right.
var sel_badge := Art.field("", Vector2(436, 357), 192)
var unlock_tip := Art.label("Clearing a dungeon opens its next difficulty.", Vector2(30, 457), Art.GOLD)

## In Hell Mode a fiend waits in one of the rooms. Only some dungeons have it.
var hell := false
var hell_button: TextureButton

var enter_glow: TextureRect
var back_glow: TextureRect


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	background.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	background.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	background.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	add_child(background)

	# Authentic Map Select crest in top-right (`interface/selectdungeon_.img` frame 8).
	add_child(Art.pic(ARROWS, 8, Vector2(486, 8)))

	signs.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	signs.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(signs)

	info_card.size = Vector2(220, 162)
	info_card.mouse_filter = Control.MOUSE_FILTER_IGNORE
	info_card.add_theme_stylebox_override("panel", Art.flat(Color(0, 0, 0, 0.8), Color(0.2, 0.2, 0.2, 0.9)))
	add_child(info_card)
	card_title.size = Vector2(204, 20)
	card_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	info_card.add_child(card_title)
	var under := ColorRect.new()
	under.color = Color(0.5, 0.5, 0.5, 0.7)
	under.position = Vector2(8, 28)
	under.size = Vector2(204, 1)
	info_card.add_child(under)
	for node in [card_meta, card_desc, card_unlock]:
		node.mouse_filter = Control.MOUSE_FILTER_IGNORE
		info_card.add_child(node)

	mark("?", Vector2(12, 456), Color8(232, 160, 24))
	add_child(unlock_tip)
	var sel_bg := ColorRect.new()
	sel_bg.color = Color(0, 0, 0, 0.7)
	sel_bg.position = Vector2(416, 355)
	sel_bg.size = Vector2(216, 18)
	sel_bg.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(sel_bg)
	mark("E", Vector2(419, 357), Color8(40, 160, 60))
	add_child(sel_badge)

	enter_glow = Art.glow(SELECT, 19, Vector2(419, 372))
	enter_glow.visible = false
	add_child(enter_glow)
	var enter_button := Art.picture_button(SELECT, [17, 18, 18], Vector2(426, 382))
	enter_button.mouse_entered.connect(func(): enter_glow.visible = true)
	enter_button.mouse_exited.connect(func(): enter_glow.visible = false)
	enter_button.pressed.connect(enter)
	add_child(enter_button)

	hell_button = Art.picture_button(SELECT, [25, 26, 26, 29], Vector2(446, 326))
	hell_button.pressed.connect(turn_hell)
	add_child(hell_button)

	back_glow = Art.glow(SELECT, 22, Vector2(424, 418))
	back_glow.visible = false
	add_child(back_glow)
	var back := Art.picture_button(SELECT, [20, 21, 21], Vector2(431, 425))
	back.mouse_entered.connect(func(): back_glow.visible = true)
	back.mouse_exited.connect(func(): back_glow.visible = false)
	back.pressed.connect(close)
	add_child(back)

	for i in list.size():
		infos.append(game.dungeon(list[i].index))
		if list[i].difficulty >= 0:
			chosen = i
	choose(chosen)


## A letter in a small coloured square.
func mark(letter: String, at: Vector2, color: Color) -> void:
	var box := Art.boxed(Art.flat(color, Color.BLACK), at, Vector2(14, 14))
	box.add_child(Art.field(letter, Vector2(0, 0), 14, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))
	add_child(box)


func close() -> void:
	hud.dungeon_select = null
	queue_free()


func enter() -> void:
	if list.is_empty():
		return
	if list[chosen].difficulty >= 0:
		game.enter_dungeon(list[chosen].index, difficulty, hell)


func turn_hell() -> void:
	hell = not hell
	game.play_sound("MAP_SELECT")
	choose(chosen)


## Whether the chosen dungeon has a Hell Mode, and whether it is open: the button says what it does.
func show_hell() -> void:
	var state: int = int(list[chosen].get("hell", -1)) if int(list[chosen].difficulty) >= 0 else -1
	hell = hell and state > 0
	hell_button.visible = state >= 0
	hell_button.disabled = state == 0
	hell_button.texture_normal = Art.tex(SELECT, 27 if hell else 25)
	hell_button.texture_hover = Art.tex(SELECT, 28 if hell else 26)
	hell_button.texture_pressed = hell_button.texture_hover
	hell_button.tooltip_text = "Finish Grandis' quests to enter Hell Mode here." if state == 0 else "Hell Mode: an Evil Quelling Stone is needed. No more than 3 Tokens can be used."


func choose(i: int) -> void:
	if list.is_empty():
		return
	chosen = clampi(i, 0, list.size() - 1)
	show_hell()
	var max_diff: int = maxi(0, int(list[chosen].difficulty))
	difficulty = clampi(difficulty, 0, max_diff)
	background.texture = infos[chosen].map
	for child in signs.get_children():
		child.queue_free()
	for other in list.size():
		if other != chosen and infos[other].region == infos[chosen].region:
			add_sign(other)
	add_sign(chosen)

	var open: bool = int(list[chosen].difficulty) >= 0
	var min_lv: int = int(list[chosen].level)
	var cleared: int = int(list[chosen].get("cleared", -1))

	card_title.text = infos[chosen].name
	card_meta.text = "Lv. %d ~ %d        1 ~ 4 players" % [min_lv, min_lv + 3]

	card_desc.clear()
	if open:
		Art.say(card_desc, infos[chosen].text)
		var d_name: String = DIFF_NAMES[difficulty]
		var d_col: Color = DIFF_COLORS[difficulty]
		sel_badge.text = "%s - %s" % [infos[chosen].name, "Hell Mode, " + d_name if hell else d_name]
		sel_badge.add_theme_color_override("font_color", d_col)
		if infos[chosen].get("tower", false):
			card_unlock.text = ""
		elif max_diff < 3:
			card_unlock.text = UNLOCK[max_diff + 1]
			card_unlock.add_theme_color_override("font_color", Art.GOLD)
		else:
			card_unlock.text = "All open. Best: %s" % DIFF_NAMES[clampi(cleared, 0, 3)]
			card_unlock.add_theme_color_override("font_color", Color(0.45, 1.0, 0.55))
	else:
		card_desc.push_color(Art.BAD)
		card_desc.add_text("Character Level %d is required to enter this dungeon." % min_lv)
		card_desc.pop()
		sel_badge.text = "Level %d is required" % min_lv
		sel_badge.add_theme_color_override("font_color", Art.BAD)
		card_unlock.text = "Reach level %d to enter" % min_lv
		card_unlock.add_theme_color_override("font_color", Art.BAD)
	place_card()


## The card grows with its text, and stands where it hides least of the signs.
func place_card() -> void:
	var font := card_desc.get_theme_font("normal_font")
	var font_size := card_desc.get_theme_font_size("normal_font_size")
	var line := font.get_height(font_size) + card_desc.get_theme_constant("line_separation")
	var lines := ceilf(font.get_multiline_string_size(card_desc.get_parsed_text(), HORIZONTAL_ALIGNMENT_LEFT, 200, font_size).y / font.get_height(font_size))
	# No line is cut in half.
	card_desc.custom_minimum_size.y = minf(lines, floorf(194.0 / line)) * line + 6
	card_desc.size.y = card_desc.custom_minimum_size.y
	card_unlock.position.y = card_desc.position.y + card_desc.size.y + 2
	info_card.size.y = card_unlock.position.y + 20
	var high := info_card.size.y
	var corner: Vector2 = infos[chosen].corner
	var taken: Array[Rect2] = [Rect2(416, 324, 224, 126), Rect2(corner, Vector2(172, 100)), sign_box(chosen, 0)]
	for i in list.size():
		if i != chosen and infos[i].region == infos[chosen].region:
			taken.append(sign_box(i, 2))
	var best := INF
	for spot in [Vector2(corner.x - 230, corner.y - 30), Vector2(corner.x + 178, corner.y - 30), Vector2(corner.x - 24, corner.y - high - 8),
			Vector2(corner.x - 24, corner.y + 104), Vector2(corner.x - 230, corner.y - high), Vector2(corner.x + 178, corner.y - high),
			Vector2(corner.x - 230, corner.y + 60), Vector2(corner.x + 178, corner.y + 60), Vector2(12, 32), Vector2(408, 32)]:
		var at := Vector2(clampf(spot.x, 8, 632 - info_card.size.x), clampf(spot.y, 32, 448 - high)).round()
		var hidden := at.distance_to(corner) * 0.5
		for box in taken:
			hidden += Rect2(at, info_card.size).intersection(box).get_area()
		if hidden < best:
			best = hidden
			info_card.position = at


## Where a sign and its mark on the map are.
func sign_box(i: int, frame: int) -> Rect2:
	var file: String = infos[i].sign
	return Rect2(game.texture_offset(file, frame), Art.tex(file, frame).get_size())


func add_sign(i: int) -> void:
	var file: String = infos[i].sign
	var open: bool = int(list[i].difficulty) >= 0
	var is_chosen := (i == chosen)
	var frame := 4 if not open else (0 if is_chosen else 2)

	var hover_halo: TextureRect = null
	if open and is_chosen:
		signs.add_child(Art.glow(file, 1, game.texture_offset(file, 1)))
	elif open:
		hover_halo = Art.glow(file, 3, game.texture_offset(file, 3))
		hover_halo.visible = false
		signs.add_child(hover_halo)

	var node := Art.pic(file, frame, game.texture_offset(file, frame))
	if not open:
		node.modulate = Color(0.75, 0.75, 0.78, 0.88)
	node.mouse_filter = Control.MOUSE_FILTER_STOP
	if hover_halo:
		node.mouse_entered.connect(func(): hover_halo.visible = true)
		node.mouse_exited.connect(func(): hover_halo.visible = false)
	node.gui_input.connect(func(event):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			if event.double_click:
				enter()
			elif i != chosen:
				game.play_sound("MAP_SELECT")
				choose(i))
	signs.add_child(node)
	if not is_chosen or not open:
		return

	var corner: Vector2 = infos[i].corner
	if difficulty > 0:
		signs.add_child(Art.pic(file, 4 + difficulty, corner))

	# Every sign has a plate at its lower edge whose halves are just as large as the arrows.
	var last: int = int(list[i].difficulty)
	for way in [[-1, [10, 11, 12, 23], Vector2(61, 65), difficulty > 0], [1, [13, 14, 15, 24], Vector2(84, 65), difficulty < last]]:
		var arrow := Art.picture_button(SELECT, way[1], corner + way[2])
		arrow.disabled = not way[3]
		if way[3]:
			arrow.tooltip_text = DIFF_NAMES[difficulty + way[0]]
			arrow.pressed.connect(turn_difficulty.bind(way[0]))
		elif way[0] > 0 and last < 3 and not infos[chosen].get("tower", false):
			arrow.tooltip_text = UNLOCK[last + 1]
		signs.add_child(arrow)


func turn_difficulty(step: int) -> void:
	if list.is_empty():
		return
	var next := clampi(difficulty + step, 0, maxi(0, int(list[chosen].difficulty)))
	if next != difficulty:
		difficulty = next
		game.play_sound("MAP_SELECT")
		choose(chosen)


func _unhandled_input(event: InputEvent) -> void:
	if Controls.matches_nav(event, "up"):
		choose(posmod(chosen - 1, list.size()))
		game.play_sound("MAP_SELECT")
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "down"):
		choose(posmod(chosen + 1, list.size()))
		game.play_sound("MAP_SELECT")
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "left"):
		turn_difficulty(-1)
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "right"):
		turn_difficulty(1)
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "confirm"):
		enter()
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "cancel"):
		close()
		get_viewport().set_input_as_handled()
