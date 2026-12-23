extends Control
## What people say and what happens to one, and a line to type in.

const Art = preload("res://ui/art.gd")
const LINES = 6
## How long a line stays, in seconds.
const STAY = 12.0

var hud: Control
var game: DfoGame
var lines := VBoxContainer.new()
var field := LineEdit.new()
## Who whispered last, for an answer.
var last := ""


func _ready() -> void:
	size = Vector2(300, 100)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	lines.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	lines.offset_bottom = -4
	lines.alignment = BoxContainer.ALIGNMENT_END
	lines.mouse_filter = Control.MOUSE_FILTER_IGNORE
	lines.add_theme_constant_override("separation", 0)
	add_child(lines)
	field.position = Vector2(0, 98)
	field.size = Vector2(290, 22)
	field.max_length = 120
	field.hide()
	field.text_submitted.connect(func(text: String):
		var clean := text.strip_edges()
		if clean.begins_with("/p "):
			game.say_party(clean.substr(3))
		elif clean.begins_with("/g "):
			game.say_to_guild(clean.substr(3))
		elif clean.begins_with("/party "):
			game.say_party(clean.substr(7))
		elif clean.begins_with("/invite "):
			game.invite_party(clean.substr(8))
		elif clean.begins_with("/w "):
			# The name ends at the first space, unless it stands in quotes.
			var rest := clean.substr(3).strip_edges()
			var end := rest.find("\"", 1) if rest.begins_with("\"") else rest.find(" ")
			if end > 0:
				game.whisper(rest.left(end).trim_prefix("\""), rest.substr(end + 1).strip_edges())
		elif clean.begins_with("/r "):
			if last:
				game.whisper(last, clean.substr(3))
			else:
				add("Nobody has whispered to you.", Art.BAD)
		elif clean.begins_with("/tr "):
			game.ask_trade(clean.substr(4).strip_edges())
		elif clean == "/leave":
			game.leave_party()
		elif clean:
			game.say(clean)
		finish())
	field.gui_input.connect(func(event):
		if event is InputEventKey and event.pressed and event.keycode == KEY_ESCAPE:
			field.accept_event()
			finish())
	add_child(field)


func typing() -> bool:
	return field.visible


func begin(words := "") -> void:
	field.show()
	field.text = words
	field.grab_focus()
	field.caret_column = words.length()


func finish() -> void:
	field.clear()
	field.release_focus()
	field.hide()


func add(text: String, color := Color.WHITE) -> void:
	var line := Art.label(text, Vector2.ZERO, color)
	line.add_theme_constant_override("outline_size", 2)
	line.add_theme_color_override("font_outline_color", Color.BLACK)
	line.mouse_filter = Control.MOUSE_FILTER_IGNORE
	lines.add_child(line)
	while lines.get_child_count() > LINES:
		lines.get_child(0).free()
	var fade := line.create_tween()
	fade.tween_interval(STAY)
	fade.tween_property(line, "modulate:a", 0.0, 1.0)
	fade.tween_callback(line.queue_free)
