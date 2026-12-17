extends Control
## Names over heads, and what people say.

const COLOURS = {"player": Color(1, 1, 1), "person": Color(0.55, 0.95, 0.55), "speech": Color(1, 1, 1)}
## The longest line of a speech, in pixels.
const WIDE = 150

var game: DfoGame


func _process(_delta: float) -> void:
	queue_redraw()


func _draw() -> void:
	var font := get_theme_default_font()
	for caption in game.captions():
		var at: Vector2 = caption.at.round()
		if caption.kind == "speech":
			bubble(font, at, caption.text)
			continue
		at.x -= round(font.get_string_size(caption.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x / 2)
		draw_string_outline(font, at, caption.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, 3, Color.BLACK)
		draw_string(font, at, caption.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, COLOURS[caption.kind])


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


static func backing() -> StyleBoxFlat:
	if not kept_bubble:
		kept_bubble = StyleBoxFlat.new()
		kept_bubble.bg_color = Color(0, 0, 0, 0.7)
		kept_bubble.set_corner_radius_all(4)
	return kept_bubble
