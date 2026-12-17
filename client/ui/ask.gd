extends Panel
## A question with OK and Cancel, and perhaps a number to choose.

const Art = preload("res://ui/art.gd")

var words := Callable()
var act := Callable()
var most := 1
var text := Art.label("", Vector2(14, 22))
var number := LineEdit.new()


## `words` makes the question from the number chosen, and `act` gets that number on OK.
static func about(on: Node, words_for: Callable, do: Callable, up_to := 1, first := 1) -> Panel:
	var box: Panel = load("res://ui/ask.gd").new()
	box.words = words_for
	box.act = do
	box.most = up_to
	box.number.text = str(first)
	on.add_child(box)
	return box


func _ready() -> void:
	add_to_group("questions")
	text.text = words.call(chosen())
	text.custom_minimum_size.x = 232
	text.size = Vector2(232, 60)
	text.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	text.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(text)
	# Long questions need more room.
	var more := maxi(text.get_line_count() - 4, 0) * 15
	size = Vector2(260, (118 if most == 1 else 142) + more)
	position = Vector2(190, 130 - floorf(more / 2.0))
	text.size.y = 60 + more
	if most > 1:
		number.position = Vector2(80, 86 + more)
		number.size = Vector2(60, 20)
		number.alignment = HORIZONTAL_ALIGNMENT_RIGHT
		number.max_length = 4
		number.text_changed.connect(func(_text): refresh())
		add_child(number)
		var all := Art.button("All", Vector2(146, 85 + more), 40)
		all.pressed.connect(func():
			number.text = str(most)
			refresh())
		add_child(all)
		number.grab_focus()
		number.select_all()
	var down := size.y - 33
	for choice in [["OK", 62, yes], ["Cancel", 134, queue_free]]:
		var button := Art.button(choice[0], Vector2(choice[1], down), 64)
		button.pressed.connect(choice[2])
		add_child(button)
	refresh()


func chosen() -> int:
	return clampi(number.text.to_int(), 1, most) if most > 1 else 1


func refresh() -> void:
	text.text = words.call(chosen())


func yes() -> void:
	act.call(chosen())
	queue_free()


func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		if event.physical_keycode in [KEY_ENTER, KEY_KP_ENTER]:
			yes()
		elif event.physical_keycode == KEY_ESCAPE:
			queue_free()
		elif most > 1:
			return
		get_viewport().set_input_as_handled()
