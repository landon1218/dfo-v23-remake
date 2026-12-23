extends Control
## A place for an item: shows what lies there, how many, and how long until it can be used again.
## Hovering displays an instant DFO item tooltip with side-by-side Equipped comparison.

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
## Which window it belongs to: `bag`, `worn`, `quick`, `shop`, `safe`, `reward`, `nx`, or `look`
## where things can only be looked at.
var kind := "bag"
## More lines for its card: a function that gets the item.
var more := Callable()
var icon := TextureRect.new()
var count := Art.label("", Vector2(0, 14), Color.WHITE)
var shade := ColorRect.new()
## A thin line in the colour of its rarity, and red over what one cannot use.
var edge := ReferenceRect.new()
var unfit := ColorRect.new()
var border := ColorRect.new()
var cooling := false
var hovered := false


static func make(for_game: DfoGame, of: String, at: Variant, where: Vector2) -> Control:
	var cell: Control = load("res://ui/item_cell.gd").new()
	cell.game = for_game
	cell.kind = of
	cell.place = at
	cell.position = where
	return cell


func _ready() -> void:
	size = Vector2(SIDE, SIDE)
	if kind in ["bag", "shop", "reward", "nx"]:
		add_child(Art.pic(Art.COMMON, 57))
	mouse_filter = MOUSE_FILTER_STOP
	icon.size = size
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	count.size = Vector2(SIDE, 12)
	if kind == "quick":
		# The key is written at the bottom of these.
		count.position.y = -3
	count.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	count.add_theme_constant_override("outline_size", 2)
	count.add_theme_color_override("font_outline_color", Color.BLACK)
	shade.color = Color(0, 0, 0, 0.65)
	shade.size = Vector2(SIDE, 0)
	edge.editor_only = false
	edge.border_width = 1
	edge.size = size
	unfit.color = Color(0.62, 0.0, 0.0, 0.45)
	unfit.size = size
	border.color = Color(1, 1, 1, 0.18)
	border.size = size
	border.visible = false
	for node in [icon, unfit, shade, border, edge, count]:
		node.mouse_filter = MOUSE_FILTER_IGNORE
		add_child(node)
	mouse_entered.connect(_on_enter)
	mouse_exited.connect(_on_exit)
	hidden.connect(_on_exit)
	tree_exiting.connect(_on_exit)


func _on_enter() -> void:
	hovered = true
	if item:
		border.visible = true
		var extra: Array = more.call(item) if more.is_valid() else []
		if extra.is_empty():
			if kind == "bag":
				var info := game.item(item.index)
				if info.has("slot"):
					extra = [["<Right Click to Equip>", Tip.LIME]]
				elif info.get("usable", false):
					extra = [["<Right Click to %s>" % ("Equip" if game.item(item.index).has("slot") else "Use"), Tip.LIME]]
			elif kind == "worn":
				extra = [["<Right Click to Remove>", Tip.LIME]]
		Tip.show_for(self, item, extra, kind != "worn")


func _on_exit() -> void:
	hovered = false
	border.visible = false
	Tip.hide_for(self)


func put(what: Dictionary) -> void:
	item = what
	tooltip_text = ""
	if item.get("virtual", false):
		icon.texture = item.get("icon")
		count.text = ""
		edge.hide()
		unfit.hide()
		if hovered:
			_on_enter()
		return
	var info := game.item(item.index) if item else {}
	icon.texture = info.get("icon")
	count.text = str(item.count) if item and (item.count > 1 or info.get("stack", 1) > 1) and kind != "shop" else ""
	var broken: bool = item and info.get("durability", 0) > 0 and item.get("wear", 0) >= info.durability
	var fits: bool = not item or (info.get("suits", true) and info.get("level", 0) <= game.sheet().get("level", 1))
	unfit.visible = broken or not fits
	var rarity: int = info.get("rarity", 0)
	edge.visible = rarity > 0
	edge.border_color = Color(Art.RARITY[clampi(rarity, 0, Art.RARITY.size() - 1)], 0.8)
	if hovered:
		if item:
			_on_enter()
		else:
			_on_exit()


func _process(_delta: float) -> void:
	var left := game.item_cooldown(item.index) if item and not item.get("virtual", false) and kind != "shop" else 0.0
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
	if not item or kind in ["reward", "nx", "look"] or item.get("virtual", false):
		return null
	var shown := TextureRect.new()
	shown.texture = icon.texture
	shown.position = -Vector2(SIDE, SIDE) / 2
	var holder := Control.new()
	holder.add_child(shown)
	set_drag_preview(holder)
	var info := game.item(item.index)
	game.play_sound(info.sound if info.get("sound", "") else "ICON_PICK")
	return self


func _can_drop_data(_at: Vector2, data: Variant) -> bool:
	return data is Control and data.get("kind") != null and data != self and not dropped.get_connections().is_empty()


func _drop_data(_at: Vector2, data: Variant) -> void:
	dropped.emit(data)
