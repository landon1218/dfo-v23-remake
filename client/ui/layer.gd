extends Control
## A sheet to draw on, for windows that paint everything themselves. `glowing` ones only add light.

var paint: Callable


static func over(parent: Control, what: Callable, glowing := false) -> Control:
	var node: Control = new()
	node.paint = what
	node.mouse_filter = Control.MOUSE_FILTER_IGNORE
	if glowing:
		node.material = CanvasItemMaterial.new()
		(node.material as CanvasItemMaterial).blend_mode = CanvasItemMaterial.BLEND_MODE_ADD
	parent.add_child(node)
	return node


func _process(_delta: float) -> void:
	queue_redraw()


func _draw() -> void:
	paint.call(self)
