extends Control
## The corner map: rooms of the dungeon seen so far, or the name of the place in town.
## Its origin is the top right corner of the screen.

const Art = preload("res://ui/art.gd")
const TILE = 18
const YOU = Color(0.2, 0.75, 1.0)
## Neighbouring cells and the door bit that leads there.
const SIDES = [[Vector2i(1, 0), 1], [Vector2i(0, -1), 2], [Vector2i(-1, 0), 4], [Vector2i(0, 1), 8]]

var place := {}
var maze := {}
var seen := {}
var caption := ""
var lit := true


func placed(game: DfoGame, info: Dictionary) -> void:
	if not info.has("dungeon") or not place.has("dungeon"):
		seen.clear()
	place = info
	maze = game.maze(info.dungeon, info.maze) if info.has("dungeon") else {}
	caption = maze.get("name", info.name)
	if info.has("cell"):
		seen[info.cell] = true
	queue_redraw()


func _process(_delta: float) -> void:
	var now := Time.get_ticks_msec() % 1000 < 700
	if now != lit:
		lit = now
		queue_redraw()


func _draw() -> void:
	var font := get_theme_default_font()
	var wide := font.get_string_size(caption, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x
	draw_rect(Rect2(-wide - 12, 0, wide + 12, 16), Color(0, 0, 0, 0.55))
	draw_string(font, Vector2(-wide - 6, 12), caption, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Art.GOLD)
	if maze.is_empty():
		return
	var cells: Vector2i = maze.size
	var corner := Vector2(-cells.x * TILE - 4, 50)
	draw_rect(Rect2(corner - Vector2(2, 2), Vector2(cells) * TILE + Vector2(4, 4)), Color(0, 0, 0, 0.55))
	for y in cells.y:
		for x in cells.x:
			var cell := Vector2i(x, y)
			var doors: int = maze.doors[y * cells.x + x]
			if doors == 0:
				continue
			var at := corner + Vector2(cell) * TILE
			# Eight pictures per set of doors: four dark, then four lit. After those, an unknown room.
			if seen.has(cell):
				draw_texture(Art.tex(maze.tiles, (doors - 1) * 8 + (4 if cell == place.cell else 0)), at)
			elif next_to_seen(cell, doors):
				draw_texture(Art.tex(maze.tiles, 120), at)
			if cell == place.boss:
				draw_texture(Art.tex("interface/minimap.img", 37), at + Vector2(1, 2))
			if cell == place.cell and lit:
				draw_circle(at + Vector2(9, 9), 3.0, YOU)


func next_to_seen(cell: Vector2i, doors: int) -> bool:
	return SIDES.any(func(side): return doors & side[1] and seen.has(cell + side[0]))
