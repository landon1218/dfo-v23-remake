extends Control
## The enemy last hit: frame, face, kind, name and health, at the top left.
## Places, sizes and times are those of the original (its code at 009b01f0 and 009a5200).

const Art = preload("res://ui/art.gd")
const BASE = "interface/base.img"
const KINDS = "common/etc/category.img"
const DIGITS = "common/etc/combo.img"
## Pixels of health in one layer of the bar.
const LAYER = 475
## A piece just lost flashes this long, and after that starts to run out.
const FLASH = 500

## How each rank looks: the frame and its place, where it is cut and the end put on,
## the bar's place and first colour, and the place of the writing.
const PLAIN = {frame = 92, at = Vector2(4, 39), bar = Vector2(33, 56), end = 98, cap = Vector2(33, 54), colour = 93, text = Vector2(35, 38), count = 33}
const NAMED = {frame = 106, at = Vector2(2, 37), bar = Vector2(38, 56), end = 107, cap = Vector2(38, 53), colour = 93, text = Vector2(36, 37), count = 33}
const BOSS = {frame = 135, at = Vector2(2, 37), bar = Vector2(35, 40), end = 136, cap = Vector2(35, 37), colour = 137, text = Vector2(39, 45), count = 43}

var game: DfoGame
var foe := {}
var look := PLAIN
var health := 0
## Pieces lost, the newest first: how far the health reached, and when it was lost.
var lost := []
var dead_since := 0


func _process(_delta: float) -> void:
	var now := game.target()
	var time := Time.get_ticks_msec()
	if not now.is_empty() and now.id != foe.get("id", -1):
		if now.hp <= 0:
			now = {}
		else:
			foe = now
			look = [PLAIN, NAMED, NAMED, BOSS][now.rank]
			health = now.now
			lost.clear()
			dead_since = 0
	if foe.is_empty():
		return
	if now.get("id", -1) == foe.id:
		if now.now < health:
			lost.push_front([health, time])
		elif now.now > health:
			lost = lost.filter(func(piece): return piece[0] > now.now)
		health = now.now
	elif health > 0:
		# It is gone, though not dead: somewhere else.
		foe = {}
	if health == 0 and not foe.is_empty():
		if dead_since == 0:
			dead_since = time
		elif time - dead_since > 1000 and lost.is_empty():
			foe = {}
	queue_redraw()


func _draw() -> void:
	if foe.is_empty():
		return
	var time := Time.get_ticks_msec()
	var width := mini(foe.long, LAYER)
	var frame := Art.tex(BASE, look.frame)
	var shown := minf(look.cap.x + width - look.at.x, frame.get_width())
	draw_texture_rect_region(frame, Rect2(look.at, Vector2(shown, frame.get_height())), Rect2(0, 0, shown, frame.get_height()))
	draw_texture(Art.tex(BASE, look.end), look.cap + Vector2(width, 0))
	if foe.face is Texture2D:
		draw_texture_rect(foe.face, Rect2(6, 41, 24, 24), false)
	if dead_since and (time - dead_since) / 250 % 2 == 0:
		draw_texture(Art.tex(BASE, 91), Vector2(6, 41))
	draw_health(time)
	var x: float = look.text.x
	for kind in foe.kinds:
		var picture := Art.tex(KINDS, kind)
		draw_texture(picture, Vector2(x, look.text.y))
		x += picture.get_width() + 1
	var font := get_theme_default_font()
	var at := Vector2(x + 2, look.text.y + 12)
	var text := "Lv%d %s" % [foe.level, foe.name]
	draw_string_outline(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, 2, Color.BLACK)
	draw_string(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11)


func draw_health(time: int) -> void:
	var layers := piece(0, health, Color.WHITE)
	var from := health
	var i := 0
	while i < lost.size() and time - lost[i][1] < FLASH:
		layers = piece(from, lost[i][0], Color(0.59, 0.59, 0.59), 1.0 - (time - lost[i][1]) / float(FLASH))
		from = lost[i][0]
		i += 1
	if i < lost.size():
		# What was lost longer ago runs out at 200 pixels a second, or quicker if there is much.
		var oldest: Array = lost.back()
		var part: float = (time - oldest[1] - FLASH) / float(mini(foe.long * 5, 6000))
		var left: int = oldest[0] - int(foe.long * part)
		if left > from:
			layers = piece(from, left, Color(0.59, 0.59, 0.59))
		else:
			lost.resize(i)
	if layers > 0:
		var place := Vector2(486, look.count)
		for digit in str(layers + 1).reverse():
			draw_texture(Art.tex(DIGITS, 33 + int(digit)), place)
			place.x -= 17
		draw_texture(Art.tex(DIGITS, 176), place)


## Part of the health bar, which lies in layers of different colours over each other.
## Returns the topmost layer.
func piece(from: int, to: int, tint: Color, flash := 0.0) -> int:
	if to <= from:
		return maxi(to - 1, 0) / LAYER
	var low := maxi(from - 1, 0) / LAYER
	var top := maxi(to - 1, 0) / LAYER
	var start := from - low * LAYER
	var end := to - top * LAYER
	if low == top:
		strip(start, end, top, tint, flash)
	else:
		# The rest of the layer below, as far as the top one does not hide it.
		strip(maxi(start, end) if low == top - 1 else end, LAYER, top - 1, tint, flash)
		strip(0, end, top, tint, flash)
	return top


func strip(from: int, to: int, layer: int, tint: Color, flash: float) -> void:
	if to <= from:
		return
	var picture := Art.tex(BASE, look.colour + layer % 5)
	if look != BOSS:
		var part := Rect2(from, 0, to - from, picture.get_height())
		draw_texture_rect_region(picture, Rect2(look.bar + Vector2(from, 0), part.size), part, tint)
	else:
		# A boss's bar is a pattern that runs to the left.
		var x := -(Time.get_ticks_msec() / 50 % 38)
		while x < to:
			var left := maxi(x, from)
			var right := mini(x + picture.get_width(), to)
			if right > left:
				var part := Rect2(left - x, 0, right - left, picture.get_height())
				draw_texture_rect_region(picture, Rect2(look.bar + Vector2(left, 0), part.size), part, tint)
			x += 38
	if flash > 0:
		draw_rect(Rect2(look.bar + Vector2(from, 0), Vector2(to - from, picture.get_height())), Color(1, 1, 1, flash))
