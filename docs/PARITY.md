# What the original client does, and how we know

Every rule the remake copies from the original is listed here with its source.
"Code" means the decompiled client (`re/fn.py show ADDR`). "Data" means a script
inside `Script.pvf` (searchable under `re/pvf`). Anything without one of those two
is a guess and belongs under "Not yet recovered".

## Damage (code 008b8650, constants in data `etc/etcparameter.etc`)

Applied in this order, physical attacks. Magical ones swap strength for
intelligence, vitality for spirit, and use the magical constants (same values).

1. `base = (attack damage + weapon attack) * (1 + skill bonus%) * (1 + attack%) * (1 + strength / 250)`
   (code 008b79c0). Weapon attack only counts when the `.atk` has `[weapon damage apply] 1`.
2. `* 1.05` when an element number stored with the hit (byte 0x1b4; 4 = none) matches one of
   the attack's elements (code 008b7970). Who sets that number is not known yet.
3. Elemental attack: multiply by the best of `(105 - resistance) / 100` over the
   attack's elements.
4. Add a random amount in `±(3 + 0.28 * grade)`. Grade is one of two levels
   passed with the hit: 0x18c for weapon-damage attacks, 0x18b otherwise. I read these as weapon
   level and attacker level (code 008b7bf0).
5. Unless the attack ignores defense:
   `* (1 - def / (def + 200 * attacker level) - extra reduction)`, where
   `def = defense * (1 + defense%)` (code 008b7c90), then `- vitality / 5`.
6. `+ strength / 3`.
7. `+ absolute damage * (1 + attack%) * (1 + skill bonus%)`, minus the target's flat reduction.
8. Clamp at 0, then roll the critical hit.
9. Multiply by the attack's overall rate and up to three conditional rates (byte flags
   0xc3-0xc5; which target kinds they mean is an inference, not confirmed), clamp to at least 1.

PvP multiplies several terms by a table (`[PVP equalization]`, code 00448c10).
Outside PvP that factor is exactly 1.

### Critical hits (code 008b7ab0)
Chance in percent is `3 + attack's critical + attacker's physical or magical critical
- target's critical resistance`, rolled as `chance * 100 > roll(0..9999)`. The multiplier is
a protected variable at 0x10bfe90.

### Random numbers (code 008ae160)
Three steps of `x = x * 0x41C64E6D + 0x3039`, combined as
`(x3 >> 16 & 0x3ff) ^ (((x2 >> 16 & 0x3ff) ^ ((x1 >> 16 & 0x7ff) << 10)) << 10)`.

## Space
- One unit is one pixel. x goes right, y goes towards the camera, z goes up.
- Walkability cells are 16 wide and 12 deep (code 00485950), 14 columns and 30 rows per tile.
- The view is 640x480. Ground and backdrop pictures start at y = -120, so the screen shows
  y from -120 to 360. Checked by drawing `map/lorien/4.map`: trees meet the grass, the dip in
  the ground matches the blocked cells, and both gates fall on the walkable edge.
- A body blocks with its `[width]` centred on its position (code 00438810-00438890), so
  `40 10` reaches 20 to each side and 5 in depth.

## Class constants (set in each class's setup code; Slayer is 00720d40)
Jump frames (take off, start falling, land), frames of `down` used while flying, falling and
on landing, frames at which a basic attack may chain, and how far an attack steps in. They are
copied into `content/remake/class/*.cls`.

## Physics (code 004bad60, 004b9fa0, 004b98f0)

- Gravity: -1500 px/s².
- Launch speed, for jumps and for being lifted or pushed:
  `power * 4000 / (2100 + 0.0121 * (weight - 10000))`.
  Slayer: jump power 430, weight 68000 → 614 px/s, 126 px high.
- Airborne peak height is `v² / (2 * 1500)`.
- Walking speed is `base * move speed / 1000` (code 004b99c0, 004b9d80). Base is 143 px/s
  across and 114 in depth, or 119 and 95 when both axes move at once (diagonal).
- Running: 286 px/s across and 136 in depth, or 238 and 114 diagonally (code 004de370 state 11).
  A jump out of a run keeps those speeds. For running attacks see below.
- `[HP regen speed]` and `[MP regen speed]` are points per minute (data: the texts of item 28251 and others).
- A basic attack steps in at 100 px/s, or 200 with forward held, slowing by 300 px/s²
  (Slayer, Priest). Walk and attack animations and speeds scale with move and attack speed.
- A knocked-down body bounces once at half the push and a quarter of the height
  (code 004bad60 state 4).
- Hit stun in ms: `max(0, 2000 - hit recovery) * 0.25 * attack's stun rate` (code 004ba620).
  Goblin (500) → 375 ms, Slayer (600) → 350 ms.
- Flinch push: starts at 400 px/s and slows evenly to 0 over `min(150 ms, hit stun)`, so
  30 px in the normal case. Push type 1 is 800 px/s and type 2 is 400 px/s, both over
  333 ms times the stun rate.
- Landing sounds by weight: up to 60000 light, up to 100000 middle, above that heavy.

### Object states (first argument of code 004bad60)
0 walk (move animation, walking speed), 1 and 2 stand (waiting animation, no speed; the
difference between the two is not known), 3 flinch, 4 knocked down, 5 dying, 6 jump.
Players add more (code 004de370): 7 jump attack, 8 basic attack, 10 throw or cast, 11 run,
12 running attack, 13 pick up, 14 buff charge.

### Monster AI state names (strings used by the table near 00f5b5cc)
STAND, HOLDPOSITION, BOIDS, SERIAL_THROW, TACKLE_READY, RECEIVE_COMMAND, QUESTION, T_GUARD,
NOTHINK, FOLLOW, MOVE_SPECIFIC_POSITION, ZONEDEFENCE, ROAMING, END. Names only so far.

## Monster scripts

### Thinking (code 0074a500; computer-controlled players: 004c1980)
Each tick, in this order:

1. Every `[destination change term]` ms: pick where to go (00535f60).
2. Without a target: pick one (00535e60).
3. Every `[think term]` ms: pick a target again, then ask the Action tree which attack to use. It is
   tried with `[warlike]` percent chance (00749fc0), and only 2000 ms after the monster appeared.
   Then the Destination tree answers 0 to 13.

`[intelligence] A B ms`: A replaces `[warlike]`. Every `ms` the monster rolls B percent to follow its
plan; if that fails it flees, circles the target or wanders until the next roll (007499a0).

When it is hit, the Event tree answers with an attack (00534130). Any answer skips the flinch.

- **Target score** (00534c90), the order of `TARGETING`: nearest, last attacker, most damage, melee or
  ranged attacker, low or high attack and defense of both kinds, low or high health, near in x, near in
  depth, can be grabbed, super armor, height, states, statuses.
- **Destinations**: 0 chase, 1 keep away, 2 flee (400 px), 3 circle the target, 4 wander, 5 friendly
  character, 6 monster, 7 to 9 circle those or an object, 10 detour, 11 keep range, 12 its master,
  13 friendly object. It has arrived within 6 px on both axes.
- **States** the trees can ask for: 0 stand or move, 1 sit, 2 sit forever, 3 hurt, 4 down, 5 die, 6 jump,
  7 jump attack, 8 attack, 9 held, 10 throw, 11 run, 12 running attack, 13 pick up, 14 own action.
- Old `[attack kind]` rows have 12 numbers: weight, kind, unknown, usually 1, then how far it reaches
  in front, behind, up and down (far and near for each).

### `.act` triggers
- A trigger has a limit, a count, and flags for enabled and fired. The count outlives a restart of the
  action. The fired flag clears when the action starts and when its animation returns to frame 0.
- `FRAME` triggers fire once per pass. All others are tested every tick.
- Clauses run in order and the first failed test ends the trigger. `[WHICH]` replaces the set of those
  looked at, which starts as the monster itself. `[DO BEHAVIOR]` runs if the set is not empty.
- A summoned monster's level is added to the target's, unless the target is a player.
- Teams: 0 characters, 100 monsters, 200 neutral.
- An object without a destroy condition is gone when its animation ends, unless that loops.
- `[throw attack]` rows throw once when `[throw frame]` is reached. Monsters that have this table and no
  script exist (Lorien's Stone Thrower), so frames must be counted for them too.
- Whatever flies covers 29% of its way in depth (table at 00faf2d8).

## Status effects (code 00513280, 005137a0, 00514100; data `etc/activestatustable_ex.etc`)
`[active status] name chance level ms strength...`, with `d = status level - target level`.

- Chance: `chance * (1 + 0.05 * d) + 0.5 * d`. Level 0 means the attacker's level (inferred).
- Duration times `1 + 0.05 * d` for freeze, stun, stone, sleep, confuse, hold, slow, blind and the breaks.
- Slow and haste change move and attack speed in percent. Curse and bless change attack and defense by
  fixed amounts. Blind makes attacks miss. Poison and bleeding spread their damage evenly and show it
  every 500 ms. Burn also spreads to those within 200 px. Stone hurts when it ends. Lightning adds
  damage to hits (spread over the time: inferred).
- Given by level alone (code 008b97f0, as skills do to their own user): slow, poison, curse, lightning, burn, bleeding,
  haste and bless last `[active status duration]` seconds; the others go in a straight line from the first number of
  `[active status power 1]` at level 1 to the second at `[active status max level]`, in seconds (008b9110, 008adcb0).
- Numbers: 0 slow, 1 freeze, 2 poison, 3 stun, 4 curse, 5 blind, 6 lightning, 7 stone, 8 sleep, 9 burn,
  10 weapon break, 11 bleeding, 12 haste, 13 bless, 14 element, 15 confuse, 16 hold, 17 armor break.
- Outlines pulse with a period of 700 ms: magenta for poison, red for burning and bleeding.

- `[weakness]` takes a share of the health that is left, at once, and so never kills. Resistance to a status takes its percent
  off the chance. Whoever is confused walks the wrong way, and at `power 0 = 1` strikes its own side.

## Guns (code 006be940, 006c3fb0, 006cfc30; data `etc/gunnerdefaultguninfo.etc`)
- A string of shots: draw, shoot up to the gun's count, then one shot with the other hand and a reload.
- **Holding forward shoots level. Holding down shoots low.** With neither, the nearer target decides,
  or the one that needs the smaller turn. Small enemies are missed by a level shot.
- Bullets bend up to 4 degrees towards someone within 480 px.
- Bullets start at the muzzle, 70 to 124 px ahead of the feet, so whoever stands closer is not hit.
- Attacking out of a run is a slide, not a shot.
- In the air: the gun's own count of shots, each pushing back and up.
- A hit by a bullet counts as the shooter's, with the shooter's number colour and health box.

## Running attack (code 004de370 state 12)
It starts at running speed and slows evenly to 0 over the first frames of the animation: Fighter 2,
Mage 3, Slayer 4, Priest 6, Gunner 8 (field 0x24c4, set in each class's setup code).

**Mage** (code 006ec208): on frame 3 she goes on only if the kick landed. If it missed she trips:
her own motion 0, 250 px/s forward, slowing by 480 px/s², sound `WZ_DASH_FALL`. Skill 1 (`EnableFinishAttack`)
counts as landed always, and gives her second attack a longer step (400 -1000, 500 -1000).

## Hits and deaths

### Damage numbers (code 00498980, 00498620, 008c1a30)
Pictures from `common/etc/combo.img`, first digit at 143 for my hits, 54 for damage to me, 44 for others,
64 for healing, 74 for mana. Over 500 ms: twice the size shrinking to normal in 100 ms, held for
200, then rising 38 px and fading. Critical hits add `criticalhit.ani`.

### Sparks (code 00494820, 004ecb00), under `common/hiteffect/animation`
- Cuts `slash{large,small}{3 down, 2 level, 1 up}`, blows `knock{large,small}`. One even roll picks the size,
  for the blood as well. Mirrored when the attacker faces left.
- Hitting someone during their own attack is a counter: the spark is 1.5 times as big and `counter+` shows.
- Elements and magic have their own pictures in `elementalhiteffect`. A plain hit has none.

### Monsters' deaths (code 0081d2a0)
`[die effect] a b c`: a 0 shows it, b is the picture of the pieces, c switches off 1 pieces, 2 blood,
4 smoke, 8 the flash. Weight from 30000 to 170000 scales the pieces from 0.5 to 1, their number from 10
to 30 and the area. This build has the pictures for adults (`m0001` to `m0029`), so those are used.

Killing the boss ends the dungeon and kills what is left in the room.

### Voices and sounds
- A monster talks 5000 ms after it appears, shouts when it first notices someone, and has sounds for being
  hurt, dying and starting an attack.
- `JUMP_START` on take-off, `JUMP_END` on landing, `DOWN_LIGHT`, `_MIDDLE` or `_HEAVY` after being thrown.
- Footsteps loop: floor in towns, soil in dungeons, stone or snow by a map type number not yet identified.

### The enemy's health box (code 009b01f0, 009a5200, 009af8a0, 009afbe0, 009ad920)
- `interface/base.img`: frame 92 for ordinary enemies, 106 for champions, 135 for bosses.
- 160 px stand for the health of an ordinary monster of the dungeon's level. Above 475 px it goes on in
  layers, with a count beside it.
- What was just lost flashes white for 500 ms and then runs out.
- It stays until the enemy dies or one leaves.

## Camera (code 00484a30, 00486aa0, 004869d0)
It moves only when the player leaves a window from 270 to 370 px across and from 160 to 240 px in depth.
It stops at the map's sides and at 120 px for each extra row of tiles. Lower rows of the ground can lie
behind the bar at the bottom, as in the original. Where it stands on coming in is a guess: at the bottom of tall rooms,
since the backdrops of those begin 105 to 125 px down and nothing is above them.

## Score and rank (code 0051c2d0, 0051bca0, 0051b920, 0053d880)
Every way through a dungeon is scored for the whole party together. `points = sum / monsters * most * rate`, never
more than `most`; `monsters` is every monster that has turned up so far, summoned ones included.

| Counted | Part of | most | rate | When |
| --- | --- | --- | --- | --- |
| Combo | Style | 30 | 0.3 | hits in a row, each within 1500 ms of the last; added at the end if 5 or more |
| Aerial | Style | 30 | 0.5 | the same for hits on someone already thrown and off the ground; 1 is enough |
| Double | Style | 10 | 0.5 | nothing in this version ever gives it |
| Overkill | Technique | 30 | 1.5 | the last blow goes 30 % of the full health or more below 0 (004af140) |
| Counter | Technique | 20 | 1.0 | the target is attacking (004e9160) |
| Back attack | Technique | 20 | 1.0 | the target looks away (004e90f0) |

Each blow taken costs `30 / monsters`, a third of that with fewer than 11 monsters. Total = style + technique - hits.
Ranks: SSS from 105, SS 95, S 85, A 70, B 55, C 45, D 40, E 35, else F.

On screen while fighting (pictures `common/etc/combo.img`): running score 0053aa40, "HitCombo!" 0053c590 (blue to 10
hits, yellow to 20, then red; gone 3000 ms after the last), "Aerial" 1 s after the first such hit, "Style+",
"Technique+" and "Hits-" 00538e20, 00538f90, 00539100 (1500 ms), words over the head 00539290 (in over 200 ms, 500 ms
still, out over 200 ms) with the announcer's voice 500 ms later (0053d220).

## After a dungeon (code 009f4690 to 009fb620)
1. Score screen (009f4fc0): comes in over 800 ms, then total 800, style 800, technique 800, hits 1200, seal of the rank
   (from B up it shrinks onto its place, below that it fades in), then each kind of extra experience for 1000 ms, a
   flash, 2000 ms later it fades. Places are those in `data/ui/newresult.sd`. Order of the extras: rank, party, guild
   member, avatar, creature, event, PC room, channel (names 00fdf708).
2. Rewards (009fb620): 800 ms, everything picked up goes into the chest at 125 ms each and adds a sack of gold beside
   it, the chest turns to light for 1800 ms, cards are dealt in 1700 ms.
3. Always two rows of 4 cards (00428853): free above, gold below. 4000 ms to choose one of each, then 5000 ms to look.
   Whoever did not choose is given a free one. Rules in `etc/itemdropinfo_clearreward.etc`: chance of an item 90 % up
   to level 15 and 80 % above it for free cards, 90 % for gold ones, plus 3, 6 or 10 % for difficulty; rarity below
   8000, 9649, 9999, 10000; item levels around the dungeon's from `[item drop ref table]`; prices by dungeon level.
   An empty gold card should give gold card coupons (item 7279), which the US list of items leaves out, so it is empty.
4. Object 48026, a camp fire, appears 80 px ahead of the host, at least 200 px from the map's sides, and NPCs 1000 to
   1999, kept 1000 px up in the sky until now (0050e140), come down 100 px beside it. A menu at the top right
   (009f81e0): same dungeon again, another dungeon, back to town.

The share of experience for the rank comes from `etc/serverparameter.etc`: 5, 10, 15, 20 and 30 % for B to SSS.

## Skills
Each class has one function that starts every skill state: which animation, which attack, what
speeds, which sounds and effects. Slayer's is code 007307b0 (about 35 states). Recurring calls:

| Call | Meaning |
| --- | --- |
| slot 0x67c(n), 0x64c(n) | skill object n, and its learned level |
| FUN_0054ff60(i) | entry i of the skill's `[static data]` |
| FUN_00550080(i, level) | column i of its `[level info]` |
| slot 0x488(axis, speed, speed diagonally, by input, slowdown, auto) | movement |
| slot 0x494(a, b, ...) | speed source for movement and animation: 0 fixed, 1 move, 2 attack, 3-4 cast |
| slot 0x38c(i) | `[etc motion]` i |
| FUN_005270f0(i) then slot 0x198 | use `[etc attack info]` i |

Ported skills are programs in `content/remake/skill`, see [SKILLS.md](SKILLS.md). More that was found:
- Weapon masteries give the attack and hit rate of their columns. Their extra effects also need Weapon Wielder's Zenith.
- An armour mastery counts each piece by its share: coat 0.3, trousers 0.25, shoulders 0.2, shoes 0.15, belt 0.1.
  A class's own mastery replaces the common one. Heavy and plate armour slow whoever never learned to wear them.
- Chances of statuses are mostly in parts of a thousand, levels of masteries in whole ones.
- Backstep is a jump of power 200 with 286 px a second backwards.
- Guard takes place before the blow is worked out, so a guarded blow never makes one reel.
- Overstrain (Fighter skill 33, code 00693960, the Fighter's own "use skill"): after a skill of `[skill class]` 1 (Nen)
  begins, `random % 1000 < [static data] 0` stuns her at level `[static data] 1`, which is 1 s, and ends the skill.
  The runtime skill keeps its class at 0x70; the Mage's element masteries test the same field for 0.
- Equipment with `[required skill] N` (boxing gloves: 34) can only be worn once skill N is learned.

## Powers of equipment (`[if]`, `[then]`, `[skill levelup]`, set files)
Nearly all equipment says what it does in data, about 60 tags. `crates/dfo-data/src/powers.rs` reads them, and
`crates/dfo-sim/src/gear.rs` carries them out: when they answer (striking, being hit, killing, using a skill, rising
again), to whom, how likely, how often, and what they give (status, damage, healing, strength for a while).

## Experience and drops (data `etc/serverparameter.etc` and `etc/itemdropinfo_*.etc`, the publisher's server settings)
- Party size XP: 1.0, 1.5, 2.0, 2.5. Difficulty XP: 1.0, 1.4, 1.8, 2.2.
- Clear rank XP bonus B to SSS: 0.05, 0.1, 0.15, 0.2, 0.3.
- `serverparameter.etc` also has older drop tables (one roll for any item). The newer `itemdropinfo` files replace them.
- `itemdropinfo_monseter.etc [drop prob]` (the name has this mistake): first and last level, then out of
  10000 the chances for gold, a consumable, equipment, a recipe and a creature's artifact. Each is rolled
  by itself, so one kill can leave several. Levels 1 to 15: 1150, 60, 190, 15, 30.
- `[basis of rarity dicision]`: for each of the four kinds of item the upper ends of common, uncommon, rare, unique.
- `[monster type drop bonusrate]`: times 1, 2, 3, 4 for normal, champion, super champion, boss.
  `[dungeon difficulty drop bonusrate]`: times 1, 1.2, 1.4, 1.6 for items, always 1 for gold.
- `[item drop ref table]`: how far below and above the monster's level the item's level may be.
- `itemdropinfo_common.etc [gold drop ref table]`: gold for each level, and by how many percent it varies.
- `itemdropinfo_object.etc`: the same tables for crates and other things that break.
- A monster's own `[item]` (item, chance out of 10000), `[common champion drop item]` for champions, and
  `[independent drop]` (item, a chance for each difficulty, four counts, two unknown numbers) come on top.
- Within a kind and rarity, `[creation rate]` is an item's weight.
- `worlddrop.etc`: what any monster of a level may leave besides, a row for each level: a number that is always 0, items
  with their chances, and -1. What the chances are parts of is not said; we take 100,000.

## Items (code 00871500, 00940ab0; data `stackable/`, `equipment/`, `itemshop/`)
### Prices
- `[value]` is `[price]` unless given, `[repair price]` is `[value]` unless given. Without a price it is not for sale.
- `equipment/pricetable.tbl` begins with the shops' rates in parts of a thousand: 200 in town, 150 in a dungeon.
  Worn equipment sells for as much less as it has lost durability.
- Repair: `int((grade + 5) * repair price / 10) * 0.1 / durability * lost`, times `etc/upgrade.etc
  [repair cost rate by upgrade level]` (all 1.00).
- `etc/goldlimitbylevel.etc`: the most gold one can carry at each level.
- Carrying limit in grams: the class's `[inventory limit]` (40000 + 300 a level) and that of what is worn.

### Wear (data `etc/etcparameter.etc [durability decrease rate]`)
A blow takes one point of durability with 8 chances in 1000 from the weapon (7 for guns) and 20 in 1000
from one piece of armour of whoever is hit. Skills: 0.6 times. At 0 the piece does nothing until repaired.

### Using things
- `[my status]` is chance, time, level, strengths. Attacks write it chance, level, time.
- `[stackable type] `[throw]` N`: N picks the thrower's motion, `[int data]` begins with the object, `[string data]` is its path.
- Things with the same `[cooltime group]` cool down together.
- The card of an item, its words and colours: code 00940ab0, texts 0x3da to 0x44f and 0x1555 to 0x1567. A weapon's
  speed is in words: from 100 up very fast, from 30 fast, to -29 average, to -99 slow.

### The bag (window at 372,12)
Places: 3 to 8 are the keys 1 to 6, then 32 each for equipment, use, material and quest from 9, 41, 73 and 105.
Avatars have 105 places, creatures 238, storage up to 120. Cells are 30 px apart, 8 in a row, from (0, 166);
the tabs stand at y 140. Worn: title (207,78), weapon (175,78), shoulder (5,46), coat (37,46), trousers (69,46),
shoes (5,78), belt (37,78), bracelet (143,46), necklace (175,46), ring (207,46).

### Shops (code 008fc990)
Seven places in a row, -1 leaves a gap. Who keeps a shop stands in the person's `[role] `[item shop]` N`; the shop's
own `[npc]` is wrong for shops 15, 21 and 28. Only weapon shops repair. Delilah (shop 1000) comes after a boss.

### Reinforcing (code 008487a0, 0045d860, 008fdc40, 0094ecb0; data `etc/upgrade.etc`)
- `[table]`, ten numbers for each level: weapons; armour, flat and percent; jewels, flat and percent;
  failures out of 100,000; what failing does (1 nothing, 2 falls, 3 breaks); levels lost; the material
  (3171, Ryan Cokes) and how many. Going from +n to +n+1 uses row n; a +n piece is worth row n-1.
- It never fails up to +4, then 20% of the time for +5 rising to 50% for +10. From +11 on it breaks.
- Worth: `(grade / [level] + 1) * number of the row * [stat weights by rarity]`. Weapons: times the
  class's `[upgrade weapon attack power rate]` by kind of weapon, and only for the kinds of attack the
  weapon has. Armour adds physical defense, jewels magical; both also take off a percentage of damage.
- Gold: `int(int([cost][grade] * [type][kind]) * [cost weights by rarity])`. Titles cannot be reinforced.
- Everyone hears of attempts from `[notice]`, +12, on.
- Kiri does it (`[upgrade item]`). The machine takes 5.9 s: lights that blink twice as fast each second
  for four, 0.1 s of rising flash, 0.3 s of white, 1.5 s of fading.

### Dismantling (code 008fda00, 008feed0; data `etc/disjoint.etc`)
Loton and Melvin do it (`[disjoint item]`); it takes 2 s. Titles 26070 to 26074 cannot be taken apart.
A piece that breaks while being reinforced leaves the same things behind.

### The safe (code 00991f00, 00ca6e60; `interface/storage2.img`)
8, 24, 40, 56, 72, 88, 104 or 120 places. The first holds 8 kg, the others any weight. The chest
(`[item storage]`) stands in every town's gate room and looks like the safe one has. No quest items.

## Quests (code 00541780, 00542120, 00496890, 00905d00; data `quest/`)
- 1,407 quests, of which 1,016 can still be had; `[exposed by npc] 0` marks withdrawn ones and
  `[event]` those of events. Ten at once. Daily ones once a day.
- `[pre required quest]`: every number in a block, and any one of several blocks.
  `[collision quest]`: hidden while one of these is under way.
- Gold = `[gold reward table][quest level]` x letter % (S300 A250 B200 C150 M10 Z750 Y625 X500 W375
  O25, else 100) x level % (7 to 11 levels above the quest: green, 12 or more: grey) x
  `[gold multiple]` %, rounded down at each step. It only comes if item 0 is among the rewards, and
  the number beside that is ignored. Experience is the same from its own table, without the multiple.
- `[condition under clear]`: dungeon, lowest difficulty, then by `[sub type]`: 0 seconds at most,
  1 blows taken at most, 2 technique, 3 style, 4 no token used, 5 party (1 is alone), 6 just clear
  it, 7 score.
- `[monster reward item]`: monster, dungeon, difficulty (exactly), item, count, percent, most held.
  `[enemy reward item]` has a kind after the first number: 1 monster, 2 computer player, 3 object.
  `[clear reward item]` comes with the end of the dungeon, straight into the bag (message 35).
- `[appear map]`: a room that shows up in the dungeon while on the quest.
- World maps name a quest behind some dungeons: they show once it has been accepted.
- Names by how far one is above the quest: under 3 levels red, under 7 yellow, under 12 green, then
  grey. Signs over heads in `common/etc/npcquest.img`: a light that comes and goes, then the sign.
  The order in which they count: done, event, sub-class, awakening, creature, daily, epic, ordinary.
  Epic and ordinary have a second sign for quests one has not been told of yet. An offer more than
  ten levels below hides all but daily and epic ones.
- Someone for whom a quest is done says so as soon as they are spoken to.
- People's `[dialog]`: levels, classes, only for the tired, how these combine, the text, and quests
  that must be done. `<npc::2>` in a text says who speaks.

## Dungeon layout letters (data, checked over all dungeons)
`[greed]` letters are door masks from `A` = none to `P` = all:
1 right, 2 up, 4 left, 8 down. 1,952 doors checked; all connect except in the tutorial.

A maze lists several start and boss rooms and each run uses one of each. Data: Lorien has `bn` maps,
ordinary rooms with the shape of a boss room, for the places not chosen.

Minimap pictures (data `[minimap image]`): eight per door mask at `(mask - 1) * 8`, four dark then
four lit; 120 is an unknown room. Gate picture names end in `%d%d`, the tens and ones of the number
beside them in `[int data]`.

## Drawing
- `[IMAGE RATE]` scales the picture about the animation's origin, its place (`[IMAGE POS]`) included, and a negative
  one mirrors it there. Checked on the 61 standing pictures of monsters drawn at another size (`re/image_rate.py`):
  so their lowest edge is 8 px below the ground (median), as for all others (9 px); scaled about the picture's own
  corner it would be 40 px.
- Worn things have orders: hair back 400, weapon back 650, shoes 1200/1400, trousers 1300/1500,
  coat 500/900/1800, hair 2000, weapon front 2600 (data). The bare body goes at 1000: a guess from
  the gap between "back" and "front" parts, checked only by eye.

## Things on a map (data: `[passive object]` and `[special passive object]` of `.map`, `passiveobject/`)
- What can be struck wears down in stages, each with its own picture, health or number of blows, and stays in the
  way until its file says that the ruin no longer is.
- `[special passive object]` says what is inside: tries at the dungeon's own lists, monsters, traps, or a fairy.

## Avatars, creatures and the cash shop (data `equipment/`, `creature/*.cre`, `etc/newcashshop.etc`)
- A picture's name with a `%04d` hole takes both numbers of `[variation]`: a hundred times the first, plus the second.
  Skin `0 2` is `sm_body0002.img`.
- `[animation job]` says for which class the layers after it are. All 691 guns have layers for both gunners; the male
  one's pictures of pistols are empty while he sprints.
- An egg's `[output index]` is the creature that hatches from it; `[creature species]` is that creature's `.cre`.
- `newcashshop.etc` lists what is sold, in order: 5,482 avatars, the eggs, and items. A row has the shop's number first
  and the item's second.

## Map select (`interface/selectdungeon.img`, `worldmap/`)
A sign is a file: 0 chosen, 1 its glow, 2 not chosen, 3 pointed at, 4 locked, 5 to 7 the title in the colour of a
higher difficulty. The arrows 10 to 15 go in the plate at its lower edge, at (61, 65) and (84, 65) from its corner:
measured on all 56 signs.

## Creatures (data `creature/`, `etc/creature*.etc`)
Growth, hunger, food, cries and what each creature's skills do come from its files; the scripts of the skills
(`content/remake/creature/`, `content/remake/passiveobject/creature/`) follow the animations and numbers there. The
distances and speeds they fly at, and how often they strike, are ours.

## Players of the computer (data `aicharacter/`; code 004c1980)
An `.aic` names class, level, gear, skills, how strong and how warlike it is; its `.ai` trees choose a `.key` file, and
that is a list of keys to press, so these fighters play by the same rules as players. The original's own notes in some
of those files explain the format. `number of in attack area()` counts as true even for 0: Tispone's tree asks for
`last result == 0` under it. Gear that is missing in the American list is taken from the list of all countries.
`[custom skill level]` sets levels of single skills. `[party member]` names fixed companions, as `apc function
history.rtf` in `aicharacter/doc/` explains; that folder has the notes of the people who made them.

## Typed commands (data `[command]` of `.skl`)
A skill can be done by its arrows and the skill key (Z). What is typed is compared with each `[command]` from its end.

## The Tower of Illusion (data `dungeon/`, `etc/deathtower.etc`)
Floors are the `[death tower map indexes]`. `[tower pc equalization]` and its sisters give everyone's level, damage,
defence, health and stats by level, so that all climb as equals; `[tower defense bonus]` weakens blows in the air and at
low health. Prizes, their weights by floor and the cards at the end are those of `etc/deathtower.etc`.

## Duels (data `etc/pvp_ref.etc`, `etc/pvpmapbasicdata.etc`, `etc/etcparameter.etc`)
Arenas 50036 to 50040, who begins where (`[pvp start area]`: everywhere, red, blue), 180 seconds, the points of all 30
ranks, and `[PVP equalization]`, which works like that of the tower. What one summons has 0.3 of the health
(`[PVP slave hp equalization]`), and poison, burns, bleeding and stone are half as strong between players. Skills of the
kinds in `[PVP high skill initial cool time rate]` begin with 0.7 of their cooldown. The countdown is
`common/etc/animation/pvpstartcount.ani`.

## Guilds (data `etc/guild.etc`, `skill/*/statusup.skl`, `experienceup.skl`; pictures `interface/guild/`)
Founding costs 300,000 Gold, at Bucken (`[role] [guild]`). `[guild levelup cost]` has experience and gold for ten
levels; `[guild exp prob] 5` and `[guild exp weight]` say how members earn it; a letter to everyone costs 50,000. Stat
Boost and Experience Boost cost one GSP and 100,000 Gold a level, at guild levels 2, 4, 6... and 1, 3, 5..., up to 5
each, and "apply to all ranks except Recruits".

## Weight, glow and other rules of combat
- What one wears makes one slower by its weight (`[equipment weight constant]` in `etc/etcparameter.etc`).
- A summoner's intelligence makes what is summoned stronger (`[summoned monster status up rate]`). Whoever is confused enough turns on its own side.
- `[upgrade effect]` of `etc/upgrade.etc`: colours, size and rhythm of the light around reinforced weapons.

## Emoticons (data `etc/emoticontypetags.etc`, `common/emoticon/`)
Writing `/hi`, `/lol`, `/sob` and so on shows a face in a balloon.

## Hell Mode (data `[hell dungeon]` of `dungeon/`, `etc/itemdropinfo_monster_hell.etc`, `quest/`, `monster/cosmofiend/`)
Which dungeons have a sealed room, which room it is, the gate, its keepers, the fiend behind it, the number of Tokens,
the three quests that open it, the stones it costs and what fiends leave behind are the original's. The fiends' own
attacks are in `content/remake/monster/cosmofiend`, after their animations and numbers. Dark Steel (1053) has no
pictures in this version and does not come.

## Beginners (data `etc/tutorialinfo.etc`, `tutorialbook.etc`, `tutorialtip.etc`, `tutorialdungeontip.etc`)
Steps, words and pictures of the tutorial, the book of advice, the tips while loading and in dungeons. When each step
begins was in the original's program.

## Awakening pictures (data `etc/ultimateskillcutscene.etc`)
Rows say where a picture goes and how many pixels it covers in a tenth of a second; where it already is, that number is
how long it stays.

## Names and chat (data `etc/slangname.etc`, `etc/slanglist.etc`)
Words nobody may be called, and words that the chat blots out; `*` in them is anything.

## Monsters' gear and coded attacks (data `monster/`, `passiveobject/`)
- Most monsters name their gear in `[equipment]`. The original's code dressed the others: `content/remake/monster/gear.etc`.
- Many older monsters have attacks that only code began. Animations, attack boxes, `[etc motion]`, `[int data]` and the
  objects they throw are the original's; `content/remake/monster` and `content/remake/passiveobject` say what happens.
- What a thing's maker threw does not strike the maker, unless its attack says `[attack myself]`.
- Stackables of type `[set]` (goblin mines, seeds) are laid at the feet.
- `[attack kind]`: a weight, two more chances (without a target in reach, with a trap ahead), whether the attack is used by
  itself at all (0: only code begins it), then reach to the front, back, far and near side, each with a hole in the middle.
- `[lie frames]` can name a frame that the motion lacks; then the last one is shown.
- An attack without a blow of its own (the Invader's leap) touches without harm.
- Comments in `passiveobject.usa.lst` and in the `.mob` files often say whose a thing is and what a number means, such as the
  daggers of water and darkness of the Ministers of the Dawn and of Shadows (30041, 30042).
- The GBL's priests and bishops (261, 262, 265, 266) pray in a circle of light: `[int data]` names the spirit that comes, a
  Stalker or a Wisp. Zealots carry the pictures of a fury that only bishops can bring (`CastBerserk.ani`).

## Pictures that are turned (`[IMAGE ROTATE]`)
In radians, against the clock, about the animation's origin, and before the picture is scaled. Found by comparing turned
pictures with their damage boxes (`re/image_rotate.py`) and by beams, whose pieces fit together no other way.

## What a dungeon is made of (data `dungeon/`, `map/`)
- `[maze info]` can come several times. `[quest connection]` (quest, 0, least difficulty) makes one of them that quest's own:
  whoever is on it goes there, everyone else into those without one.
- `[map specification]` and `[boss map specification]` list the maps one of which stands at a place. Elsewhere any map of the
  dungeon does whose doors fit.
- `[boss room entrance condition]`: which monsters have to fall before the way to the boss opens, how many there are and how
  many of them must. `[monster condition]` of a map says where they can stand. The client's picture of a barred door shows it.
- `[clear condition]` with `destroy`: so many things have to be broken instead of beating a boss.
- `[required item]` takes a ticket at the entrance; `[coin limit]` is how many Tokens a party may use.
- Behemoth's sky: objects of the layers behind with two numbers in `[int data]`, the distance at which they repeat and how
  far they move up and down.
- `[far sight scroll]` and its sisters as before; drifting fog comes in from the right as well as from the left.

## Traps and other things of the map (data `passiveobject/mapobject/`)
`content/remake/passiveobject/mapobject` has what the original's code did. The numbers in `[int data]` are mostly explained in
the files themselves. `etc/difficultpenalty.etc` makes traps faster at higher difficulties.

## Quests (data `quest/`)
- `[target character]`: classes, each with its sub-class or -1. `[pre required quest]`, `[collision quest]`, `[level]`.
- `[dialog]` numbers: 0, whether it is said at the end, the room and difficulty for coming in, 0, 0, the room for the end; found by
  comparing them with what the quests ask for. `<npc::2>`, `<apc::410>` or `<monster::3000>` before a line says who speaks,
  person 0 is the player.
- `[appear map]`: a room that turns up only for those on the quest, with a chance in percent.
- `[clear map]`: a room to be won and who has to come through it alive. Whoever comes along follows the party from room to room.
- `[delete npc index]`: this person is not in town while the quest lasts. `[substitutive names]` are what its parts are called.
- Letters come with the end of a quest or on reaching a level. Victory Points for a quest are item 2.
- `dfo-tester quests` looks at every quest: of 1407, 1016 are not withdrawn, 914 of those are for places that are in this
  version, and 825 are within reach. None of those asks for something that does not exist; that is checked from the files, not played.

## Guesses in use
These work but did not come from the original. Replace them when the real rule is found.

| Where | What we do |
| --- | --- |
| Critical hit | 1.5 times the damage |
| Clear experience | That of ten monsters; the rank's share counts all experience from the dungeon |
| Gold under free cards | That of five monsters, times the original's rates for party and difficulty |
| Score screen | Comes 3 s after the boss falls |
| Controls | A press counts for 250 ms if it comes too early; free steering in the air |
| Falling | Bounces only above 100 px/s; lying targets are launched at full lift; time to get up |
| Death | At once at 0 health; revival costs a token and gives full health |
| Tokens | Everyone has at least 5 at the start of each day |
| Monsters | Arrival circles and how they walk around walls |
| Skills | Mana and cooldown change evenly between level 1 and the last level |
| Upward Slash | Uses the third sword swing: the only one whose boxes rise |
| Experience | `needed / (25 + 5 * level)` per kill, times 1, 2, 2, 5 by rank; clearing gives ten kills |
| Loot | Potions and the like have no `[creation rate]`: those with a price weigh 1000. A recipe's level is its grade |
| Throwing by hand | Things leave the hand 20 px ahead and 60 px up, as with goblins |
| Limits | 30 skill points a level, level 70, 12 characters |
| Quest items | What monsters have for a quest falls like other loot, but only its owner sees it |
| Dungeons | One whose quest has been withdrawn is shown to everyone |
| Doors, pickup | How close one must stand; the attack key picks things up |
| Reinforcing | Common and uncommon things break from +8 on (`[destroy level by rarity]`) |
| Dismantling | Clear cubes: what a shop would pay / 150, times the rarity's number in `[cube creation const]`, at least one. Out of 1000, `grade / [additional result const]` chances of something more |
| Larger safes | Cost 20,000 to 500,000 Gold, a hundred times what they cost in the original's cash shop |
| Champions | No stronger than ordinary monsters |
| Attack speed | `[attack speed]` / 1000 times the animation (Slayer 850 bare-handed), by analogy with walking; not read from the code |
| Skill tree | V23 has no places for skills: ours are by level |
| Things on a map | How much health a fairy gives, how long and strongly the others help; gatekeepers step aside once everyone is beaten; no damage numbers; what was in something that still stands lies before it; the numbers of trap and monster rows are read as "3 in 10" |
| Creatures | How closely they follow; an egg hatches when it is put on |
| Cash shop | All prices, consumables in tens, and the last eggs, which the original only had in packages. Remy's Touch and Mana-Aid do what their descriptions say |
| Mouse pointer | How fast its pictures change |
| Levels | Each brings level x 1000 Gold |
| Weakness | 180 s after a defeat, at 70 % strength |
| Difficulty | Expert opens with any rank, Master takes a B, King an S+ |
| Pieces' quality | Where the bands between the qualities lie |
| Sealing, letters | 10 % of the candles come back; a letter costs 100 Gold, 500 more with something in it |
| Cash shop | NX = the original's cash / 20, rounded up to fives. A contract's safe and bag are 50 % larger; two more tokens a day |
| Creatures | One new skill a room, names up to 12 and cries up to 40 letters, one point of food back in 360 s while put away; where Grandma Oran stands; the keys V and B |
| Players of the computer | 400 ms for a command or a double tap, 3 s of patience for a step that waits, one line in 3 s and an idle one in 8 s; their skills of level 0 are as good as their level allows; gunners miss whoever stands nearer than 114 px |
| Tower | Invitations drop from 1 % of monsters elsewhere; a prize is given as soon as it is won; a box of experience is ten kills; nobody earns more than their own level allows; which column of the table changes which part of a blow |
| Duels | A victory brings a fifth of the points between two ranks, a defeat takes a quarter of that; 10 and 3 Victory Points; result shown for 6 s; whoever has the larger share of health wins when time is up; no items and no revival; two parties fight if their leaders do |
| Guilds | Ranks (there are six medals) and their rights; 20 members and 10 more a level; one GSP a level; experience starts over with each level; a monster counts with 5 %, for weight / 100 points; marks can be changed for nothing |
| Weapons' glow | An outline to four sides, with its brightness as alpha, since the table's alpha is 0 throughout |
| Emoticons | Which picture belongs to which word; shown for 3 s |
| Hell Mode | The room is always sealed once the stone is paid, whatever the rates 10, 5 and 1 beside it mean; the leader pays for all; keepers cannot be hurt before the gate breaks; every fiend leaves a Cosmo Eye and counts as a named monster; when each attacks, how wide auras reach, how one struggles out of a bubble, 30 s for the bugs |
| Awakening pictures | The side they come from |
| Beginners | When each lesson and each piece of advice begins |
| Names and chat | The shortest forbidden words count only as whole names; a word in the chat is blotted out whole |
| Monsters' gear | Who wears which of the pieces that no file names, by number of frames and by eye (`re/gear_match.py`): surest where only one fits; least sure for the goblins with flags, the Goblin Chief, the Artifact Digger's staff and the Heart. Missing: the Drake's glow, the upper layer of the sorceresses' ice |
| Monsters' leaps | How far, how high and for how long; at which frame they leave the ground |
| Bites | Every 340 or 480 ms; keys shake them off |
| Werewolves | When Sirogaru calls lightning and uses his last attacks; the order of Ciel's elements |
| Spiders, starfish | Which attack rolls or spins |
| Callers | When puppeteers, priests and sorceresses call, and how many at once: 3 spirits, 1 golem |
| Things thrown | Fuses, oil that catches fire after 500 ms, fire on the ground every 500 ms, poison clouds for 3 s, the speed of bubbles, the paths of boomerangs and bouncing balls, how closely arrows follow |
| Zeppelin, Rebirth sisters | How often it fires; they hold somebody for 2.5 s |
| The GBL's clergy | When they pray and for which, one spirit at a time, the barrier (half of every blow for 5 s) and the fury (+30 % for 10 s); that the first of a cleric's two attacks and the second throw the same dagger; how often the Minister of Light's thunderbolt comes; that a zealot nearly beaten takes his own life, one in four times |
| Other monsters by program | Everything their files leave open is said at the top of each program in `content/remake/monster`: when an attack begins that only code began, how far leaps and charges go, how many are called |
| Whoever walks against a thing | Stops flush against it, not a step before: between some trees there is room for a line and no more |
| Monsters' ways | They walk around things that stand in the way, not only around walls; those with scripts are as warlike as others by default; the attack delay begins after an attack; those without a picture for walking stay where they are |
| Traps | How often they work where no number says so; spikes prick as one steps on them; mud takes 40 % of one's speed; gases last 3 s, confusing gas works once; the eye of the observer curses; spiders' nests give spiders (420); rolling stones break at walls; where snow falls; that the zealots' bell does nothing to them |
| Doors | How near one must stand (`DOOR_REACH`). In 21 rooms the floor ends too far before a door for that, so it works a few pixels further inside (`crates/dfo-sim/src/doors.rs`) |
| Rooms | A quest's own layout from its difficulty on; one guard a room, at random; what is said before a barred door; breaking what has to be broken finishes the dungeon at once |
| Tickets, Tokens | Every member needs a ticket; 3 Tokens a party where they are limited |
| Whoever comes along | Follows the party into the next room. Level 20 as the file says, however strong the dungeon |
| Quests' words | Each once in a run for every player; the fight goes on meanwhile; a letter's title stands as its sender; letters come only on newly reaching the level; whoever has no portrait shows that of their class |
| World drops | Their chances are parts of 100,000 |
| Bombs in the hand | A throwing picture that goes round and round is shown once |
| The Behemoth's sky | It goes up and down once in 120 s |
| Duel rooms | 5 s of counting down, the result for 6 s, 3 s until the next pair, 4 s down in a deathmatch and 2 s spared after it, 10 points to win or 5 for each member of a team; sparring partners are of Expert strength, and no points are to be had from them |
| Tournaments | The first round after 5 s, the next ones after 12 s, a place kept for 120 s, 30, 15 and 5 Victory Points |
| Guild wars | The winner gains a twentieth of the experience of its level |
| Enchanting | What fails costs the scroll and the materials, never the gear. What monsters leave for it is switched off in the original's own files and taken from there (`content/remake/enchanter.etc`) |
| Whoever is beaten | Falls in 160 ms and lies there; 10 s to use a Token |
| Skills | How each one goes, wherever its numbers, motions, pictures and sounds leave it open: said at the top of each program. The rows below name what matters most |
| Skills' sounds | Which voice and which sound belongs to which skill, by their names |
| Weapons | The wait after changing one counts only away from town. The trail of a weapon is a picture every 33 ms at 35 % |
| Looks of advanced classes | Shown on everyone who has advanced; where a Slayer's ghost, an Asura's marks and an Exorcist's spirit stand; copies of a shadow come 150 and 300 ms late |
| Gunners | Muzzles, measured on the pictures; whoever stands beside a launcher's barrel is struck; robots explode when destroyed; the angles of Tempester, Sparrow and the G robots, and that G-2 and G-3 need no G-1; Neil's sight begins at the nearest enemy; Satellite Beam 200 px ahead; Gaebolg's fist; healing robots reach 200 px, Cartridge Supply 2000 |
| Battle Mage | Chasers' places and flight (800 px a second for 650 ms), that larger ones strike as much harder; Chaser Press needs one; how Teana begins and ends and her blows' order; the zigzag of Weapon Uppercut; key presses that speed up Punto Wave |
| Witch | Powders' extra harm goes straight to health, the last powder counts; one dash in the air per jump; which outcome of a brew shows where; how high Gravitas lifts by weight; when the Mega Drill drops, turns and ends; what the Fluore Collider and the Furnace withstand is not used |
| Summoner | Each level of a skill adds its rate to what it calls, beside the caller's intelligence; Sandor's guard for 3 s; Louise's farewell; Echeverria's beam at random; Kasijas' rain of swords on arrival; who is hers when she calls "come" |
| Fighter | Where clouds, stones and spikes rise; that Kihop Low Kick's shout itself does 1 damage; Rising Windmill's 500 ms count only during the slide |
| Priest | A Light Dragon turns one of ten headings every 100 ms; two White Tigers or more throw a ball round, eldest first; amulets close in during the last 700 ms; how far a planted weapon reaches (90 px); which skills need the weapon in hand |
| Slayer | Where the sword of blood, its drops and the 24 swords stand and how fast they fly; Ghost Step once a run; how dark a Wave Eye makes a room; ghosts reach Blache's swamp in 700 ms |
| Robots and spirits among monsters | The alarm robot sees 300 px ahead and calls an Ez-8's blast 3 s later; whom else it calls is not known and left out. A Fighting Spirit breaks when its time is up |

## Not yet recovered
- The client's code itself: this copy of the project has no decompiled client (`re/out` is empty and `DFO.exe` is
  packed), so code addresses above could not be looked up again for what was added since 2026-12-22. That is why
  behaviour that only code held, of skills as of monsters, is rebuilt from motions, pictures, numbers and descriptions.
- The value of a critical hit's multiplier (its writer was not found).
- Of the monsters that stand in rooms, a few deal no blow to somebody who stands still before them (`examples/idlers.rs`): the
  Frozenheart (1034), the Undead GBL Zealot (1038) and the Female GBL Zealot (61114) have none in their files, and the others
  work through what they call or throw. The GBL's leader (1043) stands in no dungeon one can reach.
- Numbers whose meaning is open, so nothing uses them: Hell Mode's `[seal door appear rate]` and `[hit count]`, `[attack constant]`
  of creatures, `[PVP skill damage equalization rate]`, `[pvp stuck bonus by damage motion time]`, the first row of
  `[pvp serial lose prevetion]`, `[weakness] 3.0 30.0` of `etcparameter.etc`.
- Quests on one's own of one kind (`[sub type] 6`) are not held to it, nor is there a daily limit for the Tower of Illusion: no file
  has one, only the ticket.
- Quests for dungeons that this version lacks are not offered, nor are the War Room and the Maze of Millennium: their files are
  there, but the English version's own list leaves them out.
- The original's window for buying Tokens with NX in the middle of a dungeon. Everyone has at least 5 a day instead.
