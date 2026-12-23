# Writing skills

A skill has two files: its numbers are in the original's `skill/CLASS/NAME.skl`, and what it does is a small
program in `content/remake/skill/CLASS/NAME.rhai`. Skills that all classes have are in `skill/common`.
Programs are read when the server starts, so nothing needs rebuilding. The language is [Rhai](https://rhai.rs/book).

```rust
// Moonlight Slash: a wide cut; pressing the key again cuts once more.
const USE = ["again"];

fn start(me) {
    me.play("etc", 61);              // the class's 62nd [etc motion]
    me.strike(38);                   // its 39th [etc attack info]
    me.percent(me.info(0));          // column 0 of the skill's [level info]
    me.sound("SM_MOONLIGHT");
}

fn frame(me, n) {
    if n == 3 { me.effect("moonlight/slash", 1); }   // under character/CLASS/effect/animation
}
```

## Functions that the game calls
| Function | When |
| --- | --- |
| `start(me)` | The skill begins, and again at each `me.enter(stage)`. `me.stage` tells which |
| `frame(me, n)` | The animation reaches frame n |
| `tick(me)` | 60 times a second |
| `hit(me, foe)` | One of its blows lands |
| `hurt(me, foe, amount)` | The fighter is hit meanwhile |
| `land(me)` | Feet touch the ground |
| `over(me)` | The animation or its time is over. Without this function the skill ends then |
| `leave(me)` | The skill ends for any reason |
| `ready(me)` | Asked first: may it be used now? |
| `used(me, skill)` | Any skill of the fighter's has just begun, named by its file. Every learned skill with this function hears it |
| `passive(me)` | Once when learned or when equipment changes, for `me.gift(#{...})` |
| `buff_start`, `buff_tick`, `buff_hit`, `buff_hurt`, `buff_end` | The same for what stays after `me.linger(ms)`. Passive skills have them at work always |
| `buff_threat(me, foe)` | A blow is about to land |

`this` keeps the skill's own notes, such as `this.cuts = 2`. Functions shared by a class are in its `common.rhai` and
are called as `this.name(me, ...)`.

## When a skill can be used
Standing, walking and running always work. More goes into `const USE`:

| Entry | Meaning |
| --- | --- |
| `"air"`, `"attack"`, `"skill"`, `"hurt"` | Also in a jump, out of a basic attack, out of another skill, while reeling |
| `"not standing"` | Only as the others say |
| `"again"` | Its key works once more while it runs, without costs. Look for it with `me.pressed("skill")` |
| `"instead of attack"`, `"instead of jump attack"` | Takes the place of that attack |
| `"jump when down"` | The jump key works while lying down |
| `"raises others"` | Adds a level to the skills that its `[static data]` names |
| `"free NAME"` | That other skill costs no mana |
| `"even unlearned"` | `passive` also runs, at level 0, for those who do not know it |

"Cancel" passives need no program: they let the skill they require break into attacks.

## Words
Numbers: `info(column)`, `fixed(entry of [static data])`, `level`, `casting_ms`, and `info_of`, `fixed_of`, `level_of`,
`class_of` (its `[skill class]`) for other skills by file name. `tuned("name")` reads `data/skill/CLASS.sd`.

| About | Words |
| --- | --- |
| Motion | `play(kind, n)`, `pace("attack", "cast", "move" or "fixed")`, `haste`, `within(ms)`, `set_frame`, `pause`, `resume`, `frame`, `finished` |
| Time | `enter(stage)`, `done()`, `last(ms)`, `every(ms)`, `after(ms)`, `age`, `casting(ms)` |
| Keys | `holds("skill", "attack", "forward", ...)`, `pressed(...)`, `way_x`, `way_y` |
| Moving | `slide(speed, brake)`, `move_at`, `stop`, `steer`, `leap`, `leap_back`, `gravity`, `shift`, `turn`, `face` |
| Blows | `strike(n)`, `percent`, `plus`, `power`, `push`, `raise`, `critical`, `element`, `status`, `again` (strike the same ones once more), `disarm`, `hit(foe)` |
| Safety | `armor("super")`, `ward(physical, magical)`, `invincible(ms)` |
| Others | `foes(behind, ahead, depth)`, `foes_round(radius)`, `friends_round`, `hold`, `release`, `throw_off`, `pull`, `wound`, `afflict`, `suffer` (a status by level alone, no roll) |
| Things | `make(object, x, y, z, #{percent: ...})`, `summon`, `made(object)`, `master` |
| Strength | `boost(name, ms, #{strength: 50})`, `boosted`, `unboost`, `linger(ms)`, `lingers`, `heal`, `restore`, `bleed`, `cool` |
| Pictures | `effect` (stays behind), `wear` and `drop` (moves along), `scene`, `burst`, `shake`, `flash`, `tint`, `outline`, `size` |
| Throwing | `fling(particle file, object, x, y, z[, given])` sends a thing off as a `.ptl` says; `throw_attack` tells which attack throws |
| Monsters | `attack_number`, `act(n)` (begin `[etc motion]` n as an act of its own; false if it cannot), `act_number` (-1 if none), `number(i)` (`[int data]`), `by_level(low, high)`, `hover(yes)` (whether a floater is up), `perish()`, `blessed` (whether an Oath, a bishop's fury or the like is on it) |
| Things of a room | `present(object)` (whether there is one), `things(object)` (all of them), `strike_as(kind, n)` (with one of the ordinary attacks), `clear_the_way()` (nobody is held back by it any more), `trap_rate` (how much faster traps are at this difficulty), `worn` (how often it was broken) |
| Sounds | `sound`, `weapon_sound`, `hit_sound`, `say` |
| Memory, luck | `remember`, `recall`, `chance(percent)`, `random(low, high)`, `pick(n)` |

`crates/dfo-sim/src/words.rs` has them all, with notes.

## Monsters, creatures and things
`content/remake/monster/FOLDER/NAME.rhai` belongs to the `.mob` of that name and works like a passive skill: its
`buff_tick` runs always. `content/remake/creature/NAME.rhai` are the skills of creatures, `NAME_over.rhai` those at
full growth, and `content/remake/passiveobject/...` whatever is thrown, laid or summoned. What several share is in
`monster/common.rhai` (`begins`, `at`, `feels_like`, `leap_and_strike`, `leap_and_bite`, `charge`, `seize`, `puppeteer`,
`call_others`, `throw_net`, `pray`, `show_fury`, `throw_dagger`), `passiveobject/common.rhai` (`fuse`, `blast`, `explode`,
`burn`, `turn_into`, `spread`) and `passiveobject/mapobject/common.rhai`, for what stands in rooms (`scaled`, `soon`, `upon`,
`endure`, `lift`, `bog`, `turn`).

`effect`, `wear` and `drop` take a file or a number: the picture with that number in the `[etc motion]` of the monster or object.

## Trying it out
- `cargo run --release -p dfo-sim --example cast -- 0 46,64 weapon=3` uses skills 46 and 64 of class 0 against three
  dummies and prints each hit and every mistake in the program. `show=yes` prints every picture and sound as well.
- `bash re/practise.sh OUT_FOLDER 0 46,64 hsword` does it in the real client and puts pictures onto pages.
