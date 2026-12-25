# DFO V23 Remake — Implementation Progress & Verification Log

What was done when, and how it is tested. What the game can do is in the [README](../README.md).

## 1. Classes and skills

What is checked automatically (`dfo-tester skills`, see [SKILL_REPORT.md](SKILL_REPORT.md)): every active skill begins; every one that is
meant to strike does so; every picture, particle and sound it names exists; no program makes a mistake.

| Class | Skills | Own programs | Common | Cancel | Tested |
|---|---:|---:|---:|---:|---|
| Slayer (`swordman`, 0) | 117 | 74 | 17 | 15 | 91 pass |
| Fighter (`fighter`, 1) | 121 | 69 | 17 | 19 | 86 pass |
| Gunner (`gunner`, 2) | 115 | 72 | 17 | 16 | 89 pass |
| Mage (`mage`, 3) | 131 | 88 | 17 | 10 | 105 pass |
| Priest (`priest`, 4) | 97 | 53 | 17 | 14 | 70 pass |
| Female Gunner (`atgunner`, 5) | 107 | 64 | 17 | 16 | 81 pass |

The Female Gunner shares the Gunner's programs, which ask `this.female(me)` where she differs. The rest of each class's skills
are passives that the programs of the skills they improve ask for. Three can be learned by nobody in this version: Airy Step, Ghostly
Feast and Nen Disassembly.

An earlier edition of this page called the classes complete when many skills had a program that ran without mistakes but struck
nobody or showed nothing. Section 8 says how they were gone through again.

## 2. Engine & Client Parity Fixes

- **`crates/dfo-client/src/assets.rs`**: Fixed `performs()` to fall back from `skill/atgunner/` to `skill/gunner/` so Female Gunner's shared skills display as playable in the Godot Skills window.
- **`crates/dfo-sim/src/words.rs`**: Updated `made`, `make`, `summon`, and `summon_apart` to accept Rhai `Dynamic` (`i64` or `f64`) indices cleanly, and fixed `HitKind::Magical` compilation.
- **Stat key alignment (`crates/dfo-sim/src/rules.rs`)**: Audited and corrected `boost`/`gift` stat keys across Priest, Mage, and Gunner scripts (`equipment physical attack`, `equipment magical attack`, `equipment physical defense`, `equipment magical defense`, `physical critical hit`, `magical critical hit`, `evasion`, `all active status resistance`, `weapon element`, `physical cut`).
- **Audio tag alignment (`client/game/audio.xml`)**: Audited and fixed Priest, Mage, Gunner, and Female Gunner voice/SFX tags so all newly implemented own class skills resolve cleanly with zero missing audio tags.

## 3. Custom Game Testing Tool Built

See [TESTING.md](TESTING.md) for full usage instructions.

- **Headless CLI & Simulation Suite (`crates/dfo-tester`)**:
  - `audit`: Compiles all Rhai scripts and checks skill coverage per class (`--strict` enforces 0 missing active skills).
  - `skills`: Deterministic 60 Hz multi-scenario simulation over every implemented skill of all 6 classes (checks Rhai runtime errors, `.ani`/`.ptl` assets, `audio.xml` tags, hits, damage, heals, summons, objects, movement, cooldowns) and writes Markdown ([SKILL_REPORT.md](SKILL_REPORT.md)) & JSON (`re/out/skill_report.json`) reports.
  - `parity`: 1:1 DFO V23 physics and class mechanics verification (all 6 class stats/motions, Slayer jump arc ~126 px, basic attacks, Backstep/Quick Rebound, Female Gunner inheritance, Priest party buffs/heals, Mage Elemental Burn/Chasers/Summons, Gunner Heavy Firearm Technique/RX-78).
  - `dungeon`: Live localhost TCP `dfo-server` protocol smoke test for all 6 classes (`Hello -> Register -> CreateCharacter -> Play -> Place + Sheet -> Control -> Snapshot`).
- **Windows Native Launchers (`test.ps1`, `test.bat`)**: One-command runner for `all`, `audit`, `skills`, `parity`, `dungeon`, `godot` (live automated Godot 4.7.2 client capture), and `bench` (interactive Godot Test Bench).
- **In-Game Godot Test Bench (`client/ui/test_bench.gd`)**: Integrated into `client/ui/hud.gd` (`F10` or `--test-bench 1`) for live telemetry/DPS, one-click skill casting, hotbar binding, Learn All, and automated Sweep All.

## 5. Windows and Menus (2026-12-21)

Laid out after the screenshots in `Things Missing & things to fix/Original Game Screenshots/`, which come from a
later 800x600 client: their arrangement, with V23's own art, at 640x480.

- Rebuilt: quest book and tracker, NPC menu and dialog (quests are offered and finished in it), skills, NX shop and
  checkout, party and friends, settings, Esc menu, minimap and town map, NPC shop, map select, item cards, ground labels.
- Quick keys only take things that can be used. The count stands at the top and the key at the bottom.
- `dfo-sim/tests/combat.rs` walks against the edges of every room of every dungeon.
- Tests with `--bot` keep their settings in `user://test.cfg`, not the player's `client.cfg`.

Then, after playing it:

- Things on a map are solid, wear down as they are struck, and give away what is inside.
- Avatars for the skin show, and creatures hatch and follow their owner; both also in the bag, My Info and the shop.
- The cash shop sells what the original's did (`etc/newcashshop.etc`), with its pictures and page numbers.
- Guns are drawn, and hit, only as the wearer's class has them; before, both gunners had each other's guns as well.
- Text is smooth at any size of the window. The mouse pointer is the original's, one picture for each use.
- People greet once, not at every menu. Map select has the original's arrows on the signs themselves.

## 6. The rest of the game (2026-12-22)

- Creatures fight, eat and learn; computer players help and are hunted; the Tower of Illusion; skills by typed commands.
- Duels, emoticons, the glow of reinforced weapons, guilds with their skills, mail, marks and chat.
- Hell Mode with its three fiends and their loot; the tutorial, advice, tips and the guide book; awakening pictures;
  forbidden names and the chat filter; Ctrl shows the names of what lies on the ground.
- Monsters wear their gear and use the attacks that only the original's code knew; bombs, nuts, flasks and disks work.
- Scaled pictures stand where they should: large monsters were drawn 40 to 120 px too low, and explosions off centre.

What is known, guessed and missing is in [PARITY.md](PARITY.md).

Our own, not the original's: the places of skills in the tree (V23 has no such data) and the NX rules
(2,000 to begin with; 100 to 250 for clearing a dungeon of one's level, 50 or 100 a quest, 150 a level).

## 7. The later content (2026-12-23)

- Dungeons: rooms chosen as the original's files say, layouts for those on a quest, guards before the boss, doors that stay
  shut, tickets, Tokens that run out, dungeons won by breaking things. A bot finishes every one of them.
- About 45 programs for traps, generators, barriers and gates, and about 60 for monsters whose attacks were code: Vilmark,
  the Behemoth with the GBL's clergy, the later bosses. Traps are faster at higher difficulties.
- Quests: speeches and letters, people who are away meanwhile, rooms that turn up only for them, companions to be kept alive.
  825 quests are within reach, and by their files none of them asks for something that does not exist (`dfo-tester quests`).
- Things found on the way that had been wrong for long:
  - Monsters got stuck at the corners of barrels, pots and walls and walked on the spot: 486 in 1,007 rooms, now 1.
  - Doors in 21 rooms did nothing when one walked straight at them.
  - Whoever was thrown behind some trees of the White Land could not get out again.
  - Fighters played by the computer (bosses, opponents in the tower, companions) all looked like Slayers.
  - Shields, auras and glows of monsters never showed.
  - Turned pictures were turned the wrong way.

## 8. Version 1.0.0 (2026-12-24)

- Duels in rooms: brawl, team, elimination and deathmatches, with sparring partners, battlefields to choose, ranks that fade, titles
  and tournaments. Wars between guilds.
- The Enchanter's craft: monster cards, solvent and scrolls.
- Every skill of every class gone through again, first by a test that counts blows, then by looking at pictures of it in the real client
  beside its files. Among what that brought: the Mage's Chasers, Teana, the Witch's machines and brews, all of the Summoner's servants,
  the Gunners' robots and mounted guns, the Monk's circle, the Slayer's ghosts and blades, and hundreds of particles, trails and sounds
  that nothing had played.
- Monsters that only code moved: ghosts, golems, the Heart, the undead of the GBL and others now do what their files point at.
- Whoever is beaten has ten seconds to use a Token, and lies on the ground meanwhile. Quests that follow each other, companions who
  are as strong as their files say, blows without a weapon, swords that leave trails.

| Check | Result |
| --- | --- |
| `cargo test --release --workspace` | all pass, a bot finishing every dungeon among them |
| `dfo-tester skills`, all classes | 522 pass, no warnings |
| `dfo-tester audit`, `parity`, `dungeon` | pass |
| `dfo-tester quests` | 826 within reach, none that cannot be done |
| `re/check.gd` | every script of the client compiles |
