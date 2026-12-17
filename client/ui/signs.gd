extends Control
## Signs over the heads of people with something to do, and at the right edge of the
## screen how far one is with one's quests.

const Art = preload("res://ui/art.gd")
const SIGNS = "common/etc/npcquest.img"
const DONE = Color8(255, 213, 3)
## The lights of the signs fade in and out this fast, in milliseconds.
const PULSE = 400.0
const TOP = 176.0
const WIDE = 190.0

var game: DfoGame
var hud: Control
var lights := Control.new()
var lines: Array[Array] = []
var signs: Array[Dictionary] = []


func _ready() -> void:
	lights.mouse_filter = MOUSE_FILTER_IGNORE
	lights.material = CanvasItemMaterial.new()
	(lights.material as CanvasItemMaterial).blend_mode = CanvasItemMaterial.BLEND_MODE_ADD
	lights.show_behind_parent = true
	lights.draw.connect(draw_lights)
	add_child(lights)
	game.sheet_changed.connect(func(_sheet): refresh())
	refresh()


## The guide at the edge of the screen: words, colour and how far down.
func refresh() -> void:
	lines.clear()
	var down := TOP
	for now in game.active_quests():
		if hud.quests.untracked.has(now.quest):
			continue
		var info := game.quest(now.quest)
		lines.append([info.name, info.color, down])
		down += 13
		if now.ready:
			lines.append(["Done! Talk to %s." % info.taker_name, DONE, down])
			down += 13
		else:
			for i in info.parts.size():
				var part: Dictionary = info.parts[i]
				if part.text:
					lines.append(["%s : %d/%d" % [part.text, now.progress[i], part.count], Color.WHITE, down])
					down += 13
		down += 4


func _process(_delta: float) -> void:
	signs = game.quest_signs()
	queue_redraw()
	lights.queue_redraw()


func draw_lights() -> void:
	var alpha := 0.5 + 0.5 * sin(Time.get_ticks_msec() / PULSE * PI)
	for one in signs:
		Art.put(lights, SIGNS, one.frame, corner(one), alpha)


func corner(one: Dictionary) -> Vector2:
	return (one.at + Vector2(-30, -70)).round()


func _draw() -> void:
	for one in signs:
		Art.put(self, SIGNS, one.frame + 1, corner(one))
	var font := get_theme_default_font()
	for line in lines:
		var at := Vector2(636 - WIDE, line[2])
		draw_string_outline(font, at, line[0], HORIZONTAL_ALIGNMENT_RIGHT, WIDE, 11, 3, Color.BLACK)
		draw_string(font, at, line[0], HORIZONTAL_ALIGNMENT_RIGHT, WIDE, 11, line[1])
