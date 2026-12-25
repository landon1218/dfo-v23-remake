extends Control
## Beaten: ten seconds to get up again with a Token. The words, the window and the digits are the original's
## (`interface/countdown.img`); where they stand on the screen is ours.

const Art = preload("res://ui/art.gd")
const Layer = preload("res://ui/layer.gd")
const COUNT = "interface/countdown.img"
const EPLP = "interface/eplp.img"
const DIGITS = 2
const WHITE = 14
const SLASH = 24
const GOLDEN = 25
## The window with its flashing edge, where the Tokens left stand, and where those used do if they are counted.
const PLAIN = [0, 1, Vector2(2, 2), Vector2(127, 42)]
const COUNTED = [40, 41, Vector2(2, 2), Vector2(127, 29), Vector2(134, 65)]
const HELL = [38, 39, Vector2(4, 42), Vector2(128, 63), Vector2(135, 99)]
const FLASH = 400
const MIDDLE = 320
const TOP = 226

var game: DfoGame
var hell := false
var word := Art.label("Your party fights on.", Vector2(MIDDLE - 160, 250), Art.GOLD)


func _ready() -> void:
	set_anchors_preset(PRESET_FULL_RECT)
	mouse_filter = MOUSE_FILTER_IGNORE
	Layer.over(self, draw_count)
	word.size = Vector2(320, 16)
	word.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	word.visible = false
	add_child(word)
	var town := Art.picture_button(EPLP, [9, 10, 11, 12], Vector2.ZERO)
	town.position = Vector2(MIDDLE - town.texture_normal.get_width() / 2.0, 366).round()
	town.pressed.connect(game.leave_dungeon)
	add_child(town)


func look() -> Array:
	return HELL if hell else COUNTED if game.countdown().get("most", 0) else PLAIN


func counting() -> bool:
	return game.countdown().get("left", 0.0) > 0


func draw_count(on: CanvasItem) -> void:
	var now := game.countdown()
	word.visible = not counting()
	if not counting():
		return
	var second := clampi(ceili(now.left) - 1, 0, 9)
	var digit := Art.tex(COUNT, DIGITS + second)
	Art.put(on, COUNT, DIGITS + second, Vector2(MIDDLE - digit.get_width() / 2.0, 124).round())
	var parts := look()
	var at := Vector2(MIDDLE - Art.tex(COUNT, parts[0]).get_width() / 2.0, TOP).round()
	Art.put(on, COUNT, parts[0], at)
	if Time.get_ticks_msec() % (FLASH * 2) < FLASH:
		Art.put(on, COUNT, parts[1], at + parts[2])
	number(on, WHITE, game.sheet().tokens, at + parts[3])
	if parts.size() > 4:
		var used: Vector2 = at + parts[4]
		used.x = number(on, GOLDEN, now.used, used)
		Art.put(on, COUNT, SLASH, used)
		number(on, GOLDEN, now.most, used + Vector2(19, 0))


## Returns where it ends.
func number(on: CanvasItem, zero: int, value: int, at: Vector2) -> float:
	for digit in str(maxi(value, 0)):
		Art.put(on, COUNT, zero + int(digit), at)
		at.x += Art.tex(COUNT, zero + int(digit)).get_width() + 1
	return at.x
