extends Control
## Small pictures over the right end of the bar: running contracts, faster learning, and weakness.

const Art = preload("res://ui/art.gd")
const Ink = preload("res://ui/ink.gd")
const STATUS = "interface/status_icon.img"
const BANNER = "interface/premiumservice.img"
const SIDE = 20.0
## Whose picture stands for each: contracts and a potion.
const ICONS = {"weapon": 30, "armor": 30, "jewel": 30, "skill": 43, "learning": 2700058}
const WORDS = {"weapon": "Weapon Contract", "armor": "Armor Contract", "jewel": "Accessory Contract", "skill": "Tactician's Contract",
	"perks": "Contract Benefits", "learning": "Faster Learning"}

var game: DfoGame
var hud: Control
var row := Control.new()
var tired := Art.field("", Vector2(-160, -16), 158, Art.GOLD, HORIZONTAL_ALIGNMENT_RIGHT)
var shown := []
var weak_until := 0
## Contracts that were there before, so that only a new one is announced.
var known: Variant


func _ready() -> void:
	mouse_filter = MOUSE_FILTER_IGNORE
	position = Vector2(636, 370)
	row.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(row)
	add_child(tired)
	game.sheet_changed.connect(func(_sheet): refresh())
	refresh()


func refresh() -> void:
	var sheet := game.sheet()
	if sheet.job < 0:
		return
	var now := int(Time.get_unix_time_from_system())
	weak_until = now + ceili(sheet.weak / 1000.0) if sheet.weak > 0 else 0
	var fatigue: Vector2i = sheet.fatigue
	tired.text = "Fatigue %d/%d" % [fatigue.x, fatigue.y] if fatigue.x >= 0 else ""
	shown = game.blessings().filter(func(one): return one.until > now)
	if weak_until:
		shown.append({"name": "weak", "text": "Your strength is less than usual.\nShusia can help, or some time.", "until": weak_until})
	announce()
	Art.empty(row)
	for i in shown.size():
		var one: Dictionary = shown[i]
		var icon := TextureRect.new()
		if one.name == "weak":
			icon.texture = Art.tex(STATUS, 5)
		elif ICONS.has(one.name):
			icon.texture = game.item(ICONS[one.name]).get("icon")
		else:
			icon.texture = game.item(30).get("icon")
		icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		icon.stretch_mode = TextureRect.STRETCH_SCALE
		icon.size = Vector2(SIDE - 2, SIDE - 2)
		icon.position = Vector2(-(i + 1) * SIDE, 0)
		icon.mouse_filter = MOUSE_FILTER_STOP
		icon.set_meta("one", one)
		row.add_child(icon)
	tell_time()


func _process(_delta: float) -> void:
	if Engine.get_process_frames() % 30 == 0 and not shown.is_empty():
		tell_time()


func tell_time() -> void:
	var now := int(Time.get_unix_time_from_system())
	for icon in row.get_children():
		var one: Dictionary = icon.get_meta("one")
		if one.until <= now:
			return refresh()
		icon.tooltip_text = "%s\n%s\n%s left" % [WORDS.get(one.name, "Weakness"), one.text, Art.span(one.until - now)]


## The original's banner when a contract begins.
func announce() -> void:
	var running := shown.map(func(one): return one.name)
	if known != null:
		for pair in [["weapon", 13], ["skill", 15]]:
			if running.has(pair[0]) and not known.has(pair[0]):
				var banner := Art.pic(BANNER, pair[1], Vector2(75, 110))
				hud.add_child(banner)
				var fade := banner.create_tween()
				banner.modulate.a = 0
				fade.tween_property(banner, "modulate:a", 1.0, 0.4)
				fade.tween_interval(2.4)
				fade.tween_property(banner, "modulate:a", 0.0, 0.6)
				fade.tween_callback(banner.queue_free)
	known = running
