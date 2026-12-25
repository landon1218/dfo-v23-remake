extends RefCounted
## Unified Keyboard + Controller keybind manager & persistent game settings (`user://client.cfg`).

## Where settings are kept. Tests use a file of their own, so as not to touch the player's.
static var config_path := "user://client.cfg"
const STICK_DEADZONE = 0.35
const TRIGGER_THRESHOLD = 0.55

## Negative pad codes encode analog trigger axes: `-100 - axis_index`.
const PAD_LT = -100 - JOY_AXIS_TRIGGER_LEFT
const PAD_RT = -100 - JOY_AXIS_TRIGGER_RIGHT

const ACTION_ORDER = [
	["move_up", "Move Up", "Movement"],
	["move_down", "Move Down", "Movement"],
	["move_left", "Move Left", "Movement"],
	["move_right", "Move Right", "Movement"],
	["attack", "Basic Attack / Pick Up", "Combat"],
	["jump", "Jump", "Combat"],
	["skill_key", "Skill Key (ends commands)", "Combat"],
	["interact", "Buff Key (ends commands) / Talk", "Combat"],
	["skill_1", "Skill Slot 1", "Skills"],
	["skill_2", "Skill Slot 2", "Skills"],
	["skill_3", "Skill Slot 3", "Skills"],
	["skill_4", "Skill Slot 4", "Skills"],
	["skill_5", "Skill Slot 5", "Skills"],
	["skill_6", "Skill Slot 6", "Skills"],
	["skill_7", "Expanded Skill 1", "Skills"],
	["skill_8", "Expanded Skill 2", "Skills"],
	["skill_9", "Expanded Skill 3", "Skills"],
	["skill_10", "Expanded Skill 4", "Skills"],
	["skill_11", "Expanded Skill 5", "Skills"],
	["skill_12", "Expanded Skill 6", "Skills"],
	["creature", "Creature Skill", "Skills"],
	["creature_over", "Creature Over Skill", "Skills"],
	["item_1", "Quick Item 1", "Quick Items"],
	["item_2", "Quick Item 2", "Quick Items"],
	["item_3", "Quick Item 3", "Quick Items"],
	["item_4", "Quick Item 4", "Quick Items"],
	["item_5", "Quick Item 5", "Quick Items"],
	["item_6", "Quick Item 6", "Quick Items"],
	["inventory", "Inventory", "Menus"],
	["skills", "Skill Tree", "Menus"],
	["status", "My Info / Stats", "Menus"],
	["quests", "Quest Book", "Menus"],
	["minimap", "Town Minimap", "Menus"],
	["party", "Party Window", "Menus"],
	["friends", "Friends / Community", "Menus"],
	["guild", "Guild Window", "Menus"],
	["arena", "Duel Rooms / Training", "Menus"],
	["names", "Show / Hide Item Names", "Menus"],
	["nx_shop", "NX Item Shop", "Menus"],
	["settings", "Game Settings", "Menus"],
	["menu", "System Menu (ESC)", "Menus"],
]

const DEFAULT_KEYS = {
	"move_up": KEY_UP,
	"move_down": KEY_DOWN,
	"move_left": KEY_LEFT,
	"move_right": KEY_RIGHT,
	"attack": KEY_X,
	"jump": KEY_C,
	"skill_key": KEY_Z,
	"interact": KEY_SPACE,
	"skill_1": KEY_A,
	"skill_2": KEY_S,
	"skill_3": KEY_D,
	"skill_4": KEY_F,
	"skill_5": KEY_G,
	"skill_6": KEY_H,
	"skill_7": KEY_Q,
	"skill_8": KEY_W,
	"skill_9": KEY_E,
	"skill_10": KEY_R,
	"skill_11": KEY_T,
	"skill_12": KEY_Y,
	"creature": KEY_V,
	"creature_over": KEY_B,
	"item_1": KEY_1,
	"item_2": KEY_2,
	"item_3": KEY_3,
	"item_4": KEY_4,
	"item_5": KEY_5,
	"item_6": KEY_6,
	"inventory": KEY_I,
	"skills": KEY_K,
	"status": KEY_M,
	"quests": KEY_F2,
	"minimap": KEY_N,
	"party": KEY_P,
	"friends": KEY_L,
	"guild": KEY_J,
	"arena": KEY_F3,
	"names": KEY_CTRL,
	"nx_shop": KEY_U,
	"settings": KEY_O,
	"menu": KEY_ESCAPE,
}

const DEFAULT_PADS = {
	"move_up": JOY_BUTTON_DPAD_UP,
	"move_down": JOY_BUTTON_DPAD_DOWN,
	"move_left": JOY_BUTTON_DPAD_LEFT,
	"move_right": JOY_BUTTON_DPAD_RIGHT,
	"attack": JOY_BUTTON_X,
	"jump": JOY_BUTTON_A,
	"skill_key": -1,
	"interact": JOY_BUTTON_B,
	"skill_1": JOY_BUTTON_Y,
	"skill_2": JOY_BUTTON_LEFT_SHOULDER,
	"skill_3": JOY_BUTTON_RIGHT_SHOULDER,
	"skill_4": PAD_LT,
	"skill_5": PAD_RT,
	"skill_6": JOY_BUTTON_LEFT_STICK,
	"skill_7": -1,
	"skill_8": -1,
	"skill_9": -1,
	"skill_10": -1,
	"skill_11": -1,
	"skill_12": -1,
	"creature": JOY_BUTTON_RIGHT_STICK,
	"creature_over": -1,
	"item_1": -1,
	"item_2": -1,
	"item_3": -1,
	"item_4": -1,
	"item_5": -1,
	"item_6": -1,
	"inventory": JOY_BUTTON_BACK,
	"skills": -1,
	"status": -1,
	"quests": -1,
	"minimap": -1,
	"party": -1,
	"friends": -1,
	"guild": -1,
	"arena": -1,
	"names": -1,
	"nx_shop": -1,
	"settings": -1,
	"menu": JOY_BUTTON_START,
}

static var keys := {}
static var pads := {}
static var loaded := false
static var trigger_was_down := {}

## Persistent user preferences (audio & visual/system toggles).
static var sfx_volume := 1.0
static var bgm_volume := 0.7
static var env_volume := 0.65
static var show_damage := true
static var show_shadows := true
static var show_item_names := true
static var show_player_names := true
static var reject_invites := false


static func ensure_loaded() -> void:
	if loaded:
		return
	loaded = true
	keys = DEFAULT_KEYS.duplicate()
	pads = DEFAULT_PADS.duplicate()
	var cfg := ConfigFile.new()
	if cfg.load(config_path) != OK:
		return
	for action in DEFAULT_KEYS:
		keys[action] = int(cfg.get_value("keys", action, DEFAULT_KEYS[action]))
		pads[action] = int(cfg.get_value("gamepad", action, DEFAULT_PADS[action]))
	# Settings from before there was a key for skills had the first of the upper row on it.
	if not cfg.has_section_key("keys", "skill_key"):
		if keys["skill_7"] == KEY_Z:
			keys["skill_7"] = KEY_Q
		if keys["skill_7"] == KEY_Q and keys["quests"] == KEY_Q:
			keys["quests"] = KEY_F2
	sfx_volume = clampf(float(cfg.get_value("audio", "sfx", 1.0)), 0.0, 1.0)
	bgm_volume = clampf(float(cfg.get_value("audio", "bgm", 0.7)), 0.0, 1.0)
	env_volume = clampf(float(cfg.get_value("audio", "env", 0.65)), 0.0, 1.0)
	show_damage = bool(cfg.get_value("system", "show_damage", true))
	show_shadows = bool(cfg.get_value("system", "show_shadows", true))
	show_item_names = bool(cfg.get_value("system", "show_item_names", true))
	show_player_names = bool(cfg.get_value("system", "show_player_names", true))
	reject_invites = bool(cfg.get_value("system", "reject_invites", false))


static func save() -> void:
	ensure_loaded()
	var cfg := ConfigFile.new()
	cfg.load(config_path)
	for action in keys:
		cfg.set_value("keys", action, keys[action])
	for action in pads:
		cfg.set_value("gamepad", action, pads[action])
	cfg.set_value("audio", "sfx", sfx_volume)
	cfg.set_value("audio", "bgm", bgm_volume)
	cfg.set_value("audio", "env", env_volume)
	cfg.set_value("system", "show_damage", show_damage)
	cfg.set_value("system", "show_shadows", show_shadows)
	cfg.set_value("system", "show_item_names", show_item_names)
	cfg.set_value("system", "show_player_names", show_player_names)
	cfg.set_value("system", "reject_invites", reject_invites)
	cfg.save(config_path)


static func reset_defaults() -> void:
	loaded = true
	keys = DEFAULT_KEYS.duplicate()
	pads = DEFAULT_PADS.duplicate()
	save()


static func set_key(action: String, keycode: int) -> void:
	ensure_loaded()
	keys[action] = keycode


static func set_pad(action: String, pad_code: int) -> void:
	ensure_loaded()
	pads[action] = pad_code


static func is_pressed(action: String) -> bool:
	ensure_loaded()
	var k: int = keys.get(action, 0)
	if k > 0 and Input.is_physical_key_pressed(k):
		return true
	var p: int = pads.get(action, -1)
	if p == -1:
		return false
	for dev in Input.get_connected_joypads():
		if p >= 0:
			if Input.is_joy_button_pressed(dev, p):
				return true
		elif p <= -100:
			var axis := -100 - p
			if Input.get_joy_axis(dev, axis) >= TRIGGER_THRESHOLD:
				return true
	return false


static func move_vector() -> Vector2i:
	ensure_loaded()
	var x := int(is_pressed("move_right")) - int(is_pressed("move_left"))
	var y := int(is_pressed("move_down")) - int(is_pressed("move_up"))
	if x == 0 or y == 0:
		for dev in Input.get_connected_joypads():
			var ax := Input.get_joy_axis(dev, JOY_AXIS_LEFT_X)
			var ay := Input.get_joy_axis(dev, JOY_AXIS_LEFT_Y)
			if x == 0 and absf(ax) >= STICK_DEADZONE:
				x = 1 if ax > 0 else -1
			if y == 0 and absf(ay) >= STICK_DEADZONE:
				y = 1 if ay > 0 else -1
	return Vector2i(x, y)


static func matches_event(event: InputEvent, action: String) -> bool:
	ensure_loaded()
	if event is InputEventKey:
		if not event.pressed or event.echo:
			return false
		var k: int = keys.get(action, 0)
		return k > 0 and event.physical_keycode == k
	if event is InputEventJoypadButton:
		if not event.pressed:
			return false
		var p: int = pads.get(action, -1)
		return p >= 0 and event.button_index == p
	if event is InputEventJoypadMotion:
		var p: int = pads.get(action, -1)
		if p <= -100 and event.axis == (-100 - p):
			var key := "%d:%d" % [event.device, event.axis]
			var was: bool = trigger_was_down.get(key, false)
			var now: bool = event.axis_value >= TRIGGER_THRESHOLD
			trigger_was_down[key] = now
			return now and not was
	return false


## Unified keyboard + gamepad menu navigation (`up`, `down`, `left`, `right`, `confirm`, `cancel`).
static func matches_nav(event: InputEvent, dir: String) -> bool:
	ensure_loaded()
	if event is InputEventKey:
		if not event.pressed or event.echo:
			return false
		var kc: int = event.physical_keycode
		match dir:
			"up": return kc == KEY_UP or kc == keys.get("move_up", KEY_UP)
			"down": return kc == KEY_DOWN or kc == keys.get("move_down", KEY_DOWN)
			"left": return kc == KEY_LEFT or kc == keys.get("move_left", KEY_LEFT)
			"right": return kc == KEY_RIGHT or kc == keys.get("move_right", KEY_RIGHT)
			"confirm": return kc in [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE, keys.get("interact", KEY_SPACE), keys.get("attack", KEY_X)]
			"cancel": return kc in [KEY_ESCAPE, keys.get("menu", KEY_ESCAPE)]
	elif event is InputEventJoypadButton:
		if not event.pressed:
			return false
		var b: int = event.button_index
		match dir:
			"up": return b == JOY_BUTTON_DPAD_UP
			"down": return b == JOY_BUTTON_DPAD_DOWN
			"left": return b == JOY_BUTTON_DPAD_LEFT
			"right": return b == JOY_BUTTON_DPAD_RIGHT
			"confirm": return b in [JOY_BUTTON_A, JOY_BUTTON_X]
			"cancel": return b in [JOY_BUTTON_B, JOY_BUTTON_START]
	return false


static func key_label(action: String) -> String:
	ensure_loaded()
	var k: int = keys.get(action, 0)
	if k <= 0:
		return "None"
	return OS.get_keycode_string(k)


static func short_key(action: String) -> String:
	var full := key_label(action)
	if full == "Space":
		return "SPC"
	if full == "Escape":
		return "ESC"
	if full.length() > 3:
		return full.substr(0, 3).to_upper()
	return full.to_upper()


static func pad_label(action: String) -> String:
	ensure_loaded()
	var p: int = pads.get(action, -1)
	if p == -1:
		return "None"
	if p == PAD_LT:
		return "LT / L2"
	if p == PAD_RT:
		return "RT / R2"
	if p <= -100:
		return "Axis %d" % (-100 - p)
	var names := {
		JOY_BUTTON_A: "A / Cross",
		JOY_BUTTON_B: "B / Circle",
		JOY_BUTTON_X: "X / Square",
		JOY_BUTTON_Y: "Y / Triangle",
		JOY_BUTTON_BACK: "Back / Select",
		JOY_BUTTON_START: "Start / Menu",
		JOY_BUTTON_LEFT_STICK: "L3",
		JOY_BUTTON_RIGHT_STICK: "R3",
		JOY_BUTTON_LEFT_SHOULDER: "LB / L1",
		JOY_BUTTON_RIGHT_SHOULDER: "RB / R1",
		JOY_BUTTON_DPAD_UP: "D-Pad Up",
		JOY_BUTTON_DPAD_DOWN: "D-Pad Down",
		JOY_BUTTON_DPAD_LEFT: "D-Pad Left",
		JOY_BUTTON_DPAD_RIGHT: "D-Pad Right",
	}
	return names.get(p, "Btn %d" % p)


static func apply_settings(game: DfoGame, hud: Control = null) -> void:
	ensure_loaded()
	if game:
		game.set_volumes(sfx_volume, bgm_volume, env_volume)
		game.show_damage = show_damage
		game.show_shadows = show_shadows
	if hud and hud.get("captions"):
		hud.captions.show_item_names = show_item_names
		hud.captions.show_player_names = show_player_names
