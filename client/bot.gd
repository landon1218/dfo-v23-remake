extends Node
## Plays by itself and takes pictures, to test the real client against a server:
##   godot --path client -- --server 127.0.0.1 --bot NAME --shots FOLDER
##   --practise 5,20,j16,b49,h50,r8   only use these skills in the first room: j out of a jump, b after a
##                                    Backstep, h with the key held down, r pressed again and again
## It makes the account and character NAME if needed, walks from the town to the
## dungeon gate, clears the first dungeon and quits. The exit code is 0 if it did.

const Art = preload("res://ui/art.gd")
const PASSWORD = "bot password"
## How long it may take, in seconds.
const LIMIT = 400.0
const MOST_SHOTS = 80

var main: Node
var game: DfoGame
var account: String
var job := 0
var shots := ""
var taken := 0
var place := {}
var started := 0.0
var clock := 0.0
var tried_register := false
var finished := false
var rooms := 0
var bursts := 0
## Dungeons done before the present one.
var rounds := 0
var busy_shooting := false
## Trying skills out, so not fighting.
var practising := false
## Done with the dungeons.
var over := false
## On the way to someone, so not to the dungeon.
var visiting := false
## Health a moment ago, to notice blows.
var health := 0.0
## Parts of town already visited.
var been := {}
var next_press := 0.0
var pressed := 0
var running := false
var facing := 0
var aimed_at := 0.0
var next_picture := 0.0
## Which way to step back, and until when.
var away := Vector2.ZERO
var away_until := 0.0
## Where one last was, to notice being stuck.
var last_spot := Vector2.ZERO
var last_moved := 0.0


func _ready() -> void:
	game = main.game
	account = main.options.bot
	job = int(main.options.get("job", "0"))
	shots = main.options.get("shots", "")
	if shots:
		DirAccess.make_dir_recursive_absolute(shots)
	game.refused.connect(refused)
	game.characters.connect(characters)
	game.placed.connect(placed)
	game.gate.connect(gate)
	game.cleared.connect(cleared)
	game.notice.connect(func(text): print("notice: ", text))
	game.disconnected.connect(func(): end(false, "disconnected"))
	await wait(0.6)
	await shoot("login")
	if main.options.has("ui-check"):
		main.open_display(main.screen)
		await wait(0.25)
		await shoot("display")
		main.open_display(main.screen)
	await wait(0.2)
	var problem := game.join(main.options.get("server", "127.0.0.1"))
	if problem:
		end(false, problem)
		return
	game.login(account, PASSWORD)


func wait(seconds: float) -> void:
	await get_tree().create_timer(seconds).timeout


func shoot(what: String) -> void:
	if shots and taken < MOST_SHOTS:
		taken += 1
		await get_tree().process_frame
		picture().save_png(shots.path_join("%02d_%s.png" % [taken, what]))


## Draws by itself, as Windows stops drawing what nobody can see.
func picture() -> Image:
	RenderingServer.force_draw(false)
	return get_viewport().get_texture().get_image()


## Pictures in quick succession, written out afterwards so that saving does not slow them.
func burst(what: String, count: int) -> void:
	busy_shooting = true
	var images: Array[Image] = []
	for i in count:
		images.append(picture())
		await wait(0.05)
	for i in count:
		images[i].save_png(shots.path_join("%s_%02d.png" % [what, i]))
	busy_shooting = false


func end(good: bool, why: String) -> void:
	if finished:
		return
	finished = true
	var now := game.vitals()
	var dealt := " with %d hits of %.1f, %d presses" % [now.hits, now.damage / maxf(now.hits, 1), pressed] if now else ""
	print("bot: ", "done" if good else "FAILED", ", ", why, " after %.0f s" % clock, dealt)
	await wait(0.3)
	get_tree().quit(0 if good else 1)


func refused(reason: String) -> void:
	print("refused: ", reason)
	if not tried_register and place.is_empty():
		tried_register = true
		game.register(account, PASSWORD)


func characters(list: Array[Dictionary]) -> void:
	if list.is_empty():
		await wait(0.5)
		main.screen.show_job(job)
		await wait(0.3)
		await shoot("create")
		game.create_character(account, job)
		return
	await wait(0.5)
	await shoot("characters")
	main.screen.play()


func placed(info: Dictionary) -> void:
	place = info
	print("placed: ", info)
	rooms += int(info.has("dungeon"))
	last_moved = clock
	if rooms == 1 and info.has("dungeon"):
		await wait(0.5)
		await shoot("loading")
		await wait(1.5)
		if main.options.has("practise"):
			await practise(String(main.options["practise"]).split(","))
			return
		await shoot("title")
	elif info.has("town"):
		been[info.area] = true
		await wait(0.6)
		await shoot("town")
		if been.size() == 1 and main.options.has("ui-check"):
			visiting = true
			await run_ui_check()
			visiting = false
			end(true, "ui check complete")
			return
		if been.size() == 1 and main.options.has("windows"):
			await look_at_windows()
		if been.size() == 1 and rooms == 0 and main.options.has("quest"):
			visiting = true
			await begin_story()
			visiting = false
		if main.options.has("forge") and not over:
			over = true
			await forging(main.options["forge"])
			end(true, "done forging")
		if main.options.has("sprint") and not over:
			over = true
			await sprint()
			end(true, "sprinted")
		if main.options.has("avatars") and not over:
			over = true
			await dress_up(int(main.options.avatars))
			end(true, "dressed up")
		if main.options.has("shop") and not over:
			over = true
			await shopping()
			end(true, "went shopping")


## Pictures of oneself standing, walking and sprinting to both sides.
func sprint() -> void:
	await wait(0.6)
	await shoot("standing")
	for side: int in [-1, 1]:
		game.steer(side, 0, false)
		await wait(0.5)
		await shoot("walk")
		game.steer(side, 0, true)
		await wait(0.35)
		for i in 4:
			await wait(0.12)
			await shoot("sprint")
	game.steer(0, 0, false)


## Buy one avatar for every place with NX, put them all on, and take pictures of oneself.
func dress_up(which: int) -> void:
	var hud: Control = main.screen
	await wait(1.0)
	await shoot("before")
	hud.nx_shop.open_shop()
	for slot: String in hud.nx_shop.GRID:
		var began := Time.get_ticks_msec()
		var list: Array = game.nx_catalog(job, "avatar", slot)
		print("%d in %d ms" % [list.size(), Time.get_ticks_msec() - began])
		if list.is_empty():
			print("nothing for ", slot)
			continue
		var goods: Dictionary = list[which % list.size()]
		print("%s: %s %s" % [slot, goods.index, goods.name])
		hud.nx_shop.try_on(goods)
		hud.nx_shop.add_to_cart(goods)
	for tab in ["item", "creature"]:
		hud.nx_shop.set_category(tab)
		await wait(0.2)
		await shoot("shop " + tab)
	for goods in game.nx_catalog(job, "item", ""):
		if goods.index == 8:
			hud.nx_shop.add_to_cart(goods)
	hud.nx_shop.set_category("avatar")
	var pets: Array = game.nx_catalog(job, "creature", "").filter(func(g): return g.slot == "creature")
	hud.nx_shop.add_to_cart(pets[which % pets.size()])
	print("creature: ", pets[which % pets.size()].name)
	await wait(0.3)
	await shoot("tried on")
	hud.nx_shop.open_checkout()
	hud.nx_shop.confirm_purchase()
	await wait(0.6)
	hud.nx_shop.close_shop()
	hud.toggle(hud.bag)
	hud.bag.turn(1, 0, 0)
	await wait(0.4)
	await shoot("bought")
	for round in 12:
		var worn := false
		for cell in hud.bag.cells:
			if cell.item and not worn:
				hud.bag.use(cell)
				worn = true
		await wait(0.25)
	print("worn: ", hud.bag.sheet.get("worn", {}).keys() if hud.bag.get("sheet") else [])
	await shoot("worn")
	hud.bag.turn(2, 0, 0)
	await wait(0.4)
	await shoot("egg")
	for cell in hud.bag.cells:
		if cell.item:
			hud.bag.use(cell)
			break
	await wait(0.5)
	await shoot("hatched")
	hud.bag.hide()
	await wait(0.3)
	await shoot("in town")
	game.steer(-1, 0, false)
	await wait(0.8)
	await shoot("walking")
	game.steer(0, 0, false)
	hud.toggle(hud.status)
	hud.status.set_tab(1)
	await wait(0.3)
	await shoot("status")
	hud.status.hide()


## Use skills one after the other, and take pictures of each for a while.
func practise(list: PackedStringArray) -> void:
	for entry in list:
		var how := entry.left(1)
		var skill := int(entry.trim_prefix(how) if how in ["j", "b", "h", "r"] else entry)
		var images: Array[Image] = []
		# Again if a blow came in between.
		for attempt in 5:
			practising = false
			await wait(1.0)
			while game.cooldown(skill) > 0.0:
				await wait(0.2)
			practising = true
			game.steer(0, 0, false)
			await wait(0.5)
			images = await perform(how, skill)
			if images.size() > 3:
				break
		for i in images.size():
			images[i].save_png(shots.path_join("skill%03d_%02d.png" % [skill, i]))
	end(true, "practised")


func perform(how: String, skill: int) -> Array[Image]:
	var before: float = game.vitals().hp
	var hits: int = game.vitals().hits
	var images: Array[Image] = []
	if how == "j":
		game.jump()
		await wait(0.3)
	elif how == "b":
		game.use_skill(169)
		await wait(0.15)
	game.use_skill(skill)
	game.hold(false, false, PackedInt32Array([skill] if how == "h" else []))
	game.steer(0, 0, false)
	var count := int(main.options.get("pictures", "16"))
	for i in count:
		await wait(0.12)
		images.append(around_me(picture()))
		if i == 2 and game.vitals().hp < before - 0.5 and game.vitals().hits == hits:
			break
		if how == "r" and i % 2:
			game.use_skill(skill)
		if i == 7:
			game.hold(false, false, PackedInt32Array())
			game.steer(0, 0, false)
	return images


## The part of a picture with oneself in the middle.
func around_me(whole: Image) -> Image:
	var scale := whole.get_width() / 640.0
	var size := Vector2(520, 382)
	var at := Vector2(game.head().x - size.x / 2, 85).clamp(Vector2.ZERO, Vector2(640, 480) - size)
	return whole.get_region(Rect2i(at * scale, size * scale))


func look_at_windows() -> void:
	var hud: Control = main.screen
	hud.toggle(hud.bag)
	hud.toggle(hud.skills)
	hud.skills.choose(46)
	await wait(0.3)
	await shoot("windows")
	hud.toggle(hud.bag)
	hud.toggle(hud.skills)


func run_ui_check() -> void:
	var hud: Control = main.screen
	const Tip = preload("res://ui/item_tip.gd")

	# 1. Redesigned 3-tab My Info (`char_info.png` / `char_info_2.png`) + Side-by-side Equipped Comparison (`compare_ui.png`)
	hud.toggle(hud.status)
	hud.toggle(hud.bag)
	await wait(0.3)
	await shoot("status_char_bag")
	hud.status.set_tab(1)
	await wait(0.2)
	await shoot("status_avatar_pet")
	hud.status.set_tab(2)
	await wait(0.2)
	await shoot("status_skills")
	hud.toggle(hud.status)
	# Show real side-by-side Equipped Comparison tooltip (`compare_ui.png`)
	if hud.bag.worn.has("weapon") and hud.bag.worn["weapon"].item:
		var fake_bag_sword := {"index": 27000, "count": 1, "wear": 0, "upgrade": 3}
		Tip.show_for(hud.bag.cells[0], fake_bag_sword, [["Right-click to Equip", Color(0.85, 0.82, 0.65)]], true)
		await wait(0.2)
		await shoot("compare_tooltip")
		Tip.hide_all()
	hud.toggle(hud.bag)

	# 2. Skill Tree (`skill_UI_1.png`)
	hud.toggle(hud.skills)
	if not hud.skills.tiles.is_empty():
		hud.skills.choose(hud.skills.tiles.keys()[0])
	await wait(0.3)
	await shoot("skills_tree")
	hud.toggle(hud.skills)

	# 3. Quest Book (`quest_page_1.png` / `2.png`)
	hud.quests.set_tab(0)
	hud.toggle(hud.quests)
	await wait(0.3)
	await shoot("quests_all")
	hud.quests.set_tab(1)
	await wait(0.2)
	await shoot("quests_active")
	hud.toggle(hud.quests)

	# 4. Party Match & Friends (`party_ui.png` / `guild_ui_I think.png`)
	hud.party.open_mode("party")
	await wait(0.3)
	await shoot("party_match")
	hud.party.open_mode("friends")
	await wait(0.3)
	await shoot("friends_comm")
	hud.party.hide()

	# 5. NPC Context Menu & NPC Chat (`npc_context_menu.png` / `npc_chat_ui.png`)
	var npcs := game.people()
	for p in npcs:
		if not p.roles.has("itemstorage"):
			var full := game.person_by_index(int(p.index))
			if not full.is_empty():
				game.hovered_npc = int(p.index)
				hud.npc_menu.open(full, Vector2(300, 180))
				await wait(0.3)
				await shoot("npc_menu")
				hud.npc_menu.hide()
				game.hovered_npc = -1
				hud.talk.open(full, false)
				await wait(0.3)
				await shoot("npc_talk")
				hud.talk.hide()
			break

	# 6. NX Item Shop + Try On + Checkout Modal (`nx_shop_ui.png` / `buying_ui.png`)
	hud.nx_shop.open_shop()
	await wait(0.4)
	if not hud.nx_shop.catalog.is_empty():
		hud.nx_shop.try_on(hud.nx_shop.catalog[0])
		hud.nx_shop.add_to_cart(hud.nx_shop.catalog[0])
	await wait(0.3)
	await shoot("nx_shop")
	hud.nx_shop.open_checkout()
	await wait(0.25)
	await shoot("nx_checkout")
	hud.nx_shop.dark.hide()
	for tab in ["item", "creature"]:
		hud.nx_shop.set_category(tab)
		await wait(0.25)
		await shoot("nx_" + tab)
	hud.nx_shop.close_shop()

	# 7. ESC Menu & Game Settings (Image / Sound / Controls)
	hud.open_menu()
	await wait(0.25)
	await shoot("esc_menu")
	hud.esc_menu.hide()

	hud.settings.open_tab(0)
	await wait(0.2)
	await shoot("settings_image")
	hud.settings.set_tab(1)
	await wait(0.2)
	await shoot("settings_sound")
	hud.settings.set_tab(3)
	await wait(0.2)
	await shoot("settings_controls")
	hud.settings.cancel_and_close()
	hud.town_map.open()
	await wait(0.2)
	await shoot("town_map")
	hud.town_map.hide()


func gate(list: Array[Dictionary]) -> void:
	for d in list:
		print("gate: ", d)
	await wait(0.5)
	await shoot("gate")
	main.screen.dungeon_select.choose(0)
	await wait(0.2)
	await shoot("gate_first")
	if main.options.has("ways"):
		for i in 3:
			main.screen.dungeon_select.turn_difficulty(1)
			await wait(0.2)
			await shoot("way")
		end(true, "saw the ways")
		return
	main.screen.dungeon_select.enter()


func cleared(ending: Dictionary) -> void:
	print("cleared: ", ending)
	var hud: Control = main.screen
	for i in [4.2, 1.0, 1.0, 1.0, 1.0, 0.7, 1.4, 1.0]:
		await wait(i)
		# The server may be gone by now.
		if not is_instance_valid(hud):
			return
		await shoot("result")
	while is_instance_valid(hud) and not hud.result.has_method("ask"):
		await wait(0.05)
	if not is_instance_valid(hud):
		return
	for i in 4:
		await wait(0.5)
		await shoot("chest")
	while hud.result.step < hud.result.DEAL:
		await wait(0.05)
	await wait(0.7)
	await shoot("deal")
	while hud.result.step < hud.result.CHOOSE:
		await wait(0.05)
	await wait(0.3)
	hud.result.ask(false, randi() % 4)
	await wait(0.35)
	await shoot("card")
	if hud.result.gold >= ending.price:
		hud.result.ask(true, randi() % 4)
	await wait(0.6)
	await shoot("card")
	await wait(1.0)
	await shoot("card")
	while not hud.result.get_script().resource_path.ends_with("go_on.gd"):
		await wait(0.1)
	await wait(0.4)
	await shoot("camp")
	await wait(1.5)
	hud.toggle(hud.bag)
	await shoot("bag")
	var merchant: Dictionary = hud.someone()
	if merchant.is_empty():
		print("nobody to trade with at the camp")
	else:
		hud.shop.open(merchant.shops[0], merchant.name)
		await wait(0.3)
		await shoot("merchant")
		hud.shop.hide()
	hud.bag.hide()
	if main.options.has("again") and rounds == 0:
		rounds += 1
		game.go_on(true)
		return
	over = true
	game.leave_dungeon()
	await wait(1.5)
	await shoot("back")
	if main.options.has("quest"):
		await go_on_with_story()
	await shopping()
	end(true, "cleared %d rooms" % rooms)


## The first two quests: Seria, near the gate, sends one to Linus, who wants Lorien cleared.
func begin_story() -> void:
	var hud: Control = main.screen
	await visit(2, 1)
	await shoot("signs")
	hud.talk.open(hud.someone())
	await wait(0.3)
	await shoot("quest_talk")
	for i in 2:
		hud.talk.chat()
		await wait(0.2)
		await shoot("chat")
	hud.talk.show_quest(101, "offer")
	await wait(0.3)
	await shoot("quest_offer")
	hud.quest.go_on()
	await wait(0.5)
	hud.toggle(hud.quests)
	await wait(0.3)
	await shoot("quest_list")
	hud.toggle(hud.quests)
	await visit(1, 0)
	await shoot("signs")
	await hand_in()
	hud.talk.open(hud.someone())
	await wait(0.2)
	await shoot("quest_talk")
	hud.talk.show_quest(102, "offer")
	await wait(0.2)
	hud.quest.go_on()
	await wait(0.5)
	await shoot("quest_guide")
	print("quests: ", game.active_quests())


func go_on_with_story() -> void:
	var hud: Control = main.screen
	await visit(1, 0)
	await hand_in()
	print("quests: ", game.active_quests(), " sheet: ", game.sheet())
	hud.talk.open(hud.someone())
	for topic: int in game.quests_with(1).offered:
		hud.talk.show_quest(topic, "offer")
		await wait(0.2)
		await shoot("quest_offer")
		hud.quest.go_on()
		await wait(0.4)
	hud.quests.show()
	await wait(0.2)
	await shoot("quest_list")
	for quest in game.active_quests():
		hud.quest.open(quest.quest, "look")
		await wait(0.2)
		await shoot("quest_look")
		hud.quest.go_on()
		await wait(0.2)
		await shoot("quest_abandon")
		await answer()
		break
	hud.quests.hide()


## Whoever one talks to opens what is done by themselves.
func hand_in() -> void:
	var hud: Control = main.screen
	hud.talk.open(hud.someone())
	await wait(0.3)
	await shoot("quest_done")
	if not hud.quest.visible:
		await end(false, "nothing to hand in")
	hud.quest.go_on()
	await wait(0.6)


## Walk up to someone, who is in this part of the town.
func visit(npc: int, area: int) -> void:
	var hud: Control = main.screen
	var began := clock
	while hud.someone().get("index") != npc and not finished:
		await get_tree().process_frame
		var now := game.vitals()
		if now.is_empty():
			continue
		var to := Vector2.INF
		for person in game.people():
			if person.index == npc:
				to = person.at + Vector2(0, 20)
		for way: Dictionary in game.exits():
			if to == Vector2.INF and way.area == area and way.town == place.town:
				to = way.at
		if to != Vector2.INF:
			go(Vector2(now.x, now.y), to, 8.0)
		if clock > began + 40:
			await end(false, "found nobody with number %d" % npc)
	game.steer(0, 0, false)
	await wait(0.3)


## Linus stands in the middle of Elvenguard: talk to him, sell and buy something, and repair everything.
## Walk to whoever has this role in this part of town.
func walk_to_role(role: String) -> Dictionary:
	var hud: Control = main.screen
	var began := clock
	while hud.someone().is_empty() or not hud.someone().roles.has(role):
		await get_tree().process_frame
		var now := game.vitals()
		var those := game.people().filter(func(p): return p.roles.has(role))
		if now and those:
			# In front of them, as they may stand where one cannot walk.
			go(Vector2(now.x, now.y), those[0].at + Vector2(0, 40), 8.0)
		if clock > began + 40:
			await end(false, "found nobody for " + role)
			return {}
	game.steer(0, 0, false)
	return hud.someone()


## What works on one's things: `reinforce`, `dismantle` or the `safe`.
func forging(what: String) -> void:
	var hud: Control = main.screen
	var roles := {"reinforce": "upgradeitem", "dismantle": "disjointitem", "safe": "itemstorage"}
	var person := await walk_to_role(roles[what])
	if not person:
		return
	if what == "safe":
		await fill_safe()
		return
	hud.talk.open(person)
	await wait(0.3)
	await shoot("talk")
	hud.talk.hide()
	hud.forge.open(person, what)
	await wait(0.4)
	await shoot("machine")
	for i in 3:
		var cell: Control = hud.bag.cells[0]
		if not cell.item:
			break
		show_card(cell)
		await wait(0.2)
		if i == 0:
			await shoot("card")
		hud.forge.take(cell)
		await wait(0.2)
		if i == 0:
			await shoot("question")
		await answer()
		for shot in 4 if i == 0 else 0:
			await wait(0.4 if what == "dismantle" else 1.45)
			await shoot("running")
		while hud.forge.place >= 0:
			await get_tree().process_frame
		await wait(0.5)
		await shoot("result")
		var result := hud.get_node_or_null("Forged")
		print("forged: ", result.what if result else "nothing", " gold ", game.sheet().gold)
		if result:
			result.queue_free()
		await wait(0.2)


func fill_safe() -> void:
	var hud: Control = main.screen
	hud.safe.open()
	await wait(0.3)
	await shoot("safe")
	for tab in 3:
		hud.bag.turn(0, tab, 0)
		await wait(0.1)
		hud.bag.use(hud.bag.cells[0])
		await wait(0.4)
	show_card(hud.safe.cells[0])
	await wait(0.2)
	await shoot("stored")
	for i in 7:
		hud.safe.grow_safe()
		await wait(0.2)
		if i == 0:
			await shoot("question")
		await answer()
		await wait(0.4)
		await shoot("safe")
		print("safe: ", game.safe(), " gold ", game.sheet().gold)
	hud.safe.cells[0].used.emit()
	await wait(0.4)
	print("left in it: ", game.sheet().bag.keys().filter(func(p): return p >= game.safe().first).size())
	hud.safe.first_row = 99
	hud.safe.first_row = hud.safe.rows - 7
	hud.safe.fill()
	await shoot("scrolled")


func shopping() -> void:
	var hud: Control = main.screen
	var began := clock
	while hud.someone().is_empty() or not hud.someone().shops.has(2):
		await get_tree().process_frame
		var now := game.vitals()
		if now.is_empty():
			continue
		var me := Vector2(now.x, now.y)
		# Linus has things a beginner can pay for.
		var keepers := game.people().filter(func(p): return p.shops.has(2))
		if keepers:
			go(me, keepers[0].at, 8.0)
		else:
			for way: Dictionary in game.exits():
				if way.area == 0 and way.town == place.town:
					go(me, way.at, 6.0)
		if clock > began + 25:
			print(me, " ", keepers, " ", game.people(), " ", hud.someone())
			await end(false, "found no shop")
			return
	game.steer(0, 0, false)
	var keeper: Dictionary = hud.someone()
	hud.talk.open(keeper)
	await wait(0.3)
	await shoot("talk")
	hud.talk.hide()
	hud.shop.open(keeper.shops[0], keeper.name)
	await wait(0.4)
	await shoot("shop")
	print("sheet: ", game.sheet())
	for tab in 3:
		hud.bag.turn(0, tab, 0)
		await wait(0.2)
		await shoot("tab")
	hud.bag.turn(0, 0, 0)
	var gold: int = game.sheet().gold
	for cell in hud.bag.cells:
		if cell.item:
			show_card(cell)
			await wait(0.2)
			await shoot("card")
			hud.shop.sell(cell)
			await wait(0.2)
			await shoot("sell")
			await answer()
			break
	print("sold for ", game.sheet().gold - gold)
	gold = game.sheet().gold
	for cell in hud.shop.shelves.get_children():
		if cell.get("kind") == "shop" and game.item(cell.item.index).price in range(1, gold):
			show_card(cell)
			await wait(0.2)
			await shoot("card")
			hud.shop.buy(cell)
			await wait(0.2)
			await shoot("buy")
			await answer()
			break
	print("spent ", gold - game.sheet().gold)
	hud.shop.fix_all()
	await wait(0.2)
	await shoot("fix")
	await answer()
	# Put something on the keys 1 and 2, and use it.
	hud.bag.turn(0, 1, 0)
	for i in 2:
		if hud.bag.cells[i].item:
			hud.quick[i].dropped.emit(hud.bag.cells[i])
	await wait(0.5)
	show_card(hud.quick[0] if hud.quick[0].item else hud.bag.cells[0])
	await wait(0.2)
	await shoot("quick")
	game.use_item(hud.quick[0].place)
	await wait(0.25)
	await shoot("drink")
	for side in [1, 2]:
		hud.bag.turn(side, 0, 0)
		await wait(0.2)
		await shoot("side")


func answer() -> void:
	var question := get_tree().get_first_node_in_group("questions")
	if question:
		question.yes()
	await wait(0.5)


## The card of an item, as if the mouse rested on it.
func show_card(cell: Control) -> void:
	const Tip = preload("res://ui/item_tip.gd")
	Tip.show_for(cell, cell.item, cell.more.call(cell.item) if cell.more.is_valid() else [], cell.kind != "worn")
	get_tree().create_timer(0.35).timeout.connect(Tip.hide_all)


func _process(delta: float) -> void:
	clock += delta
	if finished or place.is_empty():
		return
	if clock > LIMIT:
		end(false, "out of time")
		return
	var now := game.vitals()
	if now.is_empty():
		return
	var me := Vector2(now.x, now.y)
	if me.distance_to(last_spot) > 4:
		last_spot = me
		last_moved = clock
	if now.hp < health - 0.5:
		print("hurt: %.0f of %.0f, %.0f left, at %.1f s" % [health - now.hp, now.hp_max, now.hp, clock])
	health = now.hp
	if now.dead:
		end(false, "died")
	elif place.has("town"):
		if not over and not visiting:
			walk_to_gate(me)
	elif not practising:
		fight(me)


func walk_to_gate(me: Vector2) -> void:
	if main.screen.busy() or rooms:
		game.steer(0, 0, false)
		return
	var exits := game.exits()
	var best := Vector2.INF
	for way: Dictionary in exits:
		if way.gate or (best == Vector2.INF and way.town == place.town and not been.has(way.area)):
			best = way.at
	# A dead end: go back the way one came.
	for way: Dictionary in exits if best == Vector2.INF else ([] as Array[Dictionary]):
		if way.town == place.town:
			best = way.at
	if best == Vector2.INF:
		end(false, "no way to a gate from here")
		return
	go(me, best, 6.0)


func go(me: Vector2, to: Vector2, near: float) -> void:
	var way := to - me
	var x := int(signf(way.x)) if absf(way.x) > near else 0
	var y := int(signf(way.y)) if absf(way.y) > near else 0
	# Slide along whatever is in the way.
	if clock - last_moved > 0.5:
		y = 1 if fmod(clock, 6.0) < 3.0 else -1
	game.steer(x, y, true)
	running = true


func fight(me: Vector2) -> void:
	var foe := Vector2.INF
	for fighter: Dictionary in game.fighters():
		var at := Vector2(fighter.x, fighter.y)
		if fighter.enemy and fighter.alive and at.distance_to(me) < foe.distance_to(me):
			foe = at
	if foe != Vector2.INF:
		strike(me, foe)
		return
	var loot := game.drops()
	if loot.size():
		if not been.has("drop_shot"):
			been["drop_shot"] = true
			shoot("ground_drops")
		go(me, loot[0], 8.0)
		if me.distance_to(loot[0]) < 30 and clock > next_press:
			next_press = clock + 0.3
			game.attack()
		return
	if place.boss == place.cell or not game.doors_are_open():
		game.steer(0, 0, false)
		return
	var side := next_door()
	if side >= 0 and side < game.gates().size():
		go(me, game.gates()[side], 5.0)


## The door that leads towards the boss: 0 left, 1 right, 2 up, 3 down.
func next_door() -> int:
	const BITS := [4, 1, 2, 8]
	const STEPS := [Vector2i(-1, 0), Vector2i(1, 0), Vector2i(0, -1), Vector2i(0, 1)]
	var maze := game.maze(place.dungeon, place.maze)
	var open: Array[Vector2i] = [place.boss]
	var known := {place.boss: true}
	# Search back from the boss, so the first room next to ours is on the shortest way.
	while open:
		var cell: Vector2i = open.pop_front()
		for side in 4:
			var from: Vector2i = cell - STEPS[side]
			if known.has(from) or not Rect2i(Vector2i.ZERO, maze.size).has_point(from):
				continue
			if maze.doors[from.y * maze.size.x + from.x] & BITS[side]:
				if from == place.cell:
					return side
				known[from] = true
				open.append(from)
	return -1


## Shooters come to a halt, as attacking out of a run is a slide, tap towards the foe to face
## it, and then let go: holding forward would shoot over its head. True once that is done.
func aim(side: int) -> bool:
	if running or side != facing:
		running = false
		facing = side
		aimed_at = clock + 0.22
	game.steer(side if aimed_at - clock > 0.0 and aimed_at - clock < 0.1 else 0, 0, false)
	return clock > aimed_at


## Fight from as far off as the class reaches, and step back from a crowd.
func strike(me: Vector2, foe: Vector2) -> void:
	var way := foe - me
	var reach := 260.0 if job in [2, 5] else 75.0
	var near := 0
	for fighter: Dictionary in game.fighters():
		if fighter.enemy and fighter.alive and Vector2(fighter.x, fighter.y).distance_to(me) < 90:
			near += 1
	var shooter := reach > 200
	if clock < away_until:
		# Against a wall: past them to the other side instead.
		if clock - last_moved > 0.1 and away.y == 0:
			away = Vector2(-away.x, 1 if fmod(clock, 4.0) < 2.0 else -1)
			away_until = clock + 1.2
		game.steer(int(away.x), int(away.y), true)
		running = true
		return
	var crowded := (near >= 4 and clock > away_until + 2.5) or (shooter and absf(way.x) < 120 and absf(way.y) < 40)
	if crowded and not main.options.has("practise"):
		away_until = clock + 0.7
		away = Vector2(-signf(way.x) if way.x else 1.0, 0)
		return
	if absf(way.y) > 11 or absf(way.x) > reach:
		go(me, foe - Vector2((reach - 20) * signf(way.x), 0), 8.0)
		return
	if main.options.has("practise"):
		game.steer(0, 0, false)
		return
	if shooter:
		if not aim(int(signf(way.x))):
			return
	else:
		game.steer(int(signf(way.x)), 0, false)
	if clock > next_press:
		next_press = clock + 0.12
		pressed += 1
		var skill: int = main.screen.slotted[randi() % 6]
		if skill and game.cooldown(skill) <= 0.0:
			game.use_skill(skill)
		else:
			game.attack()
		if shots and clock > next_picture:
			next_picture = clock + 6.0
			shoot("fight")
		# One in an early room and one of the boss, each once there is something to see.
		var ready: bool = rooms > 1 if bursts == 0 else place.boss == place.cell
		if shots and bursts < 2 and ready and not busy_shooting and not game.target().is_empty():
			bursts += 1
			burst("burst%d" % bursts, 12)
