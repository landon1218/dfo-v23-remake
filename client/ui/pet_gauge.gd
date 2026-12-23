extends Control
## The creature beside the MP orb: its head, how rested it is for its two skills, and what it is called.
## `interface/creature.img` has the frames; that they follow the orb's edge is what their shape shows.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const PICTURE = "interface/creature.img"
const HEADS = "interface/creatureheadicon.img"
## Frame, arc, and the same once it is full: with one skill, and with two.
const FRAME_ONE = 55
const FRAME_BOTH = 28

var game: DfoGame
var frame := Art.pic(PICTURE, FRAME_BOTH)
var head := Art.pic(HEADS, 0, Vector2(50, 3))
var skill := arc(31, 32, Vector2(4, 2))
var over := arc(33, 34, Vector2(9, 7))
var shown := -1


func _ready() -> void:
	size = Vector2(70, 37)
	mouse_filter = MOUSE_FILTER_STOP
	for node in [frame, skill, over, head]:
		add_child(node)
	gui_input.connect(func(event: InputEvent):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			game.command_creature(false)
		elif event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
			game.command_creature(true))
	hide()


## A bar that fills from the left, and shines once it is full.
static func arc(plain: int, full: int, at: Vector2) -> Control:
	var box := Control.new()
	box.position = at
	box.clip_contents = true
	box.mouse_filter = MOUSE_FILTER_IGNORE
	box.add_child(Art.pic(PICTURE, plain))
	box.add_child(Art.pic(PICTURE, full))
	box.size = Art.tex(PICTURE, plain).get_size()
	return box


func fill(bar: Control, part: float) -> void:
	bar.visible = part >= 0
	var plain := bar.get_child(0) as TextureRect
	bar.size.x = plain.texture.get_width() * clampf(part, 0, 1)
	plain.visible = part < 1
	(bar.get_child(1) as Control).visible = part >= 1


func _process(_delta: float) -> void:
	var now := game.creature()
	visible = not now.is_empty()
	if not visible:
		shown = -1
		return
	if shown != now.index:
		shown = now.index
		head.texture = Art.tex(HEADS, maxi(int(game.item(shown).get("species", 1)) - 1, 0))
	var both: bool = now.over >= 0
	frame.texture = Art.tex(PICTURE, FRAME_BOTH if both else FRAME_ONE)
	# Hungry creatures do nothing.
	modulate = Color(0.5, 0.5, 0.5) if now.food == 0 else Color.WHITE
	fill(skill, now.skill)
	fill(over, now.over)
	var words := "%s  Lv. %d\nHunger: %d / 100" % [now.name, now.level, now.food]
	if now.skill >= 0:
		words += "\nSkill [%s or Left Click]" % Controls.key_label("creature")
	if both:
		words += "\nOver Skill [%s or Right Click]" % Controls.key_label("creature_over")
	tooltip_text = words
