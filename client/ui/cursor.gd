extends RefCounted
## Iconic DFO gauntlet mouse cursor loaded directly from `interface/base.img`.

const Art = preload("res://ui/art.gd")
const BASE = "interface/base.img"

## Frame indices verified from `interface/base.img`.
const FRAMES = {
	"normal": 61,
	"down": 62,
	"buy": 64,
	"sell": 68,
	"repair": 9,
	"dismantle": 114,
	"reinforce": 205,
	"talk": 120,
}

static var textures := {}
static var mode := "normal"
static var pressed := false
static var current_key := ""


static func init() -> void:
	textures.clear()
	mode = "normal"
	pressed = false
	current_key = ""
	for key in FRAMES:
		var tex := Art.tex(BASE, FRAMES[key])
		if tex:
			textures[key] = tex
	apply()


static func set_mode(new_mode: String) -> void:
	if new_mode == mode:
		return
	mode = new_mode if FRAMES.has(new_mode) else "normal"
	apply()


static func set_pressed(is_down: bool) -> void:
	if is_down == pressed:
		return
	pressed = is_down
	apply()


static func apply() -> void:
	var key := "down" if pressed and mode == "normal" else mode
	if key == current_key:
		return
	var tex: Texture2D = textures.get(key, textures.get("normal"))
	if not tex:
		return
	current_key = key
	var hotspot := Vector2(3, 2)
	if key == "talk":
		hotspot = Vector2(8, 8)
	Input.set_custom_mouse_cursor(tex, Input.CURSOR_ARROW, hotspot)
	Input.set_custom_mouse_cursor(tex, Input.CURSOR_POINTING_HAND, hotspot)
