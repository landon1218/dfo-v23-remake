extends Control
## The corner of the screen: the name of the place in blue, and below it a map. In town that is a
## part of the region's map with everyone on it, in a dungeon its rooms. Its origin is the upper
## right corner of the screen.

const Art = preload("res://ui/art.gd")
const Ink = preload("res://ui/ink.gd")
const TOWN = "interface/minimap_minimap_town.img"
const PEOPLE = "interface/minimap_minimap_npc_icon.img"
const MAZE = "interface/minimap.img"
const HUD = "interface/mainhud.img"
const TILE = 18
const DIFFICULTIES = ["Normal", "Expert", "Master", "King"]
const SIDES = [[Vector2i(1, 0), 1], [Vector2i(0, -1), 2], [Vector2i(-1, 0), 4], [Vector2i(0, 1), 8]]
## The map in town, small and large.
const SIZES = [Vector2(148, 118), Vector2(222, 176)]
const TOP = 27.0

var hud: Control
var game_ref: DfoGame
var place := {}
var maze := {}
var seen := {}
var region := {}
var caption := ""
## 0 no map, 1 a small one, 2 a large one.
var large := 1
var lit := true
## What a click does, by its rectangle.
var spots: Array[Array] = []
var ink: Control
## Where the map of the place ends, for what is drawn below.
var bottom := TOP


func placed(game: DfoGame, info: Dictionary) -> void:
	game_ref = game
	if not info.has("dungeon") or not place.has("dungeon"):
		seen.clear()
	place = info
	maze = game.maze(info.dungeon, info.maze) if info.has("dungeon") else {}
	region = game.region(info.town) if info.has("town") else {}
	caption = maze.get("name", info.name)
	if info.has("dungeon"):
		caption += " - %s" % DIFFICULTIES[clampi(int(info.get("difficulty", 0)), 0, 3)]
	# A tower has but one way, which needs no map.
	if info.has("floor"):
		caption += " - Floor %d / %d" % [info.floor, maze.size.x]
		maze = {}
	if info.has("cell"):
		seen[info.cell] = true
	measure()
	queue_redraw()


func measure() -> void:
	bottom = TOP
	if not large:
		return
	if maze:
		bottom += maze.size.y * TILE + 10
	elif region:
		bottom += SIZES[large - 1].y + 4


func resize(to: int) -> void:
	large = clampi(to, 0, 2)
	Art.click()
	measure()
	hud.signs.refresh()
	queue_redraw()


func toggle_expanded() -> void:
	resize(0 if large else 1)


func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT and is_visible_in_tree():
		for spot in spots:
			if spot[0].has_point(event.position - global_position) and not hud.pointer_over_window(event.position) and not hud.busy():
				get_viewport().set_input_as_handled()
				return spot[1].call()


func _process(_delta: float) -> void:
	var now := Time.get_ticks_msec() % 1000 < 700
	if now != lit or (region and large):
		lit = now
		queue_redraw()


func write(words: String, at: Vector2, color := Color.WHITE, wide := -1.0) -> void:
	ink.write(words, at, color, 0, wide)


func _draw() -> void:
	spots.clear()
	ink = Ink.over(self)
	# The strip over everything, darkest at the top.
	for i in 21:
		draw_rect(Rect2(-640, i, 640, 1), Color(0, 0, 0, 0.75 - i * 0.018))
	var words := get_theme_default_font().get_string_size(caption, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x
	var end := -40.0 if region else -4.0
	var wide := maxf(words + 28, 112)
	var box := Rect2(end - wide, 2, wide, 17)
	draw_rect(box, Color8(4, 18, 40))
	draw_rect(Rect2(box.position + Vector2(1, 1), Vector2(wide - 2, 7)), Color8(18, 62, 118))
	draw_rect(Rect2(box.position + Vector2(1, 8), Vector2(wide - 2, 8)), Color8(9, 38, 80))
	draw_rect(Rect2(box.position + Vector2(0.5, 0.5), box.size - Vector2.ONE), Color8(58, 137, 214), false, 1)
	write(caption, Vector2(box.position.x + roundf((wide - words) / 2) + (0.0 if region else 4.0), 14), Color(0.86, 0.94, 1))
	if region:
		# The green orb of the original, with the map behind it.
		draw_texture(Art.tex(HUD, 77), Vector2(-40, -8))
		spots.append([Rect2(-36, 0, 34, 28), func(): hud.town_map.open()])
	if not large:
		return
	if maze:
		draw_maze()
	elif region:
		draw_town()


func frame(box: Rect2) -> void:
	draw_rect(box, Color(0, 0, 0, 0.55))
	draw_rect(Rect2(box.position + Vector2(0.5, 0.5), box.size - Vector2.ONE), Color.BLACK, false, 1)
	draw_rect(Rect2(box.position + Vector2(1.5, 1.5), box.size - Vector2(3, 3)), Color8(99, 90, 82), false, 1)


func draw_maze() -> void:
	var cells: Vector2i = maze.size
	var corner := Vector2(-cells.x * TILE - 9, TOP + 3)
	frame(Rect2(corner - Vector2(3, 3), Vector2(cells) * TILE + Vector2(6, 6)))
	for y in cells.y:
		for x in cells.x:
			var cell := Vector2i(x, y)
			var doors: int = maze.doors[y * cells.x + x]
			if doors == 0:
				continue
			var at := corner + Vector2(cell) * TILE
			if seen.has(cell):
				draw_texture(Art.tex(maze.tiles, (doors - 1) * 8 + (4 if cell == place.cell else 0)), at)
			elif next_to_seen(cell, doors):
				draw_texture(Art.tex(maze.tiles, 120), at)
			if cell == place.boss:
				draw_texture(Art.tex(MAZE, 37), at + Vector2(1, 2))
			if cell == place.cell and lit:
				draw_texture(Art.tex(MAZE, 3), at + Vector2(6, 3))


func next_to_seen(cell: Vector2i, doors: int) -> bool:
	return SIDES.any(func(side): return doors & side[1] and seen.has(cell + side[0]))


## Where somebody in a part of a town stands on the region's map.
static func on_map(part: Dictionary, at: Vector2) -> Vector2:
	var real: Rect2 = part.real
	var drawn: Rect2 = part.drawn
	return drawn.position + ((at - real.position) / real.size).clamp(Vector2.ZERO, Vector2.ONE) * drawn.size


## Where I am on the region's map.
func me() -> Vector2:
	var now := game_ref.vitals()
	for part: Dictionary in region.parts:
		if part.town == place.town and part.area == place.area:
			return on_map(part, Vector2(now.get("x", 0), now.get("y", 0))).round()
	return Vector2(320, 220)


func draw_town() -> void:
	var wide: Vector2 = SIZES[large - 1]
	var box := Rect2(Vector2(-wide.x - 6, TOP), wide)
	frame(box)
	var picture := Art.tex(region.map[0], region.map[1])
	var shift := Art.offset(region.map[0], region.map[1])
	var you := me()
	var view := Rect2(box.position + Vector2(2, 2), box.size - Vector2(4, 4))
	var from := (you - view.size / 2).round()
	# Only what lies on the picture is drawn.
	var part := Rect2(from - shift, view.size).intersection(Rect2(Vector2.ZERO, picture.get_size()))
	if part.has_area():
		draw_texture_rect_region(picture, Rect2(view.position + part.position + shift - from, part.size), part, Color(1, 1, 1, 0.85))
	for world: Dictionary in region.worlds:
		stamp(Art.tex(TOWN, 1), world.at - from, view)
	for one: Dictionary in region.parts:
		for person: Array in one.people:
			if person[0] <= 62:
				stamp(Art.tex(PEOPLE, person[0]), on_map(one, person[1]) - from, view)
	var at := view.position + you - from
	draw_texture(Art.tex(TOWN, 4), at - Vector2(3, 6))
	if lit:
		draw_arc(at, 16, 0, TAU, 40, Color(0.2, 0.9, 1, 0.8), 1)
	# The map has names of its own, which must not run into this one.
	draw_rect(Rect2(view.position, Vector2(view.size.x, 17)), Color(0, 0, 0, 0.6))
	write(place.name, view.position + Vector2(32, 13), Color(1, 0.96, 0.86))
	for sign in [["+", 0.0, 1], ["-", 13.0, -1]]:
		var button := Rect2(view.position + Vector2(3 + sign[1], 3), Vector2(11, 11))
		draw_rect(button, Color8(40, 34, 28))
		draw_rect(Rect2(button.position + Vector2(0.5, 0.5), button.size - Vector2.ONE), Color8(160, 140, 105), false, 1)
		draw_rect(Rect2(button.position + Vector2(3, 5), Vector2(5, 1)), Color.WHITE)
		if sign[2] > 0:
			draw_rect(Rect2(button.position + Vector2(5, 3), Vector2(1, 5)), Color.WHITE)
		spots.append([button, func(): resize(maxi(large + sign[2], 1))])


## A small picture about a point of the map, if all of it can be seen.
func stamp(picture: Texture2D, at: Vector2, view: Rect2) -> void:
	var place_of := Rect2((view.position + at - picture.get_size() / 2).round(), picture.get_size())
	if view.encloses(place_of):
		draw_texture(picture, place_of.position)
