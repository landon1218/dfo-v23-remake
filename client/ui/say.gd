extends Panel
## Asks for a line of text.

const Art = preload("res://ui/art.gd")
const WIDE = 300.0

var act := Callable()
var line := Art.input(Vector2(12, 32), WIDE - 24, "", 100)


static func about(on: Node, title: String, do: Callable, most := 100, now := "") -> Panel:
	var box: Panel = load("res://ui/say.gd").new()
	box.act = do
	Art.furnish(box, title, Vector2((640 - WIDE) / 2, 180), Vector2(WIDE, 92))
	box.line.max_length = most
	box.line.text = now
	on.add_child(box)
	return box


func _ready() -> void:
	add_to_group("questions")
	z_index = 300
	add_child(line)
	line.text_submitted.connect(func(_text): done())
	for one in [["OK", 82, done], ["Cancel", 154, queue_free]]:
		var button := Art.button(one[0], Vector2(one[1], 60), 64)
		button.pressed.connect(one[2])
		add_child(button)
	(find_child("Close", true, false) as BaseButton).pressed.connect(queue_free)
	line.grab_focus()


func done() -> void:
	var text := line.text.strip_edges()
	if text:
		act.call(text)
	queue_free()


func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and event.keycode == KEY_ESCAPE:
		queue_free()
		get_viewport().set_input_as_handled()
