extends Control
## Names over heads, speech bubbles, and rarity-colored ground item name labels.

const Art = preload("res://ui/art.gd")
const COLOURS = {"player": Color(1, 1, 1), "enemy": Color(1, 0.45, 0.4), "person": Color(0.55, 0.95, 0.55), "speech": Color(1, 1, 1), "guild": Color(0.62, 0.86, 1)}
const MARKS = "interface/guild/usa_guildmark.img"
const GOLD_DROP = Color(1.0, 0.85, 0.28)
## The longest line of a speech, in pixels.
const WIDE = 150

var game: DfoGame
var show_item_names := true
var show_player_names := true
## Colours of the sides in a duel, by fighter.
var sides := {}


func _init() -> void:
	texture_filter = TEXTURE_FILTER_LINEAR


func _process(_delta: float) -> void:
	queue_redraw()


func _draw() -> void:
	if not game:
		return
	var font := get_theme_default_font()
	if show_item_names:
		draw_drops(font)
	for caption in game.captions():
		if caption.kind in ["player", "enemy", "guild"] and not show_player_names:
			continue
		var at: Vector2 = caption.at.round()
		if caption.kind == "speech":
			bubble(font, at, caption.text)
			continue
		at.x -= round(font.get_string_size(caption.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x / 2)
		if caption.get("mark", 0) > 0:
			# The mark stands before the name, and both in the middle.
			var mark := Art.tex(MARKS, caption.mark)
			at.x += roundf(mark.get_width() / 2.0) + 1
			draw_texture(mark, at - Vector2(mark.get_width() + 3, 11))
		draw_string_outline(font, at, caption.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, 2, Color.BLACK)
		var colour: Color = sides.get(caption.get("id", 0), COLOURS[caption.kind])
		draw_string(font, at, caption.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, colour)


func draw_drops(font: Font) -> void:
	var labels: Array = game.drop_labels()
	if labels.is_empty():
		return
	var placed: Array[Rect2] = []
	var pill_h := 17.0
	var ascent := font.get_ascent(11)
	for entry in labels:
		var text: String = entry.text
		var at: Vector2 = entry.at.round()
		var sz := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11)
		var w := sz.x + 10.0
		var box := Rect2(Vector2(clampf(roundf(at.x - w * 0.5), 2.0, 638.0 - w), at.y - pill_h), Vector2(w, pill_h))
		# Stack cleanly upward if another drop label overlaps this one.
		var tries := 0
		while tries < 10:
			var hit := false
			for other in placed:
				if box.intersects(other):
					box.position.y = other.position.y - pill_h - 1.0
					hit = true
					break
			if not hit:
				break
			tries += 1
		box.position.y = maxf(box.position.y, 2.0)
		placed.append(box)
		var col: Color = GOLD_DROP if entry.gold else Art.RARITY[clampi(int(entry.rarity), 0, Art.RARITY.size() - 1)]
		draw_style_box(drop_backing(), box)
		var tx := Vector2(box.position.x + 5.0, box.position.y + 2.0 + ascent)
		draw_string_outline(font, tx, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, 2, Color(0, 0, 0, 0.95))
		draw_string(font, tx, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, col)


func bubble(font: Font, at: Vector2, text: String) -> void:
	var area := font.get_multiline_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, WIDE, 11)
	var box := Rect2((at - Vector2(area.x / 2 + 5, area.y + 10)).round(), area + Vector2(10, 6))
	box.position.x = clampf(box.position.x, 2, 638 - box.size.x)
	box.position.y = maxf(box.position.y, 2)
	draw_style_box(backing(), box)
	var middle: float = clampf(at.x, box.position.x + 8, box.end.x - 8)
	draw_colored_polygon([Vector2(middle - 4, box.end.y), Vector2(middle + 4, box.end.y), Vector2(middle, box.end.y + 5)], Color(0, 0, 0, 0.7))
	draw_multiline_string(font, box.position + Vector2(5, 3 + font.get_ascent(11)), text, HORIZONTAL_ALIGNMENT_LEFT, WIDE, 11)


static var kept_bubble: StyleBoxFlat
static var kept_drop: StyleBoxFlat


static func backing() -> StyleBoxFlat:
	if not kept_bubble:
		kept_bubble = StyleBoxFlat.new()
		kept_bubble.bg_color = Color(0, 0, 0, 0.7)
		kept_bubble.set_corner_radius_all(4)
	return kept_bubble


static func drop_backing() -> StyleBoxFlat:
	if not kept_drop:
		kept_drop = StyleBoxFlat.new()
		kept_drop.bg_color = Color(0, 0, 0, 0.8)
		kept_drop.border_color = Color(0.45, 0.45, 0.45, 0.9)
		kept_drop.set_border_width_all(1)
		kept_drop.set_corner_radius_all(3)
		kept_drop.anti_aliasing = false
	return kept_drop
