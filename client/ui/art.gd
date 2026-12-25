extends RefCounted
## Interface pieces made from the original client's pictures.

const COMMON = "interface/windowcommon.img"
const QUEST = "interface/quest/reformquestwindow.img"

static var game: DfoGame
static var kept := {}
static var made_theme: Theme

const GOLD = Color(0.91, 0.79, 0.53)
const DIM = Color(0.62, 0.62, 0.66)
const BAD = Color(1.0, 0.36, 0.3)
## The first of the titles that the best duelists have in the place of a rank.
const TITLE = 30
## Common to legendary, as the original colours item names.
const RARITY = [Color.WHITE, Color(0.41, 0.84, 0.93), Color(0.70, 0.42, 1.0), Color(1.0, 0.0, 0.94), Color(1.0, 0.69, 0.0), Color(1.0, 0.4, 0.4)]


static func tex(file: String, frame: int) -> Texture2D:
	var key := "%s %d" % [file, frame]
	if not kept.has(key):
		kept[key] = game.texture(file, frame)
	return kept[key]


## A picture as a node. Its place is the corner given.
static func pic(file: String, frame: int, at := Vector2.ZERO) -> TextureRect:
	var node := TextureRect.new()
	node.texture = tex(file, frame)
	node.position = at
	node.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return node


## A picture made as large as `size`. It only takes that size once it is there.
static func sized(file: String, frame: int, at: Vector2, size: Vector2) -> TextureRect:
	var node := pic(file, frame, at)
	node.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	node.ready.connect(func(): node.size = size)
	return node


## Some pictures are light on black, to be added to what is behind them.
static func glow(file: String, frame: int, at := Vector2.ZERO) -> TextureRect:
	var node := pic(file, frame, at)
	node.material = CanvasItemMaterial.new()
	(node.material as CanvasItemMaterial).blend_mode = CanvasItemMaterial.BLEND_MODE_ADD
	return node


## Draw a picture with its own offset, as the original does. `size` stretches it from its left edge.
static func put(on: CanvasItem, file: String, frame: int, at: Vector2, alpha := 1.0, size := Vector2.ONE) -> void:
	var picture := tex(file, frame)
	if picture and alpha > 0 and size.x > 0:
		var place := at + offset(file, frame) * size
		on.draw_texture_rect(picture, Rect2(place, picture.get_size() * size), false, Color(1, 1, 1, alpha))


## The same, turned and resized about `middle`, a point on the picture.
static func turn(on: CanvasItem, file: String, frame: int, at: Vector2, middle: Vector2, angle: float, size := 1.0, alpha := 1.0) -> void:
	on.draw_set_transform(at + middle, angle, Vector2(size, size))
	on.draw_texture(tex(file, frame), -middle, Color(1, 1, 1, alpha))
	on.draw_set_transform(Vector2.ZERO)


static var offsets := {}


static func offset(file: String, frame: int) -> Vector2:
	var key := "%s %d" % [file, frame]
	if not offsets.has(key):
		offsets[key] = game.texture_offset(file, frame)
	return offsets[key]


## Which of `interface/pvp_ranksmall.img` a duel rank has: the titles above all ranks come in black and with a glow.
static func small_rank(rank: int) -> int:
	return rank if rank < TITLE else TITLE + 1 + (rank - TITLE) * 2


## The same for `interface/pvp_result.img`.
static func large_rank(rank: int) -> int:
	return rank if rank < TITLE else 46 + rank - TITLE


## A number from pictures of digits, `zero` being the first, with `gap` pixels between them.
## It starts at `at`, or ends there if `to_left`. Returns how wide it is.
static func number(on: CanvasItem, file: String, zero: int, value: int, at: Vector2, gap: int, to_left := false, alpha := 1.0) -> float:
	var digits := str(maxi(value, 0))
	var wide := 0.0
	for digit in digits:
		wide += canvas(file, zero + int(digit)) + gap
	if to_left:
		at.x -= wide
	for digit in digits:
		put(on, file, zero + int(digit), at, alpha)
		at.x += canvas(file, zero + int(digit)) + gap
	return wide


static var canvases := {}


## How wide a picture is with the space around it.
static func canvas(file: String, frame: int) -> float:
	var key := "%s %d" % [file, frame]
	if not canvases.has(key):
		canvases[key] = game.texture_canvas(file, frame).x
	return canvases[key]


static func label(text := "", at := Vector2.ZERO, color := Color.WHITE, size := 11) -> Label:
	var node := Label.new()
	node.text = text
	node.position = at
	node.add_theme_color_override("font_color", color)
	# There is but one size of letters in the original.
	node.add_theme_font_size_override("font_size", size if size > 12 else 11)
	node.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.9))
	node.add_theme_constant_override("shadow_offset_x", 1)
	node.add_theme_constant_override("shadow_offset_y", 1)
	node.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return node


## A label of a fixed width, whose text is cut off with dots if it is too long.
static func field(text: String, at: Vector2, wide: float, color := Color.WHITE, side := HORIZONTAL_ALIGNMENT_LEFT) -> Label:
	var node := label(text, at, color)
	node.horizontal_alignment = side
	node.clip_text = true
	node.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	node.custom_minimum_size.x = wide
	# Until it has its font it stays as wide as its text would be in that of Godot.
	node.size = Vector2(wide, 14)
	node.ready.connect(func(): node.size.x = wide)
	return node


## A black line to write in.
static func input(at: Vector2, wide: float, hint := "", most := 32) -> LineEdit:
	var node := LineEdit.new()
	node.placeholder_text = hint
	node.max_length = most
	node.position = at
	node.custom_minimum_size.x = wide
	node.ready.connect(func(): node.size = Vector2(wide, 19))
	return node


static func button(text: String, at := Vector2.ZERO, wide := 70.0) -> Button:
	var node := Button.new()
	node.text = text
	node.position = at
	# Not before it has its font, or it stays as high as that of Godot needs.
	node.ready.connect(func(): node.size = Vector2(wide, 23))
	node.custom_minimum_size.x = wide
	node.focus_mode = Control.FOCUS_NONE
	node.clip_text = true
	node.pressed.connect(click)
	return node


static func click() -> void:
	game.play_sound("CLICK_BUTTON1")


## A button drawn with four of the original's pictures: normal, under the mouse, down, off.
static func picture_button(file: String, frames: Array, at := Vector2.ZERO) -> TextureButton:
	var node := TextureButton.new()
	node.texture_normal = tex(file, frames[0])
	node.texture_hover = tex(file, frames[1])
	node.texture_pressed = tex(file, frames[2])
	if frames.size() > 3:
		node.texture_disabled = tex(file, frames[3])
	node.position = at
	node.focus_mode = Control.FOCUS_NONE
	node.pressed.connect(click)
	return node


static func stretched(texture: Texture2D, margin: float) -> StyleBoxTexture:
	var box := StyleBoxTexture.new()
	box.texture = texture
	box.set_texture_margin_all(margin)
	box.set_content_margin_all(4)
	return box


## A picture among empty space as large as `size`, at its own place in it.
static func padded(file: String, frame: int, size: Vector2i, at := Vector2i.ZERO) -> Texture2D:
	var key := "%s %d %s %s" % [file, frame, size, at]
	if not kept.has(key):
		var part := tex(file, frame).get_image()
		part.convert(Image.FORMAT_RGBA8)
		var whole := Image.create_empty(size.x, size.y, false, Image.FORMAT_RGBA8)
		whole.blit_rect(part, Rect2i(Vector2i.ZERO, part.get_size()), Vector2i(offset(file, frame)) + at)
		kept[key] = ImageTexture.create_from_image(whole)
	return kept[key]


## The original builds windows from nine small pictures; join them into one that stretches.
static func window_box(first := 0) -> StyleBoxTexture:
	var whole := Image.create_empty(34, 35, false, Image.FORMAT_RGBA8)
	var y := 0
	for row in 3:
		var x := 0
		for column in 3:
			var part: Image = tex(COMMON, first + row * 3 + column).get_image()
			whole.blit_rect(part, Rect2i(Vector2i.ZERO, part.get_size()), Vector2i(x, y))
			x += 12 if column == 1 else 11
		y += 11 if row == 0 else 13
	return stretched(ImageTexture.create_from_image(whole), 11)


static func flat(color: Color, border := Color.TRANSPARENT) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = color
	box.border_color = border
	box.set_border_width_all(1 if border.a > 0 else 0)
	box.set_content_margin_all(4)
	return box


static var boxes := {}


## A stretching box from one picture, made once.
static func box_of(file: String, frame: int, margin := 4.0) -> StyleBoxTexture:
	var key := "%s %d %s" % [file, frame, margin]
	if not boxes.has(key):
		boxes[key] = stretched(tex(file, frame), margin)
	return boxes[key]


## A dark hollow in a window, in which lists and texts stand.
static func well(at: Vector2, size: Vector2) -> Panel:
	return boxed(box_of(QUEST, 6), at, size)


## A lighter bar, as the original has under each entry of a list.
static func bar(at: Vector2, size: Vector2) -> Panel:
	return boxed(box_of(COMMON, 46 if size.y < 30 else 26), at, size)


static func boxed(box: StyleBox, at: Vector2, size: Vector2) -> Panel:
	var node := Panel.new()
	node.add_theme_stylebox_override("panel", box)
	node.position = at
	node.size = size
	node.custom_minimum_size = size
	node.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return node


## An entry of a list that can be chosen: blue light around it if it is, or under the mouse.
static func entry(size: Vector2, chosen: bool, act: Callable, twice := Callable()) -> Panel:
	var node := bar(Vector2.ZERO, size)
	node.mouse_filter = Control.MOUSE_FILTER_PASS
	var light := boxed(box_of(COMMON, 47 if size.y < 30 else 27, 5), Vector2.ZERO, size)
	light.visible = chosen
	light.name = "Light"
	node.add_child(light)
	node.mouse_entered.connect(func(): light.show())
	node.mouse_exited.connect(func(): light.visible = chosen)
	node.gui_input.connect(func(event: InputEvent):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			node.accept_event()
			if event.double_click and twice.is_valid():
				twice.call()
			else:
				click()
				act.call())
	return node


## A black panel at the edge of the original's scrolling lists comes with this container.
static func scroller(at: Vector2, size: Vector2, inside: Control) -> ScrollContainer:
	var node := ScrollContainer.new()
	node.position = at
	node.size = size
	node.custom_minimum_size = size
	node.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	node.add_child(inside)
	return node


## So much time in words.
static func span(seconds: int) -> String:
	if seconds >= 86400:
		return "%d days %d hours" % [seconds / 86400, seconds / 3600 % 24]
	if seconds >= 3600:
		return "%d hours %d minutes" % [seconds / 3600, seconds / 60 % 60]
	return "%d:%02d minutes" % [seconds / 60, seconds % 60]


static func column(gap := 2) -> VBoxContainer:
	var node := VBoxContainer.new()
	node.add_theme_constant_override("separation", gap)
	return node


static func empty(node: Node) -> void:
	for child in node.get_children():
		node.remove_child(child)
		child.queue_free()


static func words(at: Vector2, size: Vector2) -> RichTextLabel:
	var node := RichTextLabel.new()
	node.position = at
	node.size = size
	node.custom_minimum_size = size
	node.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.9))
	return node


static func say(on: RichTextLabel, text: String, color := Color.WHITE) -> void:
	on.push_color(color)
	on.add_text(text)
	on.pop()


## The two golden lines the original draws between parts of a window.
static func rule(at: Vector2, long: float) -> Control:
	var node := ColorRect.new()
	node.color = Color.BLACK
	node.position = at
	node.size = Vector2(long, 3)
	node.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var gold := ColorRect.new()
	gold.color = Color8(99, 82, 41)
	gold.position.y = 1
	gold.size = Vector2(long, 1)
	gold.mouse_filter = Control.MOUSE_FILTER_IGNORE
	node.add_child(gold)
	return node


static func checkbox(at: Vector2, on: bool, act: Callable) -> TextureButton:
	var node := TextureButton.new()
	node.toggle_mode = true
	node.button_pressed = on
	node.texture_normal = padded(COMMON, 49, Vector2i(16, 15))
	node.texture_hover = padded(COMMON, 50, Vector2i(16, 15))
	node.texture_pressed = padded(COMMON, 51, Vector2i(16, 15))
	node.position = at
	node.focus_mode = Control.FOCUS_NONE
	node.toggled.connect(func(now): 
		click()
		act.call(now))
	return node


static var made_fonts := {}


## Letters of the size of the original's, drawn as finely as the screen allows.
static func font(weight := 400) -> Font:
	if not made_fonts.has(weight):
		var made := SystemFont.new()
		made.font_names = PackedStringArray(["Tahoma", "Verdana", "DejaVu Sans", "Liberation Sans", "Arial"])
		made.font_weight = weight
		made.antialiasing = TextServer.FONT_ANTIALIASING_GRAY
		made.subpixel_positioning = TextServer.SUBPIXEL_POSITIONING_AUTO
		made.hinting = TextServer.HINTING_LIGHT
		# 0 is that of the window.
		made.oversampling = 0.0
		made_fonts[weight] = made
	return made_fonts[weight]


static func theme() -> Theme:
	if made_theme:
		return made_theme
	var t := Theme.new()
	t.default_font = font()
	t.default_font_size = 11
	for pair in [["normal", 12], ["hover", 13], ["pressed", 14], ["disabled", 15]]:
		for kind in ["Button", "OptionButton"]:
			var box := stretched(tex(COMMON, pair[1]), 5)
			box.content_margin_top = 2
			box.content_margin_bottom = 3
			t.set_stylebox(pair[0], kind, box)
	t.set_stylebox("focus", "Button", StyleBoxEmpty.new())
	t.set_color("font_color", "Button", Color(0.9, 0.94, 1.0))
	t.set_color("font_hover_color", "Button", Color.WHITE)
	t.set_color("font_pressed_color", "Button", Color(0.9, 0.94, 1.0))
	t.set_color("font_disabled_color", "Button", Color(0.55, 0.55, 0.55))
	t.set_color("font_outline_color", "Button", Color(0, 0, 0, 0.7))
	t.set_constant("outline_size", "Button", 2)
	t.set_stylebox("panel", "Panel", window_box())
	t.set_stylebox("panel", "PanelContainer", window_box())
	var line := flat(Color(0, 0, 0, 0.85), Color8(99, 82, 41))
	line.content_margin_left = 5
	line.content_margin_right = 5
	line.content_margin_top = 1
	line.content_margin_bottom = 2
	var lit: StyleBoxFlat = line.duplicate()
	lit.border_color = Color8(24, 113, 222)
	t.set_stylebox("normal", "LineEdit", line)
	t.set_stylebox("focus", "LineEdit", lit)
	t.set_stylebox("read_only", "LineEdit", line)
	t.set_constant("minimum_character_width", "LineEdit", 0)
	t.set_color("font_color", "LineEdit", Color.WHITE)
	t.set_color("font_placeholder_color", "LineEdit", Color(0.5, 0.5, 0.5))
	t.set_color("caret_color", "LineEdit", Color.WHITE)
	# A list to choose from is a black field with an arrow in a blue square at its end.
	for state in ["normal", "hover", "pressed", "disabled", "focus"]:
		var box: StyleBoxFlat = (lit if state in ["hover", "pressed"] else line).duplicate()
		box.content_margin_right = 20
		t.set_stylebox(state, "OptionButton", box if state != "focus" else StyleBoxEmpty.new())
	t.set_icon("arrow", "OptionButton", tex(COMMON, 59))
	t.set_constant("arrow_margin", "OptionButton", 1)
	t.set_constant("outline_size", "OptionButton", 0)
	t.set_color("font_color", "OptionButton", Color.WHITE)
	t.set_stylebox("panel", "PopupMenu", flat(Color(0.02, 0.03, 0.05, 0.97), Color8(99, 82, 41)))
	t.set_stylebox("hover", "PopupMenu", flat(Color(0.05, 0.25, 0.5)))
	t.set_constant("v_separation", "PopupMenu", 2)
	for icon in ["radio_checked", "radio_unchecked", "checked", "unchecked"]:
		t.set_icon(icon, "PopupMenu", padded(COMMON, 117, Vector2i(1, 1), Vector2i(5, 5)))
	for kind in ["VScrollBar"]:
		var way := flat(Color(0, 0, 0, 0.55))
		way.set_content_margin_all(0)
		way.content_margin_left = 4.5
		way.content_margin_right = 4.5
		t.set_stylebox("scroll", kind, way)
		t.set_stylebox("scroll_focus", kind, way)
		for pair in [["grabber", 20], ["grabber_highlight", 21], ["grabber_pressed", 21]]:
			var grip := stretched(tex(COMMON, pair[1]), 3)
			grip.set_content_margin_all(4.5)
			t.set_stylebox(pair[0], kind, grip)
		for pair in [["decrement", 16], ["decrement_highlight", 17], ["decrement_pressed", 18], ["increment", 22], ["increment_highlight", 23], ["increment_pressed", 24]]:
			t.set_icon(pair[0], kind, tex(COMMON, pair[1]))
	var hint := flat(Color(0, 0, 0, 0.82), Color(0.3, 0.3, 0.3, 0.9))
	hint.set_corner_radius_all(3)
	hint.anti_aliasing = false
	hint.content_margin_left = 6
	hint.content_margin_right = 6
	t.set_stylebox("panel", "TooltipPanel", hint)
	t.set_color("font_color", "TooltipLabel", Color.WHITE)
	t.set_font_size("font_size", "TooltipLabel", 11)
	t.set_constant("line_spacing", "Label", 1)
	t.set_constant("line_separation", "RichTextLabel", 2)
	t.set_font_size("normal_font_size", "RichTextLabel", 11)
	made_theme = t
	return t


## The medallions of the windows, in `interface/newwindowui/titleaccessory.img`.
enum {BAG, SKILL, WEAPON, PARTY, DUEL, MAIL, LOCK, KEYS, GUILD, ME, QUESTS, EPIC, FRIENDS, AUCTION, QUICK, PAPER, TOOLS}


## A window with a title, a close button, and dragging by its title.
static func window(title: String, at: Vector2, size: Vector2, icon := -1) -> Panel:
	return furnish(Panel.new(), title, at, size, icon)


static func caption(node: Control) -> Label:
	return node.get_meta("caption")


static func furnish(node: Panel, title: String, at: Vector2, size: Vector2, icon := -1) -> Panel:
	node.position = at
	node.size = size
	node.custom_minimum_size = size
	node.set_meta("plate", true)
	if icon < 0:
		node.add_theme_stylebox_override("panel", window_box(97))
	var plate: Control = load("res://ui/plate.gd").new()
	plate.window = node
	plate.icon = icon
	node.add_child(plate)
	var words := label(title)
	words.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	words.clip_text = true
	plate.add_child(words)
	node.set_meta("caption", words)
	var close := picture_button(COMMON, [42, 43, 44, 45])
	close.pressed.connect(node.hide)
	close.name = "Close"
	plate.add_child(close)
	var fit := func():
		if not is_instance_valid(plate):
			return
		words.position = Vector2(30, 10) if icon >= 0 else Vector2(12, 5)
		words.size = Vector2(plate.size.x - words.position.x * 2, 15)
		close.position = Vector2(plate.size.x - 22, 14) if icon >= 0 else Vector2(plate.size.x - 19, 9)
	plate.resized.connect(fit)
	fit.call_deferred()
	return node
