# DFO V23 remake

A new client (Godot 4.7 with a Rust extension) and a new server (Rust) for Dungeon Fighter Online
as it was in version 23. They read the original's own data and aim to play the same, and are built
so that the game can be changed: new classes, skills and monsters are text files.

**This repository has no game files in it.** You need your own folder of DFO V23 (English). The
setup takes the scripts, pictures, sounds and music from it. This is a fan project and has nothing
to do with Neople, Nexon or anyone else who made or ran the game.

## Playing (Windows)
1. Download this repository (green **Code** button, **Download ZIP**) and unpack it, or clone it.
2. Run `setup.bat` and choose your DFO V23 folder, the one with `Script.pvf` in it. You can also
   drop the folder on `setup.bat`. It downloads the programs and the Godot engine, then copies
   1.7 GB out of your folder into `client/game`. Your own folder is only read, never changed, and
   is not needed afterwards.
3. Run `server.bat` to start the standalone server (listens on `0.0.0.0:7050` and prints your local and LAN IP addresses), then run `client.bat` to launch the game. On the Login screen, the Server IP defaults to `127.0.0.1` — enter any host IP (or `IP:PORT`) to connect to another machine. Make an account on the login screen; it is kept in `dfo.sqlite` on the server.

You can also run `play.bat` as a one-click shortcut (it connects to an existing local server if one is running, or starts a temporary one for you). To prefill a remote server IP from the command line, run `client.bat -Server ADDRESS`. To update, download the new version over the old one and run `setup.bat` again. Accounts and game files stay.

Keys: arrows move (twice to run), X attack, C jump, Z after arrows does a skill by its command, A S D F G H and
Q W E R T Y skills, 1 to 6 quick items, V and B the creature's skills, Space talk, I bag, M character info, K skills, F2 quests,
N minimap, P party, L friends, J guild, Ctrl names of what lies on the ground, Enter chat (`/p` to the party, `/g` to the guild,
`/hi`, `/lol` and others show a face), Esc menu, Alt+Enter fullscreen. All of them can be changed in the settings.

## How far it is
Version 1.0.1: what the English version 23 lets one do is in, but for the few things that `docs/PARITY.md` lists as not recovered.
[CHANGELOG.md](CHANGELOG.md) says what each version brought.

- **All six classes** with their advanced classes and awakenings: 522 skills begin, strike and show in an automatic test of
  each, and most were looked at in the real client as well.
- **The world:** towns and their people, every dungeon one can enter, with scoring, cards and loot, the Tower of Illusion, Hell
  Mode, and 826 quests, none of which asks for something that does not exist.
- **Things:** equipment, sets, reinforcing, dismantling, the Enchanter's craft, the safe, shops, avatars, creatures and the
  cash shop, which takes only NX earned by playing.
- **Others:** a server for as many as like, parties of four, friends, chat, mail, trade, guilds with skills and wars, duels in rooms of
  five kinds, sparring partners and tournaments.

A bot finishes every dungeon from start to end, with a sword far too sharp for it; how hard they are has hardly been tried by
people. What only the original's program knew, such as how many monsters, traps and skills move, is rebuilt from
their pictures and numbers.

`docs/PARITY.md` lists every rule taken from the original, with its source, and every guess. `docs/TESTING.md` documents the custom testing tool (`test.ps1` / `crates/dfo-tester`) and in-game Godot Test Bench (`F10`), and `docs/SKILL_REPORT.md` records the automated verification results across all six classes.

## Building it yourself
Install [Rust](https://rustup.rs) with the Visual Studio C++ tools, then run `setup.bat -Build`.
Later, `build.ps1` is enough. `build.ps1 -Test` also runs the tests, which need the game files.

## Where things are
| Folder | What it is |
| --- | --- |
| `crates/dfo-formats` | Reads the original's archives: scripts, pictures, sounds |
| `crates/dfo-data` | Turns scripts into classes, items, monsters, maps, skills |
| `crates/dfo-sim` | The rules of fighting, 60 steps a second. Used by the server only |
| `crates/dfo-protocol` | What client and server say to each other |
| `crates/dfo-server` | Accounts, towns, dungeons, loot, saving |
| `crates/dfo-client` | Drawing, sound and network for Godot |
| `crates/dfo-setup` | Takes the game files from the player's folder |
| `crates/dfo-tester` | Custom automated test, skill verification, and parity tool (`test.ps1` / `test.bat`) |
| `client` | The Godot project: every screen and window, in GDScript |
| `content` | Our own game files: anything here replaces or adds to the original's |
| `re` | Tools for studying the original |

## Changing the game
The server and client both read `content` after the original archive, using the same paths. To
change a goblin, put your own `monster/goblin/goblin.mob` there. A new class is a `.chr` file with
a line in `character/character.usa.lst`, plus `remake/class/NAME.cls` and its skills as small
programs, which [docs/SKILLS.md](docs/SKILLS.md) explains. A list of yours can also take numbers out of
another list of the original's; `content/stackable/stackable.usa.lst` shows how. Nothing needs rebuilding. A built client also loads every
folder inside `mods` next to its program; give the server the same folders with more `--content`.

## Testing the real client
- `.\test.ps1` (or `test.bat`) runs the custom test suite: GDScript checks, Rhai script audit, 60 Hz skill simulation for all six classes, 1:1 parity checks, and live server protocol smoke tests. See [docs/TESTING.md](docs/TESTING.md).
- `.\test.ps1 -Mode bench -Class priest` launches the Godot client with the interactive **DFO Test Bench** overlay (also toggled in-game with `F10`).
- `bash re/play.sh OUT_FOLDER NAME --windows 1` starts a private server and lets a bot log in,
  walk to Lorien, clear it and take pictures.
