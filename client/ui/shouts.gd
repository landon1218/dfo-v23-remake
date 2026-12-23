extends Control
## What somebody says to everybody runs through a strip at the top of the screen.

const Art = preload("res://ui/art.gd")
const SPEED = 60.0
const WIDE = 400.0
const HIGH = 17.0

var game: DfoGame
var waiting: Array[String] = []
var words := Art.label("", Vector2(WIDE, 1), Color(1.0, 0.85, 0.45))


func _ready() -> void:
	position = Vector2(60, 1)
	size = Vector2(WIDE, HIGH)
	clip_contents = true
	mouse_filter = MOUSE_FILTER_IGNORE
	add_child(words)
	hide()
	game.shouted.connect(func(from: String, text: String):
		waiting.append("%s: %s" % [from, text])
		if not visible:
			next())


func next() -> void:
	visible = not waiting.is_empty()
	if visible:
		words.text = waiting.pop_front()
		words.position.x = WIDE


func _process(delta: float) -> void:
	if not visible:
		return
	words.position.x -= SPEED * delta
	if words.position.x < -words.size.x:
		next()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0, 0, 0, 0.6))
