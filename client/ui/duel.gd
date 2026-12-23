extends Control
## A fight between players: who meets whom, the numbers before it, the time left and how it ended.
## Pictures and the countdown are the original's; where they stand on the screen is ours.

const Art = preload("res://ui/art.gd")
const Ask = preload("res://ui/ask.gd")
const Bag = preload("res://ui/bag.gd")
const VERSUS = "interface/pvp/pvp_versus.img"
const TIME = "interface/pvptimecount.img"
const RESULT = "interface/pvp_result.img"
const RANKS = "interface/pvp_ranksmall.img"
## Numbers and "Fight!!" up to where it begins.
const COUNTDOWN = 3480
const LOW = 10

var hud: Control
var game: DfoGame
## When it is over, in ticks of the clock, and how long it takes.
var ends := 0
var lasts := 0
var decided := false
var result: Control
## Stands over the line in the versus picture that is still Korean.
var note := ColorRect.new()


func _ready() -> void:
	mouse_filter = MOUSE_FILTER_IGNORE
	set_anchors_and_offsets_preset(PRESET_FULL_RECT)
	game.challenged.connect(asked)
	game.duel_over.connect(over)
	hide()
	note.color = Color8(12, 10, 16)
	note.position = Vector2(200, 426)
	note.size = Vector2(226, 17)
	note.mouse_filter = MOUSE_FILTER_IGNORE
	note.add_child(Art.field("Connecting you to your opponent...", Vector2(0, 1), 226, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER))
	note.hide()
	hud.cover.add_child(note)
	hud.cover.visibility_changed.connect(func():
		if not hud.cover.visible:
			note.hide())


func asked(from: String) -> void:
	var ask: Panel = Ask.about(hud, func(_n): return "%s challenges you to a duel.\nDo you accept?" % from, func(_n): game.answer_challenge(from, true))
	ask.refuse = func(): game.answer_challenge(from, false)


## One came to a place, which may be an arena.
func placed(info: Dictionary) -> void:
	if result:
		result.queue_free()
		result = null
	visible = info.has("duel")
	if not visible:
		return
	decided = false
	lasts = int(info.time)
	ends = Time.get_ticks_msec() + int(info.wait) + lasts
	hud.cover_with(Art.tex(VERSUS, 0), (int(info.wait) - COUNTDOWN) / 1000.0 - 0.25)
	note.show()
	note.move_to_front()
	game.show_countdown(int(info.wait) - COUNTDOWN)


func _process(_delta: float) -> void:
	if visible:
		queue_redraw()


## Minutes and seconds, as the original writes them.
func _draw() -> void:
	if decided:
		return
	var left := clampi(ends - Time.get_ticks_msec(), 0, lasts)
	var seconds := ceili(left / 1000.0)
	# The last seconds blink.
	if seconds <= LOW and left / 250 % 2 == 0:
		return
	var signs: Array[int] = [seconds / 60, 10, seconds % 60 / 10, seconds % 60 % 10, 11]
	var wide := 0.0
	for sign: int in signs:
		wide += Art.tex(TIME, sign).get_width() + 1
	var x := roundf(320 - wide / 2)
	for sign: int in signs:
		var picture := Art.tex(TIME, sign)
		draw_texture(picture, Vector2(x, 26))
		x += picture.get_width() + 1


func over(end: Dictionary) -> void:
	decided = true
	queue_redraw()
	if result:
		result.queue_free()
	result = Control.new()
	result.mouse_filter = MOUSE_FILTER_IGNORE
	result.position = Vector2(320, 150)
	add_child(result)
	var word := Art.pic(RESULT, 106 if end.draw else 78 if end.won else 84)
	word.position = (-word.texture.get_size() / 2).round()
	word.pivot_offset = word.texture.get_size() / 2
	result.add_child(word)
	word.scale = Vector2(3, 3)
	word.modulate = Color.TRANSPARENT
	var tween := word.create_tween().set_parallel()
	tween.tween_property(word, "scale", Vector2.ONE, 0.2)
	tween.tween_property(word, "modulate", Color.WHITE, 0.2)

	var lines := Art.label("", Vector2(-160, 40), Art.GOLD)
	lines.size = Vector2(320, 34)
	lines.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	lines.text = "%s%s Duel Points     +%d Victory Points" % ["+" if end.points >= 0 else "-", Bag.commas(absi(end.points)), end.medals]
	result.add_child(lines)
	if end.rank != end.before:
		# Its sentence leaves room for the rank.
		var risen := Art.pic(RESULT, 43 if end.rank > end.before else 42)
		var size_of := risen.texture.get_size()
		risen.position = Vector2(roundf(-size_of.x / 2), 70)
		result.add_child(risen)
		var badge := Art.pic(RESULT, int(end.rank))
		badge.position = risen.position + Vector2(size_of.x - 118 - 10, (size_of.y - badge.texture.get_height()) / 2).round()
		result.add_child(badge)
	game.play_sound("REWARD_OPEN2" if end.won else "WINDOW_SHOW")
