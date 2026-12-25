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

`this` keeps the skill's own notes, such as `this.cuts = 2`. The skill itself and what stays of it have different notes:
`me.remember("cuts", 2)` and `me.recall("cuts")` reach both. Functions shared by a class are in its `common.rhai`, those of
all in `skill/common.rhai`, and are called as `this.name(me, ...)`; so is any function that itself uses `this`. A note and
a function must not have the same name.

A constant is written on one line, `const SWING = 2;`, and called `global::SWING` inside functions.

Time is counted in ms from the beginning of the stage: `me.last(500)` in `start` means half a second, in `tick`
it is `me.last(me.age + 500)`. After `me.pause()` a motion goes on only with `me.resume()` or another `play`.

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
| `"lowers mana"` | Column 0 of its table takes that many percent off what every skill costs |
| `"lying"` | Also while lying on the ground |
| `"even unlearned"` | `passive` also runs, at level 0, for those who do not know it |

"Cancel" passives need no program: they let the skill they require break into attacks.

## Words
Numbers: `info(column)`, `fixed(entry of [static data])`, `level`, `casting_ms`, and `info_of`, `fixed_of`, `level_of`,
`class_of` (its `[skill class]`) for other skills by file name. `tuned("name")` reads `data/skill/CLASS.sd`.

| About | Words |
| --- | --- |
| Motion | `play(kind, n)` with `"etc"`, `"attack"`, `"throw"`, `"damage"` or a motion's name; `pace("attack", "cast", "move" or "fixed")`, `haste`, `within(ms)`, `set_frame`, `pause`, `resume`, `frame`, `finished`, `ms_until(frame)` |
| Time | `enter(stage)`, `done()`, `last(ms)`, `time_left`, `every(ms)`, `after(ms)`, `age`, `casting(ms)` |
| What goes on | `doing("run", "attack", "dash attack", "jump attack", "skill", "lying")`, `using(skill)`, `perform()` and `perform(skill)` (begin it now, without mana or a key), `came_from(state)`, `came_at`, `leaping_back()`, `rises_in` (ms until it gets up, or -1), `suffers(status)`, `target` |
| Keys | `holds("skill", "attack", "forward", ...)`, `pressed(...)`, `way_x`, `way_y` |
| Moving | `slide(speed, brake)`, `move_at`, `stop`, `steer`, `leap`, `leap_back`, `gravity`, `shift`, `shift_to`, `set_height`, `turn`, `face`, `turn_away(foe)` |
| Blows | `strike(n)`, `strike("path.atk")`, `strike_as(kind, n)`, `percent`, `plus`, `power`, `more(percent)`, `push`, `raise`, `critical`, `element`, `status`, `again` (strike the same ones once more), `disarm`, `hit(foe)`, `hit_once(foe)`, `spare(foe)`, `struck` (how many so far) |
| More of blows | `reach(px)` (strikes nobody further ahead), `boxes(file)` (with the boxes of another animation), `unholy(percent)` (that much of it on undead, devils and spirits), `against([kinds], percent)` (the same for others), `stuck`, `stun`, `hit_stop`, `reaction` |
| Safety | `armor("super")`, `armor_for(kind, ms)`, `ward(physical, magical)`, `invincible(ms)`, `hide(ms)`, `mana_shield(share, price)`, `barrier(width, strength)` |
| Others | `foes(behind, ahead, depth)`, `foes_round(radius)`, `friends`, `friends_round`, `hold`, `pose`, `release`, `lay`, `throw_off`, `pull`, `provoke`, `wound`, `afflict`, `suffer` (a status by level alone, no roll), `cure`, `unbless(count)`, `sink(levels)` |
| Things | `make(object, x, y, z, #{percent: ...})`, `summon`, `summon_apart`, `made(object)`, `master`, `toughen(health)` (it can be broken, `hurt` hears the blows), `life_left`, `fade(ms)` |
| Strength | `boost(name, ms, #{strength: 50})` (0 ms: for good), `boosted`, `unboost`, `linger(ms)` (0: for good), `lingers`, `stop_lingering`, `heal`, `restore`, `bleed`, `spend`, `cool`, `cooling(skill)`, `resistance(element)` |
| Pictures | `effect` (stays behind and ends with the skill), `wear` and `drop` (moves along), `glow(file, layer, ms)` (worn for as long as it is said again), `scene` (stays, plays once), `burst` (specks), `shake`, `flash`, `tint`, `outline`, `size` |
| More pictures | `pour(file, x, y, z)` and `stem(file)` (specks without end, and their end), `dart(#{head, tail, from: [x, y, z], up, ms, bow})` (a picture that flies here), `trail(file, gap_ms)`, `orbit(file, part, radius, up, ms_per_round)`, `darken(percent)` (the room behind everyone), `weapon_pictures("etc 12", frame)` (names of the weapon in hand) |
| Forms | `take_form(name)`, `leave_form()`: another body or other attacks, from `content/remake/form` |
| Guns | `gun(what)`, `shoot(aim, given)`, `shot_sound()`, `pierce` |
| Throwing | `fling(particle file, object, x, y, z[, given])` sends a thing off as a `.ptl` says; `throw_attack` tells which attack throws |
| Monsters | `attack_number`, `act(n)` (begin `[etc motion]` n as an act of its own; false if it cannot), `act_number` (-1 if none), `number(i)` (`[int data]`), `by_level(low, high)`, `hover(yes)` (whether a floater is up), `perish()`, `blessed` (whether an Oath, a bishop's fury or the like is on it) |
| Things of a room | `present(object)` (whether there is one), `things(object)` (all of them), `strike_as(kind, n)` (with one of the ordinary attacks), `clear_the_way()` (nobody is held back by it any more), `trap_rate` (how much faster traps are at this difficulty), `worn` (how often it was broken) |
| Sounds | `sound` (one that ends in `_LOOP` goes on until the skill ends), `weapon_sound`, `hit_sound`, `say(text)`, `speak(n)` (a line of its file) |
| Memory, luck | `remember`, `recall`, `chance(percent)`, `random(low, high)`, `pick(n)`, `lerp(from, to, at, of)` |

`crates/dfo-sim/src/words.rs` has them all, with notes.

### Places and names of pictures
- `effect` and `wear` take `(file, layer, x ahead, y down, size)`. Layers above 0 are in front of the fighter, below behind,
  and from -100 down on the floor under everyone.
- A name without a folder is in the class's or object's own; `character/`, `common/`, `passiveobject/`, `monster/`, `map/`,
  `creature/` and `remake/` begin whole ones. `worn/JOB/LAYER/etc 12/6/FILE.equ` is a frame of a piece of gear.
- `name#0,1` puts numbers into a file name with `%d%d`, a `+` at the end makes it glow, a `!` holds its last frame.
- Worn pictures go along into the next room, and stop in a frame of 5000 ms or more until they are dropped.

### What is given to a thing
`make` and `fling` hand their map over as the thing's `this`. `power`, `percent`, `plus`, `push`, `raise`, `size`, `speed`, `spare`
and `unholy` go into the attack it is born with; after another `strike` say them again. `make` also knows `after` (ms until it
appears), `life` (ms), `left` (which way it looks), `layers`, `motion` and `attack`; `by: me.master` makes it somebody
else's. A thing without the function `over` is gone when its motion ends. `strike(0)` is the only attack of a thing
that has no `[etc attack info]`.

Notes given to somebody who was just summoned are lost, since they arrive a moment later: leave them with the master.

## Forms
`content/remake/form/NAME.etc` describes what `take_form` turns a fighter into: `[whole]` (another body's animations) or
`[motion]` (some of one's own), `[attack info]`, `[combo frames]`, `[bare hands]`, `[skill]` (which skills still work), `[sure footed]`,
`[light]` and `[shadows] COUNT DELAY_MS`, copies that do everything a little later.

## Looks of advanced classes
`[sub-class look]` in `content/remake/class/CLASS.cls` has rows of five: the class's number, a file, and where it is. An `.equ` is
worn like gear, a `.ptl` gives off specks, and a folder with a `*` at the end is a spirit at one's side (`stay1`, `move1`, ...).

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
  Further options: `at=60,120` (where the dummies stand), `hold=ms`, `again=ms` (keys), `lead=40@0` (another skill first), `also=5:5`
  (other skills learned), `air=`, `down=`, `firm=`, `run=`, `turn=`, `dice=N` (another throw of the dice), `ms=`.
- `cargo run --release -p dfo-tester -- skills mage --only 46,64` checks that they begin, strike, and that every picture and
  sound they name exists.
- `bash re/practise.sh OUT_FOLDER 0 46,64 hsword` does it in the real client and puts pictures onto pages. `PICTURES=48` takes
  more of them, `GROW=2` is the advanced class. Before a number, `j` jumps first, `b` leaps back, `h` holds the key, `r` presses it
  again and again and `a` the attack key.
