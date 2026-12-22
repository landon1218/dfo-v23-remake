extends Control
## The chest after a dungeon and the cards that come out of it: one for free, one for gold.
## Pictures, places, times and sounds are the original's (its code at 009fb620, 009f6fc0, 009f95a0).

signal finished

const Art = preload("res://ui/art.gd")
const Layer = preload("res://ui/layer.gd")
const RESULT = "interface/newresult/result.img"
const REWARD = "interface/newresult/reward.img"
const FACES = "character/defaultfaces.img"
enum {COME, PACK, GLITTER, DEAL, CHOOSE, SHOW, LEAVE}
const LENGTHS = {COME: 800, GLITTER: 1800, DEAL: 1700, CHOOSE: 4000, SHOW: 5000, LEAVE: 1500}
const CARDS = 4
const CARD = Vector2(158, 103)
const ROWS = {false: 103.0, true: 356.0}
## Half the time a card takes to turn over.
const TURN = 250
## Each thing picked up takes this long to go into the chest.
const PACK_MS = 125
const MOST_SACKS = 11

var game: DfoGame
var ending := {}
var step := COME
var since := 0.0
var clock := 0.0
var things: Array[Dictionary] = []
var packed := 0
## Cards turned over: what the server said about them, and when.
var turned := {}
var asked := {}
var gold := 0


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	for index: int in ending.found:
		things.append(game.item(index))
	gold = game.sheet().gold
	game.card_turned.connect(card_turned)
	game.sheet_changed.connect(func(sheet): gold = sheet.gold)
	Layer.over(self, func(on): Art.put(on, REWARD, 33, Vector2.ZERO, minf(fade(), 220 / 255.0)))
	Layer.over(self, paint_circle, true)
	Layer.over(self, paint_chest)
	Layer.over(self, paint_glitter, true)
	Layer.over(self, paint_band)
	Layer.over(self, func(on): Art.put(on, REWARD, 103, Vector2.ZERO, band() * 200 / 255.0), true)
	Layer.over(self, paint_cards)
	Layer.over(self, paint_glow, true)
	Layer.over(self, paint_words)


func length() -> float:
	return float(things.size() * PACK_MS) if step == PACK else float(LENGTHS[step])


func _process(delta: float) -> void:
	since += delta * 1000
	clock += delta * 1000
	if step == PACK and packed < things.size() and since > packed * PACK_MS + 25:
		packed += 1
		game.play_sound("REWARD_ICON_OFF")
	if step == CHOOSE and has(false) and has(true):
		next()
	elif since >= length():
		# Whoever does not choose gets a card anyway.
		if step == CHOOSE and not has(false):
			if not asked.get(false, false):
				var left := range(CARDS).filter(func(i): return not turned.has([false, i]))
				ask(false, left.pick_random())
			return
		next()


func next() -> void:
	if step == LEAVE:
		set_process(false)
		finished.emit()
		queue_free()
		return
	step += 1
	since = 0
	match step:
		GLITTER:
			game.play_sound("REWARD_BOX_GLITTER")
		DEAL:
			game.play_sound("REWARD_DIVIDE")


## Whether one has a card of that row.
func has(paid: bool) -> bool:
	return turned.keys().any(func(key): return key[0] == paid and turned[key].mine)


func ask(paid: bool, place: int) -> void:
	asked[paid] = true
	game.pick_card(paid, place)


func card_turned(card: Dictionary) -> void:
	card.at = clock
	card.thing = game.item(card.item) if card.item else {}
	card.opened = false
	turned[[card.paid, card.place]] = card


func place_of(paid: bool, place: int) -> Vector2:
	return Vector2(4 + CARD.x * place, ROWS[paid])


## The card under the mouse that can still be had, as its row and place.
func pointed() -> Array:
	var mouse := get_local_mouse_position()
	if step == CHOOSE:
		for paid: bool in ROWS:
			for i in CARDS:
				if Rect2(place_of(paid, i) + Vector2(3, 3), Vector2(153, 97)).has_point(mouse):
					var free: bool = not turned.has([paid, i]) and not has(paid) and not asked.get(paid, false)
					return [paid, i] if free and (not paid or gold >= ending.price) else []
	return []


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		var card := pointed()
		if card:
			game.play_sound("CLICK_BUTTON2")
			game.play_sound("REWARD_OPEN1")
			ask(card[0], card[1])
	accept_event()


func fade() -> float:
	return clampf(since / length(), 0, 1) if step == COME else 1 - clampf(since / 1000, 0, 1) if step == LEAVE else 1.0


func band() -> float:
	return clampf(since / 1200, 0, 1) if step == DEAL else fade() if step > DEAL else 0.0


func paint_circle(on: Control) -> void:
	Art.turn(on, RESULT, 1, Vector2(111, 31), Vector2(210, 210), clock / 30000.0, 1.0, minf(fade(), 120 / 255.0))


func paint_chest(on: Control) -> void:
	Art.put(on, REWARD, 84, Vector2(0, -62), fade())
	if step > GLITTER:
		return
	var left := 1 - since / length() if step == GLITTER else 1.0
	Art.put(on, REWARD, 35, Vector2.ZERO, minf(fade() * left, 220 / 255.0))
	for i in mini(packed, MOST_SACKS):
		Art.put(on, REWARD, i * 3, Vector2.ZERO, left)
	var font := get_theme_default_font()
	for row in mini(things.size() - packed, 4):
		var thing := things[packed + row]
		var at := Vector2(105, 177 + row * 31)
		if not thing.is_empty():
			on.draw_texture(thing.icon, at, Color(1, 1, 1, fade()))
			on.draw_string(font, at + Vector2(28, 18), thing.name, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color(Art.RARITY[thing.rarity], fade()))
	Art.put(on, REWARD, 53, Vector2.ZERO, fade() * left)


## The chest turns into light before the cards come out.
func paint_glitter(on: Control) -> void:
	if step != GLITTER:
		return
	var part := since / length()
	for i in mini(packed, MOST_SACKS):
		Art.put(on, REWARD, i * 3 + 1, Vector2.ZERO, part)
		Art.put(on, REWARD, i * 3 + 2, Vector2.ZERO, part * 200 / 255.0)
	for light in [[54, 1.0], [55, 200 / 255.0], [56, 200 / 255.0 * 0.78], [57, 150 / 255.0 * 0.78]]:
		Art.put(on, REWARD, light[0], Vector2.ZERO, part * light[1])


func paint_band(on: Control) -> void:
	Art.put(on, REWARD, 34, Vector2(0, -62), band() * 200 / 255.0)


## Where a card is while they are dealt out, and how visible.
func dealt(paid: bool, place: int) -> Array:
	var part := clampf((since - (500 if paid else 0)) / 1200.0, 0, 1)
	var to := place_of(paid, place)
	return [Vector2(lerpf(238, to.x, part), to.y if paid else lerpf(60, to.y, part)), part]


func paint_cards(on: Control) -> void:
	if step < DEAL:
		return
	for paid: bool in ROWS:
		for i in CARDS:
			var at := place_of(paid, i)
			if step == DEAL:
				var now := dealt(paid, i)
				Art.put(on, REWARD, 124 if paid else 45, now[0], now[1])
			elif turned.has([paid, i]):
				open_card(on, turned[[paid, i]], at)
			elif step == CHOOSE:
				face(on, paid, i, at, 1.0)
			elif step == SHOW and since < 200:
				# Nobody wanted these.
				face(on, paid, i, at + Vector2(0, since / 4), 1 - since / 200)


func face(on: Control, paid: bool, i: int, at: Vector2, alpha: float, wide := 1.0) -> void:
	var size := Vector2(wide, 1)
	at.x += 79.5 * (1 - wide)
	if not paid:
		Art.put(on, REWARD, 45 if has(false) and alpha == 1.0 and wide == 1.0 else 36 + i, at, alpha, size)
	elif wide == 1.0 and (gold < ending.price or has(true)) and not turned.has([true, i]):
		Art.put(on, REWARD, 45, at, alpha)
	else:
		Art.put(on, REWARD, 124, at, alpha, size)
		if wide == 1.0:
			Art.number(on, REWARD, 125, ending.price, at + Vector2(104, 62), -5, true, alpha)


func open_card(on: Control, card: Dictionary, at: Vector2) -> void:
	var passed: float = clock - card.at
	if passed < TURN:
		face(on, card.paid, card.place, at, 1.0, 1 - passed / TURN)
		return
	var wide := minf((passed - TURN) / TURN, 1)
	var alpha := fade()
	var corner := at + Vector2(79.5 * (1 - wide), 0)
	Art.put(on, REWARD, 41, corner, alpha, Vector2(wide, 1))
	Art.put(on, REWARD, 44 if card.thing.is_empty() else 43, corner, alpha, Vector2(wide, 1))
	if wide < 1:
		return
	if not card.opened:
		card.opened = true
		game.play_sound("REWARD_OPEN2")
	var font := get_theme_default_font()
	if not card.thing.is_empty():
		on.draw_texture(card.thing.icon, at + Vector2(65, 17), Color(1, 1, 1, alpha))
		centred(on, font, at + Vector2(79, 64), card.thing.name, Color(Art.RARITY[card.thing.rarity], alpha))
	if card.gold:
		centred(on, font, at + Vector2(85, 87), "%d Gold" % card.gold, Color(Art.GOLD, alpha))
	var plate := Vector2(at.x + 3, 60 if not card.paid else 313)
	Art.put(on, REWARD, 60 if card.mine else 61, plate, alpha)
	on.draw_texture_rect(Art.tex(FACES, card.job), Rect2(plate + Vector2(5, 5), Vector2(24, 24)), false, Color(1, 1, 1, alpha))
	on.draw_string(font, plate + Vector2(36, 21), card.name, HORIZONTAL_ALIGNMENT_LEFT, 105, 11, Color(1, 1, 1, alpha))


func centred(on: Control, font: Font, at: Vector2, text: String, colour: Color) -> void:
	var lines := text.split("\n")[0]
	var wide := minf(font.get_string_size(lines, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x, 140)
	on.draw_string_outline(font, at - Vector2(wide / 2, 0).round(), lines, HORIZONTAL_ALIGNMENT_LEFT, 140, 11, 2, Color(0, 0, 0, colour.a))
	on.draw_string(font, at - Vector2(wide / 2, 0).round(), lines, HORIZONTAL_ALIGNMENT_LEFT, 140, 11, colour)


func paint_glow(on: Control) -> void:
	for paid: bool in ROWS:
		for i in CARDS:
			if step == DEAL:
				var now := dealt(paid, i)
				Art.put(on, REWARD, 40, now[0], now[1] * 220 / 255.0)
			elif step == CHOOSE and since < 500 and not turned.has([paid, i]):
				Art.put(on, REWARD, 40, place_of(paid, i), (1 - since / 500) * 220 / 255.0)
	var card := pointed()
	if card:
		Art.put(on, REWARD, 124 if card[0] else 36 + card[1], place_of(card[0], card[1]), 0.6)
	for key: Array in turned:
		var passed: float = clock - turned[key].at - 2 * TURN
		if passed >= 0 and passed < 800 and step < LEAVE:
			var left := 1.0 if passed < 500 else 1 - (passed - 500) / 300
			Art.put(on, REWARD, 87 + mini(int(passed / 500 * 7), 6), place_of(key[0], key[1]) + Vector2(-6, -44), left)


func paint_words(on: Control) -> void:
	if step != CHOOSE:
		return
	if turned.keys().all(func(key): return key[0]):
		Art.put(on, REWARD, 83, Vector2(-3, -250))
		Art.put(on, REWARD, 82, Vector2(-3, -250))
	if turned.keys().all(func(key): return not key[0]):
		Art.put(on, REWARD, 102, Vector2(0, 1))
		Art.put(on, REWARD, 101, Vector2(0, 1))
	if since > 1000:
		var left := maxi(4 - int(since / 1000), 0)
		Art.number(on, REWARD, 114, left, Vector2(561, -8), -5)
		Art.number(on, REWARD, 104, left, Vector2(561, -8), -5)
