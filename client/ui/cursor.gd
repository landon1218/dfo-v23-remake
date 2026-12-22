extends RefCounted
## The original's hand as the mouse cursor, from `interface/base.img`. It grows with the picture of the game.

const Art = preload("res://ui/art.gd")
const BASE = "interface/base.img"

## Frames of each cursor. Those with several move all the time.
const FRAMES = {
	"normal": [62],
	"down": [63],
	"buy": [64, 65, 66, 67],
	"sell": [68, 69, 70, 71],
	"repair": [9],
	"dismantle": [114, 115, 116, 117],
	"reinforce": [205, 206, 207, 208],
	"talk": [120, 121, 122, 123],
}
## How long each of them shows, in seconds. A guess.
const STEP = 0.15
## The tip of the finger.
const TIP = Vector2(1, 1)

static var made := {}
static var mode := "normal"
static var pressed := false
static var clock := 0.0
static var grown := Vector2.ONE
static var shown := ""


static func init() -> void:
	made.clear()
	mode = "normal"
	pressed = false
	shown = ""
	apply()


## The pictures have to go before the window does.
static func done() -> void:
	for shape in [Input.CURSOR_ARROW, Input.CURSOR_POINTING_HAND]:
		Input.set_custom_mouse_cursor(null, shape)
	made.clear()


static func set_mode(new_mode: String) -> void:
	if new_mode == mode:
		return
	mode = new_mode if FRAMES.has(new_mode) else "normal"
	clock = 0.0
	apply()


static func set_pressed(is_down: bool) -> void:
	if is_down == pressed:
		return
	pressed = is_down
	apply()


## `scale` is how many pixels of the screen one of the game takes.
static func set_scale(scale: Vector2) -> void:
	scale = scale.clamp(Vector2.ONE, Vector2(6, 6))
	if scale.is_equal_approx(grown):
		return
	grown = scale
	made.clear()
	shown = ""
	apply()


static func tick(delta: float) -> void:
	if FRAMES[mode].size() > 1:
		clock += delta
		apply()


static func apply() -> void:
	if not Art.game:
		return
	var frames: Array = FRAMES["down" if pressed and mode == "normal" else mode]
	var frame: int = frames[int(clock / STEP) % frames.size()]
	var key := str(frame)
	if key == shown:
		return
	if not made.has(key):
		made[key] = picture(frame)
	if not made[key]:
		return
	shown = key
	for shape in [Input.CURSOR_ARROW, Input.CURSOR_POINTING_HAND]:
		Input.set_custom_mouse_cursor(made[key], shape, (TIP * grown).floor())


## All frames of one cursor stand on the same sheet, so their offsets count.
static func picture(frame: int) -> Texture2D:
	var tex := Art.tex(BASE, frame)
	if not tex:
		return null
	var image := tex.get_image()
	if image.is_compressed():
		image.decompress()
	image.convert(Image.FORMAT_RGBA8)
	var corner := Vector2i(Art.offset(BASE, frame))
	var sheet := Image.create_empty(image.get_width() + corner.x, image.get_height() + corner.y, false, Image.FORMAT_RGBA8)
	sheet.blit_rect(image, Rect2i(Vector2i.ZERO, image.get_size()), corner)
	var size := Vector2i((Vector2(sheet.get_size()) * grown).round()).clampi(1, 256)
	sheet.resize(size.x, size.y, Image.INTERPOLATE_NEAREST)
	return ImageTexture.create_from_image(sheet)
