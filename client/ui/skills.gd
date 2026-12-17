extends Panel
## Skills of one's class: learn them with points, and put them on the keys.

const Art = preload("res://ui/art.gd")
const COLUMNS = 7

var hud: Control
var game: DfoGame
var sheet := {}
var job := -1
var chosen := -1
var icons := {}
var grid := Control.new()
var caption := Art.label("", Vector2(14, 236), Art.GOLD)
var text := Art.label("", Vector2(14, 252))
var points := Art.label("", Vector2(14, 336), Art.GOLD)
var learn := Art.button("Learn", Vector2(206, 332), 60)
var keys: Array[Button] = []


func _ready() -> void:
	Art.furnish(self, "Skills", Vector2(20, 20), Vector2(280, 364))
	var scroll := ScrollContainer.new()
	scroll.position = Vector2(12, 26)
	scroll.size = Vector2(258, 204)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.add_child(grid)
	add_child(scroll)
	text.size = Vector2(252, 78)
	text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	text.clip_text = true
	for node in [caption, text, points, learn]:
		add_child(node)
	learn.disabled = true
	learn.pressed.connect(func(): game.learn_skill(chosen))
	for i in 6:
		var key := Art.button("ASDFGH"[i], Vector2(100 + i * 17, 334), 16)
		key.size.y = 19
		key.tooltip_text = "Put the skill on this key"
		key.hide()
		key.pressed.connect(func(): hud.put_skill(i, chosen))
		keys.append(key)
		add_child(key)


func show_sheet(now: Dictionary) -> void:
	sheet = now
	if not is_node_ready():
		return
	points.text = "Points: %d" % sheet.skill_points
	if sheet.job != job and sheet.job >= 0:
		job = sheet.job
		fill()
	for skill: int in icons:
		var known: int = sheet.skills.get(skill, 0)
		icons[skill].modulate = Color.WHITE if known else Color(0.45, 0.45, 0.5)
		icons[skill].get_child(0).text = str(known) if known else ""
	if chosen >= 0:
		choose(chosen)


func fill() -> void:
	for child in grid.get_children():
		child.queue_free()
	icons.clear()
	var list := []
	for skill in game.skills_of(job):
		var info := game.skill(job, skill)
		if info.get("icon") != null and info.max_level > 0:
			list.append([info.level * 1000 + skill, skill, info])
	list.sort_custom(func(a, b): return a[0] < b[0])
	for i in list.size():
		var skill: int = list[i][1]
		var node := TextureRect.new()
		node.texture = list[i][2].icon
		node.position = Vector2((i % COLUMNS) * 35, (i / COLUMNS) * 35)
		node.tooltip_text = list[i][2].name
		node.gui_input.connect(func(event):
			if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
				choose(skill))
		var count := Art.label("", Vector2(16, 14))
		count.add_theme_constant_override("outline_size", 3)
		count.add_theme_color_override("font_outline_color", Color.BLACK)
		node.add_child(count)
		icons[skill] = node
		grid.add_child(node)
	grid.custom_minimum_size = Vector2(240, ceilf(list.size() / float(COLUMNS)) * 35)


func choose(skill: int) -> void:
	chosen = skill
	var info := game.skill(job, skill)
	var known: int = sheet.skills.get(skill, 0)
	var needed: int = info.level + info.level_step * known
	caption.text = "%s  %d / %d" % [info.name, known, info.max_level]
	text.text = info.text if info.works else "(Cannot be used yet in this version.)\n" + info.text
	learn.tooltip_text = "%d points, level %d" % [info.cost, needed]
	learn.disabled = known >= info.max_level or sheet.skill_points < info.cost or sheet.level < needed
	for key in keys:
		key.visible = known > 0 and info.active and info.works
