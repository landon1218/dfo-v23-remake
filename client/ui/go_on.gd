extends Control
## Where to go after a dungeon, asked by the camp fire (the original's code at 009f81e0).

const Art = preload("res://ui/art.gd")
const Layer = preload("res://ui/layer.gd")
const EPLP = "interface/eplp.img"
const ROW = 30

var game: DfoGame
var pointed := -1


func _ready() -> void:
	position = Vector2(352, 22)
	size = Art.tex(EPLP, 0).get_size()
	add_child(Art.pic(EPLP, 0))
	Layer.over(self, func(on):
		if pointed >= 0:
			Art.put(on, EPLP, 13, Vector2(3, 18 + pointed * ROW)), true)
	var choices := [game.go_on.bind(true), game.go_on.bind(false), game.leave_dungeon]
	for i in choices.size():
		var first := 1 + i * 4
		var at := Vector2(3, 49 + i * ROW) + Art.offset(EPLP, first)
		var button := Art.picture_button(EPLP, [first, first + 1, first + 2, first + 3], at)
		button.mouse_entered.connect(func(): pointed = i)
		button.mouse_exited.connect(func(): pointed = -1)
		button.pressed.connect(choices[i])
		add_child(button)
