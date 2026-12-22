extends Panel
## Learning skills, over the whole screen: the skills everyone has in a strip, below them the class's
## own by level, and at the right what the chosen one does and the keys that skills lie on.
## Levels are put together here first and only learned with "Apply".

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const Controls = preload("res://ui/controls.gd")

const PICTURE = "interface/skillshop.img"
## The `skill class` of what every class can learn.
const COMMON_CLASS = 4
const TILE = Vector2(36, 48)
const STEP = Vector2(40, 60)
const COLUMNS = 11
const STRIP = 10
const TREE = Rect2(16, 112, 456, 312)
const GOLD = Color8(255, 201, 38)
const SAND = Color8(214, 206, 189)

var hud: Control
var game: DfoGame
var sheet := {}
var job := -1
var grow_type := -1
## Only what one's own class can learn, not that of the others.
var only_mine := true
var chosen := -1
## Levels asked for but not learned yet, in the order they were.
var wanted: Array[int] = []
## Skill to its tile: `root`, `icon`, `plate`, `level`, `key` and `info`, and in the tree its `cell`.
var tiles := {}
## From, to, and whether the first is good enough.
var edges: Array[Array] = []
## Level and row.
var rows: Array[Array] = []
var common: Array[int] = []
var common_from := 0
var slot_buttons: Array[Dictionary] = []

var title := Art.label("", Vector2(28, 33), GOLD)
var points := Art.field("", Vector2(26, 1), 44, Color8(60, 210, 255), HORIZONTAL_ALIGNMENT_RIGHT)
var strip := Control.new()
var arrows: Array[TextureButton] = []
var scroll: ScrollContainer
var tree := Control.new()
var bar := VScrollBar.new()
var caption := Art.field("", Vector2(484, 32), 150, GOLD, HORIZONTAL_ALIGNMENT_CENTER)
var big_icon := TextureRect.new()
var facts := Art.field("", Vector2(484, 93), 150, SAND, HORIZONTAL_ALIGNMENT_CENTER)
var marks: Array[TextureRect] = []
var text := Art.words(Vector2(486, 132), Vector2(150, 236))
var apply: Button
var undo: Button
var boxes := {}


func _ready() -> void:
	size = Vector2(640, 480)
	add_theme_stylebox_override("panel", Art.flat(Color(0.02, 0.02, 0.03, 0.8)))
	band(Rect2(0, 0, 640, 24))
	band(Rect2(0, 458, 640, 22))
	add_child(Art.label("[Shift + Left Click] raises a skill as far as possible.   [Right Click] takes a level back.   Drag a skill to a key at the right.", Vector2(8, 463), SAND))
	add_child(Art.label("Skills", Vector2(10, 6), SAND))
	var close_x := Art.picture_button(Art.COMMON, [42, 43, 44, 45], Vector2(620, 7))
	close_x.pressed.connect(close)
	add_child(close_x)

	add_child(Art.pic(Art.COMMON, 51, Vector2(10, 32)))
	add_child(title)
	var others := Art.checkbox(Vector2(214, 32), false, func(on):
		only_mine = not on
		fill())
	add_child(others)
	add_child(Art.label("Other classes", Vector2(232, 33), SAND))
	var points_box := hollow(Rect2(316, 31, 76, 18))
	points_box.add_child(Art.pic(PICTURE, 0, Vector2(1, 1)))
	points_box.add_child(points)
	var reset := Art.button("Initialize", Vector2(398, 28), 74)
	reset.tooltip_text = "Forget all skills and get the points back"
	reset.pressed.connect(ask_reset)
	add_child(reset)

	hollow(Rect2(4, 54, 470, 54))
	var name := Art.label("Common\n Skills", Vector2(8, 66), Color8(130, 200, 255))
	add_child(name)
	strip.position = Vector2(66, 57)
	strip.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(strip)
	for way in [[34, 50, -1], [38, 460, 1]]:
		var arrow := Art.picture_button(Art.COMMON, [way[0], way[0] + 1, way[0] + 2, way[0] + 3], Vector2(way[1], 74))
		arrow.pressed.connect(func(): turn_strip(way[2]))
		arrows.append(arrow)
		add_child(arrow)

	scroll = Art.scroller(TREE.position, TREE.size, tree)
	scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_SHOW_NEVER
	add_child(scroll)
	tree.draw.connect(draw_tree)
	# The original has the bar of the tree at its left.
	bar.position = Vector2(2, TREE.position.y)
	bar.size = Vector2(11, TREE.size.y)
	bar.value_changed.connect(func(value): scroll.scroll_vertical = int(value))
	scroll.get_v_scroll_bar().value_changed.connect(func(value): bar.set_value_no_signal(value))
	add_child(bar)

	hollow(Rect2(480, 28, 158, 344))
	hollow(Rect2(486, 48, 146, 42), Color(0, 0, 0, 0.7))
	big_icon.position = Vector2(545, 55)
	big_icon.mouse_filter = MOUSE_FILTER_IGNORE
	for node in [caption, big_icon, facts, text]:
		add_child(node)
	for i in 2:
		var mark := Art.pic(PICTURE, 1 + i, Vector2(490 + i * 72, 110))
		marks.append(mark)
		add_child(mark)
	add_child(Art.rule(Vector2(482, 128), 154))
	build_keys()

	var places := [["Skill Apply", 150, 74, apply_wanted], ["Cancel", 228, 62, cancel], ["Close", 294, 62, close]]
	for one in places:
		var button := Art.button(one[0], Vector2(one[1], 430), one[2])
		button.pressed.connect(one[3])
		add_child(button)
		if one[0] == "Skill Apply":
			apply = button
		elif one[0] == "Cancel":
			undo = button
	visibility_changed.connect(func():
		if visible:
			wanted.clear()
			refresh_hotkeys()
			update_tiles()
			if chosen >= 0:
				choose(chosen))


## A strip of dark stone across the screen.
func band(place: Rect2) -> void:
	var node := ColorRect.new()
	node.color = Color8(20, 18, 17, 245)
	node.position = place.position
	node.size = place.size
	node.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(node)
	add_child(Art.rule(Vector2(0, place.end.y - 3 if place.position.y == 0 else place.position.y), 640))


func hollow(place: Rect2, color := Color(0, 0, 0, 0.45)) -> Panel:
	var node := Art.boxed(Art.flat(color, Color8(66, 58, 46)), place.position, place.size)
	add_child(node)
	return node


func build_keys() -> void:
	hollow(Rect2(480, 374, 158, 82))
	add_child(Art.field("Hotkeys", Vector2(484, 377), 150, GOLD, HORIZONTAL_ALIGNMENT_CENTER))
	for i in 12:
		# The upper row of the original holds the further six.
		var slot := i + 6 if i < 6 else i - 6
		var at := Vector2(482 + (i % 6) * 26, 393 + (i / 6) * 31)
		var wrap := Art.boxed(Art.flat(Color(0, 0, 0, 0.8), Color8(82, 74, 60)), at, Vector2(25, 29))
		wrap.mouse_filter = MOUSE_FILTER_STOP
		var icon := TextureRect.new()
		icon.position = Vector2(1, 2)
		icon.size = Vector2(23, 25)
		icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		icon.mouse_filter = MOUSE_FILTER_IGNORE
		wrap.add_child(icon)
		var key := Art.field("", Vector2(2, 15), 22, Color8(255, 96, 72), HORIZONTAL_ALIGNMENT_RIGHT)
		key.add_theme_constant_override("outline_size", 2)
		key.add_theme_color_override("font_outline_color", Color.BLACK)
		wrap.add_child(key)
		wrap.gui_input.connect(func(event: InputEvent):
			if event is InputEventMouseButton and event.pressed:
				if event.button_index == MOUSE_BUTTON_LEFT and chosen >= 0:
					lay(slot, chosen)
				elif event.button_index == MOUSE_BUTTON_RIGHT:
					lay(slot, 0))
		wrap.set_drag_forwarding(
			func(_at): return drag(hud.slotted[slot], wrap) if hud.slotted[slot] else null,
			func(_at, data): return data is Dictionary and data.has("skill"),
			func(_at, data): lay(slot, data.skill))
		add_child(wrap)
		slot_buttons.append({"slot": slot, "wrap": wrap, "icon": icon, "key": key})


## Put a skill on a key, if it is one to use and known.
func lay(slot: int, skill: int) -> void:
	if skill:
		var info := game.skill(job, skill)
		if not info.get("active", false) or not info.get("works", false) or known(skill) <= 0:
			return hud.chat.add("Only skills that you know and can use go on a key.", Art.BAD)
	hud.put_skill(slot, skill)
	Art.click()
	refresh_hotkeys()
	update_tiles()


func drag(skill: int, from: Control) -> Dictionary:
	var shown := TextureRect.new()
	shown.texture = game.skill(job, skill).get("icon")
	shown.position = Vector2(-14, -14)
	var holder := Control.new()
	holder.add_child(shown)
	from.set_drag_preview(holder)
	game.play_sound("ICON_PICK")
	return {"skill": skill}


func close() -> void:
	wanted.clear()
	hide()


func cancel() -> void:
	wanted.clear()
	update_tiles()
	if chosen >= 0:
		choose(chosen)


func apply_wanted() -> void:
	for skill in wanted:
		game.learn_skill(skill)
	if wanted:
		game.play_sound("QUEST_ACCEPT")
	wanted.clear()
	update_tiles()


func ask_reset() -> void:
	Ask.about(hud, func(_n): return "Forget all skills that you have learned, and get the points for them back?", func(_n):
		wanted.clear()
		game.reset_skills())


func known(skill: int) -> int:
	return int(sheet.get("skills", {}).get(skill, 0))


## The level a skill has with those that are not learned yet.
func planned(skill: int) -> int:
	return known(skill) + wanted.count(skill)


func points_left() -> int:
	var left: int = sheet.get("skill_points", 0)
	for skill in wanted:
		left -= int(game.skill(job, skill).cost)
	return left


## What keeps one from the next level of a skill: "", or `max`, `class`, `level`, `skill` or `points`.
func obstacle(skill: int) -> String:
	var info: Dictionary = tiles[skill].info if tiles.has(skill) else game.skill(job, skill)
	var now := planned(skill)
	if not allows_grow(info, grow_type):
		return "class"
	if now >= max_level_for(info, grow_type):
		return "max"
	if int(sheet.get("level", 1)) < int(info.level) + int(info.level_step) * now:
		return "level"
	for other: int in info.required_skills:
		if planned(other) < int(info.required_skills[other]):
			return "skill"
	return "points" if points_left() < int(info.cost) else ""


func learn_chosen() -> void:
	if chosen < 0:
		return
	if obstacle(chosen):
		return choose(chosen)
	wanted.append(chosen)
	game.play_sound("ICON_PICK")
	update_tiles()
	choose(chosen)


## As many levels as points, one's own level and the skill allow.
func max_learn_chosen() -> void:
	while chosen >= 0 and wanted.size() < 200 and not obstacle(chosen):
		wanted.append(chosen)
	game.play_sound("ICON_PICK")
	update_tiles()
	choose(chosen)


## Take back a level that is not learned yet, and whatever could not be learned without it.
func take_back(skill: int) -> void:
	var last := wanted.rfind(skill)
	if last < 0:
		return
	wanted.remove_at(last)
	var all := wanted.duplicate()
	wanted.clear()
	for one: int in all:
		if not obstacle(one):
			wanted.append(one)
	game.play_sound("ICON_PICK")
	update_tiles()
	choose(skill)


func show_sheet(now: Dictionary) -> void:
	sheet = now
	if not is_node_ready() or sheet.job < 0:
		return
	var grown: int = sheet.get("grow_type", 0)
	if sheet.job != job or grown != grow_type:
		job = sheet.job
		grow_type = grown
		wanted.clear()
		chosen = -1
		title.text = "%s Skills" % game.job_name(job, grow_type)
		fill()
	else:
		update_tiles()
		if chosen >= 0:
			choose(chosen)
	refresh_hotkeys()


func allows_grow(info: Dictionary, which: int) -> bool:
	var allowed: PackedInt32Array = info.get("jobs", PackedInt32Array())
	return allowed.is_empty() or allowed.has(which)


func max_level_for(info: Dictionary, which: int) -> int:
	var by_job: PackedInt32Array = info.get("max_by_job", PackedInt32Array())
	var most: int = info.get("max_level", 1)
	return mini(most, by_job[which]) if which >= 0 and which < by_job.size() else most


func fill() -> void:
	Art.empty(strip)
	Art.empty(tree)
	tiles.clear()
	edges.clear()
	rows.clear()
	common.clear()
	common_from = 0
	if job < 0:
		return
	var by_level := {}
	for skill in game.skills_of(job):
		var info := game.skill(job, skill)
		if not info.get("icon") or info.get("max_level", 0) <= 0:
			continue
		# Of those for everyone too, only what this class has levels of.
		var mine := allows_grow(info, grow_type) and max_level_for(info, grow_type) > 0
		if not mine and (only_mine or info.skill_class == COMMON_CLASS):
			continue
		if info.skill_class == COMMON_CLASS:
			common.append(skill)
			tiles[skill] = make_tile(skill, info)
			strip.add_child(tiles[skill].root)
		else:
			var level := 1 if info.level < 5 else int(info.level) / 5 * 5
			by_level.get_or_add(level, []).append([skill, info])
	common.sort_custom(func(a, b): return [tiles[a].info.level, a] < [tiles[b].info.level, b])
	arrange(by_level)
	turn_strip(0)
	update_tiles()
	if not tiles.has(chosen):
		chosen = -1
		for skill: int in tiles:
			if tiles[skill].has("cell"):
				chosen = skill
				break
	if chosen >= 0:
		choose(chosen)


## Skills of a level share a row, each below the one it needs, if there is room.
func arrange(by_level: Dictionary) -> void:
	var levels := by_level.keys()
	levels.sort()
	var y := 0
	for level: int in levels:
		var here: Array = by_level[level]
		here.sort_custom(func(a, b): return [parent_column(a[1]), a[1].skill_class, a[0]] < [parent_column(b[1]), b[1].skill_class, b[0]])
		rows.append([level, y])
		while here:
			var taken := {}
			var left := []
			for one: Array in here:
				var wish := parent_column(one[1])
				if wish == 99:
					# Without a parent they spread by their kind: weapons, blood, ghosts and waves.
					wish = [9, 0, 3, 6, 0][clampi(one[1].skill_class, 0, 4)]
				var column := -1
				for away in COLUMNS:
					for x in [wish + away, wish - away]:
						if column < 0 and x >= 0 and x < COLUMNS and not taken.has(x):
							column = x
				if column < 0:
					left.append(one)
					continue
				taken[column] = true
				var tile := make_tile(one[0], one[1])
				tile.cell = Vector2i(column, y)
				tile.root.position = place(tile.cell)
				tiles[one[0]] = tile
				tree.add_child(tile.root)
			here = left
			y += 1
	tree.custom_minimum_size = Vector2(TREE.size.x, y * STEP.y + 8)
	bar.max_value = tree.custom_minimum_size.y
	bar.page = TREE.size.y
	bar.visible = bar.max_value > bar.page
	for skill: int in tiles:
		if tiles[skill].has("cell"):
			for other: int in tiles[skill].info.required_skills:
				if tiles.has(other) and tiles[other].has("cell"):
					edges.append([other, skill, false])


func parent_column(info: Dictionary) -> int:
	for other: int in info.required_skills:
		if tiles.has(other) and tiles[other].has("cell"):
			return tiles[other].cell.x
	return 99


static func place(cell: Vector2i) -> Vector2:
	return Vector2(20 + cell.x * STEP.x, 6 + cell.y * STEP.y)


func turn_strip(by: int) -> void:
	common_from = clampi(common_from + by, 0, maxi(common.size() - STRIP, 0))
	for i in common.size():
		var root: Control = tiles[common[i]].root
		root.visible = i >= common_from and i < common_from + STRIP
		root.position = Vector2((i - common_from) * 39, 0)
	arrows[0].disabled = common_from == 0
	arrows[1].disabled = common_from + STRIP >= common.size()


func make_tile(skill: int, info: Dictionary) -> Dictionary:
	var root := Panel.new()
	root.size = TILE
	root.mouse_filter = MOUSE_FILTER_PASS
	root.tooltip_text = "%s   SP: %d" % [info.name, info.cost]
	var icon := TextureRect.new()
	icon.position = Vector2(4, 3)
	icon.size = Vector2(28, 28)
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	icon.mouse_filter = MOUSE_FILTER_IGNORE
	root.add_child(icon)
	var plate := ColorRect.new()
	plate.position = Vector2(2, 32)
	plate.size = Vector2(32, 14)
	plate.mouse_filter = MOUSE_FILTER_IGNORE
	root.add_child(plate)
	var level := Art.field("", Vector2(0, 32), 36, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER)
	root.add_child(level)
	var key := Art.field("", Vector2(8, 19), 24, Color8(255, 96, 72), HORIZONTAL_ALIGNMENT_RIGHT)
	key.add_theme_constant_override("outline_size", 2)
	key.add_theme_color_override("font_outline_color", Color.BLACK)
	root.add_child(key)
	root.gui_input.connect(func(event: InputEvent):
		if not (event is InputEventMouseButton and event.pressed):
			return
		if event.button_index == MOUSE_BUTTON_LEFT:
			# The first click chooses a skill, further ones raise it.
			var again := chosen == skill
			choose(skill)
			if event.shift_pressed:
				max_learn_chosen()
			elif again:
				learn_chosen()
			else:
				Art.click()
			root.accept_event()
		elif event.button_index == MOUSE_BUTTON_RIGHT:
			take_back(skill)
			root.accept_event())
	root.set_drag_forwarding(
		func(_at): return drag(skill, root) if info.active and known(skill) > 0 else null,
		Callable(), Callable())
	return {"root": root, "icon": icon, "plate": plate, "level": level, "key": key, "info": info}


func box(name: String) -> StyleBoxFlat:
	if boxes.is_empty():
		for one in [["plain", Color8(84, 76, 64), 1], ["dark", Color8(48, 45, 42), 1], ["master", Color8(236, 170, 60), 2], ["chosen", Color8(255, 226, 120), 2]]:
			boxes[one[0]] = Art.flat(Color(0.03, 0.03, 0.04, 0.95), one[1])
			boxes[one[0]].set_border_width_all(one[2])
			boxes[one[0]].set_corner_radius_all(2)
			boxes[one[0]].anti_aliasing = false
	return boxes[name]


func update_tiles() -> void:
	if job < 0 or not visible and not tiles:
		return
	points.text = str(points_left())
	apply.disabled = wanted.is_empty()
	undo.disabled = wanted.is_empty()
	var keys := {}
	for i in hud.slotted.size():
		if hud.slotted[i]:
			keys[hud.slotted[i]] = Controls.short_key("skill_%d" % (i + 1))
	for skill: int in tiles:
		var tile: Dictionary = tiles[skill]
		var now := planned(skill)
		var most := max_level_for(tile.info, grow_type)
		var master := now > 0 and now >= most
		var held := obstacle(skill)
		var off: bool = now == 0 and held in ["class", "level", "skill"]
		tile.icon.texture = tile.info.icon_off if off and tile.info.icon_off else tile.info.icon
		tile.icon.modulate = Color(0.6, 0.6, 0.6) if off else Color.WHITE
		tile.key.text = keys.get(skill, "")
		tile.level.text = "Master" if master else "Lv %d" % now
		tile.level.add_theme_color_override("font_color", Color8(255, 236, 150) if master else (Color8(120, 222, 57) if now > known(skill) else (Color.WHITE if not off else Art.DIM)))
		tile.plate.color = Color8(150, 72, 8) if master else Color.BLACK
		tile.root.add_theme_stylebox_override("panel", box("chosen" if skill == chosen else ("master" if master else ("dark" if off else "plain"))))
	for edge in edges:
		edge[2] = planned(edge[0]) >= int(tiles[edge[1]].info.required_skills[edge[0]])
	tree.queue_redraw()


func draw_tree() -> void:
	var font := get_theme_default_font()
	for row in rows:
		var y: float = row[1] * STEP.y + 2
		tree.draw_line(Vector2(0, y), Vector2(TREE.size.x, y), Color(1, 1, 1, 0.07), 1)
		var words := str(row[0])
		# Slanted golden numbers.
		tree.draw_set_transform_matrix(Transform2D(Vector2(1, 0), Vector2(-0.3, 1), Vector2(3, y + 14)))
		tree.draw_string_outline(font, Vector2.ZERO, words, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, 2, Color.BLACK)
		tree.draw_string(font, Vector2.ZERO, words, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, GOLD)
		tree.draw_set_transform_matrix(Transform2D.IDENTITY)
	for edge in edges:
		var from: Vector2 = place(tiles[edge[0]].cell) + Vector2(TILE.x / 2, TILE.y)
		var to: Vector2 = place(tiles[edge[1]].cell) + Vector2(TILE.x / 2, 0)
		var color := Color8(222, 170, 80) if edge[2] else Color8(120, 116, 110)
		var turn_at := to.y - 8
		if from.x != to.x:
			tree.draw_line(from, Vector2(from.x, turn_at), color, 2)
			tree.draw_line(Vector2(from.x, turn_at), Vector2(to.x, turn_at), color, 2)
			from = Vector2(to.x, turn_at)
		tree.draw_line(from, to - Vector2(0, 4), color, 3)
		tree.draw_colored_polygon([to + Vector2(-5, -5), to + Vector2(5, -5), to], color)


func refresh_hotkeys() -> void:
	if job < 0:
		return
	for one in slot_buttons:
		var skill: int = hud.slotted[one.slot]
		var info := game.skill(job, skill) if skill else {}
		one.key.text = Controls.short_key("skill_%d" % (one.slot + 1))
		one.icon.texture = info.get("icon")
		one.wrap.tooltip_text = "%s Lv. %d" % [info.name, known(skill)] if info else ""


func choose(skill: int) -> void:
	chosen = skill
	update_tiles()
	var info := game.skill(job, skill)
	if info.is_empty():
		return
	var now := planned(skill)
	var held := obstacle(skill)
	caption.text = "%s Lv %d" % [info.name, now]
	big_icon.texture = info.icon
	facts.text = "%s     %d / %d     SP %d" % ["Active" if info.active else "Passive", now, max_level_for(info, grow_type), info.cost]
	marks[0].visible = held == "level"
	marks[1].visible = held == "skill"
	text.clear()
	var needed: int = info.level + info.level_step * now
	fact("Level", "%d or more" % needed, held != "level")
	if info.command:
		fact("Command", info.command)
	if info.casting > 0:
		fact("Casting", seconds(info.casting))
	if info.cooldown > 0:
		fact("Cooldown", seconds(info.cooldown))
	if info.mp > 0:
		fact("MP", str(roundi(info.mp)))
	if info.item_id > 0 and info.item_count > 0:
		fact("Uses", "%s x%d" % [game.item(info.item_id).get("name", ""), info.item_count])
	if held == "class":
		fact("Class", ", ".join(Array(info.jobs).map(func(which): return game.job_name(job, which))), false)
	if info.required_skills:
		Art.say(text, "\n[Required Skills]\n", GOLD)
		for other: int in info.required_skills:
			var level: int = info.required_skills[other]
			Art.say(text, "%s Lv %d\n" % [game.skill(job, other).get("name", "?"), level], Color.WHITE if planned(other) >= level else Art.BAD)
	Art.say(text, "\n[Description]\n", GOLD)
	if not info.works:
		Art.say(text, "This skill cannot be used yet.\n", Art.BAD)
	Art.say(text, info.text, SAND)
	text.scroll_to_line(0)


func fact(name: String, value: String, good := true) -> void:
	Art.say(text, name + " : ", SAND)
	Art.say(text, value + "\n", Color.WHITE if good else Art.BAD)


static func seconds(value: float) -> String:
	return "%s sec" % String.num(value, 1).trim_suffix(".0")


## Go to the closest skill in a direction.
func step(way: Vector2) -> void:
	var from: Control = tiles[chosen].root if tiles.has(chosen) else null
	var best := -1
	var closest := INF
	for skill: int in tiles:
		var root: Control = tiles[skill].root
		if not from or skill == chosen or not root.visible:
			continue
		var to := root.global_position - from.global_position
		var along := to.dot(way)
		var beside := absf(to.dot(way.orthogonal()))
		if along > 4 and along + beside * 3 < closest:
			closest = along + beside * 3
			best = skill
	if best >= 0:
		Art.click()
		choose(best)
		if tiles[best].has("cell"):
			scroll.ensure_control_visible(tiles[best].root)
	elif common.has(chosen) and way.x:
		turn_strip(int(way.x))


func _unhandled_input(event: InputEvent) -> void:
	if not visible or hud.asking():
		return
	for way in [["up", Vector2.UP], ["down", Vector2.DOWN], ["left", Vector2.LEFT], ["right", Vector2.RIGHT]]:
		if Controls.matches_nav(event, way[0]):
			step(way[1])
			return get_viewport().set_input_as_handled()
	if Controls.matches_event(event, "skills") or Controls.matches_nav(event, "cancel"):
		close()
	elif Controls.matches_nav(event, "confirm"):
		learn_chosen()
	else:
		return
	get_viewport().set_input_as_handled()
