extends Panel
## Custom interactive in-game Test Bench (toggle with F10, or launch with --test-bench 1).
## Shows live vitals/combat telemetry, lets you fire any skill of the current class on demand,
## or run an automated sweep of every working skill right inside the Godot client.

const Art = preload("res://ui/art.gd")

var hud: Control
var game: DfoGame
var job := -1
var stats_label := Art.label("", Vector2(10, 26), Art.GOLD)
var log_label := Art.label("Ready (F10 toggles Test Bench)", Vector2(10, 62))
var list_box := VBoxContainer.new()
var sweeping := false
var sweep_skills: Array[int] = []
var sweep_index := 0
var sweep_wait := 0.0
var dps_start := 0.0
var dps_base_damage := 0.0
var dps_base_hits := 0


func _ready() -> void:
	Art.furnish(self, "DFO Test Bench (F10)", Vector2(360, 8), Vector2(272, 376))
	stats_label.size = Vector2(252, 34)
	log_label.size = Vector2(252, 22)
	add_child(stats_label)
	add_child(log_label)

	var btn_sweep := Art.button("Sweep All", Vector2(10, 86), 78)
	btn_sweep.pressed.connect(toggle_sweep)
	add_child(btn_sweep)

	var btn_learn := Art.button("Learn All", Vector2(96, 86), 78)
	btn_learn.pressed.connect(learn_all)
	add_child(btn_learn)

	var btn_reset := Art.button("Reset DPS", Vector2(182, 86), 78)
	btn_reset.pressed.connect(reset_dps)
	add_child(btn_reset)

	var scroll := ScrollContainer.new()
	scroll.position = Vector2(10, 116)
	scroll.size = Vector2(252, 248)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	list_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(list_box)
	add_child(scroll)


func refresh_class(new_job: int) -> void:
	if new_job == job or new_job < 0:
		return
	job = new_job
	for c in list_box.get_children():
		c.queue_free()
	sweep_skills.clear()
	var items := []
	for skill in game.skills_of(job):
		var info := game.skill(job, skill)
		if info.active and info.works and info.max_level > 0:
			items.append([info.level * 1000 + skill, skill, info.name])
	items.sort_custom(func(a, b): return a[0] < b[0])
	for entry in items:
		var sid: int = entry[1]
		var sname: String = entry[2]
		sweep_skills.append(sid)
		var row := HBoxContainer.new()
		var cast_btn := Art.button("%3d %s" % [sid, sname], Vector2.ZERO, 206)
		cast_btn.custom_minimum_size = Vector2(206, 20)
		cast_btn.pressed.connect(func(): cast_skill(sid, sname))
		row.add_child(cast_btn)
		var slot_btn := Art.button("A", Vector2.ZERO, 26)
		slot_btn.custom_minimum_size = Vector2(26, 20)
		slot_btn.tooltip_text = "Bind to A"
		slot_btn.pressed.connect(func(): hud.put_skill(0, sid))
		row.add_child(slot_btn)
		list_box.add_child(row)
	log_label.text = "%d active skills ready for job %d" % [sweep_skills.size(), job]


func cast_skill(sid: int, sname: String) -> void:
	game.use_skill(sid)
	log_label.text = "Cast [%d] %s" % [sid, sname]


func learn_all() -> void:
	var count := 0
	for skill in game.skills_of(job):
		var info := game.skill(job, skill)
		if info.works and info.max_level > 0:
			game.learn_skill(skill)
			count += 1
	log_label.text = "Requested learn on %d skills" % count


func reset_dps() -> void:
	var v := game.vitals()
	dps_start = Time.get_ticks_msec() * 0.001
	dps_base_damage = v.damage if v else 0.0
	dps_base_hits = v.hits if v else 0
	log_label.text = "DPS counter reset"


func toggle_sweep() -> void:
	sweeping = not sweeping
	sweep_index = 0
	sweep_wait = 0.0
	log_label.text = "Sweeping %d skills..." % sweep_skills.size() if sweeping else "Sweep stopped"


func _process(delta: float) -> void:
	if not visible or game == null:
		return
	var sheet := game.sheet()
	if sheet and sheet.has("job"):
		refresh_class(sheet.job)
	var v := game.vitals()
	if v:
		var now := Time.get_ticks_msec() * 0.001
		if dps_start <= 0.0:
			dps_start = now
		var elapsed := maxf(0.1, now - dps_start)
		var dmg: float = maxf(0.0, v.damage - dps_base_damage)
		var hits: int = max(0, v.hits - dps_base_hits)
		var foes := 0
		for f in game.fighters():
			if f.enemy and f.alive:
				foes += 1
		stats_label.text = "Pos(%.0f,%.0f) HP %.0f/%.0f MP %.0f/%.0f\nFoes:%d Hits:%d Dmg:%.0f DPS:%.0f" % [
			v.x, v.y, v.hp, v.hp_max, v.mp, v.mp_max, foes, hits, dmg, dmg / elapsed
		]
	if sweeping and sweep_skills.size() > 0:
		sweep_wait -= delta
		if sweep_wait <= 0.0:
			if sweep_index >= sweep_skills.size():
				sweeping = false
				log_label.text = "Sweep complete (%d skills)" % sweep_skills.size()
				return
			var sid := sweep_skills[sweep_index]
			var info := game.skill(job, sid)
			game.use_skill(sid)
			log_label.text = "[%d/%d] %d %s" % [sweep_index + 1, sweep_skills.size(), sid, info.name]
			sweep_index += 1
			sweep_wait = 1.2
