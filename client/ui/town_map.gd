extends Control
## The original's map of the whole region over the screen, with towns, dungeons and everyone in them.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const Minimap = preload("res://ui/minimap.gd")
const TOWN = Minimap.TOWN
## Where the map lies on the background.
const CORNER = Vector2(0, 34)

var hud: Control
var game: DfoGame
var region := {}
var words := Art.input(Vector2(514, 460), 118, "Search for NPCs", 20)
var hint := Art.label("", Vector2.ZERO)
## Everyone on it: place and name.
var people: Array[Array] = []


func _ready() -> void:
	size = Vector2(640, 480)
	z_index = 190
	mouse_filter = MOUSE_FILTER_STOP
	words.text_changed.connect(func(_text): queue_redraw())
	add_child(words)
	var close := Art.button("Close", Vector2(566, 5), 66)
	close.pressed.connect(hide)
	add_child(close)
	add_child(hint)
	gui_input.connect(func(event: InputEvent):
		if event is InputEventMouseMotion:
			point(event.position))


func open() -> void:
	region = game.region(hud.place.town) if hud.place.has("town") else {}
	if region.is_empty():
		return hud.chat.add("There is no map of this place.", Art.BAD)
	if visible:
		return hide()
	people.clear()
	for part: Dictionary in region.parts:
		for person: Array in part.people:
			people.append([CORNER + Minimap.on_map(part, person[1]).round(), game.person_name(person[0]), person[0]])
	words.clear()
	hint.text = ""
	show()
	move_to_front()
	queue_redraw()
	game.play_sound("WINDOW_SHOW")


func point(at: Vector2) -> void:
	hint.text = ""
	for one in people:
		if Rect2(one[0] - Vector2(8, 8), Vector2(16, 16)).has_point(at):
			hint.text = one[1]
	for world: Dictionary in region.worlds:
		if (CORNER + world.at).distance_to(at) < 14:
			hint.text = "Lv. %d - %d" % [world.levels.x, world.levels.y]
	hint.position = (at + Vector2(14, 14)).min(Vector2(520, 440))
	queue_redraw()


func _process(_delta: float) -> void:
	if visible:
		queue_redraw()


func _draw() -> void:
	if region.is_empty():
		return
	draw_texture(Art.tex(region.back[0], region.back[1]), Vector2.ZERO)
	Art.put(self, region.map[0], region.map[1], CORNER)
	for world: Dictionary in region.worlds:
		draw_texture(Art.tex(TOWN, 1), CORNER + world.at - Vector2(9, 10))
	var wanted := words.text.strip_edges().to_lower()
	var beat := 0.5 + 0.5 * sin(Time.get_ticks_msec() / 200.0)
	for one in people:
		if one[2] <= 62:
			draw_texture(Art.tex(Minimap.PEOPLE, one[2]), one[0] - Vector2(7, 7))
		if wanted and wanted in one[1].to_lower():
			draw_arc(one[0], 12 + 3 * beat, 0, TAU, 40, Color(1, 0.75, 0.1), 2)
	var you: Vector2 = CORNER + hud.minimap.me()
	draw_texture(Art.tex(TOWN, 4), you - Vector2(3, 6))
	draw_arc(you, 14 + 4 * beat, 0, TAU, 40, Color(0.2, 0.95, 1, 0.9), 1)
	if hint.text:
		var wide := get_theme_default_font().get_string_size(hint.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x
		draw_rect(Rect2(hint.position - Vector2(5, 3), Vector2(wide + 10, 20)), Color(0, 0, 0, 0.8))


func _unhandled_input(event: InputEvent) -> void:
	if visible and (Controls.matches_nav(event, "cancel") or Controls.matches_event(event, "minimap")):
		hide()
		get_viewport().set_input_as_handled()
