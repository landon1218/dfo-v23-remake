extends Node
## Plays by itself and takes pictures, to test the real client against a server:
##   godot --path client -- --server 127.0.0.1 --bot NAME --shots FOLDER
##   --speeches 3910,4006             show what is said about these quests
##   --practise 5,20,j16,b49,h50,r8   only use these skills in the first room: j out of a jump, b after a
##                                    Backstep, h with the key held down, r pressed again and again, a with
##                                    the attack key pressed again and again
## It makes the account and character NAME if needed, walks from the town to the
## dungeon gate, clears the first dungeon and quits. The exit code is 0 if it did.

const Art = preload("res://ui/art.gd")
const Controls = preload("res://ui/controls.gd")
const Tip = preload("res://ui/item_tip.gd")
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
## With these there is something to do right where one begins.
const STAYING = ["services", "maker", "mail", "trade", "duel", "arena", "enchant", "guild"]
var visiting := false
var falling := false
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
## Going round something: which way, until when, and how often in a row.
var slide := 1
var slide_until := 0.0
var slides := 0
## When the fiend of Hell Mode came out.
var fiend_since := 0.0
var stand_since := 0.0
var thrown := 0
var looked := 0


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
	if main.options.has("look") and info.has("dungeon"):
		await look_around()
		return
	if main.options.has("tutorial"):
		if not visiting:
			learn()
		return
	if rooms == 1 and info.has("dungeon"):
		await wait(0.5)
		await shoot("loading")
		await wait(1.5)
		if main.options.has("typing"):
			await type_commands(String(main.options["typing"]).split(","))
			return
		if main.options.has("practise"):
			await practise(String(main.options["practise"]).split(","))
			return
		await shoot("title")
		if main.options.has("pet"):
			await let_it_fight()
			end(true, "saw the creature")
		if main.options.has("fighters"):
			for one in game.fighters():
				print("fighter: ", one)
			for i in 12:
				await wait(0.7)
				await shoot("fight_%02d" % i)
			end(true, "saw the fighters")
	elif info.has("town"):
		visiting = visiting or (been.is_empty() and main.options.has("pet"))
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
		if main.options.has("pet") and been.size() == 1:
			await take_along()
			visiting = false
		if main.options.has("forge") and not over:
			over = true
			await forging(main.options["forge"])
			end(true, "done forging")
		if main.options.has("speeches") and not over:
			over = true
			await hear(String(main.options.speeches).split(","))
			end(true, "heard them all")
			return
		if main.options.has("sprint") and not over:
			over = true
			await sprint()
			end(true, "sprinted")
		if main.options.has("avatars") and not over:
			over = true
			await dress_up(int(main.options.avatars))
			end(true, "dressed up")
		if main.options.has("services") and not over:
			over = true
			visiting = true
			await use_everything()
			end(true, "used everything")
		if main.options.has("mail") and not over:
			over = true
			visiting = true
			await write_letter()
			end(true, "wrote a letter")
		if main.options.has("maker") and not over:
			over = true
			visiting = true
			await see_maker()
			end(true, "saw the maker")
		if main.options.has("trade") and not over:
			over = true
			visiting = true
			await trading(main.options.trade)
			end(true, "traded")
		if main.options.has("duel") and not over:
			over = true
			visiting = true
			await dueling(main.options.duel)
			end(true, "fought a duel")
		if main.options.has("arena") and not over:
			over = true
			visiting = true
			await see_arena()
			end(true, "saw the duel rooms")
		if main.options.has("enchant") and not over:
			over = true
			visiting = true
			await enchanting()
			end(true, "enchanted something")
		if main.options.has("guild") and not over:
			over = true
			visiting = true
			await guilding()
			end(true, "founded a guild")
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


## Hatch or take the first creature in the bag, give it a name and call it.
func take_along() -> void:
	var hud: Control = main.screen
	hud.toggle(hud.bag)
	hud.bag.turn(2, 0, 0)
	await wait(0.4)
	if hud.bag.cells[0].item:
		show_card(hud.bag.cells[0])
		await wait(0.2)
		await shoot("card")
		hud.bag.use(hud.bag.cells[0])
		await wait(0.3)
		answer()
	await wait(0.6)
	await shoot("along")
	show_card(hud.bag.worn.creature)
	await wait(0.2)
	await shoot("worn card")
	await wait(0.4)
	game.name_creature("Pip")
	await wait(0.4)
	print("creature: ", game.creature())
	(hud.bag.raising.get_child(hud.bag.raising.get_child_count() - 1) as BaseButton).pressed.emit()
	await wait(0.2)
	await shoot("rename")
	get_tree().call_group("questions", "queue_free")
	hud.bag.hide()
	game.say("Hello, Pip!")
	await wait(0.35)
	await shoot("answers")
	var middle: Vector2 = hud.pet_gauge.get_global_rect().get_center()
	hud.get_viewport().warp_mouse(middle)
	await wait(0.3)
	await shoot("gauge")


## Both of its skills, a few times over, among the first monsters.
func let_it_fight() -> void:
	for time in 4:
		var over_skill := time % 2 == 1
		for i in 60:
			var now := game.creature()
			if (now.over if over_skill else now.skill) >= 1:
				break
			await wait(0.2)
		game.command_creature(over_skill)
		print("performs: ", over_skill, " ", game.creature())
		await burst("%s_%d" % ["over" if over_skill else "skill", time], 14)
		await wait(0.6)
	await shoot("after")


## Use skills one after the other, and take pictures of each for a while.
func practise(list: PackedStringArray) -> void:
	for entry in list:
		var how := entry.left(1)
		var skill := int(entry.trim_prefix(how) if how in ["j", "b", "h", "r", "a"] else entry)
		var images: Array[Image] = []
		# Again if a blow came in between.
		for attempt in 5:
			practising = false
			await wait(1.0)
			while game.cooldown(skill) > 0.0:
				await wait(0.2)
			practising = true
			await to_the_middle()
			await wait(0.5)
			images = await perform(how, skill)
			if images.size() > 3:
				break
		for i in images.size():
			images[i].save_png(shots.path_join("skill%03d_%02d.png" % [skill, i]))
	end(true, "practised")



## Away from the ends of the room, where the view stops, so that all around can be seen.
func to_the_middle() -> void:
	for i in 40:
		var x: float = game.head().x
		if x > 220 and x < 420:
			break
		game.steer(1 if x < 320 else -1, 0, true)
		await wait(0.05)
	game.steer(0, 0, false)


## Skills by their commands: `LDRZ:9` types left, down, right and the skill key, which should begin skill 9.
## Z is the key for skills, S the one for buffs, X attack and C jump; a small z holds the direction before it.
func type_commands(list: PackedStringArray) -> void:
	const WAYS = {"L": Vector2i(-1, 0), "R": Vector2i(1, 0), "U": Vector2i(0, -1), "D": Vector2i(0, 1)}
	var missed := 0
	for entry in list:
		var typed := entry.get_slice(":", 0)
		var skill := int(entry.get_slice(":", 1))
		var worked := false
		for attempt in 4:
			practising = false
			while game.cooldown(skill) > 0.0:
				await wait(0.2)
			await wait(0.6)
			practising = true
			game.steer(0, 0, false)
			await wait(0.6)
			for i in typed.length():
				var way: Vector2i = WAYS.get(typed[i], Vector2i.ZERO)
				if way:
					game.steer(way.x, way.y, false)
					await wait(0.06)
					if typed.substr(i + 1, 1) not in ["z", "x", "c"]:
						game.steer(0, 0, false)
						await wait(0.03)
				match typed[i]:
					"Z", "z": game.command(false)
					"S": game.command(true)
					"X", "x": game.attack()
					"C", "c": game.jump()
			await wait(0.25)
			worked = game.cooldown(skill) > 0.0
			await shoot("typed_%s" % typed)
			game.steer(0, 0, false)
			if worked:
				break
		print("typed ", typed, ": ", "works" if worked else "does not begin skill %d" % skill)
		missed += int(not worked)
	end(missed == 0, "typed %d commands, %d without success" % [list.size(), missed])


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
	game.hold(PackedByteArray(), PackedInt32Array([skill] if how == "h" else []))
	game.steer(0, 0, false)
	var count := int(main.options.get("pictures", "16"))
	for i in count:
		await wait(0.12)
		images.append(around_me(picture()))
		if i == 2 and game.vitals().hp < before - 0.5 and game.vitals().hits == hits:
			break
		if how == "r" and i % 2:
			game.use_skill(skill)
		if how == "a" and i % 3 == 2:
			game.attack()
		if i == 7:
			game.hold(PackedByteArray(), PackedInt32Array())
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


## What is said about some quests: when offered, when handed in, and in passing in a dungeon.
func hear(list: PackedStringArray) -> void:
	var hud: Control = main.screen
	for number in list:
		for how in ["offer", "finish"]:
			hud.quest.open(int(number), how)
			for i in hud.quest.said.size():
				await wait(0.2)
				await shoot("quest_%s_%s_%d" % [number, how, i])
				if hud.quest.next.visible:
					hud.quest.turn_page()
			hud.quest.hide()
		hud.talk.overhear(game.quest(int(number)).offer_lines)
		await wait(0.2)
		await shoot("quest_%s_in_passing" % number)
		hud.talk.hide()
	# And all that the people around here have to say, to its end.
	for npc in range(100):
		var person := game.person_by_index(npc)
		if person.is_empty():
			continue
		for i in person.speeches.size() + person.dialogs.size():
			hud.talk.open(person, false)
			if i < person.speeches.size():
				hud.talk.put(person.speeches[i].text)
			else:
				hud.talk.say(person.dialogs[i - person.speeches.size()], 0)
			var parts := 1
			while hud.talk.next.visible and hud.talk.visible and parts < 100:
				hud.talk.go_on()
				parts += 1
				if parts == 2 and taken < MOST_SHOTS:
					await wait(0.1)
					await shoot("npc_%d_%d" % [npc, i])
			if parts >= 100:
				end(false, "%s never stops talking" % person.name)
				return
			print("%s, %d: %d parts" % [person.name, i, parts])
		hud.talk.hide()


func run_ui_check() -> void:
	var hud: Control = main.screen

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


## `--look COUNT`: into every dungeon at the first gate, one after another, to stand there for a while
## (`--seconds`, 8 at first) and go up to whoever is there.
func look_around() -> void:
	practising = true
	var name := "%02d" % looked
	looked += 1
	await wait(0.6)
	var seconds := float(main.options.get("seconds", "8"))
	for i in 8:
		await wait(seconds / 8.0)
		picture().save_png(shots.path_join("look%s_%d.png" % [name, i]))
		var foes := game.fighters().filter(func(f: Dictionary) -> bool: return f.enemy and f.alive)
		if foes.is_empty() or i > 4:
			game.steer(0, 0, false)
			continue
		var now := game.vitals()
		var near: Dictionary = foes.reduce(func(a, b): return a if absf(a.x - now.x) < absf(b.x - now.x) else b)
		var way := Vector2(near.x - now.x, near.y - now.y)
		game.steer(int(signf(way.x)) if absf(way.x) > 120 else 0, int(signf(way.y)) if absf(way.y) > 30 else 0, false)
	print("look ", name, ": ", game.fighters().map(func(f: Dictionary) -> String: return "%s %d,%d" % [f.name, f.x, f.y]))
	game.steer(0, 0, false)
	if looked >= int(main.options["look"]):
		end(true, "looked around")
		return
	game.leave_dungeon()


func gate(list: Array[Dictionary]) -> void:
	if main.options.has("look"):
		var all := list.map(func(d: Dictionary) -> int: return d.index)
		all.sort()
		if looked < all.size():
			game.enter_dungeon(all[looked], int(main.options.get("difficulty", "0")), false)
		return
	for d in list:
		print("gate: ", d)
	await wait(0.5)
	await shoot("gate")
	# It may have gone in meanwhile, on its way to a quest.
	if main.screen.get("dungeon_select") == null:
		return
	var wanted := int(main.options.get("fighters", -1))
	main.screen.dungeon_select.choose(maxi(0, list.find_custom(func(d: Dictionary) -> bool: return d.index == wanted)))
	await wait(0.2)
	await shoot("gate_first")
	if main.options.has("ways"):
		for i in 3:
			main.screen.dungeon_select.turn_difficulty(1)
			await wait(0.2)
			await shoot("way")
		end(true, "saw the ways")
		return
	if main.options.has("fall"):
		for i in 3:
			main.screen.dungeon_select.turn_difficulty(1)
	if main.options.has("hell"):
		main.screen.dungeon_select.turn_hell()
		await wait(0.2)
		await shoot("gate_hell")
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
	# Whoever has more to ask goes on doing so.
	hud.talk.hide()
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
			await shoot("lost")
			print("I am at ", now)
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


## Where in the bag something lies, or -1.
func find(index: int) -> int:
	var bag: Dictionary = game.sheet().bag
	for spot: int in bag:
		if int(bag[spot].index) == index:
			return spot
	return -1


func dismiss() -> void:
	var box: Node = main.screen.get_node_or_null("Opened")
	if box:
		print("opened: ", box.game.item(box.from).name, " -> ", box.got.map(func(i): return "%d %s" % [i.count, game.item(i.index).name]))
		box.queue_free()
	await wait(0.2)


## Each kind of thing one can use, with the windows they bring.
func use_everything() -> void:
	var hud: Control = main.screen
	hud.toggle(hud.bag)
	await wait(0.3)
	var shirt := find(10051)
	print("shirt: ", game.piece(game.sheet().bag[shirt]))
	show_card(hud.bag.cells[shirt - 9])
	await wait(0.2)
	await shoot("sealed")
	hud.using.use(shirt)
	await wait(0.2)
	await shoot("break_seal")
	await answer()
	print("worn: ", game.sheet().worn.keys())
	game.unequip("coat")
	await wait(0.4)
	shirt = find(10051)
	hud.using.use(find(14))
	hud.using.on(hud.bag.cells[shirt - 9])
	await wait(0.2)
	await shoot("reseal")
	await answer()
	await dismiss()
	print("shirt again: ", game.piece(game.sheet().bag[find(10051)]), " candles ", hud.shop.held(14))
	hud.using.use(find(15))
	hud.using.on(hud.bag.cells[find(27000) - 9])
	await answer()
	await shoot("reroll")
	await dismiss()
	hud.using.use(find(5002))
	await wait(0.3)
	await shoot("recipe")
	hud.craft.produce()
	await wait(0.4)
	await shoot("made")
	await dismiss()
	hud.craft.hide()
	hud.using.use(find(7110))
	await wait(0.5)
	await shoot("pot")
	await wait(1.5)
	await shoot("pot_open")
	await dismiss()
	hud.using.use(find(31))
	await wait(0.2)
	await shoot("contract")
	await answer()
	await wait(0.6)
	await shoot("signed")
	print("blessings: ", game.blessings())
	hud.using.use(find(37))
	await wait(0.2)
	await shoot("megaphone")
	var say := get_tree().get_first_node_in_group("questions")
	say.line.text = "Selling a fine sword, come to the gate!"
	say.done()
	await wait(2.5)
	await shoot("shouted")
	hud.bag.hide()
	await buy_clothes()
	hud.bag.hide()
	await wait(0.2)
	await shoot("blessed")
	await write_letter()


func write_letter() -> void:
	var hud: Control = main.screen
	print("people: ", game.people().map(func(p): return [p.index, p.name, p.at, p.roles]))
	if not await walk_to_role("postbox"):
		return
	hud.mail.open()
	await wait(0.3)
	hud.mail.turn(1)
	hud.mail.to.text = account
	hud.mail.text.text = "This is for later."
	hud.mail.gold.text = "1000"
	hud.mail.take(hud.bag.cells[0])
	await wait(0.2)
	await shoot("letter")
	hud.mail.post()
	await wait(0.4)


## Two hats that become a third.
func buy_clothes() -> void:
	var hud: Control = main.screen
	hud.nx_shop.open_shop()
	await wait(0.4)
	for i in 2:
		hud.nx_shop.add_to_cart(hud.nx_shop.catalog[i])
		await wait(0.2)
		var ask: Node = hud.nx_shop.get_children().filter(func(n): return n.is_in_group("questions")).front() if hud.nx_shop.get_children().any(func(n): return n.is_in_group("questions")) else null
		if ask:
			if i == 0:
				await shoot("choose")
			ask.done()
		await wait(0.1)
	hud.nx_shop.open_checkout()
	await wait(0.2)
	await shoot("checkout")
	hud.nx_shop.confirm_purchase()
	await wait(0.5)
	hud.nx_shop.close_shop()
	hud.using.use(find(216))
	await wait(0.3)
	hud.cube.take(hud.bag.cells[0])
	hud.cube.take(hud.bag.cells[1])
	await wait(0.2)
	await shoot("cube")
	hud.cube.compose()
	await wait(0.5)
	await shoot("composed")
	await dismiss()
	hud.cube.hide()


## Whoever makes things from recipes, and where others take one.
func see_maker() -> void:
	var hud: Control = main.screen
	var person := await walk_to_role("productitem")
	if not person:
		return
	hud.npc_menu.open(person)
	await wait(0.3)
	await shoot("menu")
	hud.npc_menu.hide()
	hud.craft.open_maker(person, person.makes)
	await wait(0.3)
	await shoot("maker")
	print("recipes: ", hud.craft.recipes.size())


## Two of these fight each other: the one who asks strikes, the other only stands there.
func dueling(part: String) -> void:
	var hud: Control = main.screen
	var began := clock
	var other := ""
	while part == "host" and clock < began + 40 and not other:
		await wait(0.3)
		for one: Dictionary in game.captions():
			if one.kind == "player" and one.text != game.own_name():
				other = String(one.text)
	if other:
		hud.npc_menu.open_player(other, Vector2(300, 150))
		await wait(0.3)
		await shoot("player_menu")
		hud.npc_menu.hide()
		game.challenge(other)
	var asked := false
	while clock < began + 60 and not hud.duel.visible:
		await wait(0.2)
		if part == "guest":
			if get_tree().get_first_node_in_group("questions") and not asked:
				asked = true
				await shoot("challenged")
			await answer()
	print("the sides: ", hud.place.get("duel"), " for ", hud.place.get("time"))
	for n in 12:
		await shoot("countdown_%02d" % n)
		await wait(0.42)
	var pictures := 0
	var next := clock
	while clock < began + 150 and hud.duel.visible and not hud.duel.decided:
		await wait(0.1)
		if part == "guest":
			continue
		var me := {}
		var foe := {}
		for one: Dictionary in game.fighters():
			if one.enemy:
				foe = one
			elif one.name == game.own_name():
				me = one
		if me.is_empty() or foe.is_empty():
			continue
		var gap := Vector2(foe.x - me.x, foe.y - me.y)
		var close := absf(gap.x) < 55 and absf(gap.y) < 8
		var way := Vector2.ZERO if close else Vector2(signf(gap.x) if absf(gap.x) > 40 else 0.0, signf(gap.y) if absf(gap.y) > 5 else 0.0)
		game.steer(int(way.x), int(way.y), absf(gap.x) > 100)
		if close:
			game.attack()
		if clock > next and pictures < 5:
			pictures += 1
			next = clock + 2.5
			await shoot("duel_%02d" % pictures)
	game.steer(0, 0, false)
	await wait(0.6)
	await shoot("decided")
	while clock < began + 170 and hud.duel.visible:
		await wait(0.3)
	await wait(1.0)
	hud.status.show()
	await wait(0.4)
	await shoot("afterwards")
	print("won ", game.sheet().duels_won, " lost ", game.sheet().duels_lost, " points ", game.sheet().duel_points)


## All that belongs to duel rooms, with sparring partners only: a brawl, a deathmatch, training and a tournament.
func see_arena() -> void:
	var hud: Control = main.screen
	var arena: Control = hud.arena
	arena.open()
	await wait(1.0)
	await shoot("rooms_none")
	arena.show_beside("new")
	await wait(0.4)
	await shoot("room_new")
	game.open_room("Come and fight", 0, "")
	await wait(1.0)
	await shoot("room")
	game.list_players()
	arena.show_beside("invite")
	await wait(0.5)
	for i in 3:
		game.take_partner(i, 255)
	await wait(0.8)
	await shoot("room_partners")
	arena.show_beside("map")
	await wait(0.3)
	await shoot("room_battlefield")
	arena.close_beside()
	arena.choose_side(0, arena.room.seats[0])
	await wait(0.3)
	await shoot("room_sides")
	game.start_room()
	await bout("brawl", 45)
	await shoot("room_after")
	game.set_room_mode(4)
	await wait(0.6)
	await shoot("room_deathmatch")
	game.start_room()
	await bout("deathmatch", 60)
	game.leave_room()
	await wait(0.6)
	arena.turn("training")
	arena.trainer = 4
	arena.fill()
	await wait(0.5)
	await shoot("training")
	arena.train()
	await bout("training", 40)
	arena.turn("cup")
	game.enter_cup(true)
	await wait(0.6)
	await shoot("cup_entered")
	game.start_cup()
	await wait(0.8)
	await shoot("cup_begins")
	await bout("cup", 60)
	await wait(1.0)
	await shoot("cup_after")


## Beaten: what the count to get up again looks like, use one Token, and let the next count run out.
func fall() -> void:
	await wait(0.4)
	await shoot("count_begins")
	await wait(3.0)
	await shoot("count_goes_on")
	var press := InputEventKey.new()
	press.physical_keycode = Controls.keys.get("attack", 0)
	press.pressed = true
	main.screen._unhandled_input(press)
	await wait(1.0)
	if game.vitals().dead:
		end(false, "did not get up")
		return
	while not game.vitals().dead:
		await wait(0.2)
	await wait(5.0)
	await shoot("count_again")
	while not place.has("town"):
		await wait(0.5)
	await wait(1.0)
	await shoot("back_in_town")
	main.screen.status.show()
	await wait(0.4)
	await shoot("status")
	main.screen.status.hide()
	main.screen.toggle(main.screen.arena)
	await wait(0.8)
	await shoot("arena")
	end(true, "was beaten")


## Put a monster card into a coat with the scroll one has, until it works.
func enchanting() -> void:
	var hud: Control = main.screen
	var bag: Control = hud.bag
	hud.toggle(bag)
	hud.status.show()
	hud.status.set_tab(2)
	await wait(0.6)
	await shoot("craft_level")
	hud.status.hide()
	for i in 12:
		var from := -1
		var to := -1
		var items: Dictionary = game.sheet().bag
		for place: int in items:
			var info := game.item(items[place].index)
			if game.service(items[place].index).get("name", "") == "enchant":
				from = place
			elif info.get("slot", "") == "coat":
				to = place
		if from < 0 or to < 0:
			break
		if i == 0:
			for spot in [[from, "scroll_tip"], [to, "coat_tip"]]:
				Tip.show_for(bag, items[spot[0]])
				await wait(0.3)
				await shoot(spot[1])
			Tip.hide_all()
		var target := FakeCell.new()
		target.kind = "bag"
		target.place = to
		target.item = items[to]
		hud.using.use(from)
		hud.using.on(target)
		await wait(0.3)
		if i == 0:
			await shoot("question")
		await answer()
		await wait(0.8)
		var card: int = game.sheet().bag[to].card
		if i == 0 or card:
			await shoot("result")
		if hud.get_node_or_null("Forged"):
			hud.get_node("Forged").free()
		target.free()
		if card:
			Tip.show_for(bag, game.sheet().bag[to])
			await wait(0.3)
			await shoot("enchanted_tip")
			break
	print("craft: ", game.sheet().craft_level, " ", game.sheet().craft_exp)


class FakeCell extends Control:
	var kind := ""
	var place := 0
	var item := {}


## Run at whoever is an enemy and strike, until the duel is over.
func bout(what: String, longest: float) -> void:
	var hud: Control = main.screen
	var began := clock
	while clock < began + 15 and not hud.duel.visible:
		await wait(0.2)
	print(what, ": ", hud.place.get("duel"))
	var next := clock + 6.5
	var pictures := 0
	while clock < began + longest + 15 and hud.duel.visible and not hud.duel.decided:
		await wait(0.1)
		var me := {}
		var foe := {}
		for one: Dictionary in game.fighters():
			if one.name == game.own_name():
				me = one
		for one: Dictionary in game.fighters():
			if one.enemy and one.alive and me and (foe.is_empty() or absf(one.x - me.x) < absf(foe.x - me.x)):
				foe = one
		if clock > next and pictures < 4:
			pictures += 1
			next = clock + 6
			await shoot("%s_%02d" % [what, pictures])
		if me.is_empty() or foe.is_empty() or not me.alive:
			continue
		var gap := Vector2(foe.x - me.x, foe.y - me.y)
		var close := absf(gap.x) < 60 and absf(gap.y) < 10
		var way := Vector2.ZERO if close else Vector2(signf(gap.x) if absf(gap.x) > 45 else 0.0, signf(gap.y) if absf(gap.y) > 6 else 0.0)
		game.steer(int(way.x), int(way.y), absf(gap.x) > 100)
		if close:
			game.attack()
	game.steer(0, 0, false)
	if hud.duel.visible and hud.duel.decided:
		await wait(0.6)
		await shoot("%s_over" % what)
	elif hud.duel.visible:
		game.leave_dungeon()
	while clock < began + longest + 40 and hud.duel.visible:
		await wait(0.2)
	await wait(1.2)


## Found a guild at Bucken's, and look at all that belongs to it.
func guilding() -> void:
	var hud: Control = main.screen
	var guild: Control = hud.guild
	guild.open()
	await wait(0.6)
	await shoot("no_guild")
	guild.hide()
	for person: Dictionary in game.people():
		if person.roles.has("guild"):
			hud.npc_menu.open(game.person_by_index(int(person.index)), Vector2(300, 120))
	await wait(0.5)
	await shoot("master_menu")
	hud.npc_menu.hide()
	guild.open_maker(true)
	guild.name_box.text = "NightOwls"
	guild.mark = 23
	guild.show_marks()
	await wait(0.5)
	await shoot("maker")
	guild.found()
	await wait(0.3)
	await shoot("maker_asks")
	await answer()
	await wait(1.5)
	game.set_guild_notice("Tower tonight at eight. Bring potions.")
	game.set_guild_memo("Founder")
	guild.open()
	await wait(1.0)
	await shoot("members")
	guild.chosen = game.own_name()
	guild.view = 1
	guild.fill()
	await wait(0.3)
	await shoot("ranks")
	guild.view = 2
	guild.fill()
	await wait(0.3)
	await shoot("memos")
	guild.turn(1)
	await wait(0.3)
	await shoot("skills")
	game.teach_guild(201)
	await wait(1.0)
	await shoot("learned")
	guild.open_maker(false)
	await wait(0.4)
	await shoot("another_mark")
	guild.close_maker()
	guild.hide()
	game.say_to_guild("Anyone there? /hi")
	await wait(0.8)
	await shoot("badge_and_face")
	game.say("What a day /lol")
	await wait(0.8)
	await shoot("words_and_face")
	print("guild: ", game.guild().get("name"), " gold ", game.sheet().gold)


## Two of these trade with each other: the one who asks brings 100 gold, the other nothing.
func trading(part: String) -> void:
	var hud: Control = main.screen
	var began := clock
	if part == "guest":
		while clock < began + 40 and hud.trade.table.is_empty():
			await wait(0.3)
			await answer()
		while clock < began + 60 and not hud.trade.table.is_empty():
			await wait(0.3)
			if not hud.trade.table.is_empty() and hud.trade.table.theirs.locked:
				game.lock_trade()
				await wait(0.3)
				game.agree_trade()
		print("gold after: ", game.sheet().gold)
		await cross(1)
		if await walk_to_role("postbox"):
			game.send_mail(account.replace("Guesty", "Wintrade"), "Thank you for the sword!\nHere is something back.", 50, find(int(game.sheet().bag.values()[0].index)), 1)
			await wait(1.0)
		return
	var other := ""
	while clock < began + 40 and not other:
		await wait(0.3)
		for one: Dictionary in game.captions():
			if one.kind == "player" and one.text != game.own_name():
				other = String(one.text)
	print("the other: ", other, ", ", game.player_info(other))
	hud.npc_menu.open_player(other, Vector2(300, 150))
	await wait(0.3)
	await shoot("player_menu")
	hud.npc_menu.hide()
	hud.view_info.open(game.player_info(other))
	await wait(0.3)
	await shoot("player_info")
	hud.view_info.hide()
	game.whisper(other, "Hello there!")
	game.ask_trade(other)
	while clock < began + 60 and hud.trade.table.is_empty():
		await wait(0.2)
	await wait(0.3)
	hud.trade.take(hud.bag.cells[0])
	await wait(0.4)
	hud.trade.offer(hud.trade.offered(), 1000)
	await wait(0.4)
	await shoot("offer")
	game.lock_trade()
	await wait(0.2)
	await shoot("locked")
	while clock < began + 80 and not hud.trade.table.is_empty():
		await wait(0.3)
		if not hud.trade.table.is_empty() and hud.trade.table.theirs.locked and not hud.trade.table.mine.agreed:
			game.agree_trade()
	await wait(0.3)
	await shoot("traded")
	print("gold after: ", game.sheet().gold, " bag ", game.sheet().bag.size())
	await cross(1)
	if not await walk_to_role("postbox"):
		return
	await wait(4.0)
	await read_letters()


## Into another area of this town.
func cross(area: int) -> void:
	var until := clock + 30
	while place.area != area and clock < until:
		await get_tree().process_frame
		var now := game.vitals()
		for way: Dictionary in game.exits():
			if now and not way.gate and way.town == place.town and way.area == area:
				go(Vector2(now.x, now.y), way.at, 6.0)
	game.steer(0, 0, false)
	await wait(0.8)


func read_letters() -> void:
	var hud: Control = main.screen
	hud.mail.open()
	await wait(0.5)
	print("letters: ", game.letters())
	await shoot("inbox")
	if not game.letters():
		return
	hud.mail.reading = game.letters()[0].id
	hud.mail.turn(0)
	await wait(0.2)
	await shoot("read")
	game.take_mail(hud.mail.reading)
	await wait(0.4)
	await shoot("taken")
	print("gold after: ", game.sheet().gold, " bag ", game.sheet().bag.size(), " letters ", game.letters())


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
	if main.options.has("fall") and not place.has("town"):
		game.steer(0, 0, false)
		if now.dead and not falling:
			falling = true
			fall()
	elif falling:
		pass
	elif now.dead and not place.has("duel"):
		end(false, "died")
	elif place.has("town"):
		if not over and not visiting and not STAYING.any(func(what): return main.options.has(what)):
			walk_to_gate(me)
	elif not practising and not place.has("duel"):
		fight(me)


func walk_to_gate(me: Vector2) -> void:
	if main.screen.busy() or (rooms and not main.options.has("look")):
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
	# Slide along whatever is in the way, for longer and to the other side each time that did not help.
	if clock - last_moved > 0.5 and clock > slide_until:
		slides = slides + 1 if clock < slide_until + 3.0 else 0
		slide = 1 if slides % 2 == 0 else -1
		slide_until = clock + 0.4 + 0.3 * (slides % 6)
	if clock < slide_until:
		if x != 0 and slides % 4 < 2:
			y = slide
		else:
			x = slide
			y = 0 if absf(way.y) <= near else y
	game.steer(x, y, true)
	running = true


## `--tutorial 1`: a new character's comic and lessons, doing what they ask for.
func learn() -> void:
	visiting = true
	practising = true
	var shown := ""
	while not finished:
		await wait(0.1)
		var hud: Control = main.screen
		if not is_instance_valid(hud) or not hud.get("lessons"):
			continue
		for one in hud.get_children():
			if one.has_method("turn") and one.get("pages") is int and not one.is_queued_for_deletion():
				await wait(0.5)
				for i in 3:
					await shoot("comic")
					one.turn(1)
					await wait(0.1)
				one.close()
		var lessons: Control = hud.lessons
		if lessons.box.visible and lessons.words.text != shown:
			shown = lessons.words.text
			print("lesson: ", lessons.title.text, " | ", shown)
			await wait(0.1)
			await shoot("lesson")
			lessons.left = minf(lessons.left, 0.4)
		practising = lessons.needed != "beat"
		game.steer(int(lessons.needed in ["move", "dash"]), 0, lessons.needed == "dash")
		match lessons.needed:
			"attack":
				game.attack()
				lessons.did("attack")
			"jump":
				game.jump()
				lessons.did("jump")
			"skill":
				game.command(false)
				lessons.did("skill")
		if place.has("town") and rooms and not lessons.box.visible:
			await wait(1.5)
			hud.guide_book.open()
			await wait(0.3)
			await shoot("book")
			hud.guide_book.choose(5)
			await wait(0.1)
			await shoot("book")
			hud.guide_book.hide()
			hud.toggle(hud.esc_menu)
			await wait(0.2)
			await shoot("menu")
			hud.toggle(hud.esc_menu)
			for i in 6:
				await wait(1.0)
				await shoot("after")
			end(true, "learned everything")


## `--hell X,Y,GATE_X,GATE_Y`: to that room of the first dungeon with a Hell Mode, break the gate there and
## fight the fiend for a while.
func hell_way() -> PackedStringArray:
	return main.options.get("hell", "").split(",", false) if place.get("hell", false) else PackedStringArray()


func fight(me: Vector2) -> void:
	# `--stand SECONDS`: let the enemies of the first room show what they can do.
	if main.options.has("stand"):
		if stand_since == 0.0:
			stand_since = clock
		game.steer(0, 0, false)
		if clock > next_picture:
			next_picture = clock + 0.5
			shoot("stand")
			print("at %.1f: " % (clock - stand_since), game.fighters().map(func(f: Dictionary) -> String: return "%s %d,%d" % [f.name, f.x, f.y]))
			# `--throw 1`: use whatever is in the bag, one after another.
			if main.options.has("throw"):
				game.use_item(41 + thrown / 4 % maxi(1, int(main.options["throw"])))
				thrown += 1
		if clock > stand_since + float(main.options["stand"]):
			end(true, "stood there")
		return
	var foe := Vector2.INF
	var hell := hell_way()
	if hell.size() == 4 and Vector2i(int(hell[0]), int(hell[1])) == place.cell:
		next_picture = minf(next_picture, clock + 1.2)
		var fiends := game.fighters().filter(func(f: Dictionary) -> bool: return f.name in ["Blaze", "Miasma", "Nightshade"])
		if fiends.is_empty():
			if fiend_since > 0.0:
				end(true, "beat the fiend")
				return
			strike(me, Vector2(float(hell[2]), float(hell[3])))
			return
		if fiend_since == 0.0:
			fiend_since = clock
			print("the fiend is here: ", fiends[0])
		elif clock - fiend_since > 40.0:
			end(true, "saw the fiend")
			return
		# Let it show what it can do.
		if main.options.has("watch"):
			game.steer(0, 0, false)
			if clock > next_picture:
				next_picture = clock + 1.2
				shoot("fiend")
			return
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
	if (place.boss == place.cell and hell.is_empty()) or not game.doors_are_open():
		if hell.size() and clock > next_picture:
			next_picture = clock + 5.0
			print("waiting at ", me, " with ", game.fighters())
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
	var goal: Vector2i = place.boss
	var hell := hell_way()
	if hell.size() == 4:
		goal = Vector2i(int(hell[0]), int(hell[1]))
	var open: Array[Vector2i] = [goal]
	var known := {goal: true}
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
