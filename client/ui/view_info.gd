extends Panel
## What another player wears.

const Art = preload("res://ui/art.gd")
const Cell = preload("res://ui/item_cell.gd")
const Bag = preload("res://ui/bag.gd")
const PICTURE = "interface/newiteminventory.img"

var hud: Control
var game: DfoGame
var picture := Art.pic(PICTURE, 0, Vector2(8, 39))
var figure := DfoPuppet.new()
var cells := Control.new()


func _ready() -> void:
	Art.furnish(self, "Player Info", Vector2(60, 60), Vector2(262, 146), Art.ME)
	add_child(picture)
	# Only the part with the figure is needed.
	var part := AtlasTexture.new()
	part.atlas = Art.tex(PICTURE, 0)
	part.region = Rect2(0, 0, part.atlas.get_width(), 98)
	picture.texture = part
	figure.position = Vector2(129, 114)
	for node: Node in [figure, cells]:
		add_child(node)


func open(who: Dictionary) -> void:
	if who.is_empty():
		return
	Art.caption(self).text = who.name
	figure.dress(game, who.job, who.grow_type, who.worn)
	Art.empty(cells)
	for index: int in who.worn:
		var at: Variant = Bag.SIDES[0][4].get(game.item(index).get("slot", ""))
		if at == null:
			continue
		var cell := Cell.make(game, "look", 0, Bag.CORNER + at)
		cells.add_child(cell)
		cell.put({"index": index, "count": 1, "wear": 0, "upgrade": 0})
	show()
	move_to_front()
