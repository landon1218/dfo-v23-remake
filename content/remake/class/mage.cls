// What the original keeps in code rather than data. Source: client 006e5860 and 006f3e90.
[combo frames] 3 4
[attack step] 100 -300 200 -300
// A running attack comes to a halt over this many frames.
[dash attack brake] 3
// On frame 3 it goes on at frame 4 if it landed; if not she trips: her own motion 0, speed and
// slowdown. Source: client 006ec208 and 006f3e90.
[dash attack miss] 3 4 0 250 480

// The clothes shown where no avatar is worn (the *_default.equ files).
[outfit] 51400 52600 53000 53800 54200

// What one hears from the fighter. Source: the fields of each class set in its setup code.
[voice]
`jump attack`	`WZ_JUMP_ATK`
`dash attack`	`WZ_DASH_ATK`
`dash attack landed`	`WZ_DASH_HIT`
`dash attack missed`	`WZ_DASH_FALL`
`hurt`	`R_WZ_DMG`
`die`	`WZ_DIE`
`jump`	`WZ_JUMP`
`back step`	`WZ_BACKSTEP`
`no mana`	`WZ_NOMANA`
`cooling down`	`WZ_NOMANA`
`throw`	`R_WZ_THROW`
[/voice]
