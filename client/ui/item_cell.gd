extends Control
## A place for an item: shows what lies there, how many, and how long until it can be used again.
## Things can be dragged from one place to another.

signal clicked
## A right click, or two left ones.
signal used
## Something was dragged here: the cell it came from.
signal dropped(from: Control)

const Art = preload("res://ui/art.gd")
const Tip = preload("res://ui/item_tip.gd")
const SIDE = 28.0

var game: DfoGame
## Index, count, wear and upgrade, or nothing.
var item := {}
## The place in the bag, the slot it is worn in, or the number of the shelf in a shop.
var place: Variant
## Which window it belongs to: `bag`, `worn`, `quick`, `shop`, `safe` or `reward`.
var kind := "bag"
## More lines for its card: a function that gets the item.
var more := Callable()
var icon := TextureRect.new()
var count := Art.label("", Vector2(0, 15), Color.WHITE, 10)
var shade := ColorRect.new()
var cooling := false


static func make(for_game: DfoGame, of: String, at: Variant, where: Vector2) -> Control:
	var cell: Control = load("res://ui/item_cell.gd").new()
	cell.game = for_game
	cell.kind = of
	cell.place = at
	cell.position = where
	return cell


func _ready() -> void:
	size = Vector2(SIDE, SIDE)
	if kind in ["bag", "shop", "reward"]:
		add_child(Art.pic(Art.COMMON, 57))
	mouse_filter = MOUSE_FILTER_STOP
	icon.size = size
	count.size = Vector2(SIDE, 12)
	count.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	count.add_theme_constant_override("outline_size", 3)
	count.add_theme_color_override("font_outline_color", Color.BLACK)
	shade.color = Color(0, 0, 0, 0.65)
	shade.size = Vector2(SIDE, 0)
	for node in [icon, shade, count]:
		node.mouse_filter = MOUSE_FILTER_IGNORE
		add_child(node)


func put(what: Dictionary) -> void:
	item = what
	var info := game.item(item.index) if item else {}
	icon.texture = info.get("icon")
	count.text = str(item.count) if item and (item.count > 1 or info.stack > 1) and kind != "shop" else ""
	tooltip_text = info.get("name", "")
	var broken: bool = item and info.get("durability", 0) > 0 and item.get("wear", 0) >= info.durability
	var fits: bool = not item or (info.suits and info.level <= game.sheet().level)
	icon.modulate = Color(1, 0.35, 0.35) if broken else (Color.WHITE if fits else Color(1, 0.6, 0.6))


func _process(_delta: float) -> void:
	var left := game.item_cooldown(item.index) if item and kind != "shop" else 0.0
	shade.size.y = SIDE * left
	if cooling and left <= 0 and kind == "quick":
		game.play_sound("COOLTIME_ITEM_END")
	cooling = left > 0


func _gui_input(event: InputEvent) -> void:
	if not (event is InputEventMouseButton and item):
		return
	if event.button_index == MOUSE_BUTTON_RIGHT and event.pressed:
		used.emit()
	elif event.button_index == MOUSE_BUTTON_LEFT and event.double_click:
		used.emit()
	elif event.button_index == MOUSE_BUTTON_LEFT and not event.pressed and Rect2(Vector2.ZERO, size).has_point(event.position):
		clicked.emit()


func _get_drag_data(_at: Vector2) -> Variant:
	if not item or kind == "reward":
		return null
	var shown := TextureRect.new()
	shown.texture = icon.texture
	shown.position = -Vector2(SIDE, SIDE) / 2
	var holder := Control.new()
	holder.add_child(shown)
	set_drag_preview(holder)
	game.play_sound(game.item(item.index).sound if game.item(item.index).sound else "ICON_PICK")
	return self


func _can_drop_data(_at: Vector2, data: Variant) -> bool:
	return data is Control and data.get("kind") != null and data != self and not dropped.get_connections().is_empty()


func _drop_data(_at: Vector2, data: Variant) -> void:
	dropped.emit(data)


func _make_custom_tooltip(_text: String) -> Object:
	return Tip.card(item, more.call(item) if more.is_valid() else []) if item else null
