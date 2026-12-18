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
| `skills` | `.\test.ps1 -Mode skills -Class mage` | Runs deterministic 60 Hz simulation rooms for every implemented skill, checking zero Rhai runtime errors, zero missing `.ani`/`.ptl` assets, audio tag lookup, hits/damage, buffs, summons, passive objects, movement, and cooldowns. Filter with `-Only 1,2,3`. |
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
