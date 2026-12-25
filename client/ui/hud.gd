extends Control
## Everything on screen while playing: bars, slots, minimap, windows, NPC clicking,
## customizable keybinds + controller support, loading screen tips, and instant comparison tooltips.

const Art = preload("res://ui/art.gd")
const Bag = preload("res://ui/bag.gd")
const Cell = preload("res://ui/item_cell.gd")
const Controls = preload("res://ui/controls.gd")
const Cursor = preload("res://ui/cursor.gd")
const Ask = preload("res://ui/ask.gd")
const Tip = preload("res://ui/item_tip.gd")
const Forge = preload("res://ui/forge.gd")
const Safe = preload("res://ui/safe.gd")
const Shop = preload("res://ui/shop.gd")
const Skills = preload("res://ui/skills.gd")
const DungeonSelect = preload("res://ui/dungeon_select.gd")
const Talk = preload("res://ui/talk.gd")
const NpcMenu = preload("res://ui/npc_menu.gd")
const Quest = preload("res://ui/quest.gd")
const Quests = preload("res://ui/quests.gd")
const Signs = preload("res://ui/signs.gd")
const Chat = preload("res://ui/chat.gd")
const Minimap = preload("res://ui/minimap.gd")
const TownMap = preload("res://ui/town_map.gd")
const Foe = preload("res://ui/foe.gd")
const PetGauge = preload("res://ui/pet_gauge.gd")
const Captions = preload("res://ui/captions.gd")
const Score = preload("res://ui/score.gd")
const Result = preload("res://ui/result.gd")
const Cards = preload("res://ui/cards.gd")
const GoOn = preload("res://ui/go_on.gd")
const Party = preload("res://ui/party.gd")
const PartyHud = preload("res://ui/party_hud.gd")
const Status = preload("res://ui/status.gd")
const NxShop = preload("res://ui/nx_shop.gd")
const Lessons = preload("res://ui/lessons.gd")
const GuideBook = preload("res://ui/guide_book.gd")
const EscMenu = preload("res://ui/esc_menu.gd")
const Settings = preload("res://ui/settings.gd")
const Craft = preload("res://ui/craft.gd")
const Cube = preload("res://ui/cube.gd")
const Mail = preload("res://ui/mail.gd")
const Trade = preload("res://ui/trade.gd")
const Duel = preload("res://ui/duel.gd")
const Arena = preload("res://ui/arena.gd")
const Guild = preload("res://ui/guild.gd")
const Using = preload("res://ui/using.gd")
const ViewInfo = preload("res://ui/view_info.gd")
const Opened = preload("res://ui/opened.gd")
const Blessings = preload("res://ui/blessings.gd")
const Shouts = preload("res://ui/shouts.gd")
const TestBench = preload("res://ui/test_bench.gd")
const GoDown = preload("res://ui/go_down.gd")

const HUD = "interface/mainhud.img"
const EPLP = "interface/eplp.img"
## The numbers of a tower's floors.
const FLOORS = "interface/usa_deathtower_rank.img"
## The keys written on slots.
const KEY_RED = Color8(255, 96, 72)
const TOP = 392.0
const FIRST_QUICK = 3
const AFTER_BOSS = 3.0
const RUN_PRESS = 300
const WHISPER = Color(1.0, 0.62, 0.86)
const SHOUT = Color(1.0, 0.78, 0.3)

## Shown while loading besides the original's own tips: what is different here.
const OUR_TIPS = [
	"[NX Item Shop] Press U to open the NX Shop. Earn NX by clearing dungeons at your level, completing quests, and leveling up!",
	"[Controls] Press O or open Settings -> Controls to customize Keyboard and Gamepad bindings anytime.",
]

var main: Node
var game: DfoGame
var place := {}
var hp := Art.pic(HUD, 1)
var mp := Art.pic(HUD, 2)
var exp_bar := Art.pic(HUD, 4)
var level := Art.label("", Vector2(20, TOP + 72))
var points := Art.label("", Vector2(588, TOP + 72))
var hp_hit := Control.new()
var mp_hit := Control.new()
var quick: Array[Control] = []
var slots: Array[TextureRect] = []
var shades: Array[ColorRect] = []
var item_key_lbls: Array[Label] = []
var skill_key_lbls: Array[Label] = []
var skill_lv_lbls: Array[Label] = []
var extra_skill_bar := Control.new()
var expand_btn: TextureButton
var skills_expanded := true
var my_info_popup := Panel.new()
## Skill in each of the 12 slots (0..5 bottom row A-H, 6..11 expandable top row Z-Y), 0 for none.
var slotted := [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
var foe := Foe.new()
var pet_gauge := PetGauge.new()
var party_hud := PartyHud.new()
var captions := Captions.new()
var score := Score.new()
var bag := Bag.new()
var shop := Shop.new()
var forge := Forge.new()
var safe := Safe.new()
var skills := Skills.new()
var status := Status.new()
var party := Party.new()
var nx_shop := NxShop.new()
var esc_menu := EscMenu.new()
var lessons := Lessons.new()
var guide_book := GuideBook.new()
var settings := Settings.new()
var bench := TestBench.new()
var craft := Craft.new()
var cube := Cube.new()
var mail := Mail.new()
var trade := Trade.new()
var duel := Duel.new()
var arena := Arena.new()
var guild := Guild.new()
var view_info := ViewInfo.new()
var using := Using.new()
var blessings := Blessings.new()
var shouts := Shouts.new()
var talk := Talk.new()
var npc_menu := NpcMenu.new()
var quest := Quest.new()
var quests := Quests.new()
var signs := Signs.new()
var chat := Chat.new()
var minimap := Minimap.new()
var town_map := TownMap.new()
var dungeon_select: Control
var revive: Control
var result: Control
var over := false
## Right of the chat, whose lines are up to 300 wide.
var hint := Art.label("", Vector2(304, 366), Art.GOLD)

# Authentic loading screen cover (`loading_screen_map_transition.png`)
var cover := Control.new()
var cover_pic := TextureRect.new()
var cover_title := Art.label("", Vector2(0, 206), Color.WHITE, 20)
var floor_sign: Control
var cover_line := ColorRect.new()
var cover_tip_bg := ColorRect.new()
var cover_tip := Art.label("", Vector2(46, 412), Color(0.95, 0.94, 0.90), 10)
var cover_tween: Tween

var running := false
var last_tap := {}


func _ready() -> void:
	signs.hud = self
	blessings.hud = self
	using.hud = self
	using.game = game
	for layer in [captions, signs, foe, party_hud, score]:
		layer.game = game
		layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(layer)
	build_bottom()
	for layer in [blessings, shouts]:
		layer.game = game
		add_child(layer)
	minimap.hud = self
	minimap.position = Vector2(640, 0)
	add_child(minimap)
	hint.size.x = 332
	hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(hint)
	chat.position = Vector2(4, 290)
	for window in [duel, chat, arena, bag, shop, forge, safe, craft, cube, mail, trade, view_info, skills, status, quests, talk, npc_menu, quest, party, guild, nx_shop, town_map, guide_book, lessons, esc_menu, settings, bench]:
		window.hud = self
		window.game = game
		add_child(window)
	for window in [arena, bag, shop, forge, safe, craft, cube, mail, trade, view_info, skills, status, quests, talk, npc_menu, quest, party, guild, nx_shop, town_map, esc_menu, settings, bench]:
		window.hide()
	if main and main.options.has("test-bench"):
		bench.show()

	build_cover()
	Tip.mount(self)
	Controls.apply_settings(game, self)
	refresh_key_labels()

	game.placed.connect(placed)
	game.sheet_changed.connect(show_sheet)
	game.gate.connect(choose_dungeon)
	game.cleared.connect(show_result)
	game.overheard.connect(talk.overhear)
	game.notice.connect(func(text): chat.add(text, Art.GOLD))
	game.refused.connect(func(text): chat.add(text, Art.BAD))
	game.said.connect(func(from, text): chat.add("%s: %s" % [from, text]))
	game.guild_said.connect(func(from, text): chat.add("[Guild] %s: %s" % [from, text], Color(0.6, 0.95, 0.5)))
	game.party_said.connect(func(from, text): chat.add("[Party] %s: %s" % [from, text], Color(0.45, 0.85, 1.0)))
	game.party_invite.connect(show_party_invite)
	game.opened.connect(show_opened)
	game.safe_here.connect(func(): safe.open())
	game.whispered.connect(func(from, to, text):
		if from == game.own_name():
			chat.add("To %s: %s" % [to, text], WHISPER)
		else:
			chat.last = from
			chat.add("From %s: %s" % [from, text], WHISPER))
	game.shouted.connect(func(from, text): chat.add("%s: %s" % [from, text], SHOUT))
	show_sheet(game.sheet())


func build_cover() -> void:
	cover.size = Vector2(640, 480)
	cover.z_index = 500
	cover.mouse_filter = Control.MOUSE_FILTER_IGNORE
	cover.hide()
	cover_pic.size = Vector2(640, 480)
	cover_pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	cover_pic.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	cover_pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	cover.add_child(cover_pic)

	cover_title.size = Vector2(640, 30)
	cover_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	cover_title.add_theme_constant_override("outline_size", 4)
	cover_title.add_theme_color_override("font_outline_color", Color.BLACK)
	cover_title.mouse_filter = Control.MOUSE_FILTER_IGNORE
	cover.add_child(cover_title)

	cover_line.position = Vector2(190, 238)
	cover_line.size = Vector2(260, 2)
	cover_line.color = Color(0.92, 0.80, 0.45, 0.90)
	cover_line.mouse_filter = Control.MOUSE_FILTER_IGNORE
	cover.add_child(cover_line)

	cover_tip_bg.position = Vector2(36, 404)
	cover_tip_bg.size = Vector2(568, 42)
	cover_tip_bg.color = Color(0.02, 0.03, 0.05, 0.78)
	cover_tip_bg.mouse_filter = Control.MOUSE_FILTER_IGNORE
	cover.add_child(cover_tip_bg)

	cover_tip.size = Vector2(548, 30)
	cover_tip.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	cover_tip.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	cover_tip.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	cover_tip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	cover.add_child(cover_tip)
	add_child(cover)


func clipped(picture: TextureRect, at: Vector2) -> Control:
	var box := Control.new()
	box.position = at
	box.size = picture.texture.get_size()
	box.clip_contents = true
	box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	picture.position = Vector2.ZERO
	box.add_child(picture)
	return box


func build_bottom() -> void:
	var frame := Art.pic(HUD, 0, Vector2(0, TOP))
	frame.mouse_filter = Control.MOUSE_FILTER_STOP
	add_child(frame)
	add_child(clipped(hp, Vector2(11, TOP + 14)))
	add_child(clipped(mp, Vector2(571, TOP + 14)))
	add_child(clipped(exp_bar, Vector2(71, TOP + 81)))
	add_child(Art.pic(HUD, 22, Vector2(279, TOP + 48)))
	hp_hit.position = Vector2(11, TOP + 14)
	hp_hit.size = Vector2(56, 56)
	hp_hit.mouse_filter = Control.MOUSE_FILTER_PASS
	add_child(hp_hit)
	mp_hit.position = Vector2(571, TOP + 14)
	mp_hit.size = Vector2(56, 56)
	mp_hit.mouse_filter = Control.MOUSE_FILTER_PASS
	add_child(mp_hit)
	for text in [[level, 38.0], [points, 32.0]]:
		text[0].size = Vector2(text[1], 14)
		text[0].horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		add_child(text[0])
	for i in 6:
		var cell := Cell.make(game, "quick", FIRST_QUICK + i, Vector2(88 + i * 30, TOP + 49))
		cell.used.connect(func(): using.use(cell.place))
		cell.dropped.connect(func(from):
			if from.kind in ["bag", "quick"]:
				# Only what can be used from there belongs on a key.
				if from.item.is_empty() or not game.item(from.item.index).get("usable", false):
					return
				bag.move(from, cell)
				game.play_sound("ICON_DROP_TO_QUICKSLOT"))
		cell.more = bag.hints
		quick.append(cell)
		add_child(cell)
		var kl := Art.field(str(i + 1), Vector2(88 + i * 30, TOP + 63), 26, KEY_RED, HORIZONTAL_ALIGNMENT_RIGHT)
		kl.add_theme_constant_override("outline_size", 2)
		kl.add_theme_color_override("font_outline_color", Color.BLACK)
		kl.mouse_filter = Control.MOUSE_FILTER_IGNORE
		item_key_lbls.append(kl)
		add_child(kl)
	for i in 6:
		var at := Vector2(379 + i * 30, TOP + 49)
		_build_skill_slot(self, i, at)

	# Authentic DFO expandable upper 6-slot skill bar (slots 6..11), cropped from the real
	# `interface/mainhud.img` gothic bronze frame + swirl slot artwork so it matches the lower bar 1:1.
	extra_skill_bar.position = Vector2(376, TOP + 12)
	extra_skill_bar.size = Vector2(184, 34)
	extra_skill_bar.mouse_filter = Control.MOUSE_FILTER_PASS
	var bar_atlas := AtlasTexture.new()
	bar_atlas.atlas = Art.tex(HUD, 0)
	bar_atlas.region = Rect2(376, 44, 184, 34)
	var bar_bg := TextureRect.new()
	bar_bg.texture = bar_atlas
	bar_bg.position = Vector2.ZERO
	bar_bg.size = Vector2(184, 34)
	bar_bg.mouse_filter = Control.MOUSE_FILTER_IGNORE
	extra_skill_bar.add_child(bar_bg)
	add_child(extra_skill_bar)
	for i in 6:
		_build_skill_slot(extra_skill_bar, 6 + i, Vector2(3 + i * 30, 5))

	# Authentic DFO gold arrow button (`mainhud.img` frames 30..35, 7x11) seated in the groove left of the skill bar.
	skills_expanded = bool(main.setting("skills_expanded", true)) if main else true
	extra_skill_bar.visible = skills_expanded
	expand_btn = TextureButton.new()
	expand_btn.position = Vector2(369, TOP + 58)
	expand_btn.tooltip_text = "Expand / Collapse Upper Skill Hotbar"
	_sync_expand_arrow()
	expand_btn.pressed.connect(func():
		skills_expanded = not skills_expanded
		extra_skill_bar.visible = skills_expanded
		_sync_expand_arrow()
		Art.click()
		if main:
			main.set_setting("skills_expanded", skills_expanded))
	add_child(expand_btn)
	pet_gauge.game = game
	pet_gauge.position = Vector2(558, TOP - 8)
	add_child(pet_gauge)

	# Authentic DFO V23 center 5 HUD buttons (frames 5..19):
	# [5..7] My Info menu, [8..10] Party/Friends, [11..13] Skill Tree, [14..16] NX Item Shop, [17..19] System Menu.
	var buttons := [
		[5, "My Info (Inventory / Stats / Quests)", _toggle_my_info_popup],
		[8, "Community (Party / Friends)", func():
			my_info_popup.hide()
			party.open_mode("party")],
		[11, "Skill Tree (K)", func():
			my_info_popup.hide()
			toggle(skills)],
		[14, "NX Item Shop (U)", func():
			my_info_popup.hide()
			nx_shop.open_shop()],
		[17, "System Menu (Esc)", func():
			my_info_popup.hide()
			open_menu()],
	]
	for i in buttons.size():
		var first: int = buttons[i][0]
		var button := Art.picture_button(HUD, [first, first + 1, first + 2], Vector2(280 + i * 17, TOP + 57))
		button.tooltip_text = buttons[i][1]
		button.pressed.connect(buttons[i][2])
		add_child(button)

	_build_my_info_popup()


func _sync_expand_arrow() -> void:
	var base := 30 if skills_expanded else 33
	expand_btn.texture_normal = Art.tex(HUD, base)
	expand_btn.texture_hover = Art.tex(HUD, base + 1)
	expand_btn.texture_pressed = Art.tex(HUD, base + 2)


func _build_my_info_popup() -> void:
	const MYINFO = "interface/globalnavigation/myinfomenu.img"
	var entries := [
		[0, func(): toggle(bag)],
		[4, func(): toggle(skills)],
		[8, func(): toggle(status)],
		[16, func(): toggle(quests)],
		[20, func(): town_map.open()],
	]
	var row_h := 26
	var w := 114
	var h := entries.size() * row_h + 6
	my_info_popup.position = Vector2(248, TOP + 46 - h)
	my_info_popup.size = Vector2(w, h)
	my_info_popup.z_index = 40
	my_info_popup.add_theme_stylebox_override("panel", Art.flat(Color(0.05, 0.06, 0.10, 0.96), Color(0.55, 0.50, 0.36, 0.95)))
	my_info_popup.hide()
	for idx in entries.size():
		var base: int = entries[idx][0]
		var act: Callable = entries[idx][1]
		var row := Control.new()
		row.position = Vector2(3, 3 + idx * row_h)
		row.size = Vector2(108, 26)
		row.mouse_filter = Control.MOUSE_FILTER_STOP
		var pic := TextureRect.new()
		var t_norm := Art.tex(MYINFO, base)
		var t_hov := Art.tex(MYINFO, base + 1)
		var t_down := Art.tex(MYINFO, base + 2)
		pic.texture = t_norm
		pic.position = Vector2(5, 3)
		pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.add_child(pic)
		row.mouse_entered.connect(func():
			pic.texture = t_hov
			pic.position = Vector2.ZERO)
		row.mouse_exited.connect(func():
			pic.texture = t_norm
			pic.position = Vector2(5, 3))
		row.gui_input.connect(func(ev: InputEvent):
			if ev is InputEventMouseButton and ev.button_index == MOUSE_BUTTON_LEFT:
				if ev.pressed:
					pic.texture = t_down
					pic.position = Vector2.ZERO
				else:
					Art.click()
					pic.texture = t_norm
					pic.position = Vector2(5, 3)
					my_info_popup.hide()
					act.call())
		my_info_popup.add_child(row)
	add_child(my_info_popup)


func _toggle_my_info_popup() -> void:
	my_info_popup.visible = not my_info_popup.visible
	if my_info_popup.visible:
		my_info_popup.move_to_front()


func _build_skill_slot(parent: Node, idx: int, at: Vector2) -> void:
	var slot := TextureRect.new()
	slot.position = at
	slot.size = Vector2(28, 28)
	slot.gui_input.connect(func(event):
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
			put_skill(idx, 0))
	slots.append(slot)
	parent.add_child(slot)
	var shade := ColorRect.new()
	shade.color = Color(0, 0, 0, 0.65)
	shade.position = at
	shade.size = Vector2(28, 0)
	shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	shades.append(shade)
	parent.add_child(shade)
	var lv_lbl := Art.field("", at + Vector2(0, -2), 28, Color8(90, 214, 255), HORIZONTAL_ALIGNMENT_RIGHT)
	lv_lbl.add_theme_constant_override("outline_size", 2)
	lv_lbl.add_theme_color_override("font_outline_color", Color.BLACK)
	lv_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	skill_lv_lbls.append(lv_lbl)
	parent.add_child(lv_lbl)
	var sk_lbl := Art.field(Controls.short_key("skill_%d" % (idx + 1)), at + Vector2(0, 15), 27, KEY_RED, HORIZONTAL_ALIGNMENT_RIGHT)
	sk_lbl.add_theme_constant_override("outline_size", 2)
	sk_lbl.add_theme_color_override("font_outline_color", Color.BLACK)
	sk_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	skill_key_lbls.append(sk_lbl)
	parent.add_child(sk_lbl)


func refresh_key_labels() -> void:
	for i in mini(6, item_key_lbls.size()):
		item_key_lbls[i].text = Controls.short_key("item_%d" % (i + 1))
	for i in mini(12, skill_key_lbls.size()):
		skill_key_lbls[i].text = Controls.short_key("skill_%d" % (i + 1))
	for pair in [[bag, "Inventory", "inventory"], [status, "My Info", "status"], [quests, "Quests", "quests"], [settings, "Settings", "settings"], [esc_menu, "Menu", "menu"]]:
		Art.caption(pair[0]).text = "%s (%s)" % [pair[1], Controls.short_key(pair[2]).capitalize()]
	if skills and skills.is_node_ready():
		skills.refresh_hotkeys()
		skills.update_tiles()


func placed(info: Dictionary) -> void:
	var entering: bool = info.has("dungeon") and (over or not place.has("dungeon"))
	over = false
	if info.has("duel"):
		info.name = Arena.FIELDS.get(info.arena, info.name)
	var before := place
	place = info
	for window in [dungeon_select, result]:
		if window:
			window.queue_free()
	dungeon_select = null
	result = null
	using.tool = -1
	for w in [my_info_popup, talk, npc_menu, quest, shop, forge, safe, craft, cube, mail, view_info, esc_menu, town_map, guide_book]:
		w.hide()
	Tip.hide_all()
	minimap.show()
	signs.show()
	minimap.placed(game, info)
	if entering or not info.has("dungeon"):
		score.reset()
	if entering:
		var d_info := game.dungeon(info.dungeon)
		cover_with(d_info.get("cutscene"), 1.35, d_info.get("name", info.get("name", "")))
		game.show_title(info.dungeon, 1450.0)
	elif not info.has("duel"):
		cover_with(Art.tex(Art.COMMON, 129), 0.12, "")
	duel.placed(info)
	arena.placed(info, before)
	lessons.placed(info)
	if lessons.in_clearing():
		minimap.hide()
	if info.has("floor"):
		show_floor(info, 1.45 if entering else 0.3)


## The number of a tower's floor, and what the original tells about whoever waits on some of them.
func show_floor(info: Dictionary, wait: float) -> void:
	if floor_sign:
		floor_sign.queue_free()
	floor_sign = Control.new()
	floor_sign.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var parts := [[FLOORS, int(info.floor) - 1, 96.0, 100.0]]
	if info.has("story"):
		parts = [[info.story, 1, 150.0, 320.0], [info.story, 0, 150.0, 320.0]]
	for part: Array in parts:
		var picture := Art.tex(part[0], part[1])
		if picture:
			var sign := Art.pic(part[0], part[1])
			sign.position = (Vector2(part[3], part[2]) - picture.get_size() / 2).round()
			floor_sign.add_child(sign)
	add_child(floor_sign)
	floor_sign.modulate = Color.TRANSPARENT
	var tween := floor_sign.create_tween()
	tween.tween_interval(wait)
	tween.tween_property(floor_sign, "modulate", Color.WHITE, 0.2)
	tween.tween_interval(4.5 if info.has("story") else 1.8)
	tween.tween_property(floor_sign, "modulate", Color.TRANSPARENT, 0.4)
	tween.tween_callback(floor_sign.queue_free)


## Hide the change of place behind an authentic DFO loading screen (`loading_screen_map_transition.png`).
func cover_with(texture: Variant, seconds: float, area_title := "") -> void:
	if not texture is Texture2D:
		return
	if cover_tween and cover_tween.is_valid():
		cover_tween.kill()
	cover_pic.texture = texture
	var show_loading := area_title != ""
	cover_title.visible = show_loading
	cover_line.visible = show_loading
	cover_tip_bg.visible = show_loading
	cover_tip.visible = show_loading
	if show_loading:
		cover_title.text = area_title
		var tips := game.loading_tips()
		tips.append_array(OUR_TIPS)
		cover_tip.text = tips[randi() % tips.size()]
	cover.modulate = Color.WHITE
	cover.show()
	cover.move_to_front()
	cover_tween = create_tween()
	cover_tween.tween_interval(seconds)
	cover_tween.tween_property(cover, "modulate", Color.TRANSPARENT, 0.25)
	cover_tween.tween_callback(cover.hide)


func show_sheet(sheet: Dictionary) -> void:
	level.text = "%d" % sheet.level
	points.text = "%d" % sheet.skill_points
	var part := 0.0
	if sheet.exp_to > sheet.exp_from:
		part = float(sheet.exp - sheet.exp_from) / float(sheet.exp_to - sheet.exp_from)
	(exp_bar.get_parent() as Control).size.x = 497 * clampf(part, 0, 1)
	if sheet.job >= 0:
		if slotted.max() == 0:
			load_slots(sheet)
		else:
			draw_slots()
	bag.show_sheet(sheet)
	safe.show_sheet()
	for cell in quick:
		cell.put(sheet.bag.get(cell.place, {}))
	skills.show_sheet(sheet)
	status.show_sheet(sheet)
	lessons.fresh = true


func slot_setting() -> String:
	return "skills_%s" % main.playing


func load_slots(sheet: Dictionary) -> void:
	var saved: Array = main.setting(slot_setting(), [])
	for i in mini(saved.size(), 12):
		if sheet.skills.has(saved[i]):
			slotted[i] = saved[i]
	for skill: int in sheet.skills if saved.is_empty() else {}:
		var info := game.skill(sheet.job, skill)
		if slotted.has(0) and info.get("active", false) and info.get("works", false):
			slotted[slotted.find(0)] = skill
	draw_slots()


func put_skill(slot: int, skill: int) -> void:
	var old := slotted.find(skill)
	if skill and old >= 0:
		slotted[old] = slotted[slot]
	slotted[slot] = skill
	main.set_setting(slot_setting(), slotted)
	draw_slots()


func draw_slots() -> void:
	var s := game.sheet()
	var job: int = s.job
	var skills_map: Dictionary = s.get("skills", {})
	for i in 12:
		var sid: int = slotted[i]
		var info := game.skill(job, sid) if sid else {}
		var known: int = int(skills_map.get(sid, 0)) if sid else 0
		slots[i].texture = info.get("icon")
		slots[i].tooltip_text = "%s Lv.%d" % [info.get("name", ""), known] if sid and not info.is_empty() else ""
		if i < skill_lv_lbls.size():
			skill_lv_lbls[i].text = "Lv.%d" % known if sid and known > 0 else ""


func _process(_delta: float) -> void:
	var now := game.vitals()
	if now.is_empty():
		return
	fill_orb(hp, now.hp / maxf(now.hp_max, 1.0))
	fill_orb(mp, now.mp / maxf(now.mp_max, 1.0))
	hp_hit.tooltip_text = "HP: %d / %d" % [int(roundf(now.hp)), int(roundf(now.hp_max))]
	mp_hit.tooltip_text = "MP: %d / %d" % [int(roundf(now.mp)), int(roundf(now.mp_max))]
	for i in 12:
		shades[i].size.y = 28.0 * game.cooldown(slotted[i]) if slotted[i] else 0.0
	if now.dead and not revive and not place.has("duel"):
		ask_revive()
	elif not now.dead and revive:
		revive.queue_free()
		revive = null
	var person := someone()
	var interact_key := Controls.key_label("interact")
	hint.text = "" if person.is_empty() or busy() or shop.visible or forge.visible or safe.visible else "%s  [%s or Click]" % [person.label, interact_key]
	update_hover_and_cursor()
	steer()


func update_hover_and_cursor() -> void:
	if shop.visible and shop.mode == "sell":
		game.hovered_npc = -1
		Cursor.set_mode("sell")
		return
	if shop.visible and shop.mode == "fix":
		game.hovered_npc = -1
		Cursor.set_mode("repair")
		return
	var mpos := get_viewport().get_mouse_position()
	if shop.visible and shop.mode == "" and shop.get_global_rect().has_point(mpos):
		game.hovered_npc = -1
		Cursor.set_mode("buy")
		return
	if forge.visible:
		game.hovered_npc = -1
		Cursor.set_mode("reinforce" if forge.mode == "reinforce" else "dismantle")
		return
	if using.tool >= 0:
		game.hovered_npc = -1
		Cursor.set_mode("reinforce")
		return
	if busy():
		game.hovered_npc = -1
		Cursor.set_mode("normal")
		return
	if mpos.y >= TOP or pointer_over_window(mpos):
		game.hovered_npc = -1
		Cursor.set_mode("normal")
		return
	if place.has("town") or over or game.doors_are_open():
		var hit := game.person_at(mpos)
		if not hit.is_empty():
			game.hovered_npc = int(hit.index)
			Cursor.set_mode("talk")
			return
	game.hovered_npc = -1
	Cursor.set_mode("normal")


func pointer_over_window(mpos: Vector2) -> bool:
	for w in [my_info_popup, arena, bag, shop, forge, safe, craft, cube, mail, trade, view_info, skills, status, quests, party, guild, bench]:
		if w.visible and w.get_global_rect().has_point(mpos):
			return true
	return false


func fill_orb(orb: TextureRect, part: float) -> void:
	var empty := roundf(56.0 * (1.0 - clampf(part, 0, 1)))
	var box := orb.get_parent() as Control
	box.position.y = TOP + 14 + empty
	box.size.y = 56 - empty
	orb.position.y = -empty


func someone() -> Dictionary:
	return game.person_nearby() if place.has("town") or over or game.doors_are_open() else {}


func asking() -> bool:
	return get_tree().get_first_node_in_group("questions") != null


func _can_drop_data(_at: Vector2, data: Variant) -> bool:
	return data is Control and data.get("kind") in ["bag", "quick"]


func _drop_data(_at: Vector2, data: Variant) -> void:
	bag.throw_away(data)


func typing_anywhere() -> bool:
	return chat.typing() or (get_viewport().gui_get_focus_owner() is LineEdit or get_viewport().gui_get_focus_owner() is TextEdit)


func busy() -> bool:
	return (
		typing_anywhere()
		or asking()
		or (talk.visible and not talk.in_passing)
		or npc_menu.visible
		or shop.visible
		or trade.visible
		or craft.visible
		or mail.visible
		or questing()
		or dungeon_select != null
		or nx_shop.visible
		or town_map.visible
		or skills.visible
		or esc_menu.visible
		or guide_book.visible
		or has_node("Comic")
		or settings.visible
		or result is Result
		or result is Cards
	)


func questing() -> bool:
	return quest.visible and quest.mode != "look"


func steer() -> void:
	if busy() or main.bot:
		if not main.bot:
			game.steer(0, 0, false)
		return
	var mv := Controls.move_vector()
	if mv.x == 0 and mv.y == 0:
		running = false
	var down := PackedInt32Array()
	for i in 12:
		if slotted[i] and Controls.is_pressed("skill_%d" % (i + 1)):
			down.append(slotted[i])
	var typing := PackedByteArray()
	for key in ["attack", "jump", "skill_key", "interact"]:
		typing.append(int(Controls.is_pressed(key)))
	game.hold(typing, down)
	game.steer(mv.x, mv.y, running)


func _unhandled_input(event: InputEvent) -> void:
	# Close My Info flyout when clicking elsewhere
	if event is InputEventMouseButton and event.pressed and my_info_popup.visible:
		if not my_info_popup.get_global_rect().has_point(event.position):
			my_info_popup.hide()
	# Left-click on an NPC in the game world opens the authentic DFO NPC Context Menu (`npc_context_menu.png`)!
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		if not busy() and event.position.y < TOP and not pointer_over_window(event.position):
			if place.has("town") or over or game.doors_are_open():
				var hit := game.person_at(event.position)
				if not hit.is_empty():
					npc_menu.open(hit, event.position)
					get_viewport().set_input_as_handled()
					return

	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT and place.has("town"):
		if not busy() and event.position.y < TOP and not pointer_over_window(event.position):
			var other := game.player_at(event.position)
			if other:
				npc_menu.open_player(other, event.position)
				return get_viewport().set_input_as_handled()

	if typing_anywhere():
		return

	# ESC / Controller Start closes topmost window or opens System Menu
	if Controls.matches_event(event, "menu"):
		escape()
		get_viewport().set_input_as_handled()
		return

	if busy():
		return

	# Double-tap Left / Right (keyboard or D-pad) to sprint
	if Controls.matches_event(event, "move_left"):
		var now := Time.get_ticks_msec()
		running = running or now - last_tap.get("left", -RUN_PRESS) < RUN_PRESS
		last_tap["left"] = now
		return
	if Controls.matches_event(event, "move_right"):
		var now := Time.get_ticks_msec()
		running = running or now - last_tap.get("right", -RUN_PRESS) < RUN_PRESS
		last_tap["right"] = now
		return

	if Controls.matches_event(event, "attack") and revive:
		if revive.counting():
			game.revive()
	elif Controls.matches_event(event, "attack"):
		game.attack()
		lessons.did("attack")
	elif Controls.matches_event(event, "jump"):
		game.jump()
		lessons.did("jump")
	elif Controls.matches_event(event, "skill_key"):
		game.command(false)
		lessons.did("skill")
	elif Controls.matches_event(event, "interact"):
		var person := someone()
		if person.is_empty():
			game.command(true)
		else:
			npc_menu.open(person)
	elif Controls.matches_event(event, "creature"):
		game.command_creature(false)
	elif Controls.matches_event(event, "creature_over"):
		game.command_creature(true)
	elif Controls.matches_event(event, "inventory"):
		toggle(bag)
	elif Controls.matches_event(event, "skills"):
		toggle(skills)
	elif Controls.matches_event(event, "status"):
		toggle(status)
	elif Controls.matches_event(event, "quests"):
		toggle(quests)
	elif Controls.matches_event(event, "minimap"):
		town_map.open()
	elif Controls.matches_event(event, "party"):
		party.open_mode("party")
	elif Controls.matches_event(event, "friends"):
		party.open_mode("friends")
	elif Controls.matches_event(event, "guild"):
		guild.toggle()
	elif Controls.matches_event(event, "arena"):
		arena.toggle()
	elif Controls.matches_event(event, "names"):
		captions.show_item_names = not captions.show_item_names
	elif Controls.matches_event(event, "nx_shop"):
		nx_shop.open_shop()
	elif Controls.matches_event(event, "settings"):
		settings.open_tab(0)
	elif event is InputEventKey and event.pressed and not event.echo and event.physical_keycode == KEY_F10:
		toggle(bench)
	elif event is InputEventKey and event.pressed and not event.echo and event.physical_keycode in [KEY_ENTER, KEY_KP_ENTER]:
		chat.begin()
	else:
		for i in 12:
			if Controls.matches_event(event, "skill_%d" % (i + 1)):
				var skill: int = slotted[i]
				if skill:
					game.use_skill(skill)
					lessons.did("skill")
				get_viewport().set_input_as_handled()
				return
		for i in 6:
			if Controls.matches_event(event, "item_%d" % (i + 1)):
				var cell := quick[i]
				if cell.item:
					using.use(cell.place)
				get_viewport().set_input_as_handled()
				return
		return
	get_viewport().set_input_as_handled()


func toggle(window: Control) -> void:
	window.visible = not window.visible
	if window.visible:
		window.move_to_front()
	Tip.hide_all()
	game.play_sound("WINDOW_SHOW" if window.visible else "WINDOW_CLOSE")


func show_opened(item: int, got: Array) -> void:
	var old := get_node_or_null("Opened")
	if old:
		old.free()
	add_child(Opened.of(game, item, got))


func escape() -> void:
	Tip.hide_all()
	if using.tool >= 0:
		using.tool = -1
		return
	if trade.visible:
		return game.cancel_trade()
	if dungeon_select:
		dungeon_select.close()
		return
	for window in [my_info_popup, settings, esc_menu, guide_book, town_map, nx_shop, npc_menu, talk, quest, shop, forge, safe, craft, cube, mail, view_info, bag, quests, skills, status, party, guild, arena]:
		if window.visible:
			if window == settings:
				settings.cancel_and_close()
			else:
				window.hide()
			return
	open_menu()


func open_party() -> void:
	party.open_mode("party")


func show_party_invite(info: Dictionary) -> void:
	if Controls.reject_invites:
		game.respond_invite(int(info.party), false)
		return
	var pid: int = info.party
	var words := func(_n): return "%s invites you to the party\n\"%s\".\nWill you join?" % [info.from, info.title]
	var ask: Panel = Ask.about(self, words, func(_n): game.respond_invite(pid, true))
	ask.refuse = func(): game.respond_invite(pid, false)


func open_menu() -> void:
	toggle(esc_menu)


func choose_dungeon(list: Array[Dictionary]) -> void:
	if dungeon_select or list.is_empty():
		return
	Tip.hide_all()
	dungeon_select = DungeonSelect.new()
	dungeon_select.game = game
	dungeon_select.hud = self
	dungeon_select.list = list
	dungeon_select.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(dungeon_select)


func ask_revive() -> void:
	revive = GoDown.new()
	revive.game = game
	revive.hell = place.get("hell", false)
	add_child(revive)


func show_result(ending: Dictionary) -> void:
	over = true
	var here := place
	await get_tree().create_timer(AFTER_BOSS).timeout
	if place == here:
		score.reset()
		show_after(Result.new(), ending, func():
			show_after(Cards.new(), ending, func():
				game.camp()
				result = GoOn.new()
				result.game = game
				# The question stands where these are.
				minimap.hide()
				signs.hide()
				add_child(result)))


func show_after(screen: Control, ending: Dictionary, then: Callable) -> void:
	Tip.hide_all()
	for window in [bag, shop, forge, safe, craft, cube, mail, view_info, skills, status, quests, talk, npc_menu, quest, nx_shop, esc_menu, settings]:
		window.hide()
	result = screen
	screen.game = game
	screen.ending = ending
	screen.finished.connect(then)
	add_child(screen)
