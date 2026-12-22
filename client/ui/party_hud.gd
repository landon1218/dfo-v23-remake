extends Control
## Left-side party member HUD showing teammates' portraits, levels, HP and MP bars.

const Art = preload("res://ui/art.gd")
const FACES = "character/defaultfaces.img"
const ROW_H = 38.0
const CARD_W = 142.0
const CARD_H = 34.0

var game: DfoGame
var party := {}


func _ready() -> void:
	position = Vector2(6, 76)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	game.party_changed.connect(func(info: Dictionary):
		party = info
		queue_redraw())
	party = game.party()
	queue_redraw()


func _draw() -> void:
	var members: Array = party.get("members", [])
	if members.is_empty():
		return
	var font := get_theme_default_font()
	for i in members.size():
		var m: Dictionary = members[i]
		var y := i * ROW_H
		var bg := Rect2(0, y, CARD_W, CARD_H)
		draw_rect(bg, Color(0.03, 0.05, 0.11, 0.80))
		var border_col := Art.GOLD if m.leader else Color(0.35, 0.48, 0.68, 0.9)
		draw_rect(bg, border_col, false, 1.0)

		var face := Art.tex(FACES, int(m.job))
		if face:
			draw_texture_rect(face, Rect2(4, y + 5, 24, 24), false, Color(0.45, 0.45, 0.45) if m.dead else Color.WHITE)

		var prefix := "[L] " if m.leader else ""
		var label := "%sLv.%d %s" % [prefix, int(m.level), m.name]
		var name_col := Art.GOLD if m.leader else (Color(0.6, 0.88, 1.0) if m.mine else Color.WHITE)
		draw_string_outline(font, Vector2(32, y + 13), label, HORIZONTAL_ALIGNMENT_LEFT, 106, 10, 2, Color.BLACK)
		draw_string(font, Vector2(32, y + 13), label, HORIZONTAL_ALIGNMENT_LEFT, 106, 10, name_col)

		# HP bar
		var hp_bg := Rect2(32, y + 17, 104, 6)
		draw_rect(hp_bg, Color(0.18, 0.04, 0.04, 0.9))
		var hp_frac := clampf(float(m.hp) / maxf(float(m.hp_max), 1.0), 0.0, 1.0)
		if hp_frac > 0.0:
			draw_rect(Rect2(32, y + 17, 104.0 * hp_frac, 6), Color(0.88, 0.18, 0.18))
		draw_rect(hp_bg, Color(0.45, 0.25, 0.25, 0.8), false, 1.0)

		# MP bar
		var mp_bg := Rect2(32, y + 25, 104, 4)
		draw_rect(mp_bg, Color(0.04, 0.08, 0.22, 0.9))
		var mp_frac := clampf(float(m.mp) / maxf(float(m.mp_max), 1.0), 0.0, 1.0)
		if mp_frac > 0.0:
			draw_rect(Rect2(32, y + 25, 104.0 * mp_frac, 4), Color(0.22, 0.55, 0.96))

		if m.dead:
			draw_string_outline(font, Vector2(64, y + 24), "DEAD", HORIZONTAL_ALIGNMENT_LEFT, -1, 10, 2, Color.BLACK)
			draw_string(font, Vector2(64, y + 24), "DEAD", HORIZONTAL_ALIGNMENT_LEFT, -1, 10, Art.BAD)
