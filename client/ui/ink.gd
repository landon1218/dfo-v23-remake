extends Control
## The words of a drawing, above it. They are smooth where its pictures are not: the window
## stretches both, and letters that are not whole pixels large come out ragged otherwise.

const NAME = "Ink"

var words: Array[Array] = []


func _init() -> void:
	name = NAME
	mouse_filter = MOUSE_FILTER_IGNORE
	texture_filter = TEXTURE_FILTER_LINEAR


## The words of what `on` is about to draw, with those of the last time gone.
static func over(on: Control) -> Control:
	var ink: Control = on.get_node_or_null(NAME)
	if not ink:
		ink = new()
		on.add_child(ink)
		on.move_child(ink, 0)
	ink.words.clear()
	ink.queue_redraw()
	return ink


## With a dark edge if `edge` is not 0, and else a shadow.
func write(text: String, at: Vector2, color := Color.WHITE, edge := 2, wide := -1.0, size_of := 11, slant := 0.0) -> void:
	words.append([text, at, color, edge, wide, size_of, slant])


func _draw() -> void:
	var font := get_theme_default_font()
	for one in words:
		var dark := Color(0, 0, 0, one[2].a)
		draw_set_transform_matrix(Transform2D(Vector2.RIGHT, Vector2(-one[6], 1), one[1]))
		if one[3] > 0:
			draw_string_outline(font, Vector2.ZERO, one[0], HORIZONTAL_ALIGNMENT_LEFT, one[4], one[5], one[3], dark)
		elif one[3] == 0:
			draw_string(font, Vector2.ONE, one[0], HORIZONTAL_ALIGNMENT_LEFT, one[4], one[5], dark)
		draw_string(font, Vector2.ZERO, one[0], HORIZONTAL_ALIGNMENT_LEFT, one[4], one[5], one[2])
