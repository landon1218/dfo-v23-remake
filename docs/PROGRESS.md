# DFO V23 Remake — Implementation Progress & Verification Log

All 6 Dungeon Fighter Online V23 (English) character classes, their active and passive skill sets, passive objects, and a custom automated + interactive testing suite are implemented and verified.

## 1. Class & Skill Coverage (All 6 Classes Complete)

Verified via `.\test.ps1 -Mode all -Report docs\SKILL_REPORT.md -Json re\out\skill_report.json`:

- **Compiled Rhai programs**: **674** (`0` compile errors)
- **Missing active skills (`TodoAct`)**: **0** across all 6 classes
- **60 Hz deterministic skill simulation**: **510 skills tested — 465 PASS, 45 WARN, 0 FAIL**

| Class | Job ID | Total Skills | Own Scripts | Common | Cancel | Missing Active | Sim Result (`dfo-tester`) |
|---|---:|---:|---:|---:|---:|---:|---|
| Slayer (`swordman`) | 0 | 117 | 72 | 17 | 15 | 0 | 74 PASS / 15 WARN / **0 FAIL** |
| Fighter (`fighter`) | 1 | 121 | 68 | 17 | 19 | 0 | 78 PASS / 7 WARN / **0 FAIL** |
| Gunner (`gunner`) | 2 | 115 | 69 | 17 | 16 | 0 | 83 PASS / 3 WARN / **0 FAIL** |
| Mage (`mage`) | 3 | 131 | 87 | 17 | 10 | 0 | 90 PASS / 14 WARN / **0 FAIL** |
| Priest (`priest`) | 4 | 97 | 51 | 17 | 14 | 0 | 65 PASS / 3 WARN / **0 FAIL** |
| Female Gunner (`atgunner`) | 5 | 107 | 61* | 17 | 16 | 0 | 75 PASS / 3 WARN / **0 FAIL** |

\* Female Gunner shares `content/remake/skill/gunner/*.rhai` via automatic fallback in `dfo-sim` and `dfo-client`, branching with `this.female(me)` where Female Gunner differs (e.g., Photon Bomb, FM-92 mk2 Lancer, Steyr blast, Gale Force, and `FG_*` voice tags).

### Subclass Breakdown Added / Completed

- **Slayer (`content/remake/skill/swordman/`)**: Complete (Blade Master, Soul Bender, Berserker, Asura).
- **Fighter (`content/remake/skill/fighter/`)**: Complete (Nen Master, Striker, Brawler, Grappler). Fixed float-range bug in `poisonmastery.rhai`.
- **Priest (`content/remake/skill/priest/` & `content/remake/passiveobject/character/priest/`)**:
  - **Monk**: `ducking`, `duckingstraight`, `duckingbodyblow`, `duckingupper`, `willdriver`, `shadowboxer`, `quickparry`, `secondupper`, `twisterofjudgement`, `heavenlycombination`, `hurricaneandroll`, `bigbangpunch`.
  - **Crusader**: `striking`, `bless`, `hpmaxuppersonal`, `hpmaxupparty`, `emblemofsafeguard`, `gloriousbless`, `slowheal`, `fastheal`, `healwind`, `cure`, `fountainoflife`, `divinelight`, `revengeoflight`, `changehptomp`, `grasphandofanger`, `deflectwall`, `flashglobe`, `hammerofrepentance`, `apocalypse`, `armormasteryplatecs`, `graceofgod`, `sacrificeofsoul`.
  - **Exorcist**: `enteringnirvana`, `oppressiontalisman`, `thunderbolttalisman`, `chakraofpassion`, `chakraofcalmness`, `hyunmoo`, `baekho`, `phoenixhammer`, `starintheearth`, `floorofextinction`, `giantweaponlauncher`, `atomic smash`, `armormasteryheavyex`.
  - **Passive Objects**: 11 Priest passive object scripts (`deflectwall`, `flashglobe`, `willdriver`, `oppressiontalisman`, `thunderbolttalisman`, `baekho`, `hyunmoo`, `healwind`, `fountainoflife`, `apocalypse`, `floorofextinction`, etc.).
- **Mage (`content/remake/skill/mage/` & `content/remake/passiveobject/character/mage/`)**:
  - **Elementalist**: All actives + masteries (`elementalburn`, `memorize`, `moveoncast`, `elementalchain`, `magicaltempoup`, all 4 element masteries, `disenchant`, `void`, `arcticburst`, `halloweenbuster`, `astralstorm`, etc.).
  - **Summoner**: All 14 summons (Hodor, Ador, Naias, Wisp, Stalker, Flame Hulk, Aquarius, Glaerin, Dead Murker, Louise, Aukuso, Sandor, Echeverria, Kasijas) + `whip`, `followme`, `sacrificespirit`, `targetit`, `summonmonsterreckless`, `summonmonsteraura`, `upgradesummonskill`, `markthetarget`.
  - **Battle Mage**: `thrust`, `upperswing`, `swing`, `handstrike`, `pokethrow`, `randompiercestrike`, `strengthhandstrike`, `dragonspear`, `chaserlaunch`, `chaserautocreate`, `chasersexplosion`, `bellatrix`, all 5 Chaser passives (`chaserdefault`, `chaserfire`, `chaserwater`, `chaserdark`, `chaserlight`), and 6 Chaser passive object scripts.
  - **Witch**: `provocationdoll`, `chillingpowder`, `deathpowder`, `blackmantle`, `transformflapper`, `sweetcandybar`, `broomspin`, `acidcloud`, `enhancedmagicmissile`, `lavapotion`, `antigravitystarter`, `megadrill`, `fluorecollider`, `heatingfurnace`, `armormasteryleatherwc`, and all Witch machine/hazard passive objects.
- **Gunner & Female Gunner (`content/remake/skill/gunner/` & `content/remake/passiveobject/character/gunner/`)**:
  - **Ranger**: `headshot`, `westernefire`, `revenge`, `wildshot`, `movingfire`, `deathhawk`, `scudgenocide` / `desperado`, `doublegunhawk`, `fastdraw`, `stylish`.
  - **Launcher**: `gattlinggun`, `flamethrower`, `bbq`, `laser`, `chargebeam`, `grenadelauncher`, `steyr`, `quantum`, `extruder`, `fm92` / `fm92mk2`, `satellitelaser`, `heavyfirearm`, `handcannonmastery`.
  - **Spitfire**: `freezingbullet`, `blazingbullet`, `silverbullet`, `crossmore`, `napalm`, `grenade`, `flashmine`, `freezinggrenade`, `c4`, `neil`, `blackrose`, `photonbomb`, bullet hooks in `common.rhai`.
  - **Mechanic**: `landrunner`, `timebomb`, `viper`, `aircombat` / `galeforce`, `tempester`, `g1`, `g2`, `g3`, `sparrowfactory`, `gaebolgpunch`, `robotics`, `detonation`, `mechdrop`, plus all Gunner passive objects.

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

## 4. Verification Summary

| Check | Command | Result |
|---|---|---|
| Release build (`dfo-server`, `dfo-setup`, `dfo_client.dll`) | `.\build.ps1` | **PASS** |
| Simulation & protocol unit tests | `cargo test --release -p dfo-sim -p dfo-protocol` | **42/42 PASS** |
| Data & format unit tests | `cargo test --release -p dfo-data -p dfo-formats` | **31/31 PASS** |
| Server unit tests | `cargo test --release -p dfo-server --lib` | **7/7 PASS** |
| GDScript syntax check (all client scripts incl. `test_bench.gd`) | `re/check.gd` via Godot 4.7.2 | **PASS** |
| Full `dfo-tester` audit + 510-skill sim + 8 parity checks + 6 live TCP smoke tests | `.\test.ps1 -Mode all -Report docs\SKILL_REPORT.md -Json re\out\skill_report.json` | **PASS** (`0 FAIL`, exit code `0`) |
| Live Godot 4.7.2 end-to-end client verification (Priest, Mage, Gunner, Female Gunner) | `.\test.ps1 -Mode godot -Class <class> -Practise "..."` | **PASS** (73 PNG frames captured per class, `0` script errors) |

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
