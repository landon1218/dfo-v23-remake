# Testing & Parity Verification Guide

This project includes a custom automated testing tool (`crates/dfo-tester`, launched via `test.ps1` / `test.bat`) and an interactive in-game Godot Test Bench (`client/ui/test_bench.gd`) to verify all six classes, their skills, passive objects, combat physics, server protocol, and Godot client rendering.

## Quick Start (Windows)

```powershell
# Full verification suite: GDScript check, script audit, all-class skill simulation,
# 1:1 DFO V23 parity checks, and live TCP server smoke tests for all 6 classes
.\test.ps1

# Generate Markdown + JSON skill verification reports
.\test.ps1 -Mode all -Report docs\SKILL_REPORT.md -Json re\out\skill_report.json
```

Or double-click / run `test.bat` with any of the same arguments.

## Modes

| Mode | Command | What it verifies |
| --- | --- | --- |
| `audit` | `.\test.ps1 -Mode audit -Class all -Strict` | Compiles every `.rhai` skill and passive object script and audits coverage across all 6 classes (`--strict` fails if any active skill is missing). |
| `skills` | `.\test.ps1 -Mode skills -Class mage` | Runs deterministic 60 Hz simulation rooms for every implemented skill, checking zero Rhai runtime errors, zero missing `.ani`/`.ptl` assets, audio tag lookup, hits/damage, buffs, summons, passive objects, movement, and cooldowns. It warns of an active skill that does not begin, and of one that strikes nobody unless it is on the list of peaceful ones (`PEACEFUL` in `crates/dfo-tester/src/skills.rs`). Skills that need others, lying enemies or keys get them (`trial` there). Filter with `-Only 1,2,3`. |
| `parity` | `.\test.ps1 -Mode parity` | Verifies 1:1 DFO V23 rules: all 6 classes load and land basic attacks, Slayer jump arc (~126 px), Backstep/Quick Rebound, Female Gunner fallback inheritance, Priest party buffs & healing, Mage summons & Chasers, Gunner Heavy Firearm Technique & RX-78 Land Runner. |
| `dungeon` | `.\test.ps1 -Mode dungeon -Class all` | Starts a live `dfo-server` on localhost and runs headless TCP protocol clients through register, character creation, town entry, sheet sync, and movement snapshots for all 6 classes. |
| `godot` | `.\test.ps1 -Mode godot -Class priest -Practise "1,4,5,13,69,70"` | Runs GDScript syntax validation (`re/check.gd`), starts `dfo-server`, launches Godot 4.7.2 with the real client + bot, and captures visual skill contact sheets. |
| `bench` | `.\test.ps1 -Mode bench -Class mage` | Seeds a high-level character with all skills unlocked and launches Godot with the interactive **DFO Test Bench** overlay open. |

## Interactive In-Game Godot Test Bench

Press **F10** in-game (or launch with `--test-bench 1` / `.\test.ps1 -Mode bench -Class <class>`) to open the **DFO Test Bench** overlay:

- **Live Telemetry**: Displays real-time `(x, y)` coordinates, HP/MP, active enemies, hits dealt, total damage, and live DPS.
- **One-Click Skill Caster**: Lists every active skill of the current class sorted by level — click any skill to cast it immediately or click `A` to bind it to hotbar slot A.
- **Sweep All**: Automatically fires every working active skill of the current class sequentially inside the live Godot client.
- **Learn All / Reset DPS**: Unlocks learnable skills and resets the live DPS meter.

## Tests of the workspace

`cargo test --release --workspace` runs everything. `crates/dfo-server/tests/play_through.rs` plays through a real
server: the first dungeons and quests, items for quests, the tutorial, the tower, duels, creatures, computer players and
Hell Mode. It takes several minutes. `crates/dfo-sim/tests/monsters.rs` and `items.rs` watch monsters' leaps, bites and
callers, and everything that is thrown.

| Test | What it does |
| --- | --- |
| `dfo-server`, `every_dungeon` | A bot goes through every dungeon, and through every room layout that is only for a quest, until the boss has fallen, with a sword that is ten times as sharp. `DUNGEONS=8,37` takes only those, `SEED=7` another way through them, `JOBS=3` that many at once. With `--nocapture` it says whom it met and who hit it |
| `dfo-server`, `dungeon_rules` | Guards before the boss, tickets, Tokens, rooms and words for those on a quest, letters |
| `dfo-server`, `quests` | Goals, rewards and what quests change |
| `dfo-server`, `arena`, `guilds`, `enchanter`, `services`, `multiplayer` | Duel rooms, tournaments, guilds and their wars, enchanting, shops and mail, several players at once |
| `dfo-sim`, `rooms` | From every door of every room one gets to all others, whoever walks straight at a door touches it, and nobody is caught between trees |
| `dfo-sim`, `ways` | Every eighth room with its own monsters: none walks on the spot. `EVERY=1` takes all rooms, which lasts some minutes |
| `dfo-sim`, `traps` | Traps, generators, barriers and everything else in the rooms that does something |

`dfo-tester quests` looks at every quest: whether its place, its prey and its things exist and what it waits for.

## Skills in the real client

`bash re/practise.sh OUT_FOLDER CLASS 46,64 hsword` seeds a character with everything learned and photographs the skills; see
the end of [SKILLS.md](SKILLS.md). Several can run at once with different `PORT=`s.

## Monsters

| Tool | What it does |
| --- | --- |
| `target/release/examples/idlers.exe 273 422` | Puts each monster before a target that stands still for a while and says which deal no blows, and every `MISTAKE` in their programs. `SHOW=1` prints where it goes, `FAR=1` puts the target somewhere else every four seconds, `DOWN=1` throws it down now and then and lets it wound the monster, `LEVEL=n` sets its level |
| `bash re/look.sh OUT_FOLDER 26 37:7009` | Goes into the boss room of dungeon 26 and into map 7009 of dungeon 37 with the real client and puts pictures of each onto a page |
| `python re/stage.py FILES 262+260 422` | Makes bare rooms with these monsters for `look.sh`: `EXTRA=FILES bash re/look.sh OUT 26:4001 26:4002` |
| `python re/monster_info.py 422` | A monster's motions in short: how long each frame lasts and which ones hit |
| `python re/object_look.py OUT.png FILE.ani` | Draws animations of map objects over their place |
| `python re/things.py 30015` | The files of an object and who uses it |
| `python re/attacks.py 273` | A monster's attacks, their frames, boxes and pictures |
| `python re/monster_look.py OUT.png "folder/file.mob@attack 1:3"` | Draws it with its gear |
| `python re/gear_match.py`, `re/gear_table.py` | Which gear fits which monster |
| `python re/image_rate.py`, `re/image_rotate.py` | How scaled and turned pictures are placed |

## The client by itself

The client's `--bot` plays alone and takes pictures into `--shots FOLDER`. What else it can try: `--windows 1`,
`--ui-check 1`, `--shop 1`, `--quest 1`, `--services 1`, `--maker 1`, `--mail 1`, `--trade host` or `guest`, `--duel host`
or `guest`, `--guild 1`, `--pet 1`, `--fighters DUNGEON`, `--typing ...`, `--practise 86,60`, `--hell X,Y,GATE_X,GATE_Y`,
`--arena 1` (duel rooms and sparring partners), `--enchant 1`, `--fall 1` (is beaten and uses a Token),
`--tutorial 1`, `--avatars N`, `--forge reinforce`, `dismantle` or `safe`, `--sprint 1`, `--stand SECONDS` (does nothing, one
picture every half second) and with it `--throw N` (uses the first N places of the bag in turn); `--look N` goes from room to room of dungeons 9001 and on, which `re/look.py`
makes; `--speeches 1` shows what people say to those on a quest.
