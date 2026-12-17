extends Control
## The score after a dungeon, counted up step by step. Pictures, places, times and sounds are
## the original's (its code at 009f4690, 009f4fc0 and 009f4820).

signal finished

const Art = preload("res://ui/art.gd")
const Layer = preload("res://ui/layer.gd")
const RESULT = "interface/newresult/result.img"
const REWARD = "interface/newresult/reward.img"
const MOST = 70.0
enum {COME, TOTAL, STYLE, TECHNIQUE, HITS, RANK, EXP, FLASH, LEAVE}
const LENGTHS = [800, 800, 800, 800, 1200, 1000, 400, 2000, 1000]
## Each kind of extra experience: where it stands and its name's picture, bright and grey.
const EXTRAS = [
	[Vector2(305, 283), 181], [Vector2(423, 283), 183], [Vector2(305, 316), 185], [Vector2(423, 316), 187],
	[Vector2(305, 349), 189], [Vector2(423, 349), 191], [Vector2(305, 382), 193], [Vector2(423, 382), 195],
]
const EXTRA_MS = 1000

var game: DfoGame
var ending := {}
var step := COME
## Milliseconds since this step began.
var since := 0.0
var clock := 0.0
## Extras there are, in the order they are counted.
var extras: Array[int] = []


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	for i in EXTRAS.size():
		if ending.bonuses[i] > 0:
			extras.append(i)
	Layer.over(self, func(on): Art.put(on, REWARD, 33, Vector2.ZERO, fade() * 220 / 255.0))
	Layer.over(self, paint_circles, true)
	Layer.over(self, paint_score)
	Layer.over(self, paint_light, true)
	Layer.over(self, paint_text)
	Layer.over(self, paint_flash, true)
	game.play_music("M_RESULT")


func length() -> float:
	return LENGTHS[step] + extras.size() * EXTRA_MS if step == EXP else float(LENGTHS[step])


func _process(delta: float) -> void:
	since += delta * 1000
	clock += delta * 1000
	if since < length():
		return
	if step == LEAVE:
		finished.emit()
		queue_free()
		set_process(false)
		return
	step += 1
	since = 0
	match step:
		TOTAL, STYLE, TECHNIQUE, HITS:
			game.play_sound("RESULT_CHARACTER")
		RANK:
			game.play_sound("RESULT_RANK1" if ending.rank >= 4 else "RESULT_RANK2")
		FLASH:
			game.play_sound("RESULT_FLASH")


## How visible everything is.
func fade() -> float:
	return clampf(since / length(), 0, 1) if step == COME else 1 - clampf(since / length(), 0, 1) if step == LEAVE else 1.0


## How far a step has come: 0 before it and 1 after it.
func part(of: int) -> float:
	return 1.0 if step > of else 0.0 if step < of else clampf(since / 700.0, 0, 1)


func paint_circles(on: Control) -> void:
	Art.turn(on, RESULT, 1, Vector2(111, 31), Vector2(210, 210), clock / 30000.0, 1.0, minf(fade(), 120 / 255.0))
	if step >= RANK:
		Art.turn(on, RESULT, 2, Vector2(71, 245), Vector2(113.5, 113.5), -clock / 30000.0, 1.0, fade() * 200 / 255.0)


func paint_score(on: Control) -> void:
	var alpha := fade()
	Art.put(on, RESULT, 0, Vector2(94, 63), alpha * 220 / 255.0)
	Art.put(on, RESULT, 12, Vector2(264, 13), alpha)
	if step < TOTAL:
		return
	var total: float = ending.style * part(STYLE) + ending.technique * part(TECHNIQUE) - ending.loss * part(HITS)
	Art.number(on, RESULT, 27, int(total), Vector2(351, 86), -5, true, alpha)
	Art.put(on, RESULT, 24, Vector2(351, 84), alpha)
	Art.number(on, RESULT, 27, int(MOST * 2), Vector2(381, 86), -5, false, alpha)
	if step >= STYLE:
		row(on, 14, ending.style * part(STYLE), 142, alpha, true)
	if step >= TECHNIQUE:
		row(on, 15, ending.technique * part(TECHNIQUE), 176, alpha, true)
	if step >= HITS:
		row(on, 16, ending.loss * part(HITS), 208, alpha, false)
	if step >= EXP:
		Art.put(on, RESULT, 178, Vector2(297, 269), alpha * 200 / 255.0)


func row(on: Control, word: int, value: float, y: float, alpha: float, bar: bool) -> void:
	Art.put(on, RESULT, word, Vector2(172, y - 1), alpha)
	if step >= RANK and ending.records[word - 14] and fmod(clock, 2000) < 1000:
		Art.put(on, RESULT, 17, Vector2(173, y - 3), alpha)
	Art.number(on, RESULT, 47 if bar else 58, int(value), Vector2(312, y), -5, true, alpha)
	if not bar:
		return
	var picture := Art.tex(RESULT, 23)
	var shown := Rect2(0, 0, minf(161 * value / MOST, picture.get_width()), picture.get_height())
	on.draw_texture_rect_region(picture, Rect2(Vector2(366, y - 1), shown.size), shown, Color(1, 1, 1, alpha))
	Art.put(on, RESULT, 78, Vector2(364, y - 3), alpha)
	Art.number(on, RESULT, 68, int(value / MOST * 100), Vector2(451, y + 1), -3, true, alpha)
	Art.put(on, RESULT, 26, Vector2(451, y + 1), alpha)


func paint_light(on: Control) -> void:
	if step < EXP:
		return
	Art.put(on, RESULT, 139, Vector2(299, 422), fade())
	for i in EXTRAS.size():
		Art.put(on, RESULT, 179, EXTRAS[i][0], fade() * (1.0 if counted(i) > 0 else 120 / 255.0))
		var passed := counted(i) * EXTRA_MS
		if passed > 0 and passed < 400:
			var glow := passed / 150 if passed < 150 else 1 - (passed - 150) / 250
			Art.put(on, RESULT, 140, EXTRAS[i][0] + Vector2(2, -19), glow)


## How far an extra has been counted, from 0 to 1.
func counted(i: int) -> float:
	var at := extras.find(i)
	return 0.0 if at < 0 or step < EXP else 1.0 if step > EXP else clampf((since - at * EXTRA_MS) / EXTRA_MS, 0, 1)


func paint_text(on: Control) -> void:
	var alpha := fade()
	if step >= RANK:
		var seal: int = 11 - ending.rank
		var passed := since if step == RANK else 1000.0
		if ending.rank >= 4:
			Art.turn(on, RESULT, seal, Vector2(116, 289), Vector2(70, 71), 0, lerpf(3, 1, minf(passed / 300, 1)), alpha)
		else:
			Art.put(on, RESULT, seal, Vector2(116, 289), alpha * minf(passed / 800, 1))
		Art.put(on, RESULT, 13, Vector2(232, 324), alpha)
	if step < EXP:
		return
	Art.put(on, RESULT, 173, Vector2(320, 427), alpha)
	var sum: float = ending.exp
	for i in EXTRAS.size():
		var at: Vector2 = EXTRAS[i][0]
		var done := counted(i)
		var bright: bool = ending.bonuses[i] > 0
		Art.put(on, RESULT, EXTRAS[i][1] + int(not bright), at + Vector2(0, 3), alpha if bright else alpha * 120 / 255.0)
		sum += ending.bonuses[i] * done
		if done > 0 and done < 1:
			Art.number(on, RESULT, 162, ending.bonuses[i], at + Vector2(50, -40 * done), -4, false, alpha * (1 - done * done))
	Art.number(on, RESULT, 151, int(sum), Vector2(504, 425), -4, true, alpha)


func paint_flash(on: Control) -> void:
	if step == FLASH and since < 640:
		Art.put(on, RESULT, 79 + int(since / 80), Vector2(2, 395))
