extends Panel
## The settings of the game: picture, sound, system, and which key or button does what.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const Display = preload("res://ui/display.gd")
const Tabs = preload("res://ui/tabs.gd")
const PICTURE = "interface/newwindowui/newoptionwindow.img"
const TEXT = Color8(214, 206, 189)
const WIDE = 274.0
const HIGH = 24.0

var hud: Control
var game: DfoGame
var tab := 0
## Where the settings live. A class cannot be asked for its variables by name, an object can.
var store: Object = Controls
var tabs: Control
var pages: Array[Control] = []

var resolution := OptionButton.new()
var window_mode := OptionButton.new()
var aspect := OptionButton.new()
## Name of the setting in `Controls` to its box or slider.
var boxes := {}
var sliders := {}
var vsync_off: TextureButton

var pad_status := Art.field("", Vector2(4, 3), 180)
var bind_list := Art.column(1)
## Action to its two buttons, for the keyboard and for a controller.
var binds := {}
var capturing := ""
var capturing_pad := false
## As everything was when the window was opened, to go back to.
var backup := {}


func _ready() -> void:
	z_index = 205
	Art.furnish(self, "Settings (O)", Vector2(175, 58), Vector2(290, 336), Art.TOOLS)
	tabs = Tabs.make(self, ["Image", "Sound", "System", "Controls"], Vector2(6, 16), 278, set_tab)
	add_child(Art.well(Vector2(6, 40), Vector2(278, 262)))
	for i in 4:
		var page := Control.new()
		page.position = Vector2(8, 44)
		page.size = Vector2(WIDE, 254)
		page.mouse_filter = MOUSE_FILTER_IGNORE
		add_child(page)
		pages.append(page)
	build_image(pages[0])
	build_sound(pages[1])
	build_system(pages[2])
	build_controls(pages[3])
	var save := Art.button("Save", Vector2(82, 307), 62)
	save.pressed.connect(save_and_close)
	add_child(save)
	var cancel := Art.button("Cancel", Vector2(148, 307), 62)
	cancel.pressed.connect(cancel_and_close)
	add_child(cancel)
	(find_child("Close", true, false) as BaseButton).pressed.connect(cancel_and_close)
	hide()


## A line of a page: its name, and dots up to what is at its right.
func line(on: Control, n: int, words: String, right: float) -> float:
	var y := 6 + n * HIGH
	var name := Art.label(":: " + words, Vector2(8, y), TEXT)
	on.add_child(name)
	var from: float = 14 + Art.font().get_string_size(name.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x
	if right - from > 8:
		var dots := Control.new()
		dots.mouse_filter = MOUSE_FILTER_IGNORE
		dots.draw.connect(func(): dots.draw_dashed_line(Vector2(from, y + 8), Vector2(right - 6, y + 8), Color(0.45, 0.42, 0.36, 0.7), 1, 3, false))
		on.add_child(dots)
	return y


func check(on: Control, n: int, words: String, setting: String) -> void:
	var y := line(on, n, words, 250)
	var box := Art.checkbox(Vector2(250, y), false, func(now):
		store.set(setting, now)
		Controls.apply_settings(game, hud))
	on.add_child(box)
	boxes[setting] = box


func choose(on: Control, n: int, words: String, node: OptionButton, names: Array) -> void:
	var y := line(on, n, words, 128)
	node.position = Vector2(128, y - 2)
	node.size = Vector2(138, 20)
	node.focus_mode = FOCUS_NONE
	for name in names:
		node.add_item(name)
	on.add_child(node)


func build_image(page: Control) -> void:
	choose(page, 0, "Resolution", resolution, Display.RESOLUTIONS.map(func(r): return "%d x %d" % [r.x, r.y]))
	choose(page, 1, "Window", window_mode, Display.MODES.map(func(m): return m[1]))
	choose(page, 2, "Picture", aspect, Display.ASPECTS.map(func(a): return a[1]))
	var y := line(page, 3, "Vertical Sync Off", 250)
	vsync_off = Art.checkbox(Vector2(250, y), false, func(_on): pass)
	page.add_child(vsync_off)
	check(page, 4, "Shadow Effect", "show_shadows")
	check(page, 5, "Damage Numbers", "show_damage")
	page.add_child(Art.label("Alt + Enter changes to the whole screen and back.", Vector2(8, 232), Art.DIM))


func build_sound(page: Control) -> void:
	slide(page, 0, "Sound Effects (SE)", "sfx_volume")
	slide(page, 2, "Background Music (BGM)", "bgm_volume")
	slide(page, 4, "Surroundings and Footsteps", "env_volume")


func slide(on: Control, n: int, words: String, setting: String) -> void:
	var y := line(on, n, words, 236)
	var part := Art.field("", Vector2(228, y), 38, Art.GOLD, HORIZONTAL_ALIGNMENT_RIGHT)
	on.add_child(part)
	var node := HSlider.new()
	node.position = Vector2(20, y + 20)
	node.size = Vector2(246, 16)
	node.focus_mode = FOCUS_NONE
	node.max_value = 100
	var groove := Art.flat(Color(0, 0, 0, 0.8), Color8(66, 58, 46))
	groove.set_content_margin_all(2.5)
	node.add_theme_stylebox_override("slider", groove)
	for state in ["grabber_area", "grabber_area_highlight"]:
		var fill := Art.stretched(Art.tex(PICTURE, 10), 1)
		fill.set_content_margin_all(1.5)
		node.add_theme_stylebox_override(state, fill)
	for state in ["grabber", "grabber_highlight", "grabber_disabled"]:
		node.add_theme_icon_override(state, Art.tex(PICTURE, 11))
	node.value_changed.connect(func(value: float):
		part.text = "%d%%" % roundi(value)
		store.set(setting, value / 100)
		game.set_volumes(Controls.sfx_volume, Controls.bgm_volume, Controls.env_volume))
	on.add_child(node)
	sliders[setting] = node


func build_system(page: Control) -> void:
	check(page, 0, "Reject Party Invites", "reject_invites")
	check(page, 1, "Names of Items on the Ground", "show_item_names")
	check(page, 2, "Names of Players", "show_player_names")


func build_controls(page: Control) -> void:
	page.add_child(pad_status)
	var defaults := Art.button("Defaults", Vector2(198, 0), 70)
	defaults.pressed.connect(func():
		capturing = ""
		Controls.keys = Controls.DEFAULT_KEYS.duplicate()
		Controls.pads = Controls.DEFAULT_PADS.duplicate()
		refresh_binds())
	page.add_child(defaults)
	for head in [["Action", 6], ["Keyboard", 119], ["Controller", 189]]:
		page.add_child(Art.label(head[0], Vector2(head[1], 24), Art.GOLD))
	page.add_child(Art.scroller(Vector2(2, 40), Vector2(270, 180), bind_list))
	var part := ""
	for one: Array in Controls.ACTION_ORDER:
		if one[2] != part:
			part = one[2]
			var head := Art.bar(Vector2.ZERO, Vector2(254, 18))
			head.add_child(Art.label(part, Vector2(6, 2), Art.GOLD))
			bind_list.add_child(head)
		var row := Control.new()
		row.custom_minimum_size = Vector2(254, 23)
		row.add_child(Art.field(one[1], Vector2(4, 4), 110, TEXT))
		var pair := []
		for i in 2:
			var button := Art.button("", Vector2(116 + i * 65, 0), 73 if i else 63)
			button.pressed.connect(start_capture.bind(one[0], "pad" if i else "key"))
			row.add_child(button)
			pair.append(button)
		bind_list.add_child(row)
		binds[one[0]] = pair
	page.add_child(Art.label("Click one, then press the new key or button.\nDel clears it, Esc keeps it.", Vector2(6, 223), Art.DIM))


func open_tab(which: int) -> void:
	Controls.ensure_loaded()
	if not visible:
		backup = {"keys": Controls.keys.duplicate(), "pads": Controls.pads.duplicate()}
		for setting in boxes.keys() + sliders.keys():
			backup[setting] = store.get(setting)
	sync_from_state()
	set_tab(which)
	show()
	move_to_front()
	game.play_sound("WINDOW_SHOW")


func sync_from_state() -> void:
	if hud.main:
		resolution.select(maxi(Display.RESOLUTIONS.find(hud.main.display_resolution()), 0))
		for i in Display.MODES.size():
			if Display.MODES[i][0] == hud.main.display_mode():
				window_mode.select(i)
		for i in Display.ASPECTS.size():
			if Display.ASPECTS[i][0] == hud.main.display_aspect():
				aspect.select(i)
	vsync_off.set_pressed_no_signal(DisplayServer.window_get_vsync_mode() == DisplayServer.VSYNC_DISABLED)
	for setting in boxes:
		boxes[setting].set_pressed_no_signal(store.get(setting))
	for setting in sliders:
		sliders[setting].value = roundf(store.get(setting) * 100)
		sliders[setting].value_changed.emit(sliders[setting].value)
	refresh_binds()


func set_tab(which: int) -> void:
	tab = clampi(which, 0, pages.size() - 1)
	capturing = ""
	tabs.pick(tab)
	for i in pages.size():
		pages[i].visible = i == tab
	refresh_binds()


func start_capture(action: String, how: String) -> void:
	capturing = action
	capturing_pad = how == "pad"
	refresh_binds()


func refresh_binds() -> void:
	var found := Input.get_connected_joypads()
	pad_status.text = "No controller" if found.is_empty() else Input.get_joy_name(found[0])
	pad_status.add_theme_color_override("font_color", Art.DIM if found.is_empty() else Color(0.45, 0.95, 0.55))
	for action: String in binds:
		var words := [Controls.key_label(action), Controls.pad_label(action)]
		for i in 2:
			var button: Button = binds[action][i]
			var waiting := capturing == action and capturing_pad == (i == 1)
			button.text = "Press..." if waiting else ("-" if words[i] == "None" else words[i])
			button.add_theme_color_override("font_color", Color(1.0, 0.88, 0.25) if waiting else Color.WHITE)


func save_and_close() -> void:
	capturing = ""
	if hud.main:
		var size_of := Display.RESOLUTIONS[maxi(resolution.selected, 0)]
		hud.main.apply_display(size_of.x, size_of.y, Display.MODES[maxi(window_mode.selected, 0)][0], Display.ASPECTS[maxi(aspect.selected, 0)][0], true)
		hud.main.set_setting("show_damage", Controls.show_damage)
	if DisplayServer.get_name() != "headless":
		DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED if vsync_off.button_pressed else DisplayServer.VSYNC_ENABLED)
	Controls.save()
	Controls.apply_settings(game, hud)
	hud.refresh_key_labels()
	backup = {}
	hide()


func cancel_and_close() -> void:
	capturing = ""
	for setting in backup:
		store.set(setting, backup[setting])
	backup = {}
	Controls.apply_settings(game, hud)
	hud.refresh_key_labels()
	hide()


## Give the action being changed this key or button. Whatever had it before loses it.
func capture(code: int) -> void:
	var none := -1 if capturing_pad else 0
	var all := Controls.pads if capturing_pad else Controls.keys
	if code != none:
		for action in all:
			if all[action] == code:
				all[action] = none
	all[capturing] = code
	capturing = ""
	Art.click()
	refresh_binds()


func _input(event: InputEvent) -> void:
	if not visible:
		return
	if not capturing:
		if Controls.matches_nav(event, "cancel"):
			cancel_and_close()
			get_viewport().set_input_as_handled()
		return
	if event is InputEventKey:
		get_viewport().set_input_as_handled()
		if not event.pressed or event.echo:
			return
		if event.physical_keycode == KEY_ESCAPE:
			capturing = ""
			refresh_binds()
		elif event.physical_keycode in [KEY_DELETE, KEY_BACKSPACE]:
			capture(-1 if capturing_pad else 0)
		elif not capturing_pad:
			capture(int(event.physical_keycode))
	elif capturing_pad and event is InputEventJoypadButton and event.pressed:
		get_viewport().set_input_as_handled()
		capture(int(event.button_index))
	elif capturing_pad and event is InputEventJoypadMotion and event.axis in [JOY_AXIS_TRIGGER_LEFT, JOY_AXIS_TRIGGER_RIGHT] and event.axis_value >= 0.65:
		get_viewport().set_input_as_handled()
		capture(-100 - int(event.axis))
