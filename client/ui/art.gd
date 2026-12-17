extends RefCounted
## Interface pieces made from the original client's pictures.

const COMMON = "interface/windowcommon.img"

static var game: DfoGame
static var kept := {}
static var made_theme: Theme

const GOLD = Color(0.91, 0.79, 0.53)
const DIM = Color(0.62, 0.62, 0.66)
const BAD = Color(1.0, 0.36, 0.3)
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
	node.add_theme_font_size_override("font_size", size)
	return node


static func button(text: String, at := Vector2.ZERO, wide := 70.0) -> Button:
	var node := Button.new()
	node.text = text
	node.position = at
	# Not before it has its font, or it stays as high as that of Godot needs.
	node.ready.connect(func(): node.size = Vector2(wide, 21))
	node.focus_mode = Control.FOCUS_NONE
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


## The original builds windows from nine small pictures; join them into one that stretches.
static func window_box() -> StyleBoxTexture:
	var whole := Image.create_empty(34, 35, false, Image.FORMAT_RGBA8)
	var y := 0
	for row in 3:
		var x := 0
		for column in 3:
			var part: Image = tex(COMMON, row * 3 + column).get_image()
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


static func theme() -> Theme:
	if made_theme:
		return made_theme
	var font := SystemFont.new()
	font.font_names = PackedStringArray(["Tahoma", "Verdana", "DejaVu Sans"])
	var t := Theme.new()
	t.default_font = font
	t.default_font_size = 11
	for pair in [["normal", 12], ["hover", 13], ["pressed", 14], ["disabled", 15]]:
		var box := stretched(tex(COMMON, pair[1]), 5)
		box.content_margin_top = 1
		box.content_margin_bottom = 1
		t.set_stylebox(pair[0], "Button", box)
	t.set_stylebox("focus", "Button", StyleBoxEmpty.new())
	t.set_color("font_disabled_color", "Button", DIM)
	t.set_stylebox("panel", "Panel", window_box())
	t.set_stylebox("panel", "PanelContainer", window_box())
	var ink := Color(0.04, 0.05, 0.08, 0.9)
	t.set_stylebox("normal", "LineEdit", flat(ink, Color(0.35, 0.36, 0.42)))
	t.set_stylebox("focus", "LineEdit", flat(Color(0, 0, 0, 0), Color(0.18, 0.55, 0.95)))
	for bar in [["scroll", Color(0, 0, 0, 0.5)], ["grabber", Color(0.35, 0.38, 0.46)], ["grabber_highlight", Color(0.45, 0.5, 0.6)], ["grabber_pressed", Color(0.55, 0.6, 0.7)]]:
		var box := flat(bar[1])
		box.set_content_margin_all(3)
		t.set_stylebox(bar[0], "VScrollBar", box)
	t.set_stylebox("panel", "TooltipPanel", flat(Color(0.02, 0.03, 0.06, 0.94), Color(0.5, 0.43, 0.3)))
	t.set_color("font_color", "TooltipLabel", Color.WHITE)
	t.set_font_size("font_size", "TooltipLabel", 11)
	t.set_constant("line_spacing", "Label", 1)
	made_theme = t
	return t


## A window with a title, a close button, and dragging by its top edge.
static func window(title: String, at: Vector2, size: Vector2) -> Panel:
	return furnish(Panel.new(), title, at, size)


static func furnish(node: Panel, title: String, at: Vector2, size: Vector2) -> Panel:
	node.position = at
	node.size = size
	var caption := label(title, Vector2(0, 4), GOLD)
	caption.size = Vector2(size.x, 16)
	caption.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	node.add_child(caption)
	var close := picture_button(COMMON, [42, 43, 44, 45], Vector2(size.x - 18, 8))
	close.pressed.connect(node.hide)
	node.add_child(close)
	node.gui_input.connect(func(event: InputEvent):
		if event is InputEventMouseMotion and event.button_mask & MOUSE_BUTTON_MASK_LEFT:
			var room: Vector2 = node.get_viewport_rect().size - node.size
			node.position = (node.position + event.relative).clamp(Vector2.ZERO, room))
	return node
