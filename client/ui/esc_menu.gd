extends Panel
## The menu of everything there is: tiles of glass with a picture and a name, in rows for oneself,
## others, contests, help and the game. The empty ones have nothing on them, as in the original.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const FILES = "interface/globalnavigation/%smenu.img"
const COLUMNS = 7
const ROWS = 4
const TILE = Vector2(56, 55)

var hud: Control
var game: DfoGame
var tiles: Array[Dictionary] = []
var selected := 0
var glass := {}


func _ready() -> void:
	z_index = 210
	Art.furnish(self, "Menu (Esc)", Vector2(115, 106), Vector2(410, 244), Art.TOOLS)
	for state in [["idle", Color(0.03, 0.05, 0.09, 0.85), Color(0.16, 0.22, 0.3)], ["lit", Color(0.05, 0.17, 0.33, 0.95), Color8(24, 113, 222)]]:
		var box := Art.flat(state[1], state[2])
		box.set_corner_radius_all(3)
		box.anti_aliasing = false
		glass[state[0]] = box
	visibility_changed.connect(func():
		if visible:
			rebuild())
	hide()


## Where a tile stands: name, file, frame, whether it can be used, and what it does.
func rows() -> Array:
	var inside: bool = hud.place.has("dungeon") or hud.place.has("duel")
	return [
		[
			["My Info", "myinfo", 8, true, func(): hud.toggle(hud.status)],
			["Inventory", "myinfo", 0, true, func(): hud.toggle(hud.bag)],
			["Quests", "myinfo", 16, true, func(): hud.toggle(hud.quests)],
			["Skills", "myinfo", 4, true, func(): hud.toggle(hud.skills)],
			["Town Map", "myinfo", 20, not inside, func(): hud.town_map.open()],
		],
		[
			["Party", "community", 4, true, func(): hud.party.open_mode("party")],
			["Friends", "community", 8, true, func(): hud.party.open_mode("friends")],
			["Guild", "community", 12, true, func(): hud.guild.open()],
			["Block", "community", 20, true, func(): hud.party.open_mode("block")],
		],
		[
			["Arena", "contents", 0, not inside, func(): hud.arena.open()],
			["Item Shop", "service", 0, not inside, func(): hud.nx_shop.open_shop()],
			["Tutorial", "myinfo", 12, true, func(): hud.guide_book.open()],
		],
		[
			["Settings", "system", 0, true, func(): hud.settings.open_tab(0)],
			["Hotkeys", "system", 4, true, func(): hud.settings.open_tab(3)],
			null,
			null,
			["Characters", "system", 8, true, func(): game.leave()],
			["To Town", "system", 16, inside, func(): game.leave_dungeon()],
			["End Game", "system", 20, true, func(): get_tree().quit()],
		],
	]


func rebuild() -> void:
	for tile in tiles:
		tile.node.queue_free()
	tiles.clear()
	var all := rows()
	for y in ROWS:
		for x in COLUMNS:
			add_tile(all[y][x] if x < all[y].size() else null, Vector2(9 + x * TILE.x, 16 + y * TILE.y))
	if not tiles[selected].on:
		selected = 0
	light()


func add_tile(what: Variant, at: Vector2) -> void:
	var node := Art.boxed(glass.idle, at, TILE - Vector2(1, 1))
	add_child(node)
	var on: bool = what != null and what[3]
	var n := tiles.size()
	tiles.append({"node": node, "on": on, "act": what[4] if what else Callable()})
	if not what:
		return
	var icon := icon_of(FILES % what[1], what[2])
	icon.position = Vector2(roundf((55 - icon.size.x) / 2), 6)
	node.add_child(icon)
	node.add_child(Art.field(what[0], Vector2(1, 36), 53, Color8(214, 206, 189), HORIZONTAL_ALIGNMENT_CENTER))
	node.modulate = Color.WHITE if on else Color(0.45, 0.45, 0.45)
	if on:
		node.mouse_filter = MOUSE_FILTER_STOP
		node.mouse_entered.connect(func():
			selected = n
			light())
		node.gui_input.connect(func(event: InputEvent):
			if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
				choose(n))


## The original's lines have the picture before their words: only that, as large as it fits.
static func icon_of(file: String, frame: int) -> TextureRect:
	var whole := Art.tex(file, frame)
	var cut := AtlasTexture.new()
	cut.atlas = whole
	cut.region = Rect2(0, 0, mini(20, whole.get_width()), whole.get_height())
	var node := TextureRect.new()
	node.texture = cut
	node.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	node.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	node.size = Vector2(28, 28)
	node.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return node


func light() -> void:
	for i in tiles.size():
		tiles[i].node.add_theme_stylebox_override("panel", glass.lit if i == selected else glass.idle)


func choose(which: int) -> void:
	Art.click()
	hide()
	tiles[which].act.call()


## Go on to the next tile that way with something on it.
func step(x: int, y: int) -> void:
	var at := Vector2i(selected % COLUMNS, selected / COLUMNS)
	for i in COLUMNS * ROWS:
		at = Vector2i(posmod(at.x + x, COLUMNS), posmod(at.y + y, ROWS))
		# Up and down also find the closest one to the left in a shorter row.
		var column := at.x
		while y and column > 0 and not tiles[at.y * COLUMNS + column].on:
			column -= 1
		if tiles[at.y * COLUMNS + column].on:
			selected = at.y * COLUMNS + column
			break
	Art.click()
	light()


func _unhandled_input(event: InputEvent) -> void:
	if not visible:
		return
	for way in [["left", -1, 0], ["right", 1, 0], ["up", 0, -1], ["down", 0, 1]]:
		if Controls.matches_nav(event, way[0]):
			step(way[1], way[2])
			return get_viewport().set_input_as_handled()
	if Controls.matches_nav(event, "confirm"):
		get_viewport().set_input_as_handled()
		choose(selected)
	elif Controls.matches_nav(event, "cancel"):
		get_viewport().set_input_as_handled()
		hide()
