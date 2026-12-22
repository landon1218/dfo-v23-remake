extends Control
## Signs over people's heads, and the quests one follows at the right edge of the screen.

const Art = preload("res://ui/art.gd")
const Ink = preload("res://ui/ink.gd")
const SIGNS = "common/etc/npcquest.img"
const GUIDE = "interface/quest/questguide.img"
const DONE = Color8(255, 213, 3)
const PULSE = 400.0
const WIDE = 158.0
const LINE = 15.0
## From here down the number of hits in a row takes the place of the quests.
const COMBO_TOP = 100.0

var game: DfoGame
var hud: Control
var lights := Control.new()
## Text, colour, place, and for the first line of a quest its number and sign.
var lines: Array[Array] = []
var close_rects: Array[Dictionary] = []
var signs: Array[Dictionary] = []
## How much of the quests behind the number of hits is to be seen.
var clear := 1.0


func _ready() -> void:
	mouse_filter = MOUSE_FILTER_IGNORE
	lights.mouse_filter = MOUSE_FILTER_IGNORE
	lights.material = CanvasItemMaterial.new()
	(lights.material as CanvasItemMaterial).blend_mode = CanvasItemMaterial.BLEND_MODE_ADD
	lights.show_behind_parent = true
	lights.draw.connect(draw_lights)
	add_child(lights)
	game.sheet_changed.connect(func(_sheet): refresh())
	refresh()


func refresh() -> void:
	lines.clear()
	close_rects.clear()
	var x := 636 - WIDE
	var down: float = hud.minimap.bottom + 16
	for now in game.active_quests():
		if hud.quests.untracked.has(now.quest):
			continue
		var info := game.quest(now.quest)
		if info.is_empty() or down > 360:
			continue
		lines.append([info.name, info.color, Vector2(x + 16, down), info.tag])
		close_rects.append({"quest": now.quest, "rect": Rect2(624, down - 11, 13, 13)})
		down += LINE
		var parts := []
		if now.ready:
			parts.append(["Talk to %s" % info.taker_name, DONE])
		else:
			for i in info.parts.size():
				if info.parts[i].text:
					var have: int = now.progress[i]
					parts.append(["%s %d/%d" % [info.parts[i].text, have, info.parts[i].count], DONE if have >= info.parts[i].count else Color.WHITE])
		if parts.is_empty() and info.task:
			parts.append([info.task.split("\n")[0], Color.WHITE])
		for part in parts:
			lines.append([part[0], part[1], Vector2(x + 16, down), -1])
			down += LINE - 1
		down += 3
	queue_redraw()


func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		if hud.busy() or hud.pointer_over_window(event.position):
			return
		for entry in close_rects:
			if entry.rect.has_point(event.position):
				hud.quests.untracked[entry.quest] = true
				Art.click()
				refresh()
				hud.quests.refresh()
				return get_viewport().set_input_as_handled()


func _process(delta: float) -> void:
	signs = game.quest_signs()
	clear = move_toward(clear, 0.0 if hud.score.counting() else 1.0, delta * 6)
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
	var ink := Ink.over(self)
	var seen := func(y: float) -> Color: return Color(1, 1, 1, clear if y > COMBO_TOP else 1.0)
	for line in lines:
		var first: bool = line[3] >= 0
		var wide := WIDE - 32 if first else WIDE - 18
		var words: String = line[0]
		while font.get_string_size(words, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x > wide:
			words = words.trim_suffix("...").left(-1).strip_edges() + "..."
		if first:
			draw_texture(Art.tex(GUIDE, clampi(line[3], 0, 8)), line[2] + Vector2(-16, -11), seen.call(line[2].y))
		ink.write(words, line[2], line[1] * seen.call(line[2].y))
	for entry in close_rects:
		draw_texture(Art.tex(Art.COMMON, 42), entry.rect.position + Vector2(1, 2), seen.call(entry.rect.position.y + 11))
