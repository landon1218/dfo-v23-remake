// The female gunner. Shares the gunner's code, see gunner.cls.
[combo frames]
[attack step] 0 0 0 0
// A running attack comes to a halt over this many frames.
[dash attack brake] 8

[guns] `etc/gunnerdefaultguninfo.etc`
// `at gun draw speed rate` and `at gun shoot delay rate` in data/skill/gunner.sd.
[gun rates] 1.1 0.9
// Source: the tables from 00d692f8 on.
[shoulder] 45 104
[muzzle level] 84 102 85 106 106 107 98 94 73 99
[muzzle low] 75 72 77 68 94 55 89 59 77 65
[muzzle air] 59 56 60 55 78 41 65 36 62 49
[first hand] 46 -6 46 -5 0 0
[flash] `pistol` `pistol` `musket` `handcannon` `bowgun`

// The clothes shown where no avatar is worn (the *_default.equ files).
[outfit] 1600000 1610000 1640000 1650000 1670000 1680000

// What one hears from the fighter. Source: the fields of each class set in its setup code.
[voice]
`dash attack`	`R_FG_SLIDING`
`hurt`	`R_FG_DMG`
`die`	`R_FG_DIE`
`jump`	`FG_JUMP`
`back step`	`FG_BSTEP`
`no mana`	`R_FG_NOMANA`
`cooling down`	`R_FG_COOLTIME`
`throw`	`FG_SHOT`
[/voice]

// What shows that one has become this sub-class: worn on top of everything else, or specks that rise from this place
// (ahead, before, up) all the time.
[sub-class look]
1	`equipment/character/gunner/growtype/ranger.equ`	0 0 0
2	`equipment/character/gunner/growtype/launcher.equ`	0 0 0
4	`equipment/character/gunner/growtype/spitfire.equ`	0 0 0
[/sub-class look]
