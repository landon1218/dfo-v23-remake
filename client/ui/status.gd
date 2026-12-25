extends Panel
## What one is and wears: gear and figures, looks and creature, and the skills one knows.
## The parts come from `interface/userinfomation/newuserinfo.img`.

const Art = preload("res://ui/art.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const Controls = preload("res://ui/controls.gd")
const Tabs = preload("res://ui/tabs.gd")
const PICTURE = "interface/userinfomation/newuserinfo.img"
const EFFECTS = "interface/status_icon.img"
## Where the pages begin.
const CORNER = Vector2(8, 40)
const WIDE = 230.0
const LIME = Color8(120, 222, 57)
## The skill that stands for the Enchanter's craft.
const ENCHANTING = 191

## Slots of the gear: where they stand, and where their picture lies in frame 14.
const GEAR = {
	"shoulder": [Vector2(5, 5), Vector2(0, 0)], "coat": [Vector2(35, 5), Vector2(30, 0)],
	"pants": [Vector2(5, 35), Vector2(60, 0)], "waist": [Vector2(35, 35), Vector2(30, 30)],
	"shoes": [Vector2(5, 65), Vector2(0, 30)],
	"weapon": [Vector2(167, 5), Vector2(166, 30)], "title name": [Vector2(197, 5), Vector2(196, 30)],
	"wrist": [Vector2(167, 35), Vector2(136, 0)], "amulet": [Vector2(197, 35), Vector2(166, 0)],
	"ring": [Vector2(197, 65), Vector2(196, 0)],
}
## Slots of the second page, whose picture has places for them.
const LOOKS = {
	"hair avatar": Vector2(125, 29), "hat avatar": Vector2(158, 29), "face avatar": Vector2(191, 29),
	"breast avatar": Vector2(125, 63), "coat avatar": Vector2(158, 63), "skin avatar": Vector2(191, 63),
	"waist avatar": Vector2(125, 97), "pants avatar": Vector2(158, 97), "shoes avatar": Vector2(191, 97),
	"creature": Vector2(9, 168), "artifact red": Vector2(192, 167), "artifact blue": Vector2(192, 208),
	"artifact green": Vector2(192, 249),
}
## Figures in the order of the original's page: name, words, and the picture: its number in frame 0
## counted row by row, or below zero that of an effect. The last is what gear raises.
const FIGURES = [
	["hp", "HP", 0, "hp max"], ["mp", "MP", 1, "mp max"],
	["strength", "Strength", 2, "physical attack"], ["vitality", "Vitality", 3, "physical defense"],
	["intelligence", "Intelligence", 4, "magical attack"], ["spirit", "Spirit", 5, "magical defense"],
	["physical_attack", "Phys. Atk", 6, ""], ["physical_defense", "Phys. Def", 7, ""],
	["magical_attack", "Mag. Atk", 8, ""], ["magical_defense", "Mag. Def", 9, ""],
	["physical_critical", "Phys. Crit", -64, "physical critical hit"], ["magical_critical", "Mag. Crit", -65, "magical critical hit"],
	["attack_speed", "Atk. Speed", -58, "attack speed"], ["cast_speed", "Cast Speed", -66, "cast speed"],
	["move_speed", "Mov. Speed", -54, "move speed"], ["jump_power", "Jump", -84, "jump power"],
	["hit_rate", "Hit Rate", -55, "stuck"], ["evasion", "Evasion", -88, "stuck resistance"],
	["hit_recovery", "Recovery", -57, "hit recovery"], ["weight", "Max Weight", -86, "inventory limit"],
	["fire_res", "Fire Res.", 10, "fire resistance"], ["water_res", "Water Res.", 11, "water resistance"],
	["light_res", "Light Res.", 12, "light resistance"], ["dark_res", "Shadow Res.", 13, "dark resistance"],
]

var hud: Control
var game: DfoGame
var sheet := {}
var tab := 0
var tabs: Control
var pages: Array[Control] = []
var cells := {}
var figures: Array[DfoPuppet] = []
var pet: DfoPuppet
var who := Art.field("", Vector2(35, 99), 160, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER)
var class_words := Art.field("", Vector2(35, 112), 160, Art.GOLD, HORIZONTAL_ALIGNMENT_CENTER)
var values := {}
var raised := {}
var grown := Art.field("", Vector2(74, 251), 150, Color.WHITE, HORIZONTAL_ALIGNMENT_RIGHT)
var grown_bar := Control.new()
var duels := Art.field("", Vector2(74, 281), 150, Color.WHITE, HORIZONTAL_ALIGNMENT_RIGHT)
var duel_rank := TextureRect.new()
var purse := Art.field("", Vector2(74, 295), 150, Art.GOLD, HORIZONTAL_ALIGNMENT_RIGHT)
var skill_list := Art.column(2)
var skill_words := Art.label("", Vector2(4, 3), Art.GOLD)


func _ready() -> void:
	Art.furnish(self, "My Info (M)", Vector2(20, 34), Vector2(246, 362), Art.ME)
	tabs = Tabs.make(self, ["Character", "Avatar/Pet", "Skill Level"], Vector2(4, 18), 238, set_tab, 74)
	for i in 3:
		var page := Control.new()
		page.position = CORNER
		page.mouse_filter = MOUSE_FILTER_IGNORE
		add_child(page)
		pages.append(page)
	make_character(pages[0])
	make_looks(pages[1])
	make_skills(pages[2])
	set_tab(0)


static func piece(file: String, frame: int, part: Rect2, at: Vector2) -> TextureRect:
	var cut := AtlasTexture.new()
	cut.atlas = Art.tex(file, frame)
	cut.region = part
	var node := TextureRect.new()
	node.texture = cut
	node.position = at
	node.mouse_filter = MOUSE_FILTER_IGNORE
	return node


func figure(on: Control, place: Rect2, feet: Vector2) -> void:
	var stage := Control.new()
	stage.position = place.position
	stage.size = place.size
	stage.clip_contents = true
	stage.mouse_filter = MOUSE_FILTER_IGNORE
	on.add_child(stage)
	var puppet := DfoPuppet.new()
	puppet.position = feet - place.position
	stage.add_child(puppet)
	figures.append(puppet)


func slot(on: Control, name: String, at: Vector2) -> void:
	var cell := Cell.make(game, "worn", name, at)
	cell.used.connect(func(): game.unequip(name))
	on.add_child(cell)
	if not cells.has(name):
		cells[name] = []
	cells[name].append(cell)


func make_character(page: Control) -> void:
	page.add_child(Art.well(Vector2.ZERO, Vector2(WIDE, 128)))
	# The original shows them from the knees up, over their name.
	figure(page, Rect2(2, 2, WIDE - 4, 95), Vector2(114, 121))
	for name: String in GEAR:
		var at: Vector2 = GEAR[name][0]
		page.add_child(piece(PICTURE, 14, Rect2(GEAR[name][1], Vector2(30, 30)), at))
		slot(page, name, at + Vector2(1, 1))
	page.add_child(who)
	page.add_child(class_words)

	page.add_child(Art.well(Vector2(0, 130), Vector2(WIDE, 118)))
	var rows := GridContainer.new()
	rows.columns = 2
	rows.add_theme_constant_override("h_separation", 2)
	rows.add_theme_constant_override("v_separation", 1)
	page.add_child(Art.scroller(Vector2(3, 133), Vector2(224, 112), rows))
	for one: Array in FIGURES:
		var row := Control.new()
		row.custom_minimum_size = Vector2(105, 18)
		var n: int = one[2]
		if n >= 0:
			row.add_child(piece(PICTURE, 0, Rect2(4 + 114 * (n % 2), 89 + 19 * (n / 2), 16, 16), Vector2(0, 1)))
		else:
			row.add_child(piece(EFFECTS, -n, Rect2(1, 1, 16, 16), Vector2(0, 1)))
		row.add_child(Art.label(one[1], Vector2(18, 2), Color8(214, 206, 189)))
		var arrow := Art.pic(PICTURE, 2, Vector2(64, 6))
		row.add_child(arrow)
		raised[one[0]] = arrow
		var value := Art.field("", Vector2(60, 2), 45, Color.WHITE, HORIZONTAL_ALIGNMENT_RIGHT)
		value.text_overrun_behavior = TextServer.OVERRUN_NO_TRIMMING
		row.add_child(value)
		values[one[0]] = value
		rows.add_child(row)

	page.add_child(Art.well(Vector2(0, 250), Vector2(WIDE, 63)))
	page.add_child(Art.label("Experience", Vector2(5, 251), Color8(214, 206, 189)))
	page.add_child(grown)
	page.add_child(Art.boxed(Art.flat(Color.BLACK), Vector2(5, 268), Vector2(220, 7)))
	grown_bar.position = Vector2(6, 269)
	grown_bar.size = Vector2(0, 5)
	grown_bar.clip_contents = true
	grown_bar.mouse_filter = MOUSE_FILTER_IGNORE
	for x in range(0, 220, 69):
		grown_bar.add_child(piece(PICTURE, 9, Rect2(1, 1, 69, 5), Vector2(x, 0)))
	page.add_child(grown_bar)
	page.add_child(Art.label("Duel", Vector2(5, 281), Color8(214, 206, 189)))
	page.add_child(duels)
	duel_rank.position = Vector2(44, 281)
	duel_rank.mouse_filter = MOUSE_FILTER_IGNORE
	page.add_child(duel_rank)
	page.add_child(Art.label("Gold", Vector2(5, 295), Color8(214, 206, 189)))
	page.add_child(purse)


func make_looks(page: Control) -> void:
	page.add_child(Art.pic(PICTURE, 5))
	figure(page, Rect2(2, 2, 120, 150), Vector2(58, 138))
	figure(page, Rect2(42, 168, 148, 116), Vector2(98, 264))
	pet = figures.pop_back()
	for name: String in LOOKS:
		slot(page, name, LOOKS[name])
	var shop := Art.button("Item Shop", Vector2(74, 288), 82)
	shop.pressed.connect(func():
		hide()
		hud.nx_shop.open_shop())
	page.add_child(shop)


func make_skills(page: Control) -> void:
	page.add_child(Art.well(Vector2.ZERO, Vector2(WIDE, 313)))
	page.add_child(skill_words)
	page.add_child(Art.scroller(Vector2(3, 20), Vector2(224, 290), skill_list))


func set_tab(which: int) -> void:
	tab = clampi(which, 0, pages.size() - 1)
	tabs.pick(tab)
	for i in pages.size():
		pages[i].visible = i == tab
	if tab == 2:
		list_skills()


func show_sheet(now: Dictionary) -> void:
	sheet = now
	if is_node_ready():
		refresh()


## How much what one wears adds to this.
func from_gear(stat: String) -> float:
	var sum := 0.0
	if stat:
		for item: Dictionary in sheet.worn.values():
			var value: Variant = game.item(item.index).get("stats", {}).get(stat, 0.0)
			sum += value.x if value is Vector2 else float(value)
	return -sum if stat == "stuck" else sum


func refresh() -> void:
	if sheet.is_empty() or sheet.job < 0:
		return
	who.text = "Lv.%d %s" % [sheet.level, hud.main.playing if hud.main else ""]
	class_words.text = "[%s]" % game.job_name(sheet.job, sheet.grow_type)
	for name: String in cells:
		for cell: Control in cells[name]:
			cell.put(sheet.worn.get(name, {}))
	for one in figures:
		one.dress(game, sheet.job, sheet.grow_type, sheet.outfit)
	pet.show_creature(game, sheet.worn.get("creature", {}).get("index", -1))

	var span := maxi(sheet.exp_to - sheet.exp_from, 1)
	var got := clampi(sheet.exp - sheet.exp_from, 0, span)
	grown.text = "%s / %s" % [Bag.commas(got), Bag.commas(span)]
	grown.mouse_filter = MOUSE_FILTER_STOP
	grown.tooltip_text = "%.2f%%" % (100.0 * got / span)
	grown_bar.size.x = roundf(218.0 * got / span)
	duels.text = "%d Won  %d Lost" % [sheet.duels_won, sheet.duels_lost]
	duels.mouse_filter = MOUSE_FILTER_STOP
	duels.tooltip_text = "%s Victory Points\n%s / %s to the next rank" % [Bag.commas(sheet.medals), Bag.commas(sheet.duel_points - sheet.duel_from), Bag.commas(maxi(sheet.duel_to - sheet.duel_from, 0))]
	duel_rank.texture = Art.tex("interface/pvp_ranksmall.img", Art.small_rank(sheet.rank))
	purse.text = Bag.commas(sheet.gold)

	var st: Dictionary = sheet.stats
	var texts := {
		"hp": Bag.commas(roundi(sheet.hp_max)), "mp": Bag.commas(roundi(sheet.mp_max)),
		"physical_attack": middle(st.physical_attack), "magical_attack": middle(st.magical_attack),
		"physical_critical": "%.1f%%" % (3.0 + st.physical_critical), "magical_critical": "%.1f%%" % (3.0 + st.magical_critical),
		"attack_speed": "%+.1f%%" % (st.attack_speed / 10.0), "cast_speed": "%+.1f%%" % (st.cast_speed / 10.0),
		"move_speed": "%+.1f%%" % (st.move_speed / 10.0), "hit_rate": "%+.1f%%" % st.hit_rate,
		"evasion": "%+.1f%%" % (st.evasion / 10.0), "weight": "%.0fkg" % (sheet.weight.y / 1000.0),
	}
	for one: Array in FIGURES:
		var name: String = one[0]
		var more := from_gear(one[3]) > 0
		values[name].text = texts[name] if texts.has(name) else str(roundi(st[name]))
		values[name].add_theme_color_override("font_color", LIME if more else Color.WHITE)
		raised[name].visible = more
		raised[name].position.x = 96.0 - values[name].get_theme_font("font").get_string_size(values[name].text, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x
	if tab == 2:
		list_skills()


static func middle(range: Vector2) -> String:
	return str(roundi(range.x)) if range.x == range.y else "%d~%d" % [roundi(range.x), roundi(range.y)]


func list_skills() -> void:
	Art.empty(skill_list)
	if sheet.is_empty() or sheet.job < 0:
		return
	var rows := []
	for skill: int in sheet.skills:
		var info := game.skill(sheet.job, skill)
		if sheet.skills[skill] > 0 and info:
			rows.append([info.level * 1000 + skill, info, sheet.skills[skill]])
	rows.sort_custom(func(a, b): return a[0] < b[0])
	skill_words.text = "%d %s    SP %d" % [rows.size(), "skill" if rows.size() == 1 else "skills", sheet.skill_points]
	if sheet.craft > 0:
		rows.push_front([0, {"name": "Magical Enhancement", "icon": game.skill(sheet.job, ENCHANTING).get("icon")}, sheet.craft_level])
	for row: Array in rows:
		var bar := Art.bar(Vector2.ZERO, Vector2(211, 32))
		var icon := TextureRect.new()
		icon.texture = row[1].icon
		icon.position = Vector2(2, 2)
		icon.mouse_filter = MOUSE_FILTER_IGNORE
		bar.add_child(icon)
		bar.add_child(Art.field(row[1].name, Vector2(35, 9), 130))
		bar.add_child(Art.field("Lv. %d" % row[2], Vector2(165, 9), 40, LIME, HORIZONTAL_ALIGNMENT_RIGHT))
		if row[0] == 0:
			bar.mouse_filter = MOUSE_FILTER_PASS
			bar.tooltip_text = "Enchantment Specialist\n%d / %d to the next level" % [sheet.craft_exp - sheet.craft_from, sheet.craft_to - sheet.craft_from]
		skill_list.add_child(bar)


func _unhandled_input(event: InputEvent) -> void:
	if visible and Controls.matches_nav(event, "cancel"):
		hide()
		get_viewport().set_input_as_handled()
