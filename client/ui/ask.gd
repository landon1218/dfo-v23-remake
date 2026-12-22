extends Panel
## A question with OK and Cancel, and perhaps a number to choose.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const POPUP = "interface/popup.img"
const WIDE = 252.0

var words := Callable()
var act := Callable()
## Called when it is declined, if that means anything.
var refuse := Callable()
var most := 1
var text := Art.label("", Vector2(12, 18))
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
	z_index = 300
	Art.furnish(self, "Notice", Vector2(194, 130), Vector2(WIDE, 118))
	text.text = words.call(chosen())
	text.custom_minimum_size.x = WIDE - 24
	text.size = Vector2(WIDE - 24, 60)
	text.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	text.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(text)
	# Long questions need more room.
	var more := maxi(text.get_line_count() - 4, 0) * 15
	var high := (118 if most == 1 else 144) + more
	size = Vector2(WIDE, high)
	position = Vector2(194, roundf((400 - high) / 2.0))
	text.size.y = 60 + more
	if most > 1:
		add_child(Art.label("Qty. :", Vector2(56, 86 + more)))
		number.position = Vector2(92, 84 + more)
		number.size = Vector2(60, 18)
		number.alignment = HORIZONTAL_ALIGNMENT_RIGHT
		number.max_length = 4
		number.text_changed.connect(func(_text): refresh())
		add_child(number)
		for way in [[51, 1, 84], [54, -1, 94]]:
			var step := Art.picture_button(POPUP, [way[0], way[0] + 1, way[0] + 2], Vector2(156, way[2] + more))
			step.pressed.connect(func():
				number.text = str(clampi(chosen() + way[1], 1, most))
				refresh())
			add_child(step)
		var all := Art.button("All", Vector2(174, 82 + more), 34)
		all.pressed.connect(func():
			number.text = str(most)
			refresh())
		add_child(all)
		number.grab_focus()
		number.select_all()
	for choice in [[9, 66, yes], [12, 130, no]]:
		var button := Art.picture_button(POPUP, [choice[0], choice[0] + 1, choice[0] + 2], Vector2(choice[1], size.y - 32))
		button.pressed.connect(choice[2])
		add_child(button)
	(find_child("Close", true, false) as BaseButton).pressed.connect(no)
	refresh()


func chosen() -> int:
	return clampi(number.text.to_int(), 1, most) if most > 1 else 1


func refresh() -> void:
	text.text = words.call(chosen())


func yes() -> void:
	act.call(chosen())
	queue_free()


func no() -> void:
	if refuse.is_valid():
		refuse.call()
	queue_free()


func _input(event: InputEvent) -> void:
	if Controls.matches_nav(event, "cancel"):
		no()
		get_viewport().set_input_as_handled()
	elif Controls.matches_nav(event, "confirm"):
		if most > 1 and event is InputEventKey and event.physical_keycode not in [KEY_ENTER, KEY_KP_ENTER]:
			return
		yes()
		get_viewport().set_input_as_handled()
	elif most > 1 and Controls.matches_nav(event, "left"):
		number.text = str(maxi(1, chosen() - 1))
		refresh()
		get_viewport().set_input_as_handled()
	elif most > 1 and Controls.matches_nav(event, "right"):
		number.text = str(mini(most, chosen() + 1))
		refresh()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo and most == 1:
		get_viewport().set_input_as_handled()
