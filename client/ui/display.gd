extends Panel
## Display settings window: resolutions from 800x600 up to 1920x1080,
## window mode (Windowed / Borderless / Fullscreen), and aspect ratio.

const Art = preload("res://ui/art.gd")

const RESOLUTIONS: Array[Vector2i] = [
	Vector2i(800, 600),
	Vector2i(1024, 768),
	Vector2i(1280, 720),
	Vector2i(1280, 960),
	Vector2i(1366, 768),
	Vector2i(1440, 1080),
	Vector2i(1600, 900),
	Vector2i(1920, 1080),
]

const MODES := [
	["windowed", "Windowed"],
	["borderless", "Borderless"],
	["fullscreen", "Fullscreen"],
]

const ASPECTS := [
	["keep", "4:3 Original"],
	["ignore", "Fill Screen"],
]

var main: Node
var res_buttons: Array[Button] = []
var mode_buttons := {}
var aspect_buttons := {}
var info_label := Art.label("", Vector2(12, 232), Art.DIM, 10)


func _ready() -> void:
	Art.furnish(self, "Display Settings", Vector2(174, 96), Vector2(292, 286))
	add_child(Art.label("Resolution (800x600 - 1920x1080)", Vector2(14, 28), Art.GOLD))

	for i in RESOLUTIONS.size():
		var res := RESOLUTIONS[i]
		var col := i % 2
		var row := i / 2
		var tag := "4:3" if res.x * 3 == res.y * 4 else "16:9"
		var btn := Art.button("%dx%d (%s)" % [res.x, res.y, tag], Vector2(14 + col * 134, 46 + row * 24), 128)
		btn.pressed.connect(func():
			main.apply_display(res.x, res.y, main.display_mode(), main.display_aspect(), true)
			refresh())
		res_buttons.append(btn)
		add_child(btn)

	add_child(Art.label("Display Mode", Vector2(14, 146), Art.GOLD))
	for i in MODES.size():
		var key: String = MODES[i][0]
		var btn := Art.button(MODES[i][1], Vector2(14 + i * 89, 164), 84)
		btn.pressed.connect(func():
			var cur: Vector2i = main.display_resolution()
			main.apply_display(cur.x, cur.y, key, main.display_aspect(), true)
			refresh())
		mode_buttons[key] = btn
		add_child(btn)

	add_child(Art.label("Aspect Ratio", Vector2(14, 192), Art.GOLD))
	for i in ASPECTS.size():
		var key: String = ASPECTS[i][0]
		var btn := Art.button(ASPECTS[i][1], Vector2(14 + i * 134, 210), 128)
		btn.pressed.connect(func():
			var cur: Vector2i = main.display_resolution()
			main.apply_display(cur.x, cur.y, main.display_mode(), key, true)
			refresh())
		aspect_buttons[key] = btn
		add_child(btn)

	info_label.size = Vector2(268, 16)
	info_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(info_label)

	var close := Art.button("Close", Vector2(106, 254), 80)
	close.pressed.connect(queue_free)
	add_child(close)

	refresh()


func refresh() -> void:
	if not main:
		return
	var cur: Vector2i = main.display_resolution()
	var mode: String = main.display_mode()
	var aspect: String = main.display_aspect()
	for i in RESOLUTIONS.size():
		var selected: bool = RESOLUTIONS[i] == cur
		res_buttons[i].modulate = Color(1.25, 1.18, 0.88) if selected else Color.WHITE
	for key: String in mode_buttons:
		mode_buttons[key].modulate = Color(1.25, 1.18, 0.88) if key == mode else Color.WHITE
	for key: String in aspect_buttons:
		aspect_buttons[key].modulate = Color(1.25, 1.18, 0.88) if key == aspect else Color.WHITE
	info_label.text = "Current: %dx%d  |  Alt+Enter: Fullscreen" % [cur.x, cur.y]


func _unhandled_key_input(event: InputEvent) -> void:
	if visible and event is InputEventKey and event.pressed and not event.echo and event.physical_keycode == KEY_ESCAPE:
		queue_free()
		get_viewport().set_input_as_handled()
