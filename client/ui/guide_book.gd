extends Panel
## The original's book for beginners: chapters at the left, what they say at the right. From here
## one can also go to the clearing where fighting is taught.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")

var hud: Control
var game: DfoGame
var pages: Array[Dictionary] = []
var list := Art.column(1)
var heading := Art.label("", Vector2(190, 36), Art.GOLD, 13)
var text := Art.words(Vector2(190, 60), Vector2(230, 190))
var learn := Art.button("Play the tutorial", Vector2(190, 262), 120)
var chosen := 0


func _ready() -> void:
	z_index = 200
	Art.furnish(self, "Tutorial", Vector2(102, 82), Vector2(436, 298), Art.TOOLS)
	add_child(Art.well(Vector2(10, 32), Vector2(170, 254)))
	add_child(Art.scroller(Vector2(13, 35), Vector2(164, 248), list))
	for node in [heading, text, learn]:
		add_child(node)
	learn.pressed.connect(func():
		hide()
		hud.lessons.begin(game.sheet().job))
	visibility_changed.connect(func():
		if visible:
			choose(chosen))
	hide()


func open() -> void:
	if pages.is_empty():
		pages = game.guide_book()
	hud.toggle(self)


func choose(which: int) -> void:
	chosen = clampi(which, 0, maxi(pages.size() - 1, 0))
	learn.disabled = not hud.place.has("town")
	Art.empty(list)
	for i in pages.size():
		var row := Art.entry(Vector2(148, 19), i == chosen, choose.bind(i))
		row.add_child(Art.field(pages[i].title, Vector2(6, 2), 140, Art.GOLD if i == chosen else Color8(214, 206, 189)))
		list.add_child(row)
	heading.text = pages[chosen].title
	text.clear()
	Art.say(text, pages[chosen].text)


func _unhandled_input(event: InputEvent) -> void:
	if not visible:
		return
	for way in [["up", -1], ["down", 1]]:
		if Controls.matches_nav(event, way[0]):
			choose(posmod(chosen + way[1], pages.size()))
			return get_viewport().set_input_as_handled()
