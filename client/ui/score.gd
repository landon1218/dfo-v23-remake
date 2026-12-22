extends Control
## How one is doing in a dungeon: the score so far, hits in a row and what was done well.
## Places and times are the original's (its code at 0053aa40, 0053c590, 00538e20 and 00539290).

const Art = preload("res://ui/art.gd")
const Layer = preload("res://ui/layer.gd")
const COMBO = "common/etc/combo.img"
## Hits belong together when they follow within this time; the counter shows a little longer.
const TOGETHER = 1500
const SHOWN = 3000
const MOST = 70.0
## Pictures of words over the head, and the voice that goes with them.
const FEATS = {"overkill": [87, "HK2_OVERKILL"], "behind": [86, "HK2_BACK_ATK"], "counter": [85, "HK2_COUNTER"]}
const VOICE_WAIT = 500

var game: DfoGame
var score := {}
var hits := 0
var last_hit := -SHOWN
var hits_open := false
var aerial := 0
var last_aerial := -SHOWN
## When "Aerial" shows.
var aerial_at := -SHOWN
var aerial_said := true
var style_at := -SHOWN
var technique_at := -SHOWN
var taken := 0
var taken_at := -SHOWN
## Since when each word is over the head, and voices yet to come.
var praised := {}
var voices := {}


func _ready() -> void:
	Layer.over(self, paint_glow, true)
	Layer.over(self, paint)
	game.landed.connect(landed)
	game.suffered.connect(suffered)
	game.scored.connect(scored)


func _process(_delta: float) -> void:
	var now := Time.get_ticks_msec()
	if hits_open and now - last_hit > TOGETHER:
		hits_open = false
		if hits > 19 and aerial > 7:
			game.play_sound("R_HK2_1GOOD")
		elif hits > 9 and aerial > 3:
			game.play_sound("R_HK2_2GOOD")
		elif hits > 1 and aerial > 1:
			game.play_sound("R_HK2_3GOOD")
	if not aerial_said and now >= aerial_at:
		aerial_said = true
		game.play_sound("HK2_AIRIAL")
	for feat: String in voices.keys():
		if now >= voices[feat]:
			voices.erase(feat)
			game.play_sound(FEATS[feat][1])


## A new dungeon starts from nothing.
func reset() -> void:
	score = {}
	hits = 0
	aerial = 0
	last_hit = -SHOWN


func landed(feats: Dictionary) -> void:
	var now := Time.get_ticks_msec()
	if now - last_hit > TOGETHER:
		hits = 0
	if now - last_aerial > TOGETHER:
		aerial = 0
	hits += 1
	last_hit = now
	hits_open = true
	if feats.aerial:
		aerial += 1
		last_aerial = now
		if aerial_said and now - aerial_at > 725:
			aerial_at = now + 1000
			aerial_said = false
	for feat: String in FEATS:
		if feats[feat]:
			praised[feat] = now
			voices[feat] = now + VOICE_WAIT


func suffered() -> void:
	var now := Time.get_ticks_msec()
	taken = taken + 1 if now - taken_at < TOGETHER else 1
	taken_at = now


func scored(now: Dictionary) -> void:
	if not score.is_empty():
		if now.style > score.style:
			style_at = Time.get_ticks_msec()
			game.play_sound("HK_STYLE")
		if now.technique > score.technique:
			technique_at = Time.get_ticks_msec()
			game.play_sound("HK_TECHNIC")
	score = now


## Things come in from the right and swing a little past their place.
func slide(since: int, ms := 250) -> float:
	if since < ms:
		return lerpf(110, 0, since / float(ms)) - 5
	return lerpf(0, 5, (since - ms) / 50.0) - 5 if since < ms + 50 else 0.0


func paint_glow(on: Control) -> void:
	var since := Time.get_ticks_msec() - aerial_at
	if since >= 0 and since < 325:
		Art.put(on, COMBO, 108 if since < 125 else 109 if since < 250 else 110, Vector2(415, 195))


## The number of hits is on the screen.
func counting() -> bool:
	return hits >= 2 and Time.get_ticks_msec() - last_hit < SHOWN


func paint(on: Control) -> void:
	var now := Time.get_ticks_msec()
	if not score.is_empty():
		running_score(on)
	if counting():
		counter(on, now - last_hit)
	if now >= aerial_at and now - aerial_at < 725:
		Art.put(on, COMBO, 100, Vector2(555, 200))
	if now - style_at < TOGETHER:
		pop(on, 43, int(score.get("style", 0)), 549, now - style_at)
	if now - technique_at < TOGETHER:
		pop(on, 99, int(score.get("technique", 0)), 513, now - technique_at)
	if now - taken_at < TOGETHER:
		var x := slide(now - taken_at)
		Art.put(on, COMBO, 98, Vector2(508 + x, 248))
		Art.number(on, COMBO, 88, taken, Vector2(571 + x, 248), -4)
	for feat: String in praised.keys():
		if now - praised[feat] >= 900:
			praised.erase(feat)
		else:
			praise(on, FEATS[feat][0], now - praised[feat])


func running_score(on: Control) -> void:
	const FAINT = 165 / 255.0
	Art.put(on, COMBO, 153, Vector2(546, 307), FAINT)
	for line in [[score.style, 560, 309], [score.technique, 532, 325]]:
		Art.put(on, COMBO, 164, Vector2(line[1], line[2]), FAINT)
		small_number(on, int(line[0] / MOST * 100), line[1] - 14, line[2], FAINT)
	small_number(on, int(score.loss), 571, 341, FAINT)
	var rank: int = score.rank
	Art.put(on, COMBO, 165 + rank, Vector2([564, 552, 543][maxi(rank - 6, 0)], 357), FAINT)


func small_number(on: Control, value: int, x: float, y: float, alpha: float) -> void:
	for digit in str(value).reverse():
		Art.put(on, COMBO, 154 + int(digit), Vector2(x, y), alpha)
		x -= 12


func counter(on: Control, since: int) -> void:
	var colour := 0 if hits <= 10 else 11 if hits <= 20 else 22
	var x := 515.0
	if hits == 2:
		x += slide(since) + 5 if since < 250 else slide(since)
	elif since < 50:
		x += lerpf(5, 0, since / 50.0)
	elif since < 100:
		x += lerpf(0, 5, (since - 50) / 50.0) - 5
	Art.put(on, COMBO, colour + 10, Vector2(x, 131))
	Art.number(on, COMBO, colour, hits, Vector2(x, 123), -4, true)


func pop(on: Control, word: int, value: int, x: float, since: int) -> void:
	x += slide(since)
	Art.put(on, COMBO, word, Vector2(x + 5, 278))
	Art.number(on, COMBO, 33, value, Vector2(x, 278), -4, true)


## A word that flies in over one's head, stays half a second and flies on.
func praise(on: Control, word: int, since: int) -> void:
	var wide := Art.tex(COMBO, word).get_width()
	var x := -wide / 2.0
	var alpha := 1.0
	if since < 200:
		alpha = since / 200.0
		x += wide * 1.5 * (1 - alpha)
	elif since >= 700:
		alpha = 1 - (since - 700) / 200.0
		x -= wide * (1 - alpha)
	Art.put(on, COMBO, word, game.head() + Vector2(x, -64), alpha)
